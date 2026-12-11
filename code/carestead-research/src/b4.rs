// SPDX-License-Identifier: Apache-2.0
//! Track B4: the years the Assyrian sources give for Israel's and Judah's
//! contacts with Assyria. The registration is
//! `bible/share-alike/registrations/B4-assyrian-eponym-dates.md`. The rule
//! names here (R1-R4, V1-V3, E1-E7, C1-C6, D1-D3) are the registration's.
//!
//! Years are BC throughout, so a larger number is earlier. No line label and
//! no guide-word year is read by any rule, except where V1 compares the
//! count against the labels after the count is made.

use crate::oracc::{Entry, Line, Word};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// The year the eclipse names (R1's one external anchor).
pub const ECLIPSE_YEAR: i32 = 763;

/// Everything the run reads.
#[derive(Clone, Debug, Default)]
pub struct Corpus {
    /// The composite Eponym List, `Q004243`.
    pub list: Vec<Line>,
    /// The composite Eponym Chronicle, `Q007771`.
    pub chronicle: Vec<Line>,
    /// The SAAS 2 manuscripts (`P`/`X` ids), by designation.
    pub manuscripts: Vec<(String, Vec<Line>)>,
    /// Royal inscriptions: id, catalogue entry, lines.
    pub texts: Vec<(String, Entry, Vec<Line>)>,
}

/// A year or a range of years, BC: `hi` is the earliest, `lo` the latest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub hi: i32,
    pub lo: i32,
}

impl Span {
    #[must_use]
    pub fn point(y: i32) -> Self {
        Self { hi: y, lo: y }
    }
    #[must_use]
    pub fn is_point(self) -> bool {
        self.hi == self.lo
    }
    #[must_use]
    pub fn contains(self, y: i32) -> bool {
        self.lo <= y && y <= self.hi
    }
    fn join(self, o: Self) -> Self {
        Self {
            hi: self.hi.max(o.hi),
            lo: self.lo.min(o.lo),
        }
    }
}

impl std::fmt::Display for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_point() {
            write!(f, "{}", self.hi)
        } else {
            write!(f, "{}-{}", self.hi, self.lo)
        }
    }
}

/// R1's count: the List's year lines with their counted years.
#[derive(Clone, Debug, Default)]
pub struct Count {
    /// The Chronicle's eclipse eponym, when found.
    pub anchor: Option<String>,
    /// Per List year line: its label, its first name, its counted year.
    pub rows: Vec<(String, Option<String>, i32)>,
}

fn first_name(l: &Line) -> Option<&Word> {
    l.words.iter().find(|w| w.is_name())
}

/// One R2 date: line index, year, eponym.
pub type Date = (usize, i32, String);

/// A king's text: id, lines, its R2 dates.
pub type KingText<'a> = (&'a str, &'a [Line], Vec<Date>);

/// Year lines with the sub-lines under each.
fn groups(lines: &[Line]) -> Vec<Vec<&Line>> {
    let mut out: Vec<Vec<&Line>> = Vec::new();
    for l in lines {
        if l.is_subline() {
            if let Some(g) = out.last_mut() {
                g.push(l);
                continue;
            }
        }
        out.push(vec![l]);
    }
    out
}

/// R1: count the List's year lines from the Chronicle's eclipse eponym.
#[must_use]
pub fn count(c: &Corpus) -> Count {
    let anchor = groups(&c.chronicle)
        .into_iter()
        .find(|g| g.iter().any(|l| l.has("antalû")) && g.iter().any(|l| l.has("Šamaš")))
        .and_then(|g| first_name(g[0]).map(|w| w.cf().to_string()));
    let year_lines: Vec<&Line> = c.list.iter().filter(|l| !l.is_subline()).collect();
    let i0 = anchor.as_deref().and_then(|a| {
        year_lines
            .iter()
            .position(|l| first_name(l).map(Word::cf) == Some(a))
    });
    let rows = match i0 {
        Some(i0) => year_lines
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let k = i32::try_from(i0).unwrap_or(0) - i32::try_from(i).unwrap_or(0);
                (
                    l.label.clone(),
                    first_name(l).map(|w| w.cf().to_string()),
                    ECLIPSE_YEAR + k,
                )
            })
            .collect(),
        None => Vec::new(),
    };
    Count { anchor, rows }
}

/// V1: the count equals every year line's label and no label repeats.
#[must_use]
pub fn v1(k: &Count) -> (bool, usize, usize, Vec<String>) {
    let mut bad = Vec::new();
    let mut seen = BTreeSet::new();
    for (label, _, y) in &k.rows {
        if label.parse::<i32>().ok() != Some(*y) {
            bad.push(format!("{label}: counted {y}"));
        }
        if !seen.insert(label.clone()) {
            bad.push(format!("{label}: label repeats"));
        }
    }
    let ok = k.anchor.is_some() && !k.rows.is_empty() && bad.is_empty();
    (
        ok,
        k.rows.len() - bad.len().min(k.rows.len()),
        k.rows.len(),
        bad,
    )
}

/// Year lines' positions by name.
fn positions(k: &Count) -> BTreeMap<String, Vec<usize>> {
    let mut m: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, (_, n, _)) in k.rows.iter().enumerate() {
        if let Some(n) = n {
            m.entry(n.clone()).or_default().push(i);
        }
    }
    m
}

/// Years by name (R1).
#[must_use]
pub fn years(k: &Count) -> BTreeMap<String, Vec<i32>> {
    let mut m: BTreeMap<String, Vec<i32>> = BTreeMap::new();
    for (_, n, y) in &k.rows {
        if let Some(n) = n {
            m.entry(n.clone()).or_default().push(*y);
        }
    }
    m
}

/// V2's candidate rule, as the registered unit count applied it: the
/// citation form begins with an ASCII capital `A`-`Z`.
fn starts_upper(w: &Word) -> bool {
    w.cf()
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_uppercase())
}

/// V2: (candidate pairs, pairs found in the composite, found pairs adjacent).
#[must_use]
pub fn v2(c: &Corpus, k: &Count) -> (usize, usize, usize) {
    let pos = positions(k);
    let (mut cand, mut found, mut adj) = (0, 0, 0);
    for (_, lines) in &c.manuscripts {
        let heads: Vec<Option<&Word>> = lines
            .iter()
            .map(|l| l.words.first().filter(|w| starts_upper(w)))
            .collect();
        for w in heads.windows(2) {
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
            }
        }
    }
    (cand, found, adj)
}

