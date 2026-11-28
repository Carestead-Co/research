// SPDX-License-Identifier: Apache-2.0
//! The reader for the UBS Dictionary of Biblical Hebrew (adapted from SDBH),
//! v0.9.4's English JSON. It keeps what a study counts with: each entry's
//! Strong's numbers, each sense's lexical domain codes and the word-level
//! Scripture references. It reads no definition, gloss, comment or footnote
//! into memory a study can print.
//!
//! A reference is `BBBCCCVVVSSWWW` (book in canonical order from `001`,
//! Hebrew chapter and verse, a segment, and the word in even numbers),
//! optionally followed by a note marker such as `{N:001}`.

use std::collections::{BTreeMap, HashMap};

use serde_json::Value;

/// `(book from 1, Hebrew chapter, Hebrew verse, word from 1)`: the reference's
/// word number halved.
pub type Position = (u8, u16, u16, u16);

/// One dictionary entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    /// The entry's Hebrew lemma as written.
    pub lemma: String,
    /// Its `H` Strong's numbers cut to `H` and four digits (`H0835b` is
    /// `H0835`), sorted and unique. `A` (Aramaic) codes are dropped.
    pub strongs: Vec<String>,
    /// Its senses, as indices into [`Dictionary::senses`].
    pub senses: Vec<u32>,
}

/// One sense (one `LEXMeanings` item).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sense {
    /// Index into [`Dictionary::entries`].
    pub entry: u32,
    /// Each `LEXDomains` item's `DomainCode`, as written.
    pub domains: Vec<String>,
    /// Each non-empty `LEXDomains` `DomainSourceCode`.
    pub sources: Vec<String>,
}

/// The dictionary, indexed by position.
#[derive(Debug, Default)]
pub struct Dictionary {
    pub entries: Vec<Entry>,
    pub senses: Vec<Sense>,
    /// The senses each position names.
    pub at: HashMap<Position, Vec<u32>>,
    /// References read.
    pub references: usize,
    /// References carrying a note marker after the 14 digits.
    pub with_marker: usize,
    /// Positions more than one sense names.
    pub shared_positions: usize,
}

/// `H0835b` as `H0835`; `None` for an Aramaic or unreadable code.
pub fn base_strongs(code: &str) -> Option<String> {
    let digits = code.strip_prefix('H')?;
    let n: String = digits.chars().take_while(char::is_ascii_digit).collect();
    let n: u32 = n.parse().ok()?;
    Some(format!("H{n:04}"))
}

/// One reference's position.
///
/// # Errors
///
/// Fewer than 14 leading digits, a segment other than `00`, or an odd or
/// zero word number.
pub fn position(r: &str) -> Result<Position, String> {
    let head = r
        .get(..14)
        .filter(|h| h.bytes().all(|b| b.is_ascii_digit()));
    let Some(h) = head else {
        return Err(format!("unreadable reference {r:?}"));
    };
    let num = |a: usize, b: usize| h[a..b].parse::<u16>().unwrap_or(0);
    if &h[9..11] != "00" {
        return Err(format!("reference {r:?} has segment {}", &h[9..11]));
    }
    let word = num(11, 14);
    if word == 0 || word % 2 == 1 {
        return Err(format!("reference {r:?} has word {word}"));
    }
    let book = u8::try_from(num(0, 3)).map_err(|_| format!("book in {r:?}"))?;
    Ok((book, num(3, 6), num(6, 9), word / 2))
}

fn strs<'a>(v: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    v.get(key)
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
        .iter()
}

