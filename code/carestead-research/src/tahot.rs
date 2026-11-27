// SPDX-License-Identifier: Apache-2.0
//! The TAHOT token reader: one token per morpheme of a STEPBible TAHOT row,
//! keeping the letter, the grammar and verse 0, and dropping every English
//! column. Copied from the Carestead product's `flock-scripture-data` crate
//! (`tokens.rs` and `strongs::row_ref`) at commit `33f04d8d5`; only the
//! TAGNT half is left out.

use std::collections::BTreeSet;

use crate::books;

/// TAHOT's punctuation tags: maqqef, paseq, sof pasuq and the paragraph signs.
/// Not tokens; every other `H90xx` tag is.
pub const PUNCTUATION: [&str; 5] = ["H9014", "H9015", "H9016", "H9017", "H9018"];

/// One source token: one morpheme of a TAHOT row, or one TAGNT row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// `Rut.1.20#01.2`: the row reference with its alternate numbering
    /// removed, then the token's place in the row, from 1. `.0` is a row with
    /// no token (`Rut.3.12#05.0`).
    pub id: String,
    /// `Rut.1.20`, in the English numbering.
    pub verse: String,
    /// `H`, `A` or `G`: the language letter a form table keys on.
    pub lang: &'static str,
    /// The word or morpheme as written.
    pub surface: String,
    /// STEPBible's transliteration.
    pub translit: String,
    /// The Strong's number with its extended letter, joined by `+` for a
    /// TAGNT word with two numbers. Empty on a no-token row.
    pub lemma: String,
    /// The grammar code, without TAHOT's language letter, joined by `+` for a
    /// TAGNT word with two numbers.
    pub morph: String,
    /// Whether a drafter renders it. `false` is the sheet's `variant-only`.
    pub base: bool,
    /// What the row lists, on its first token only, with no English.
    pub variants: String,
    /// TAGNT's editions for this word; empty for TAHOT.
    pub witnesses: String,
}

/// What the row check (D0, from the product's track 292) checks about one row
/// against the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowCheck {
    /// The reference as written, with its type (`Rut.3.12#05=Q(K)`).
    pub row: String,
    /// Whether the row is a base row.
    pub base: bool,
    /// Tokens the row gave.
    pub tokens: usize,
    /// Parts of the grammar column.
    pub morph_parts: usize,
    /// Whether the word column is empty.
    pub empty_surface: bool,
    /// Whether the word column splits into as many parts as the tag column.
    pub aligned: bool,
}

impl RowCheck {
    /// D0's check of a base row: its tokens match its grammar column, it
    /// aligns with its tag column, and only a row with an empty surface may
    /// give no token.
    pub fn holds(&self) -> bool {
        self.aligned && self.tokens == self.morph_parts && (self.tokens > 0 || self.empty_surface)
    }
}

/// A file's tokens and the row checks that go with them.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Rows {
    /// In file order.
    pub tokens: Vec<Token>,
    /// One per row kept.
    pub checks: Vec<RowCheck>,
}

impl Rows {
    /// Another file's rows, after this one's.
    pub fn extend(&mut self, other: Self) {
        self.tokens.extend(other.tokens);
        self.checks.extend(other.checks);
    }

    /// Refuse an id two tokens share: an English verse built from two Hebrew
    /// verses numbers each part's words from 1, so a book that has one needs
    /// a new id form, not a silent overwrite.
    ///
    /// # Errors
    ///
    /// The first duplicate.
    pub fn check_unique(&self) -> Result<(), String> {
        let mut seen = BTreeSet::new();
        for t in &self.tokens {
            if !seen.insert(t.id.as_str()) {
                return Err(format!("two tokens share the id {}", t.id));
            }
        }
        Ok(())
    }
}

/// `Psa.23.0(23.1)#01=L` as `("Psa.23.0", "#01", "L")`, its alternate numbering
/// removed. `None` for a line that is not a word row.
fn row_parts(cell: &str) -> Result<Option<(String, String, String)>, String> {
    if row_ref(cell)?.is_none() {
        return Ok(None);
    }
    let (reference, kind) = cell.split_once('=').unwrap_or((cell, ""));
    let (verse, word) = reference.split_once('#').unwrap_or((reference, ""));
    let english = verse.split(['(', '[', '{']).next().unwrap_or(verse);
    Ok(Some((
        english.to_owned(),
        format!("#{word}"),
        kind.to_owned(),
    )))
}