/// A composite's year lines' positions by their first name (PN or RN).
pub fn name_positions(lines: &[Line]) -> BTreeMap<String, Vec<usize>> {
    let mut m: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, l) in lines.iter().filter(|l| !l.is_subline()).enumerate() {
        if let Some(w) = first_name(l) {
            m.entry(w.cf().to_string()).or_default().push(i);
        }
    }
    m
}

/// B5's V2 for one manuscript family: (candidate pairs, found, adjacent).
/// A candidate is two consecutive lines whose first word is a name by lemma
/// (PN or RN); found means both names are in the composite.
#[must_use]
pub fn v2_family(c: &Corpus, prefix: &str, composite: &[Line]) -> (usize, usize, usize) {
    let pos = name_positions(composite);
    let (mut cand, mut found, mut adj) = (0, 0, 0);
    for (d, lines) in c.manuscripts.iter().filter(|(d, _)| d.starts_with(prefix)) {
        let _ = d;
        let heads: Vec<Option<&Word>> = lines
            .iter()
            .map(|l| l.words.first().filter(|w| w.is_name()))
            .collect();
        for w in heads.windows(2) {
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
            }
        }
    }
    (cand, found, adj)
}

/// The Chronicle's groups with their years: the year line's first name, at
/// the occurrence nearest the year after the previous group's; a group with
/// no usable name takes the next year down.
#[must_use]
pub fn chronicle_years<'a>(
    c: &'a Corpus,
    ys: &BTreeMap<String, Vec<i32>>,
) -> Vec<(i32, Vec<&'a Line>)> {
    let mut out = Vec::new();
    let mut prev: Option<i32> = None;
    for g in groups(&c.chronicle) {
        let cands = first_name(g[0]).and_then(|w| ys.get(w.cf()));
        let y = match (cands, prev) {
            (Some(v), Some(p)) => v.iter().copied().min_by_key(|y| (y - (p - 1)).abs()),
            (Some(v), None) => v.iter().copied().max(),
            (None, Some(p)) => Some(p - 1),
            (None, None) => None,
        };
        if let Some(y) = y {
            prev = Some(y);
            out.push((y, g));
        }
    }
    out
}

/// A king: his List citation form and his eponym years.
#[derive(Clone, Debug)]
pub struct King {
    pub cf: String,
    pub gw: String,
    pub eponym_years: Vec<i32>,
}

/// Kings in order, from the List's RN year lines.
#[must_use]
pub fn kings(c: &Corpus, k: &Count) -> Vec<King> {
    let year_lines: Vec<&Line> = c.list.iter().filter(|l| !l.is_subline()).collect();
    let mut out: Vec<King> = Vec::new();
    for (l, (_, _, y)) in year_lines.iter().zip(&k.rows) {
        if let Some(w) = first_name(l).filter(|w| w.pos == "RN") {
            match out.iter_mut().find(|x| x.cf == w.cf()) {
                Some(x) => x.eponym_years.push(*y),
                None => out.push(King {
                    cf: w.cf().to_string(),
                    gw: w.gw.clone(),
                    eponym_years: vec![*y],
                }),
            }
        }
    }
    out.sort_by_key(|x| std::cmp::Reverse(x.eponym_years.iter().copied().max().unwrap_or(0)));
    out
}

/// The List king a catalogue ruler names.
#[must_use]
pub fn king_for<'a>(kings: &'a [King], ruler: &str) -> Option<&'a King> {
    kings
        .iter()
        .find(|k| k.cf.replace('_', " ") == ruler || k.gw.starts_with(&format!("{ruler},")))
}

fn number(w: &Word) -> Option<i32> {
    let d: String = w.form.chars().take_while(char::is_ascii_digit).collect();
    d.parse().ok()
}

/// R4: a king's reign and where each end came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reign {
    pub span: Span,
    pub hi_from: &'static str,
    pub lo_from: &'static str,
}

impl Reign {
    /// True when either end is an eponym-year fallback.
    #[must_use]
    pub fn uses_fallback(self) -> bool {
        self.hi_from.contains("eponym") || self.lo_from.contains("eponym")
    }
}

/// R4: each king's reign.
#[must_use]
pub fn reigns(kings: &[King], chron: &[(i32, Vec<&Line>)]) -> BTreeMap<String, Reign> {
    let mut acc: BTreeMap<&str, i32> = BTreeMap::new();
    let mut span: BTreeMap<&str, (i32, i32)> = BTreeMap::new();
    for (y, g) in chron {
        for l in g {
            for w in l.words.iter().filter(|w| w.pos == "RN") {
                if let Some(k) = kings.iter().find(|k| k.cf == w.cf()) {
                    if l.has("kussû") && l.has("ašābu") {
                        acc.entry(&k.cf).or_insert(*y);
                    }
                }
            }
        }
    }
    // `N šattu <king>`: a numeral right before `šattu` and the king's RN
    // right after it. The first such note for a king is kept.
    for (y, g) in chron {
        for l in g {
            for (i, w) in l.words.iter().enumerate() {
                if w.cf() != "šattu" || i == 0 {
                    continue;
                }
                let (Some(n), Some(rn)) = (number(&l.words[i - 1]), l.words.get(i + 1)) else {
                    continue;
                };
                if rn.pos != "RN" {
                    continue;
                }
                if let Some(k) = kings.iter().find(|k| k.cf == rn.cf()) {
                    span.entry(&k.cf).or_insert((y + n, *y));
                }
            }
        }
    }
    let mut out = BTreeMap::new();
    for (i, k) in kings.iter().enumerate() {
        let prev = i.checked_sub(1).and_then(|j| kings.get(j));
        let next = kings.get(i + 1);
        let own = k.cf.as_str();
        // The widest bound wins among the notes; the eponym years are a
        // fallback only when no note gives that bound.
        let his: Vec<(i32, &'static str)> = [
            acc.get(own).map(|y| (*y, "own accession note")),
            span.get(own).map(|s| (s.0, "own year-count note")),
            prev.and_then(|p| span.get(p.cf.as_str()))
                .map(|s| (s.1, "previous king's year-count note")),
        ]
        .into_iter()
        .flatten()
        .collect();
        let hi = his.into_iter().max_by_key(|x| x.0).unwrap_or_else(|| {
            prev.and_then(|p| p.eponym_years.iter().min())
                .map(|y| (*y, "previous king's last eponym year (fallback)"))
                .unwrap_or_else(|| {
                    (
                        k.eponym_years.iter().copied().max().unwrap_or(0),
                        "own eponym year (fallback)",
                    )
                })
        });
        let los: Vec<(i32, &'static str)> = [
            span.get(own).map(|s| (s.1, "own year-count note")),
            next.and_then(|n| acc.get(n.cf.as_str()))
                .map(|y| (*y, "next king's accession note")),
            next.and_then(|n| span.get(n.cf.as_str()))
                .map(|s| (s.0 - 1, "next king's year-count note")),
        ]
        .into_iter()
        .flatten()
        .collect();
        let lo = los.into_iter().min_by_key(|x| x.0).unwrap_or_else(|| {
            next.and_then(|n| n.eponym_years.iter().max())
                .map(|y| (*y, "next king's first eponym year (fallback)"))
                .unwrap_or_else(|| {
                    (
                        k.eponym_years.iter().copied().min().unwrap_or(0),
                        "own eponym year (fallback)",
                    )
                })
        });
        out.insert(
            k.cf.clone(),
            Reign {
                span: Span { hi: hi.0, lo: lo.0 },
                hi_from: hi.1,
                lo_from: lo.1,
            },
        );
    }
    out
}

