// SPDX-License-Identifier: Apache-2.0
//! Track B6: what the manuscript pairs that B5's V2 found non-adjacent are.
//! The registration is
//! `bible/share-alike/registrations/B6-eponym-pair-variant-audit.md`. Class
//! and claim names (REPEAT, OMIT, DISPLACE, INVERT, C1, C2) are its.

use crate::b4::{name_positions, Corpus};
use crate::oracc::{Line, Word};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// A non-adjacent pair's class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// The same name twice in a row.
    Repeat,
    /// In composite order with a gap, and none of the skipped names is
    /// anywhere in the manuscript.
    Omit,
    /// In composite order with a gap, and a skipped name is elsewhere in the
    /// manuscript.
    Displace,
    /// No occurrence of the second name follows an occurrence of the first.
    Invert,
}

/// One non-adjacent pair, classified.
#[derive(Clone, Debug)]
pub struct Pair {
    pub family: &'static str,
    pub manuscript: String,
    pub a: String,
    pub b: String,
    pub class: Class,
    /// The smallest forward gap (composite positions) for a skip.
    pub gap: Option<usize>,
}

fn heads(lines: &[Line]) -> Vec<Option<&Word>> {
    lines
        .iter()
        .map(|l| l.words.first().filter(|w| w.is_name()))
        .collect()
}

/// Per family: (candidates, found, adjacent, classified non-adjacent pairs).
#[must_use]
pub fn audit(
    c: &Corpus,
    family: &'static str,
    prefix: &str,
    composite: &[Line],
) -> (usize, usize, usize, Vec<Pair>) {
    let pos = name_positions(composite);
    let year_names: Vec<Option<String>> = composite
        .iter()
        .filter(|l| !l.is_subline())
        .map(|l| {
            l.words
                .iter()
                .find(|w| w.is_name())
                .map(|w| w.cf().to_string())
        })
        .collect();
    let (mut cand, mut found, mut adj) = (0, 0, 0);
    let mut out = Vec::new();
    for (d, lines) in c.manuscripts.iter().filter(|(d, _)| d.starts_with(prefix)) {
        let hs = heads(lines);
        // A line's first name (PN or RN), wherever it falls on the line, as
        // the registration's DISPLACE rule reads it.
        let in_ms: BTreeSet<&str> = lines
            .iter()
            .filter_map(|l| l.words.iter().find(|w| w.is_name()).map(Word::cf))
            .collect();
        for w in hs.windows(2) {
            let (Some(a), Some(b)) = (w[0], w[1]) else {
                continue;
            };
            cand += 1;
            let (Some(pa), Some(pb)) = (pos.get(a.cf()), pos.get(b.cf())) else {
                continue;
            };
            found += 1;
            if pa.iter().any(|i| pb.contains(&(i + 1))) {
                adj += 1;
                continue;
            }
            let gap = pa
                .iter()
                .flat_map(|i| {
                    pb.iter()
                        .filter(move |j| **j > i + 1)
                        .map(move |j| (*i, j - i))
                })
                .min_by_key(|x| x.1);
            let class = if a.cf() == b.cf() {
                Class::Repeat
            } else if let Some((i, g)) = gap {
                let skipped = (i + 1..i + g).filter_map(|k| year_names.get(k).cloned().flatten());
                if skipped.into_iter().any(|n| in_ms.contains(n.as_str())) {
                    Class::Displace
                } else {
                    Class::Omit
                }
            } else {
                Class::Invert
            };
            out.push(Pair {
                family,
                manuscript: d.clone(),
                a: a.cf().to_string(),
                b: b.cf().to_string(),
                class,
                gap: if matches!(class, Class::Omit | Class::Displace) {
                    gap.map(|x| x.1)
                } else {
                    None
                },
            });
        }
    }
    (cand, found, adj, out)
}

/// B6's unit count: candidates, found and non-adjacent pairs per family,
/// never a class.
#[must_use]
pub fn units(c: &Corpus) -> String {
    let mut r = String::from("# Track B6 unit count\n\n");
    for (f, p, comp) in [
        ("List", "SAAS 2 A", &c.list),
        ("Chronicle", "SAAS 2 B", &c.chronicle),
    ] {
        let (cand, found, adj, pairs) = audit(c, f, p, comp);
        let _ = writeln!(
            r,
            "* {f} manuscripts: {cand} candidate pairs, {found} found, {} non-adjacent",
            found - adj
        );
        debug_assert_eq!(pairs.len(), found - adj);
    }
    r
}