/// A TAHOT or TAGNT word cell's listed entries, split on `splits`.
fn entries<'a>(cell: &'a str, splits: &'a [char]) -> impl Iterator<Item = &'a str> {
    cell.split(splits).map(str::trim).filter(|e| !e.is_empty())
}

/// A TAHOT meaning variant without its quoted English:
/// `K= 'im (אִם) "if" (H0518B=HTc)` is `K= 'im (אִם) (H0518B=HTc)`.
fn tahot_meaning(entry: &str) -> String {
    let mut out = String::new();
    for (i, part) in entry.split('"').enumerate() {
        if i % 2 == 0 {
            out.push_str(part);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One parsed TAHOT row, before its verse's base rows are known.
struct TahotRow {
    verse: String,
    word: String,
    kind: String,
    row: String,
    lang: &'static str,
    tags: Vec<(usize, String)>,
    surfaces: Vec<String>,
    translit: Vec<String>,
    morphs: Vec<String>,
    variants: String,
    empty_surface: bool,
}

/// Every `\`-joined part of every `/`-part, with its `/` index.
fn flatten(cell: &str) -> Vec<(usize, &str)> {
    cell.split('/')
        .enumerate()
        .flat_map(|(i, part)| part.split('\\').map(move |p| (i, p)))
        .collect()
}

fn tahot_row(cols: &[&str], verse: String, word: String, kind: String) -> TahotRow {
    let cell = |i: usize| cols.get(i).map_or("", |s| s.trim());
    let tags = flatten(cell(4))
        .into_iter()
        .map(|(i, t)| (i, t.replace(['{', '}', '+'], "").trim().to_owned()))
        .collect();
    let grammar = cell(5);
    let lang = if grammar.starts_with('A') { "A" } else { "H" };
    let mut morphs: Vec<String> = grammar
        .split('/')
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .map(str::to_owned)
        .collect();
    if let Some(first) = morphs.first_mut() {
        *first = first
            .strip_prefix(['H', 'A'])
            .map_or_else(|| first.clone(), str::to_owned);
    }
    let mut variants: Vec<String> = entries(cell(6), &['¦']).map(tahot_meaning).collect();
    variants.extend(entries(cell(7), &['¦', ';']).map(str::to_owned));
    TahotRow {
        verse,
        word,
        kind,
        row: cols[0].to_owned(),
        lang,
        tags,
        surfaces: flatten(cell(1))
            .into_iter()
            .map(|(_, s)| s.trim().to_owned())
            .collect(),
        translit: cell(2).split('/').map(|t| t.trim().to_owned()).collect(),
        morphs,
        variants: variants.join(" ; "),
        empty_surface: cell(1).is_empty(),
    }
}

/// Every row of `keep`'s verses in one TAHOT file. A base row is typed `L` or
/// `Q`, with any bracketed suffix; a verse with none takes its `R` rows. A
/// base row with an empty surface is `variant-only`, as any other row is.
///
/// # Errors
///
/// A word row with an unknown book.
pub fn tahot(src: &str, keep: impl Fn(&str) -> bool) -> Result<Rows, String> {
    let mut rows = Vec::new();
    for (n, line) in src.lines().enumerate() {
        let cols: Vec<&str> = line.split('\t').collect();
        let at = |e: String| format!("TAHOT line {}: {e}", n + 1);
        let Some((verse, word, kind)) = row_parts(cols[0]).map_err(at)? else {
            continue;
        };
        if keep(&verse) {
            rows.push(tahot_row(&cols, verse, word, kind));
        }
    }
    let main: BTreeSet<&str> = rows
        .iter()
        .filter(|r| r.kind.starts_with(['L', 'Q']))
        .map(|r| r.verse.as_str())
        .collect();
    let mut out = Rows::default();
    for r in &rows {
        let typed_base = r.kind.starts_with(['L', 'Q'])
            || (r.kind.starts_with('R') && !main.contains(r.verse.as_str()));
        let base = typed_base && !r.empty_surface;
        let aligned = r.tags.len() == r.surfaces.len() || r.empty_surface;
        let mut place = 0_usize;
        for (k, (slash, tag)) in r.tags.iter().enumerate() {
            if tag.is_empty() || PUNCTUATION.contains(&tag.as_str()) {
                continue;
            }
            place += 1;
            out.tokens.push(Token {
                id: format!("{}{}.{place}", r.verse, r.word),
                verse: r.verse.clone(),
                lang: r.lang,
                surface: r.surfaces.get(k).cloned().unwrap_or_default(),
                translit: r.translit.get(*slash).cloned().unwrap_or_default(),
                lemma: tag.clone(),
                morph: r.morphs.get(place - 1).cloned().unwrap_or_default(),
                base,
                variants: if place == 1 {
                    r.variants.clone()
                } else {
                    String::new()
                },
                witnesses: String::new(),
            });
        }
        if place == 0 {
            out.tokens.push(Token {
                id: format!("{}{}.0", r.verse, r.word),
                verse: r.verse.clone(),
                lang: r.lang,
                surface: String::new(),
                translit: String::new(),
                lemma: String::new(),
                morph: String::new(),
                base: false,
                variants: r.variants.clone(),
                witnesses: String::new(),
            });
        }
        out.checks.push(RowCheck {
            row: r.row.clone(),
            base: typed_base,
            tokens: place,
            morph_parts: r.morphs.len(),
            empty_surface: r.empty_surface,
            aligned,
        });
    }
    Ok(out)
}

/// `Mat.1.1#01=NKO` (or `Psa.3.1(3.2)#01=L`) as `(OSIS verse, row type)`, the
/// English-numbered reference first. `None` for any other line (headers,
/// the `#` summary lines, blank lines).
///
/// # Errors
///
/// An unknown book, or a reference that does not read as chapter and verse.
pub fn row_ref(cell: &str) -> Result<Option<(String, &str)>, String> {
    let Some((reference, kind)) = cell.split_once('=') else {
        return Ok(None);
    };
    let Some((verse, word_no)) = reference.split_once('#') else {
        return Ok(None);
    };
    if verse.is_empty() || word_no.is_empty() || !word_no.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(None);
    }
    // From here the cell IS a word row: an unreadable reference is an error,
    // never a skip, or a whole verse's words would vanish without a word.
    let unreadable = || format!("unreadable reference {cell:?}");
    // The leading number is the one the BSB uses. The alternate after it is
    // TAHOT's Hebrew numbering (`Psa.3.1(3.2)`) or, in TAGNT, the KJV's for a
    // word on a verse boundary (`2Co.13.12[13.13]`, `Rom.16.25{14.24}`).
    let english = verse.split(['(', '[', '{']).next().unwrap_or(verse);
    let mut parts = english.split('.');
    let (Some(book), Some(chapter), Some(v), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(unreadable());
    };
    let (Ok(chapter), Ok(v)) = (chapter.parse::<u16>(), v.parse::<u16>()) else {
        return Err(unreadable());
    };
    let osis = books::osis_for_usfm(&book.to_ascii_uppercase())
        .ok_or_else(|| format!("unknown book {book:?} in {cell:?}"))?;
    Ok(Some((format!("{osis}.{chapter}.{v}"), kind)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tahot_line(cells: &[&str]) -> String {
        cells.join("\t")
    }

    fn pilot_hebrew() -> String {
        [
            tahot_line(&[
                "Rut.1.20#01=L",
                "וַ/תֹּ֣אמֶר",
                "va./To.mer",
                "and/ she said",
                "H9001/{H0559}",
                "Hc/Vqw3fs",
                "",
                "",
                "H0559",
            ]),
            tahot_line(&[
                "Rut.3.5#04=L",
                "אֲשֶׁר\\־",
                "'a.Sher-",
                "which",
                "{H0834A}\\H9014",
                "HTr",
            ]),
            tahot_line(&[
                "Rut.3.5#05=Q(K)",
                "תֹּאמְרִ֥י/ /אֵלַ֖/י",
                "tom.Ri/ /e.La/i",
                "you say/ /to/ me",
                "{H0559}/ /{H0413}/H9030",
                "HVqi2fs//Rd/Sp1bs",
                "K= tom.Ri (תֹּאמְרִ֥י) \"you are saying\" (H0559=HVqi2fs)",
                "L= תֹּאמְרִ֥יֵַ֖ ¦ ;",
            ]),
            tahot_line(&[
                "Rut.3.12#05=Q(K)",
                "",
                "[ ]",
                "",
                "",
                "",
                "K= 'im (אִם) \"if\" (H0518B=HTc)",
                "L= אם ¦ ;",
            ]),
            tahot_line(&[
                "Psa.23.0(23.1)#01=L",
                "מִזְמ֥וֹר",
                "miz.Mor",
                "a psalm",
                "{H4210}",
                "HNcmsa",
            ]),
            tahot_line(&["Exo.1.1#01=X", "זֶה", "zeh", "this", "{H2088}", "HTd"]),
        ]
        .join("\n")
    }

    #[test]
    fn a_tahot_row_splits_into_morphemes_with_no_english() {
        let rows = tahot(&pilot_hebrew(), |v| !v.starts_with("Exo")).unwrap();
        rows.check_unique().unwrap();
        let by_id = |id: &str| rows.tokens.iter().find(|t| t.id == id).unwrap();
        let waw = by_id("Rut.1.20#01.1");
        assert_eq!(
            (waw.lemma.as_str(), waw.morph.as_str(), waw.lang),
            ("H9001", "c", "H")
        );
        let say = by_id("Rut.1.20#01.2");
        assert_eq!(
            (say.lemma.as_str(), say.morph.as_str()),
            ("H0559", "Vqw3fs")
        );
        assert_eq!(say.surface, "תֹּ֣אמֶר");
        assert_eq!(say.translit, "To.mer");
        // A title is verse 0, and its id drops the Hebrew numbering.
        assert_eq!(by_id("Psa.23.0#01.1").verse, "Psa.23.0");
        // Neither the translation column nor a variant's quoted gloss survives.
        for t in &rows.tokens {
            assert!(!t.variants.contains('"'), "{t:?}");
            assert!(!t.variants.contains("saying"), "{t:?}");
            assert!(!t.surface.contains("said"), "{t:?}");
        }
        assert!(by_id("Rut.3.5#05.1").variants.starts_with("K= tom.Ri ("));
    }

    #[test]
    fn punctuation_and_blank_parts_are_not_tokens() {
        let rows = tahot(&pilot_hebrew(), |v| v == "Rut.3.5").unwrap();
        let ids: Vec<&str> = rows.tokens.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "Rut.3.5#04.1",
                "Rut.3.5#05.1",
                "Rut.3.5#05.2",
                "Rut.3.5#05.3"
            ]
        );
        assert_eq!(rows.tokens[2].morph, "Rd");
        assert_eq!(rows.tokens[2].translit, "e.La");
        assert!(rows.checks.iter().all(RowCheck::holds));
    }

    #[test]
    fn an_empty_qere_is_variant_only_with_a_place_0_id() {
        let rows = tahot(&pilot_hebrew(), |v| v == "Rut.3.12").unwrap();
        assert_eq!(rows.tokens.len(), 1);
        let t = &rows.tokens[0];
        assert_eq!(t.id, "Rut.3.12#05.0");
        assert!(!t.base);
        assert_eq!(t.variants, "K= 'im (אִם) (H0518B=HTc) ; L= אם");
        assert!(rows.checks[0].holds());
    }

    #[test]
    fn d0_refuses_a_row_whose_tokens_do_not_match_its_grammar() {
        let line = tahot_line(&["Rut.1.1#01=L", "א/ב", "a/b", "x", "H0001/H0002", "HNcmsa"]);
        let rows = tahot(&line, |_| true).unwrap();
        assert!(!rows.checks[0].holds());
        let line = tahot_line(&["Rut.1.1#01=L", "א", "a", "x", "H0001/H0002", "HNcmsa/Sp3ms"]);
        let rows = tahot(&line, |_| true).unwrap();
        assert!(!rows.checks[0].holds());
        // A row with a surface and no token.
        let line = tahot_line(&["Rut.1.1#01=L", "א", "a", "x", "H9016", ""]);
        let rows = tahot(&line, |_| true).unwrap();
        assert!(!rows.checks[0].holds());
    }

    #[test]
    fn an_r_row_is_base_only_in_a_verse_with_no_main_row() {
        let src = [
            tahot_line(&["Rut.1.1#01=L", "א", "a", "x", "H0001", "HNcmsa"]),
            tahot_line(&["Rut.1.1#02=R", "ב", "b", "x", "H0002", "HNcmsa"]),
            tahot_line(&["Rut.1.2#01=R", "ג", "c", "x", "H0003", "HNcmsa"]),
        ]
        .join("\n");
        let rows = tahot(&src, |_| true).unwrap();
        let base: Vec<bool> = rows.tokens.iter().map(|t| t.base).collect();
        assert_eq!(base, [true, false, true]);
    }
}