/// R2: the eponym dates in one text, as (line index, year).
#[must_use]
pub fn r2_dates(
    lines: &[Line],
    ys: &BTreeMap<String, Vec<i32>>,
    reign: Option<Span>,
) -> Vec<(usize, i32, String)> {
    let mut out: Vec<(usize, i32, String)> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let Some(p) = l.words.iter().position(|w| w.cf() == "līmu") else {
            continue;
        };
        let Some(name) = l.words[p + 1..].iter().find(|w| w.is_name()) else {
            continue;
        };
        let Some(cands) = ys.get(name.cf()) else {
            continue;
        };
        let prev = out.last().map(|x| x.1);
        let pick = cands
            .iter()
            .copied()
            .filter(|y| reign.is_none_or(|r| r.contains(*y)))
            .filter(|y| prev.is_none_or(|p| *y <= p))
            .max();
        if let Some(y) = pick {
            out.push((i, y, name.cf().to_string()));
        }
    }
    out
}

/// The lines holding `līmu` followed by a name, resolved or not.
#[must_use]
pub fn limu_lines(lines: &[Line]) -> Vec<usize> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            l.words
                .iter()
                .position(|w| w.cf() == "līmu")
                .is_some_and(|p| l.words[p + 1..].iter().any(Word::is_name))
        })
        .map(|(i, _)| i)
        .collect()
}

/// The R2 date that governs line `e`: the nearest `līmu` line at or before
/// it, within 25 lines. If that nearest line gives no year, there is no R2
/// date; a farther line never dates it.
#[must_use]
pub fn r2_at(dates: &[(usize, i32, String)], limus: &[usize], e: usize) -> Option<i32> {
    let near = limus.iter().rev().find(|d| **d <= e && e - **d <= 25)?;
    dates.iter().find(|(d, _, _)| d == near).map(|x| x.1)
}

const ORDINALS: [(&str, i32); 21] = [
    ("mahrû", 1),
    ("šanû", 2),
    ("šalšu", 3),
    ("rebû", 4),
    ("hamšu", 5),
    ("šeššu", 6),
    ("sebû", 7),
    ("samānû", 8),
    ("tišû", 9),
    ("ešrû", 10),
    ("ištēnšeret", 11),
    ("šinšeret", 12),
    ("šalāšeret", 13),
    ("erbēšeret", 14),
    ("hamiššeret", 15),
    ("šeššeret", 16),
    ("sebēšeret", 17),
    ("samānēšret", 18),
    ("samānēšeret", 18),
    ("tišēšeret", 19),
    ("ešrā", 20),
];

/// A numeral word's value (R3).
#[must_use]
pub fn numeral(w: &Word) -> Option<i32> {
    number(w).or_else(|| ORDINALS.iter().find(|(c, _)| *c == w.cf()).map(|x| x.1))
}

/// The palû numerals of a line, as (word index of `palû`, n).
fn palu(l: &Line) -> Vec<(usize, i32)> {
    l.words
        .iter()
        .enumerate()
        .filter(|(_, w)| w.cf() == "palû")
        .filter_map(|(q, _)| {
            q.checked_sub(1)
                .and_then(|p| numeral(&l.words[p]))
                .map(|n| (q, n))
        })
        .collect()
}

/// R3: the palû of line `e`: its own, or the nearest within the 10 before.
#[must_use]
pub fn palu_at(lines: &[Line], e: usize) -> Option<i32> {
    (0..=10)
        .filter_map(|d| e.checked_sub(d))
        .find_map(|i| palu(&lines[i]).last().map(|x| x.1))
}

/// A campaign's place: the first GN/SN after word `q` of line `l`, in that
/// line or the next 10, skipping one right after `ištu`.
#[must_use]
pub fn place_after(lines: &[Line], l: usize, q: usize) -> Option<String> {
    let mut prev: Option<&Word> = lines[l].words.get(q);
    for (i, line) in lines.iter().enumerate().skip(l).take(11) {
        let start = if i == l { q + 1 } else { 0 };
        for w in line.words.iter().skip(start) {
            if w.is_place() && prev.map(Word::cf) != Some("ištu") {
                return Some(w.cf().to_string());
            }
            prev = Some(w);
        }
    }
    None
}

/// V3: a king's calibration pairs (n, y, place) and the offset, when every
/// pair agrees.
#[must_use]
pub fn calibrate(
    texts: &[KingText<'_>],
    chron: &[(i32, Vec<&Line>)],
    reign: Option<Span>,
    unique_places: bool,
) -> (Vec<(i32, i32, String)>, Option<i32>) {
    let mut palus: Vec<(i32, String)> = Vec::new();
    let mut dated: Vec<(i32, String)> = Vec::new();
    for (_, lines, dates) in texts {
        for (i, l) in lines.iter().enumerate() {
            for (q, n) in palu(l) {
                if let Some(p) = place_after(lines, i, q) {
                    palus.push((n, p));
                }
            }
        }
        for (d, y, _) in dates {
            let l = &lines[*d];
            let q = l.words.iter().position(|w| w.cf() == "līmu").and_then(|p| {
                l.words[p + 1..]
                    .iter()
                    .position(Word::is_name)
                    .map(|x| p + 1 + x)
            });
            if let Some(q) = q {
                if let Some(p) = place_after(lines, *d, q) {
                    dated.push((*y, p));
                }
            }
        }
    }
    for (y, g) in chron {
        if !reign.is_some_and(|r| r.contains(*y)) {
            continue;
        }
        let words: Vec<&Word> = g.iter().flat_map(|l| l.words.iter()).collect();
        if let Some(p) = words
            .windows(2)
            .find(|w| (w[0].cf() == "ana" || w[0].cf() == "ina") && w[1].is_place())
            .map(|w| w[1].cf().to_string())
        {
            dated.push((*y, p));
        }
    }
    if unique_places {
        let one = |v: &[(i32, String)], p: &str| {
            v.iter()
                .filter(|x| x.1 == p)
                .map(|x| x.0)
                .collect::<BTreeSet<_>>()
                .len()
                == 1
        };
        let (pc, dc) = (palus.clone(), dated.clone());
        palus.retain(|x| one(&pc, &x.1));
        dated.retain(|x| one(&dc, &x.1));
    }
    let mut pairs = Vec::new();
    for (n, p) in &palus {
        for (y, q) in &dated {
            if p == q {
                pairs.push((*n, *y, p.clone()));
            }
        }
    }
    let offsets: BTreeSet<i32> = pairs.iter().map(|(n, y, _)| y + n).collect();
    let off = if offsets.len() == 1 {
        offsets.into_iter().next()
    } else {
        None
    };
    (pairs, off)
}

/// One event's date in one text, and the rule that gave it.
#[derive(Clone, Debug)]
pub struct Dated {
    pub text: String,
    pub span: Span,
    pub rule: &'static str,
}

/// Which rules an event may use (the registration's table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rules {
    /// R2, then R3, then R4.
    All,
    /// R2, then R4 (the events table registers R2 only).
    EponymOrReign,
    /// R3, then R4 (no eponym formula is expected).
    PaluOrReign,
    /// R4 only (summary lists).
    Reign,
}