/// Parse `UBSHebrewDic-v0.9.4-en.JSON`.
///
/// # Errors
///
/// Invalid JSON, a top level that is not a list, or an unreadable reference.
pub fn parse(bytes: &[u8]) -> Result<Dictionary, String> {
    let root: Value = serde_json::from_slice(bytes).map_err(|e| format!("SDBH JSON: {e}"))?;
    let list = root.as_array().ok_or("SDBH JSON is not a list")?;
    let mut d = Dictionary::default();
    for e in list {
        let entry = u32::try_from(d.entries.len()).map_err(|_| "too many entries")?;
        let mut strongs: Vec<String> = strs(e, "StrongCodes")
            .filter_map(Value::as_str)
            .filter_map(base_strongs)
            .collect();
        strongs.sort();
        strongs.dedup();
        let mut senses = Vec::new();
        for bf in strs(e, "BaseForms") {
            for m in strs(bf, "LEXMeanings") {
                let id = u32::try_from(d.senses.len()).map_err(|_| "too many senses")?;
                let mut domains = Vec::new();
                let mut sources = Vec::new();
                for x in strs(m, "LEXDomains") {
                    if let Some(c) = x.get("DomainCode").and_then(Value::as_str) {
                        if !c.is_empty() {
                            domains.push(c.to_owned());
                        }
                    }
                    if let Some(c) = x.get("DomainSourceCode").and_then(Value::as_str) {
                        if !c.is_empty() {
                            sources.push(c.to_owned());
                        }
                    }
                }
                for r in strs(m, "LEXReferences").filter_map(Value::as_str) {
                    d.references += 1;
                    if r.len() > 14 {
                        d.with_marker += 1;
                    }
                    let ids = d.at.entry(position(r)?).or_default();
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
                d.senses.push(Sense {
                    entry,
                    domains,
                    sources,
                });
                senses.push(id);
            }
        }
        d.entries.push(Entry {
            lemma: e
                .get("Lemma")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            strongs,
            senses,
        });
    }
    d.shared_positions = d.at.values().filter(|s| s.len() > 1).count();
    Ok(d)
}

/// A domain list (`UBSHebrewDicLexicalDomains-v0.9.4-en.JSON`): code to its
/// English label.
///
/// # Errors
///
/// Invalid JSON or a top level that is not a list.
pub fn domain_labels(bytes: &[u8]) -> Result<BTreeMap<String, String>, String> {
    let root: Value =
        serde_json::from_slice(bytes).map_err(|e| format!("SDBH domains JSON: {e}"))?;
    let list = root.as_array().ok_or("SDBH domains JSON is not a list")?;
    let mut out = BTreeMap::new();
    for x in list {
        let Some(code) = x.get("Code").and_then(Value::as_str) else {
            continue;
        };
        let label = strs(x, "SemanticDomainLocalizations")
            .find(|l| l.get("LanguageCode").and_then(Value::as_str) == Some("en"))
            .and_then(|l| l.get("Label").and_then(Value::as_str))
            .unwrap_or_default();
        out.insert(code.to_owned(), label.to_owned());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_reads_as_book_chapter_verse_and_halved_word() {
        assert_eq!(position("00100100100022"), Ok((1, 1, 1, 11)));
        assert_eq!(position("01900300100002{N:001}"), Ok((19, 3, 1, 1)));
        assert!(position("00100100100021").is_err());
        assert!(position("00100100101002").is_err());
        assert!(position("0010010010").is_err());
    }

    #[test]
    fn strongs_codes_cut_to_four_digits_and_aramaic_drops() {
        assert_eq!(base_strongs("H0835b").as_deref(), Some("H0835"));
        assert_eq!(base_strongs("H1121a").as_deref(), Some("H1121"));
        assert_eq!(base_strongs("A0004"), None);
    }

    #[test]
    fn parse_indexes_senses_by_position_and_keeps_no_text() {
        let json = r#"[{"Lemma":"x","StrongCodes":["H0001","A0002"],"BaseForms":[
            {"LEXMeanings":[
              {"LEXDomains":[{"DomainCode":"001002","DomainSourceCode":""}],
               "LEXSenses":[{"Glosses":["g"]}],
               "LEXReferences":["00100100100002","00100100100004{N:001}"]},
              {"LEXDomains":[{"DomainCode":"003","DomainSourceCode":"001"}],
               "LEXReferences":["00100100100002"]}]}]}]"#;
        let d = parse(json.as_bytes()).unwrap();
        assert_eq!(d.entries[0].strongs, vec!["H0001".to_owned()]);
        assert_eq!(d.at[&(1, 1, 1, 1)], vec![0, 1]);
        assert_eq!(d.at[&(1, 1, 1, 2)], vec![0]);
        assert_eq!(d.senses[1].sources, vec!["001".to_owned()]);
        assert_eq!((d.references, d.with_marker, d.shared_positions), (3, 1, 1));
    }
}
