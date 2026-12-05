// SPDX-License-Identifier: Apache-2.0
//! ORACC's JSON (`corpusjson/<id>.json` and `catalogue.json`), read as lines
//! of lemmatised words (track B4).
//!
//! A text is its `line-start` nodes in document order. Each line holds the
//! `l` (lemma) nodes after it, up to the next `line-start`. Nothing else in
//! a text is read: no translation, and no year a label or a guide word
//! carries is interpreted here.

use serde_json::Value;
use std::collections::BTreeMap;

/// One lemmatised word: citation form, guide word, part of speech and form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Word {
    pub cf: Option<String>,
    pub gw: String,
    pub pos: String,
    pub form: String,
}

impl Word {
    /// The citation form, or "" when the sign group is not lemmatised.
    #[must_use]
    pub fn cf(&self) -> &str {
        self.cf.as_deref().unwrap_or("")
    }

    /// A personal or royal name.
    #[must_use]
    pub fn is_name(&self) -> bool {
        self.cf.is_some() && (self.pos == "PN" || self.pos == "RN")
    }

    /// A geographical or settlement name.
    #[must_use]
    pub fn is_place(&self) -> bool {
        self.cf.is_some() && (self.pos == "GN" || self.pos == "SN")
    }
}

/// One line: its label as the edition prints it, and its words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub label: String,
    pub words: Vec<Word>,
}

impl Line {
    /// True when the label ends in a lower-case letter (`744a`): a sub-line.
    #[must_use]
    pub fn is_subline(&self) -> bool {
        self.label
            .chars()
            .last()
            .is_some_and(|c| c.is_ascii_lowercase())
    }

    /// True when any word has this citation form.
    #[must_use]
    pub fn has(&self, cf: &str) -> bool {
        self.words.iter().any(|w| w.cf() == cf)
    }
}

fn walk(v: &Value, out: &mut Vec<Line>) {
    match v {
        Value::Object(m) => {
            let node = m.get("node").and_then(Value::as_str);
            if node == Some("d") && m.get("type").and_then(Value::as_str) == Some("line-start") {
                let label = m
                    .get("label")
                    .or_else(|| m.get("n"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                out.push(Line {
                    label,
                    words: Vec::new(),
                });
            }
            if node == Some("l") {
                if let (Some(line), Some(f)) = (out.last_mut(), m.get("f")) {
                    let s = |k: &str| f.get(k).and_then(Value::as_str).unwrap_or("").to_string();
                    let cf = f.get("cf").and_then(Value::as_str).map(str::to_string);
                    line.words.push(Word {
                        cf,
                        gw: s("gw"),
                        pos: s("pos"),
                        form: s("form"),
                    });
                }
            }
            for x in m.values() {
                walk(x, out);
            }
        }
        Value::Array(a) => {
            for x in a {
                walk(x, out);
            }
        }
        _ => {}
    }
}

/// The lines of one corpusjson text.
///
/// # Errors
///
/// Bytes that are not JSON.
pub fn lines(bytes: &[u8]) -> Result<Vec<Line>, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    walk(&v, &mut out);
    Ok(out)
}

/// A catalogue entry: the fields B4 reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub ruler: String,
    pub provenience: String,
    pub designation: String,
}

/// A project's `catalogue.json`, by text id.
///
/// # Errors
///
/// Bytes that are not JSON, or no `members` object.
pub fn catalogue(bytes: &[u8]) -> Result<BTreeMap<String, Entry>, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let m = v
        .get("members")
        .and_then(Value::as_object)
        .ok_or("catalogue: no members")?;
    Ok(m.iter()
        .map(|(k, e)| {
            let s = |f: &str| e.get(f).and_then(Value::as_str).unwrap_or("").to_string();
            (
                k.clone(),
                Entry {
                    ruler: s("ruler"),
                    provenience: s("provenience"),
                    designation: s("designation"),
                },
            )
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_collect_lemmas_in_document_order() {
        let j = br#"{"cdl":[{"node":"d","type":"line-start","label":"910"},
          {"node":"l","f":{"cf":"Adad-nerari_II","gw":"king","pos":"RN","form":"x"}},
          {"node":"d","type":"line-start","label":"910a"},
          {"node":"l","f":{"form":"x"}}]}"#;
        let l = lines(j).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].words[0].cf(), "Adad-nerari_II");
        assert!(l[0].words[0].is_name());
        assert!(!l[0].is_subline() && l[1].is_subline());
        assert_eq!(l[1].words[0].cf, None);
    }
}