/// An event row: name, king, the names that mark it, its rules, and its
/// fixed source texts (empty: every text of the king naming it).
type Event = (
    &'static str,
    &'static str,
    &'static [&'static str],
    Rules,
    &'static [&'static str],
);

/// Which track's rules a run applies. B4's are frozen as registered; B5
/// (bible/share-alike/registrations/B5-assyrian-eponym-dates-split.md)
/// changes V2, the name rule and R3's place match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub track: &'static str,
    /// B5: V2a (List manuscripts against the List) and V2b (Chronicle
    /// manuscripts against the Chronicle), names by lemma.
    pub split_v2: bool,
    /// B5: a calibration place must take one palû number and one year.
    pub unique_places: bool,
}

/// B4, as registered.
pub const B4: Config = Config {
    track: "B4",
    split_v2: false,
    unique_places: false,
};

/// B5, as registered.
pub const B5: Config = Config {
    track: "B5",
    split_v2: true,
    unique_places: true,
};

/// Everything the run computed.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub report: String,
    pub v1: bool,
    pub v2: bool,
    pub events: BTreeMap<&'static str, Option<Span>>,
    /// Events whose R4 bracket rests on an eponym-year fallback.
    pub fallback: BTreeSet<&'static str>,
}

fn has_any(lines: &[Line], cfs: &[&str]) -> bool {
    lines.iter().any(|l| cfs.iter().any(|c| l.has(c)))
}

/// Run B4 and write its report.
#[must_use]
pub fn run(c: &Corpus) -> Run {
    run_with(c, B4)
}

#[allow(clippy::cast_precision_loss)]
fn pct(adj: usize, found: usize) -> f64 {
    if found == 0 {
        0.0
    } else {
        adj as f64 / found as f64
    }
}