/// Run B6 and write its report.
#[must_use]
pub fn run(c: &Corpus, registered: &[(usize, usize, usize)]) -> String {
    let mut r = String::from("# Track B6 run\n\n## V\n\n");
    let fams = [
        ("List", "SAAS 2 A", &c.list),
        ("Chronicle", "SAAS 2 B", &c.chronicle),
    ];
    let res: Vec<_> = fams
        .iter()
        .map(|(f, p, comp)| audit(c, f, p, comp))
        .collect();
    let got: Vec<(usize, usize, usize)> = res.iter().map(|x| (x.0, x.1, x.1 - x.2)).collect();
    let v0 = got == registered;
    let v1 = res.iter().all(|x| x.3.len() == x.1 - x.2);
    let _ = writeln!(
        r,
        "* V0 (units equal the registered count {registered:?}): {got:?}: {}",
        if v0 { "PASS" } else { "FAIL" }
    );
    let _ = writeln!(
        r,
        "* V1 (every non-adjacent pair has exactly one class): {}",
        if v1 { "PASS" } else { "FAIL" }
    );
    let all: Vec<&Pair> = res.iter().flat_map(|x| x.3.iter()).collect();
    let found: usize = res.iter().map(|x| x.1).sum();
    let mut n: BTreeMap<Class, usize> = BTreeMap::new();
    for p in &all {
        *n.entry(p.class).or_default() += 1;
    }
    let get = |k: Class| n.get(&k).copied().unwrap_or(0);
    let skips = get(Class::Omit) + get(Class::Displace);
    let _ = writeln!(r, "\n## Classes (both families)\n");
    for k in [Class::Repeat, Class::Omit, Class::Displace, Class::Invert] {
        let _ = writeln!(r, "* {k:?}: {}", get(k));
    }
    let _ = writeln!(r, "\n## Claims\n");
    if !(v0 && v1) {
        let _ = writeln!(r, "V0 or V1 failed: no claim is read.");
    } else {
        // C1: skips are at least 90% of the non-adjacent pairs.
        let c1 = !all.is_empty() && skips * 10 >= all.len() * 9;
        let _ = writeln!(
            r,
            "* C1 (OMIT + DISPLACE are at least 90% of the {} non-adjacent pairs): {skips} of {}: {}",
            all.len(),
            all.len(),
            if c1 { "shown" } else { "not shown" }
        );
        // C2: inversions are at most 1% of all found pairs.
        let inv = get(Class::Invert);
        let c2 = found > 0 && inv * 100 <= found;
        let _ = writeln!(
            r,
            "* C2 (INVERT is at most 1% of the {found} found pairs): {inv}: {}",
            if c2 { "shown" } else { "not shown" }
        );
    }
    let _ = writeln!(r, "\n## Descriptive (decides nothing)\n");
    for (f, _, _) in fams {
        let mut m: BTreeMap<Class, usize> = BTreeMap::new();
        for p in all.iter().filter(|p| p.family == f) {
            *m.entry(p.class).or_default() += 1;
        }
        let _ = writeln!(r, "* D1 {f}: {m:?}");
    }
    let mut gaps: BTreeMap<usize, usize> = BTreeMap::new();
    for p in &all {
        if let Some(g) = p.gap {
            *gaps.entry(g).or_default() += 1;
        }
    }
    let _ = writeln!(
        r,
        "* D2 skip gaps (composite positions apart: pairs): {gaps:?}"
    );
    let _ = writeln!(r, "* D3 every non-adjacent pair:");
    for p in &all {
        let _ = writeln!(
            r,
            "  * {} {}: {} -> {}: {:?}{}",
            p.family,
            p.manuscript,
            p.a,
            p.b,
            p.class,
            p.gap.map_or(String::new(), |g| format!(" (gap {g})"))
        );
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(cf: &str) -> Word {
        Word {
            cf: Some(cf.into()),
            gw: String::new(),
            pos: "PN".into(),
            form: String::new(),
        }
    }
    fn line(label: &str, n: &str) -> Line {
        Line {
            label: label.into(),
            words: vec![w(n)],
        }
    }

    fn corpus(ms: &[&str]) -> Corpus {
        Corpus {
            list: ["A", "B", "C", "D", "E"]
                .iter()
                .enumerate()
                .map(|(i, n)| line(&i.to_string(), n))
                .collect(),
            chronicle: Vec::new(),
            manuscripts: vec![(
                "SAAS 2 A01".into(),
                ms.iter()
                    .enumerate()
                    .map(|(i, n)| line(&i.to_string(), n))
                    .collect(),
            )],
            texts: Vec::new(),
        }
    }

    #[test]
    fn each_class_is_assigned_by_its_rule() {
        // A,B adjacent; B,D omits C (C not in ms); D,D repeat; D,A inverts.
        let c = corpus(&["A", "B", "D", "D", "A"]);
        let (cand, found, adj, pairs) = audit(&c, "List", "SAAS 2 A", &c.list);
        assert_eq!((cand, found, adj), (4, 4, 1));
        let classes: Vec<Class> = pairs.iter().map(|p| p.class).collect();
        assert_eq!(classes, vec![Class::Omit, Class::Repeat, Class::Invert]);
        assert_eq!(pairs[0].gap, Some(2));
    }

    #[test]
    fn a_skipped_name_present_elsewhere_is_a_displacement() {
        // A,C skips B, and B is later in the manuscript.
        let c = corpus(&["A", "C", "B"]);
        let (_, _, _, pairs) = audit(&c, "List", "SAAS 2 A", &c.list);
        assert_eq!(pairs[0].class, Class::Displace);
        // C,B inverts.
        assert_eq!(pairs[1].class, Class::Invert);
    }

    #[test]
    fn a_skipped_name_later_on_a_line_still_counts_as_present() {
        // A,C skips B; B is the first name of a line that opens with another word.
        let mut c = corpus(&["A", "C"]);
        let mut formula = w("ina");
        formula.pos = "PRP".into();
        c.manuscripts[0].1.push(Line {
            label: "9".into(),
            words: vec![formula, w("B")],
        });
        let (_, _, _, pairs) = audit(&c, "List", "SAAS 2 A", &c.list);
        assert_eq!(pairs[0].class, Class::Displace);
    }
}