/// Run B4 or B5 and write its report.
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn run_with(c: &Corpus, cfg: Config) -> Run {
    let mut r = String::new();
    let mut out = Run::default();
    let k = count(c);
    let ys = years(&k);
    let (v1ok, v1n, v1d, v1bad) = v1(&k);
    let (cand, found, adj) = v2(c, &k);
    let rate = pct(adj, found);
    let fa = v2_family(c, "SAAS 2 A", &c.list);
    let fb2 = v2_family(c, "SAAS 2 B", &c.chronicle);
    let v2ok = if cfg.split_v2 {
        fa.1 > 0 && pct(fa.2, fa.1) >= 0.95 && fb2.1 > 0 && pct(fb2.2, fb2.1) >= 0.95
    } else {
        found > 0 && rate >= 0.95
    };
    out.v1 = v1ok;
    out.v2 = v2ok;
    let _ = writeln!(r, "# Track {} run\n", cfg.track);
    let _ = writeln!(r, "## V\n");
    let _ = writeln!(
        r,
        "* V1: anchor eponym {:?}; counted year equals the label on {v1n} of {v1d} List year lines: {}",
        k.anchor,
        if v1ok { "PASS" } else { "FAIL" }
    );
    for b in v1bad.iter().take(20) {
        let _ = writeln!(r, "  * {b}");
    }
    if cfg.split_v2 {
        for (name, (cand, found, adj)) in [
            ("V2a (List manuscripts against the List)", fa),
            ("V2b (Chronicle manuscripts against the Chronicle)", fb2),
        ] {
            let p = pct(adj, found);
            let _ = writeln!(
                r,
                "* {name}: {cand} candidate pairs, {found} with both names in the composite, {adj} adjacent there in order ({:.1}%, bar 95%): {}",
                p * 100.0,
                if found > 0 && p >= 0.95 { "PASS" } else { "FAIL" }
            );
        }
    } else {
        let _ = writeln!(
            r,
            "* V2: {cand} candidate pairs, {found} with both names in the composite, {adj} adjacent there in order ({:.1}%, bar 95%): {}",
            rate * 100.0,
            if v2ok { "PASS" } else { "FAIL" }
        );
    }
    let chron = chronicle_years(c, &ys);
    let ks = kings(c, &k);
    let reigns = reigns(&ks, &chron);
    let _ = writeln!(r, "\n## R4 reigns (D3)\n");
    for kg in &ks {
        let g = reigns[&kg.cf];
        let _ = writeln!(
            r,
            "* {}: {} (from {}; to {}; eponym years {:?})",
            kg.cf, g.span, g.hi_from, g.lo_from, kg.eponym_years
        );
    }

    // Per-king texts with their R2 dates.
    let mut by_king: BTreeMap<String, Vec<KingText<'_>>> = BTreeMap::new();
    for (id, e, lines) in &c.texts {
        let Some(kg) = king_for(&ks, &e.ruler) else {
            continue;
        };
        let dates = r2_dates(lines, &ys, reigns.get(&kg.cf).map(|g| g.span));
        by_king
            .entry(kg.cf.clone())
            .or_default()
            .push((id.as_str(), lines.as_slice(), dates));
    }
    let mut offsets: BTreeMap<String, Option<i32>> = BTreeMap::new();
    let _ = writeln!(r, "\n## V3 calibration (D3)\n");
    for (kcf, texts) in &by_king {
        let (pairs, off) = calibrate(
            texts,
            &chron,
            reigns.get(kcf).map(|g| g.span),
            cfg.unique_places,
        );
        let _ = writeln!(
            r,
            "* {kcf}: {} pair(s), offset {}",
            pairs.len(),
            off.map_or_else(
                || "none (V3 fails or no pair: R4 for R3 events)".to_string(),
                |o| o.to_string()
            )
        );
        for (n, y, p) in pairs.iter().take(12) {
            let _ = writeln!(r, "  * palû {n} = {y} at {p}");
        }
        offsets.insert(kcf.clone(), off);
    }

    // Events E1-E5.
    let ruler_cf = |name: &str| {
        king_for(&ks, name)
            .map(|x| x.cf.clone())
            .unwrap_or_default()
    };
    // The events table fixes E1's, E3's and E5's source texts; E2 and E4
    // take every text of the king naming the person.
    let events: [Event; 5] = [
        (
            "E1 Ahab at Qarqar",
            "Shalmaneser III",
            &["Ah-abi"],
            Rules::EponymOrReign,
            &["Q004607"],
        ),
        (
            "E2 Jehu's tribute",
            "Shalmaneser III",
            &["Iaua"],
            Rules::PaluOrReign,
            &[],
        ),
        (
            "E3 Joash's tribute",
            "Adad-nerari III",
            &["Iuʾasu"],
            Rules::Reign,
            &["Q004755"],
        ),
        (
            "E4 Menahem's tribute",
            "Tiglath-pileser III",
            &["Menaheme"],
            Rules::Reign,
            &[],
        ),
        (
            "E5 Samaria under Sargon II",
            "Sargon II",
            &["Samerina"],
            Rules::PaluOrReign,
            &["Q006482", "Q006488", "Q006489", "Q006490"],
        ),
    ];
    let _ = writeln!(r, "\n## Events\n");
    for (name, ruler, cfs, rules, only) in events {
        let kcf = ruler_cf(ruler);
        let reign = reigns.get(&kcf).copied();
        let fallback = reign.is_some_and(Reign::uses_fallback);
        let reign = reign.map(|g| g.span);
        let mut got: Vec<Dated> = Vec::new();
        for (id, _, lines) in &c.texts {
            if !only.is_empty() && !only.contains(&id.as_str()) {
                continue;
            }
            let Some((_, _, dates)) = by_king
                .get(&kcf)
                .and_then(|v| v.iter().find(|(t, _, _)| *t == id.as_str()))
            else {
                continue;
            };
            for (e, l) in lines.iter().enumerate() {
                if !cfs.iter().any(|cf| {
                    l.words
                        .iter()
                        .any(|w| w.cf() == *cf && (*cf != "Menaheme" || w.gw.contains("Israel")))
                }) {
                    continue;
                }
                let d = match rules {
                    Rules::All | Rules::EponymOrReign => {
                        r2_at(dates, &limu_lines(lines), e).map(|y| (Span::point(y), "R2"))
                    }
                    _ => None,
                }
                .or_else(|| match rules {
                    Rules::Reign | Rules::EponymOrReign => None,
                    _ => palu_at(lines, e)
                        .zip(offsets.get(&kcf).copied().flatten())
                        .map(|(n, o)| (Span::point(o - n), "R3")),
                })
                .or_else(|| reign.map(|s| (s, "R4")));
                if let Some((span, rule)) = d {
                    got.push(Dated {
                        text: id.clone(),
                        span,
                        rule,
                    });
                }
                break;
            }
        }
        let span = got.iter().map(|d| d.span).reduce(Span::join);
        let _ = writeln!(
            r,
            "* {name}: {}",
            span.map_or_else(|| "not dated".to_string(), |s| s.to_string())
        );
        for d in &got {
            let _ = writeln!(r, "  * {} {}: {}", d.text, d.rule, d.span);
        }
        if fallback && got.iter().any(|d| d.rule == "R4") {
            let _ = writeln!(r, "  * R4 here rests on an eponym-year fallback bound");
            out.fallback.insert(name);
        }
        out.events.insert(name, span);
    }

    // E6: Sennacherib's accession.
    let mut e6 = None;
    let flat: Vec<(i32, &Line)> = chron
        .iter()
        .flat_map(|(y, g)| g.iter().map(move |l| (*y, *l)))
        .collect();
    for (i, (y, l)) in flat.iter().enumerate() {
        let senn = l
            .words
            .iter()
            .any(|w| w.pos == "RN" && w.gw.starts_with("Sennacherib"));
        let acc = (l.has("kussû") && l.has("ašābu")) || (l.has("māru") && l.has("šarru"));
        let death =
            (i.saturating_sub(3)..i).any(|j| flat[j].1.has("dâku") || flat[j].1.has("dīku"));
        if senn && acc && death {
            e6 = Some(e6.map_or(Span::point(*y), |s: Span| s.join(Span::point(*y))));
        }
    }
    let _ = writeln!(
        r,
        "* E6 Sennacherib's accession: {}",
        e6.map_or_else(|| "not dated".to_string(), |s| s.to_string())
    );
    out.events.insert("E6 Sennacherib's accession", e6);

    // E7: the campaign against Hezekiah, from Sennacherib's accession down
    // to Y1, the earliest dated text naming Hezekiah or Jerusalem.
    let senn = ruler_cf("Sennacherib");
    let mut judah: Vec<(i32, &str)> = Vec::new();
    for (id, lines, dates) in by_king.get(&senn).map(Vec::as_slice).unwrap_or_default() {
        let Some(first) = dates.iter().map(|d| d.1).max() else {
            continue;
        };
        if has_any(lines, &["Hazaqi-Yau", "Ursalimmu"]) {
            judah.push((first, id));
        }
    }
    let y1 = judah.iter().map(|x| x.0).max();
    let acc = reigns.get(&senn).map(|g| g.span.hi);
    let e7 = y1.zip(acc).map(|(y1, a)| Span {
        hi: a.max(y1),
        lo: y1,
    });
    let _ = writeln!(
        r,
        "* E7 the campaign against Hezekiah: {} (Y1 {:?} from {} dated Judah texts; Sennacherib's accession bound {:?})",
        e7.map_or_else(|| "not dated".to_string(), |s| s.to_string()),
        y1,
        judah.len(),
        acc
    );
    if reigns
        .get(&senn)
        .is_some_and(|g| g.hi_from.contains("eponym"))
        && e7.is_some()
    {
        let _ = writeln!(
            r,
            "  * E7's upper end rests on an eponym-year fallback bound"
        );
        out.fallback.insert("E7 the campaign against Hezekiah");
    }
    out.events.insert("E7 the campaign against Hezekiah", e7);

    // Claims.
    let _ = writeln!(
        r,
        "\n## Claims (every year conditional on the {ECLIPSE_YEAR} eclipse)\n"
    );
    if !(v1ok && v2ok) {
        let _ = writeln!(r, "V1 or V2 failed: no claim is read.");
    } else {
        let ev = |n: &str| {
            out.events
                .iter()
                .find(|(k, _)| k.starts_with(n))
                .and_then(|(_, v)| *v)
        };
        let verdict = |s: Option<Span>, ts: &[i32]| match s {
            None => "not dated".to_string(),
            Some(s) if s.is_point() && ts.contains(&s.hi) => format!("confirmed ({s})"),
            Some(s) if ts.iter().any(|t| s.contains(*t)) => format!("consistent, not pinned ({s})"),
            Some(s) => format!("contradicted ({s})"),
        };
        let fb = |n: &str| {
            if out.fallback.iter().any(|k| k.starts_with(n)) {
                " [rests on a fallback bound]"
            } else {
                ""
            }
        };
        let _ = writeln!(
            r,
            "* C1 (E1 is 853): {}{}",
            verdict(ev("E1"), &[853]),
            fb("E1")
        );
        let _ = writeln!(
            r,
            "* C2 (E2 is 841): {}{}",
            verdict(ev("E2"), &[841]),
            fb("E2")
        );
        let _ = writeln!(
            r,
            "* C3 (E5 includes 722 or 721): {}{}",
            verdict(ev("E5"), &[722, 721]),
            fb("E5")
        );
        let _ = writeln!(r, "* C4 (E6 is 705): {}", verdict(ev("E6"), &[705]));
        let _ = writeln!(
            r,
            "* C5 (E7 includes 701): {}{}",
            verdict(ev("E7"), &[701]),
            fb("E7")
        );
        let (e3, e4) = (ev("E3"), ev("E4"));
        for (s, t) in [(793, 753), (789, 748)] {
            let v = match (e3, e4) {
                (Some(a), Some(b)) if s < a.hi && t > b.lo => "consistent, not pinned".to_string(),
                (Some(_), Some(_)) => "contradicted".to_string(),
                _ => "not dated".to_string(),
            };
            let _ = writeln!(
                r,
                "* C6 (Jeroboam II {s}-{t} between E3 and E4): {v}{}{}",
                fb("E3"),
                fb("E4")
            );
        }
    }

    // D1: Jeroboam II from Kings' lengths alone, between E3 and E4.
    let _ = writeln!(r, "\n## Descriptive\n");
    if let (Some(e3), Some(e4)) = (
        out.events
            .iter()
            .find(|(k, _)| k.starts_with("E3"))
            .and_then(|x| *x.1),
        out.events
            .iter()
            .find(|(k, _)| k.starts_with("E4"))
            .and_then(|x| *x.1),
    ) {
        // Jeroboam acceded after a Joash tribute year (at most 16 years
        // into Joash), and died within a year before Menahem's accession,
        // which is at most 9 years before a Menahem tribute year.
        let start_hi = e3.hi - 1;
        let start_lo = e3.lo - 16;
        let end_hi = e4.hi + 9 + 1;
        let end_lo = e4.lo + 1;
        let _ = writeln!(
            r,
            "* D1: from E3 and Kings, Jeroboam II acceded {start_hi}-{start_lo}; from E4 and Kings, he died {end_hi}-{end_lo}; with 41 years, accession {}-{} by the death bound",
            end_hi + 40,
            end_lo + 40
        );
    }
    // D2: provenance.
    let mut prov: BTreeMap<(String, String), Vec<Vec<i32>>> = BTreeMap::new();
    for (kcf, texts) in &by_king {
        for (id, _, dates) in texts {
            if let Some(e) = c.texts.iter().find(|t| t.0 == *id).map(|t| &t.1) {
                let v = prov
                    .entry((kcf.clone(), e.provenience.clone()))
                    .or_default();
                v.push(dates.iter().map(|d| d.1).collect());
            }
        }
    }
    for ((kcf, p), v) in &prov {
        if kcf != &senn && kcf != &ruler_cf("Sargon II") {
            continue;
        }
        let dated_texts = v.iter().filter(|d| !d.is_empty()).count();
        let dated: Vec<i32> = v.iter().flatten().copied().collect();
        let _ = writeln!(
            r,
            "* D2 {kcf} at {p}: {} text(s), {} eponym-dated{}",
            v.len(),
            dated_texts,
            if dated.is_empty() {
                String::new()
            } else {
                format!(
                    ", {}-{}",
                    dated.iter().max().unwrap_or(&0),
                    dated.iter().min().unwrap_or(&0)
                )
            }
        );
    }
    out.report = r;
    out
}

/// `bible/share-alike/manifest.toml`: the five bundles B4 and B5 read.
pub const BUNDLES: [(&str, &str); 5] = [
    (
        "saao-saas2.zip",
        "ed724a8fd80dcb8d1691e4af6df10d5077360a5df6dffbc51de4adde88d31547",
    ),
    (
        "riao-ria5.zip",
        "360910d056d94b49c6d37fdbe8e06b8593b9d2011a892e36503c29e7449e933f",
    ),
    (
        "rinap-rinap1.zip",
        "0c3c9f23002e0fed22b6498a898bb1199968be30760d244fdb8e0c3ed877c124",
    ),
    (
        "rinap-rinap2.zip",
        "fc753e90bb736479354bdc80ccf013053585786cd5755e6fc6ef8fd6838cf2b1",
    ),
    (
        "rinap-rinap3.zip",
        "d8041d9c9fdef51402d7470b0b64993545dda65a1838f3a389620d9e548fc98c",
    ),
];

const FILES: &str = include_str!("../b4-files.tsv");

const PROJECTS: [&str; 4] = ["riao/ria5", "rinap/rinap1", "rinap/rinap2", "rinap/rinap3"];

/// Read the pinned corpus from `dir` (the bundles, and their extracted
/// files under `x/`), checking every bundle and file against its pin.
/// Returns the corpus, the number of files verified and the number of
/// royal inscriptions that were empty or unreadable.
///
/// # Errors
///
/// A missing or mis-hashed bundle or file, or an unreadable composite.
pub fn load(dir: &std::path::Path) -> Result<(Corpus, usize, usize), String> {
    use crate::{oracc, pin};
    for (f, h) in BUNDLES {
        pin::read_verified(&dir.join(f), h)?;
    }
    let mut files: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    for row in FILES.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let mut c = row.split('\t');
        let (Some(p), Some(_), Some(h)) = (c.next(), c.next(), c.next()) else {
            return Err(format!("b4-files.tsv: bad row {row}"));
        };
        files.insert(p, pin::read_verified(&dir.join("x").join(p), h)?);
    }
    let get = |p: &str| files.get(p).ok_or_else(|| format!("{p}: not pinned"));
    let text = |p: &str| -> Result<Vec<Line>, String> { oracc::lines(get(p)?) };
    let list = text("saao/saas2/corpusjson/Q004243.json")?;
    let chronicle = text("saao/saas2/corpusjson/Q007771.json")?;
    let saas2 = oracc::catalogue(get("saao/saas2/catalogue.json")?)?;
    let mut manuscripts = Vec::new();
    for (id, e) in &saas2 {
        if id.starts_with('Q') {
            continue;
        }
        if let Ok(l) = text(&format!("saao/saas2/corpusjson/{id}.json")) {
            manuscripts.push((e.designation.clone(), l));
        }
    }
    let mut texts = Vec::new();
    let mut unreadable = 0;
    for proj in PROJECTS {
        let cat = oracc::catalogue(get(&format!("{proj}/catalogue.json"))?)?;
        for (id, e) in cat {
            let p = format!("{proj}/corpusjson/{id}.json");
            if !files.contains_key(p.as_str()) {
                continue;
            }
            match oracc::lines(get(&p)?) {
                Ok(l) => texts.push((id, e, l)),
                Err(_) => unreadable += 1,
            }
        }
    }
    let n = files.len();
    Ok((
        Corpus {
            list,
            chronicle,
            manuscripts,
            texts,
        },
        n,
        unreadable,
    ))
}

/// B5's unit count, made by the run's own rules and reading no outcome:
/// V2's candidate and found pairs (never adjacency), the number of
/// calibration pairs per king (never their years or offsets), and each
/// event's source texts.
#[must_use]
pub fn units(c: &Corpus, cfg: Config) -> String {
    let mut r = String::new();
    let k = count(c);
    let ys = years(&k);
    let fa = v2_family(c, "SAAS 2 A", &c.list);
    let fb = v2_family(c, "SAAS 2 B", &c.chronicle);
    let _ = writeln!(r, "# Track {} unit count\n", cfg.track);
    let _ = writeln!(r, "* List year lines: {}", k.rows.len());
    let _ = writeln!(
        r,
        "* V2a (List manuscripts): {} candidate pairs, {} with both names in the List",
        fa.0, fa.1
    );
    let _ = writeln!(
        r,
        "* V2b (Chronicle manuscripts): {} candidate pairs, {} with both names in the Chronicle",
        fb.0, fb.1
    );
    let chron = chronicle_years(c, &ys);
    let ks = kings(c, &k);
    let reigns = reigns(&ks, &chron);
    let mut by_king: BTreeMap<String, Vec<KingText<'_>>> = BTreeMap::new();
    for (id, e, lines) in &c.texts {
        let Some(kg) = king_for(&ks, &e.ruler) else {
            continue;
        };
        let dates = r2_dates(lines, &ys, reigns.get(&kg.cf).map(|g| g.span));
        by_king
            .entry(kg.cf.clone())
            .or_default()
            .push((id.as_str(), lines.as_slice(), dates));
    }
    for (kcf, texts) in &by_king {
        let (pairs, _) = calibrate(
            texts,
            &chron,
            reigns.get(kcf).map(|g| g.span),
            cfg.unique_places,
        );
        let dated = texts.iter().filter(|t| !t.2.is_empty()).count();
        let _ = writeln!(
            r,
            "* {kcf}: {} texts, {dated} with an R2 date, {} calibration pair(s)",
            texts.len(),
            pairs.len()
        );
    }
    for (name, ruler, cfs) in [
        ("E1", "Shalmaneser III", &["Ah-abi"][..]),
        ("E2", "Shalmaneser III", &["Iaua"][..]),
        ("E3", "Adad-nerari III", &["Iuʾasu"][..]),
        ("E4", "Tiglath-pileser III", &["Menaheme"][..]),
        ("E5", "Sargon II", &["Samerina"][..]),
        ("E7", "Sennacherib", &["Hazaqi-Yau", "Ursalimmu"][..]),
    ] {
        let n = c
            .texts
            .iter()
            .filter(|(_, e, l)| e.ruler == ruler && has_any(l, cfs))
            .count();
        let _ = writeln!(
            r,
            "* {name}: {n} text(s) of {ruler} naming {}",
            cfs.join(" or ")
        );
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(cf: &str, pos: &str) -> Word {
        Word {
            cf: Some(cf.to_string()),
            gw: String::new(),
            pos: pos.to_string(),
            form: String::new(),
        }
    }
    fn line(label: &str, words: Vec<Word>) -> Line {
        Line {
            label: label.to_string(),
            words,
        }
    }

    fn corpus() -> Corpus {
        Corpus {
            list: vec![
                line("765", vec![w("A", "PN")]),
                line("764", vec![w("B", "PN")]),
                line("764a", vec![w("šattu", "N")]),
                line("763", vec![w("Bur", "PN")]),
                line("762", vec![w("C", "PN")]),
            ],
            chronicle: vec![
                line("764", vec![w("B", "PN")]),
                line(
                    "763",
                    vec![w("Bur", "PN"), w("Šamaš", "DN"), w("antalû", "N")],
                ),
                line(
                    "762",
                    vec![w("C", "PN"), w("ana", "PRP"), w("Arpadda", "SN")],
                ),
            ],
            manuscripts: vec![(
                "A01".into(),
                vec![
                    line("1", vec![w("A", "PN")]),
                    line("2", vec![w("B", "PN")]),
                    line("3", vec![w("C", "PN")]),
                ],
            )],
            texts: Vec::new(),
        }
    }

    #[test]
    fn the_count_runs_from_the_eclipse_and_skips_sublines() {
        let k = count(&corpus());
        assert_eq!(k.anchor.as_deref(), Some("Bur"));
        let ys: Vec<i32> = k.rows.iter().map(|r| r.2).collect();
        assert_eq!(ys, vec![765, 764, 763, 762]);
        assert!(v1(&k).0);
    }

    #[test]
    fn a_label_the_count_disagrees_with_fails_v1() {
        let mut c = corpus();
        c.list[0].label = "766".into();
        assert!(!v1(&count(&c)).0);
    }

    #[test]
    fn v2_counts_adjacent_pairs_in_order() {
        let c = corpus();
        let (cand, found, adj) = v2(&c, &count(&c));
        assert_eq!((cand, found, adj), (2, 2, 1));
    }

    #[test]
    fn r2_takes_the_earliest_year_not_before_the_previous_date() {
        let mut ys = BTreeMap::new();
        ys.insert("D".to_string(), vec![853, 826]);
        ys.insert("E".to_string(), vec![855]);
        let l = vec![
            line("1", vec![w("līmu", "N"), w("E", "PN")]),
            line("2", vec![w("līmu", "N"), w("D", "PN")]),
            line("3", vec![w("Ah-abi", "RN")]),
        ];
        let d = r2_dates(&l, &ys, Some(Span { hi: 858, lo: 824 }));
        assert_eq!(d.iter().map(|x| x.1).collect::<Vec<_>>(), vec![855, 853]);
        let lim = limu_lines(&l);
        assert_eq!(r2_at(&d, &lim, 2), Some(853));
        assert_eq!(r2_at(&d, &lim, 40), None);
        // A nearer līmu line whose name gives no year stops R2.
        let l2 = vec![
            line("1", vec![w("līmu", "N"), w("E", "PN")]),
            line("2", vec![w("līmu", "N"), w("Unknown", "PN")]),
            line("3", vec![w("Ah-abi", "RN")]),
        ];
        let d2 = r2_dates(&l2, &ys, Some(Span { hi: 858, lo: 824 }));
        assert_eq!(r2_at(&d2, &limu_lines(&l2), 2), None);
    }

    #[test]
    fn palu_reads_digits_and_ordinals_and_skips_a_starting_point() {
        let mut n = w("x", "N");
        n.cf = None;
        n.form = "3-ši".into();
        let l = vec![
            line(
                "1",
                vec![
                    n,
                    w("palû", "N"),
                    w("ištu", "PRP"),
                    w("Ninua", "SN"),
                    w("Arpadda", "SN"),
                ],
            ),
            line("2", vec![w("samānēšret", "NU"), w("palû", "N")]),
            line("3", vec![w("Iaua", "RN")]),
        ];
        assert_eq!(palu_at(&l, 0), Some(3));
        assert_eq!(palu_at(&l, 2), Some(18));
        assert_eq!(place_after(&l, 0, 1).as_deref(), Some("Arpadda"));
    }

    #[test]
    fn a_calibration_needs_every_pair_to_agree() {
        let l = vec![line(
            "1",
            vec![
                w("3", "NU"),
                w("palû", "N"),
                w("ana", "PRP"),
                w("Arpadda", "SN"),
            ],
        )];
        let mut l0 = l.clone();
        l0[0].words[0].form = "3".into();
        let c = corpus();
        let k = count(&c);
        let chron = chronicle_years(&c, &years(&k));
        let texts = vec![("t", l0.as_slice(), Vec::new())];
        let (pairs, off) = calibrate(&texts, &chron, Some(Span { hi: 765, lo: 760 }), false);
        assert_eq!(pairs.len(), 1);
        assert_eq!(off, Some(765));
    }

    #[test]
    fn a_year_count_note_needs_numeral_sattu_king_in_sequence() {
        let kings = vec![
            King {
                cf: "K1".into(),
                gw: String::new(),
                eponym_years: vec![800],
            },
            King {
                cf: "K2".into(),
                gw: String::new(),
                eponym_years: vec![780],
            },
        ];
        let mut n = w("x", "NU");
        n.cf = None;
        n.form = "28".into();
        let note = line(
            "782a",
            vec![n.clone(), w("šattu", "N"), w("K1", "RN"), w("K2", "RN")],
        );
        let stray = line("770a", vec![w("K2", "RN"), n, w("šattu", "N")]);
        let g = vec![(782, vec![&note]), (770, vec![&stray])];
        let r = reigns(&kings, &g);
        assert_eq!(r["K1"].hi_from, "own year-count note");
        assert_eq!(r["K1"].span.hi, 810);
        assert_ne!(r["K2"].hi_from, "own year-count note");
    }

    #[test]
    fn v2_family_reads_names_by_lemma_against_its_own_composite() {
        let mut c = corpus();
        c.manuscripts = vec![
            (
                "SAAS 2 A01".into(),
                vec![line("1", vec![w("A", "PN")]), line("2", vec![w("B", "PN")])],
            ),
            (
                "SAAS 2 B01".into(),
                vec![
                    line("1", vec![w("B", "PN")]),
                    line("2", vec![w("Šamaš", "DN")]),
                    line("3", vec![w("C", "PN")]),
                ],
            ),
        ];
        // A01's pair (A, B) is adjacent in the List.
        assert_eq!(v2_family(&c, "SAAS 2 A", &c.list), (1, 1, 1));
        // B01's lines are B, a god's name, C: no pair of two names.
        assert_eq!(v2_family(&c, "SAAS 2 B", &c.chronicle), (0, 0, 0));
    }

    #[test]
    fn a_place_with_two_palu_numbers_does_not_calibrate() {
        let mut d3 = w("3", "NU");
        d3.form = "3".into();
        let mut d4 = w("4", "NU");
        d4.form = "4".into();
        let l = vec![
            line(
                "1",
                vec![d3, w("palû", "N"), w("ana", "PRP"), w("Arpadda", "SN")],
            ),
            line(
                "2",
                vec![d4, w("palû", "N"), w("ana", "PRP"), w("Arpadda", "SN")],
            ),
        ];
        let c = corpus();
        let k = count(&c);
        let chron = chronicle_years(&c, &years(&k));
        let texts = vec![("t", l.as_slice(), Vec::new())];
        let reign = Some(Span { hi: 765, lo: 760 });
        assert_eq!(calibrate(&texts, &chron, reign, false).0.len(), 2);
        assert!(calibrate(&texts, &chron, reign, true).0.is_empty());
    }

    #[test]
    fn reigns_read_accession_and_year_count_notes() {
        let kings = vec![
            King {
                cf: "K1".into(),
                gw: String::new(),
                eponym_years: vec![800],
            },
            King {
                cf: "K2".into(),
                gw: String::new(),
                eponym_years: vec![780],
            },
        ];
        let acc = line(
            "790a",
            vec![w("K2", "RN"), w("kussû", "N"), w("ašābu", "V")],
        );
        let g = vec![(790, vec![&acc])];
        let r = reigns(&kings, &g);
        assert_eq!(r["K2"].span.hi, 790);
        assert_eq!(r["K1"].span.lo, 790);
        assert!(!r["K2"].hi_from.contains("fallback"));
        assert!(r["K1"].hi_from.contains("fallback"));
    }
}
