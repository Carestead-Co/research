// SPDX-License-Identifier: Apache-2.0
//! Track B1 (`bible/share-alike/registrations/B1-parallel-fields.md`): do
//! the two halves of a poetic line share grammar AND a field of meaning, more
//! than mismatched halves, prose halves and adjacent lines do?
//!
//! Track 36's text, units, grammar profile and donor pools are copied here
//! from the Carestead product's `research/scripture/src/tracks/parallel.rs`
//! and `chiasm_text.rs`, and its TAHOT word reading from
//! `flock_scripture_data::strongs::parse_tahot`, not re-derived. The fields
//! are SDBH's lexical domains, joined per occurrence by pre-run amendment 1.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use crate::books;
use crate::kernel::v1::{holm, quantile, Report};
use crate::rng::Rng;
use crate::sdbh::Dictionary;
use crate::tahot;

/// The registered seed.
pub const SEED: u64 = 20_261_127;
/// Null and bootstrap replicates.
pub const REPLICATES: usize = 9_999;
/// A donor pool widens until it holds at least this many verses.
pub const MIN_POOL: usize = 5;
/// The level every Holm-adjusted p is compared with (strictly below).
pub const ALPHA: f64 = 0.001;
/// V0: the share of each group's content tokens that must join.
pub const V0_NEED: f64 = 0.90;
/// V1: classic pairs that must share a field.
pub const V1_NEED: usize = 20;
/// F4's centile of a verse's own donor values.
pub const CENTILE: f64 = 0.9;

/// Track 36's published counts: verses per group, and those that split
/// cleanly, before B1 leaves any verse out.
pub const TRACK_36_COUNTS: [(Group, usize, usize); 2] =
    [(Group::Poetry, 4399, 4233), (Group::Prose, 9913, 9355)];

/// `(canonical book, chapter, verse)`, English numbering.
pub type VerseKey = (usize, u16, u16);

/// Poetry or prose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    Poetry,
    Prose,
}

impl Group {
    fn name(self) -> &'static str {
        match self {
            Self::Poetry => "Poetry",
            Self::Prose => "Prose",
        }
    }

    fn idx(self) -> usize {
        match self {
            Self::Poetry => 0,
            Self::Prose => 1,
        }
    }
}

const GROUPS: [Group; 2] = [Group::Poetry, Group::Prose];

type At = (u16, u16);

/// Track 25's embedded poems, removed from prose.
pub const EMBEDDED: [(&str, At, At); 15] = [
    ("Gen", (4, 23), (4, 24)),
    ("Gen", (49, 2), (49, 27)),
    ("Exod", (15, 1), (15, 18)),
    ("Num", (21, 27), (21, 30)),
    ("Num", (23, 7), (23, 10)),
    ("Num", (23, 18), (23, 24)),
    ("Num", (24, 3), (24, 9)),
    ("Num", (24, 15), (24, 24)),
    ("Deut", (32, 1), (32, 43)),
    ("Deut", (33, 2), (33, 29)),
    ("Judg", (5, 2), (5, 31)),
    ("1Sam", (2, 1), (2, 10)),
    ("2Sam", (1, 19), (1, 27)),
    ("2Sam", (22, 2), (22, 51)),
    ("2Sam", (23, 1), (23, 7)),
];

const PROSE_BOOKS: [&str; 11] = [
    "Gen", "Exod", "Lev", "Num", "Deut", "Josh", "Judg", "1Sam", "2Sam", "1Kgs", "2Kgs",
];

/// Track 36's groups.
pub fn group(book: &str, chapter: u16, verse: u16) -> Option<Group> {
    let at = (chapter, verse);
    match book {
        "Ps" if verse != 0 => Some(Group::Poetry),
        "Prov" => Some(Group::Poetry),
        "Job" if ((3, 2)..=(42, 6)).contains(&at) => Some(Group::Poetry),
        b if PROSE_BOOKS.contains(&b) => {
            let poem = EMBEDDED
                .iter()
                .any(|(pb, from, to)| *pb == b && (*from..=*to).contains(&at));
            (!poem).then_some(Group::Prose)
        }
        _ => None,
    }
}

/// Whether the poetic accent system applies (track 6).
pub fn is_poetic(book: &str, chapter: u16, verse: u16) -> bool {
    match book {
        "Ps" | "Prov" => true,
        "Job" => (chapter, verse) >= (3, 2) && (chapter, verse) <= (42, 6),
        _ => false,
    }
}

/// A divider after a word, as track 25's split reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    Atnach,
    OlehWeYored,
    Other,
}

/// Track 6's prose reading: the strongest divider a word carries.
fn prose_accent(raw: &str) -> Option<Accent> {
    [
        ('\u{0591}', Accent::Atnach),
        ('\u{0592}', Accent::Other),
        ('\u{0593}', Accent::Other),
        ('\u{0594}', Accent::Other),
        ('\u{0595}', Accent::Other),
        ('\u{0596}', Accent::Other),
    ]
    .into_iter()
    .find(|(c, _)| raw.contains(*c))
    .map(|(_, a)| a)
}

/// Track 6's poetic reading: atnach, and oleh we-yored on the merkha word.
fn poetic_accents(raw: &[&str]) -> Vec<Option<Accent>> {
    let mut out = vec![None; raw.len()];
    for (i, w) in raw.iter().enumerate() {
        if w.contains('\u{0591}') {
            out[i] = Some(Accent::Atnach);
        }
    }
    for (i, w) in raw.iter().enumerate() {
        if !w.contains('\u{05ab}') {
            continue;
        }
        let at = if w.contains('\u{05a5}') {
            Some(i)
        } else if raw.get(i + 1).is_some_and(|n| n.contains('\u{05a5}')) {
            Some(i + 1)
        } else {
            None
        };
        if let Some(j) = at {
            out[j] = Some(Accent::OlehWeYored);
        }
    }
    out
}

/// Track 25's split: the A half's word count, or `None` when the verse does
/// not split cleanly.
pub fn main_cut(accents: &[Option<Accent>], poetic: bool) -> Option<usize> {
    let at = |a: Accent| -> Vec<usize> {
        accents
            .iter()
            .enumerate()
            .filter(|(_, x)| **x == Some(a))
            .map(|(i, _)| i)
            .collect()
    };
    let atnach = at(Accent::Atnach);
    let ole = if poetic {
        at(Accent::OlehWeYored)
    } else {
        Vec::new()
    };
    let cut = match (ole.as_slice(), atnach.as_slice()) {
        ([o], _) => Some(o + 1),
        ([], [a]) => Some(a + 1),
        _ => None,
    };
    cut.filter(|c| *c > 0 && *c < accents.len())
}

/// One TAHOT word row, as `parse_tahot` keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HWord {
    pub key: VerseKey,
    /// The verse in the Hebrew numbering.
    pub source: (u16, u16),
    pub word_no: u16,
    /// The word column as written.
    pub raw: String,
    /// The morphology column (`HR/Ncfsa`).
    pub morph: String,
    /// The Strong's column (`H9003/{H7225G}`).
    pub tag: String,
    /// `L` or `Q` (main) against `R` (fallback).
    pub main: bool,
}

/// The product's `strongs::base_strongs`: `H0430G` is `H0430`.
pub fn tag_base(tag: &str) -> Option<String> {
    let (prefix, rest) = tag.split_at_checked(1)?;
    if prefix != "G" && prefix != "H" {
        return None;
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let tail = &rest[digits..];
    (digits > 0 && tail.bytes().all(|b| b.is_ascii_alphabetic()))
        .then(|| format!("{prefix}{}", &rest[..digits]))
}

fn word_no(cell: &str) -> u16 {
    cell.split_once('#')
        .and_then(|(_, rest)| rest.split('=').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

fn hebrew_verse(cell: &str) -> (u16, u16) {
    let verse = cell.split('#').next().unwrap_or_default();
    let numbered = verse
        .split_once('(')
        .map_or(verse, |(_, alt)| alt.trim_end_matches(')'));
    let mut parts = numbered.split('.').rev();
    let v = parts.next().and_then(|x| x.parse().ok());
    let c = parts.next().and_then(|x| x.parse().ok());
    c.zip(v).unwrap_or((0, 0))
}

fn verse_key(osis: &str) -> Option<VerseKey> {
    let mut parts = osis.split('.');
    let book = books::canon_index(parts.next()?)?;
    Some((
        book,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ))
}

/// The word rows of one TAHOT file, as `parse_tahot` selects them: `L`, `Q`
/// and `R` rows, less a row empty in both its Hebrew and its Strong's.
///
/// # Errors
///
/// An unreadable reference, fewer than five columns, or no Hebrew Strong's
/// number.
pub fn parse_tahot(src: &str) -> Result<Vec<HWord>, String> {
    let mut out = Vec::new();
    for (n, line) in src.lines().enumerate() {
        let at = |e: String| format!("TAHOT line {}: {e}", n + 1);
        let cols: Vec<&str> = line.split('\t').collect();
        let Some((osis, kind)) = tahot::row_ref(cols[0]).map_err(at)? else {
            continue;
        };
        let main = if kind.starts_with('L') || kind.starts_with('Q') {
            true
        } else if kind.starts_with('R') {
            false
        } else {
            continue;
        };
        let (Some(hebrew), Some(tag)) = (cols.get(1), cols.get(4)) else {
            return Err(at("fewer than five columns".into()));
        };
        if hebrew.trim().is_empty() && tag.trim().is_empty() {
            continue;
        }
        let lemmas: Vec<String> = tag
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter_map(tag_base)
            .collect();
        if lemmas.is_empty() || lemmas.iter().any(|l| !l.starts_with('H')) {
            return Err(at(format!("no Hebrew Strong's number in {tag:?}")));
        }
        let Some(key) = verse_key(&osis) else {
            return Err(at(format!("unreadable verse {osis:?}")));
        };
        out.push(HWord {
            key,
            source: hebrew_verse(cols[0]),
            word_no: word_no(cols[0]),
            raw: (*hebrew).to_owned(),
            morph: cols.get(5).map_or_else(String::new, |m| (*m).to_owned()),
            tag: (*tag).to_owned(),
            main,
        });
    }
    Ok(out)
}

/// Each English verse's words: its main rows, or its fallback rows when it
/// has none, by `(Hebrew verse, word number)` (track 36's `rows`).
pub fn select(words: Vec<HWord>) -> BTreeMap<VerseKey, Vec<HWord>> {
    let mut by: BTreeMap<VerseKey, Vec<HWord>> = BTreeMap::new();
    for w in words {
        by.entry(w.key).or_default().push(w);
    }
    for ws in by.values_mut() {
        let main = ws.iter().any(|w| w.main);
        ws.retain(|w| w.main == main);
        ws.sort_by_key(|w| (w.source, w.word_no));
    }
    by
}

/// A word's morphology codes, as track 36 reads them: after the language
/// letter, split on `/`, the empty code of a two-word Qere's `//` dropped.
pub fn codes(morph: &str) -> Vec<&str> {
    match morph.get(1..) {
        Some(m) if !m.is_empty() => m.split('/').filter(|c| !c.is_empty()).collect(),
        _ => Vec::new(),
    }
}

/// Amendment 1's join rule: for every word of every selected verse, each
/// code's SDBH word number (`None` for a suffix code). Numbered through each
/// Hebrew verse in word order, every code not beginning `S` counting one.
pub fn positions(
    verses: &BTreeMap<VerseKey, Vec<HWord>>,
) -> HashMap<VerseKey, Vec<Vec<Option<u16>>>> {
    type ByHebrewVerse = BTreeMap<(usize, (u16, u16)), Vec<(u16, VerseKey, usize)>>;
    let mut hebrew: ByHebrewVerse = BTreeMap::new();
    for (k, ws) in verses {
        for (i, w) in ws.iter().enumerate() {
            hebrew
                .entry((k.0, w.source))
                .or_default()
                .push((w.word_no, *k, i));
        }
    }
    let mut out: HashMap<VerseKey, Vec<Vec<Option<u16>>>> = verses
        .iter()
        .map(|(k, ws)| (*k, vec![Vec::new(); ws.len()]))
        .collect();
    for mut ws in hebrew.into_values() {
        ws.sort();
        let mut n: u16 = 0;
        for (_, k, i) in ws {
            let w = &verses[&k][i];
            let ps = codes(&w.morph)
                .iter()
                .map(|c| {
                    if c.starts_with('S') {
                        None
                    } else {
                        n += 1;
                        Some(n)
                    }
                })
                .collect();
            if let Some(v) = out.get_mut(&k) {
                v[i] = ps;
            }
        }
    }
    out
}

/// Track 36's features of one morphology code; `None` for an unknown part
/// of speech.
pub fn morpheme_features(code: &str) -> Option<Vec<String>> {
    let c: Vec<char> = code.chars().collect();
    let pos = *c.first()?;
    let mut out = vec![format!("pos:{pos}")];
    let at = |i: usize| c.get(i).copied().filter(|x| *x != 'x');
    let push = |name: &str, i: usize, out: &mut Vec<String>| {
        if let Some(x) = at(i) {
            out.push(format!("{name}:{x}"));
        }
    };
    match pos {
        'N' => {
            push("type:N", 1, &mut out);
            if at(1) != Some('p') {
                push("gen", 2, &mut out);
                push("num", 3, &mut out);
                push("st", 4, &mut out);
            }
        }
        'A' => {
            push("type:A", 1, &mut out);
            push("gen", 2, &mut out);
            push("num", 3, &mut out);
            push("st", 4, &mut out);
        }
        'P' | 'S' => {
            push(if pos == 'P' { "type:P" } else { "type:S" }, 1, &mut out);
            push("per", 2, &mut out);
            push("gen", 3, &mut out);
            push("num", 4, &mut out);
        }
        'T' => push("type:T", 1, &mut out),
        'R' => {
            if at(1) == Some('d') {
                out.push("type:Rd".into());
            }
        }
        'V' => {
            push("stem", 1, &mut out);
            push("conj", 2, &mut out);
            let rest = c.len().saturating_sub(3);
            match at(2) {
                Some('r' | 's') => {
                    push("gen", 3, &mut out);
                    push("num", 4, &mut out);
                    push("st", 5, &mut out);
                }
                Some('a' | 'c') if rest == 1 => push("st", 3, &mut out),
                _ => {
                    push("per", 3, &mut out);
                    push("gen", 4, &mut out);
                    push("num", 5, &mut out);
                }
            }
        }
        'C' | 'c' | 'D' => {}
        _ => return None,
    }
    Some(out)
}

/// Interned strings.
#[derive(Debug, Default)]
pub struct Interner {
    pub names: Vec<String>,
    ids: HashMap<String, u32>,
}

impl Interner {
    pub fn id(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.ids.get(s) {
            return id;
        }
        let id = u32::try_from(self.names.len()).unwrap_or(u32::MAX);
        self.names.push(s.to_owned());
        self.ids.insert(s.to_owned(), id);
        id
    }

    pub fn name(&self, id: u32) -> &str {
        self.names
            .get(usize::try_from(id).unwrap_or(usize::MAX))
            .map_or("?", String::as_str)
    }
}

/// One content token (an `N`, `A` or `V` morpheme with a lemma).
#[derive(Debug, Clone)]
pub struct Tok {
    /// Interned base Strong's number.
    pub lemma: u32,
    /// The SDBH senses it joins (empty: not joined): every sense its
    /// position names, or under an agreed join (track B3) those whose entry
    /// lists its Strong's number.
    pub senses: Vec<u32>,
    /// Every sense its position names, whatever the join.
    pub pos_senses: Vec<u32>,
    /// Whether a joined sense's entry lists the token's Strong's number.
    pub agrees: bool,
    pub book: usize,
    pub group: Group,
}

/// A cleanly split verse that is read.
#[derive(Debug, Clone)]
pub struct Unit {
    pub key: VerseKey,
    pub group: Group,
    /// Index into [`Built::chapters`].
    pub chap: usize,
    pub a: Vec<f64>,
    pub an: f64,
    pub b: Vec<f64>,
    pub bn: f64,
    pub a_toks: Vec<u32>,
    pub b_toks: Vec<u32>,
    pub b_len: usize,
}

/// Cosine of two profiles; 0 when either is empty.
pub fn cosine(a: &[f64], an: f64, b: &[f64], bn: f64) -> f64 {
    if an == 0.0 || bn == 0.0 {
        return 0.0;
    }
    a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>() / (an * bn)
}

impl Unit {
    pub fn sim(&self, other: &Self) -> f64 {
        cosine(&self.a, self.an, &other.b, other.bn)
    }

    fn label(&self) -> String {
        format!(
            "{} {}:{}",
            books::BOOKS[self.key.0].1,
            self.key.1,
            self.key.2
        )
    }
}

/// Everything built before any draw.
#[derive(Debug, Default)]
pub struct Built {
    pub units: Vec<Unit>,
    pub toks: Vec<Tok>,
    pub chapters: Vec<(Group, usize, u16)>,
    pub lemmas: Interner,
    pub features: Interner,
    /// Verses per group; cleanly split before B1's exclusion; read.
    pub verses: BTreeMap<Group, (usize, usize, usize)>,
    /// English verses left out because two of their words share a number.
    pub collided: Vec<(VerseKey, Group, bool)>,
    pub morphemes: usize,
    pub unknown_codes: usize,
    pub mismatched_words: usize,
    /// Verses of a group left out because they hold an Aramaic morpheme.
    pub aramaic: usize,
}

/// What a track's build reads differently from B1's.
#[derive(Debug, Clone, Copy)]
pub struct BuildCfg {
    /// A verse's group.
    pub group: fn(&str, u16, u16) -> Option<Group>,
    /// Leave out a verse holding any Aramaic morpheme.
    pub hebrew_only: bool,
    /// Join only senses whose entry lists the token's Strong's number.
    pub agreed: bool,
}

/// B1's build.
pub const B1_BUILD: BuildCfg = BuildCfg {
    group,
    hebrew_only: false,
    agreed: false,
};

/// Build the units of both groups, in text order.
pub fn build(verses: &BTreeMap<VerseKey, Vec<HWord>>, dict: &Dictionary) -> Built {
    build_with(verses, dict, &B1_BUILD)
}

/// [`build`] under another track's [`BuildCfg`].
pub fn build_with(
    verses: &BTreeMap<VerseKey, Vec<HWord>>,
    dict: &Dictionary,
    cfg: &BuildCfg,
) -> Built {
    let pos = positions(verses);
    let mut out = Built::default();
    let mut halves = Vec::new();
    let mut feature_ids: Vec<(Vec<u32>, Vec<u32>)> = Vec::new();
    for (key, ws) in verses {
        let osis = books::BOOKS[key.0].1;
        let Some(g) = (cfg.group)(osis, key.1, key.2) else {
            continue;
        };
        let e = out.verses.entry(g).or_default();
        e.0 += 1;
        if cfg.hebrew_only && ws.iter().any(|w| w.morph.starts_with('A')) {
            out.aramaic += 1;
            continue;
        }
        let poetic = is_poetic(osis, key.1, key.2);
        let raw: Vec<&str> = ws.iter().map(|w| w.raw.as_str()).collect();
        let accents: Vec<Option<Accent>> = if poetic {
            poetic_accents(&raw)
        } else {
            raw.iter().map(|r| prose_accent(r)).collect()
        };
        let cut = main_cut(&accents, poetic);
        let mut nos: Vec<u16> = ws.iter().map(|w| w.word_no).collect();
        nos.sort_unstable();
        let collides = nos.windows(2).any(|p| p[0] == p[1]);
        if collides {
            out.collided.push((*key, g, cut.is_some()));
        }
        let Some(cut) = cut else {
            continue;
        };
        e.1 += 1;
        if collides {
            continue;
        }
        e.2 += 1;
        halves.push((*key, g, cut));
    }
    for (key, g, cut) in halves {
        let ws = &verses[&key];
        let ps = &pos[&key];
        let c = (g, key.0, key.1);
        if out.chapters.last() != Some(&c) {
            out.chapters.push(c);
        }
        let mut feats: Vec<Vec<u32>> = Vec::with_capacity(ws.len());
        let mut toks: Vec<Vec<u32>> = Vec::with_capacity(ws.len());
        for (w, wp) in ws.iter().zip(ps) {
            let (f, t) = read_word(w, wp, key, g, dict, cfg.agreed, &mut out);
            feats.push(f);
            toks.push(t);
        }
        let ids = |r: std::ops::Range<usize>| -> Vec<u32> {
            feats[r].iter().flatten().copied().collect()
        };
        let (fa, fb) = (ids(0..cut), ids(cut..ws.len()));
        feature_ids.push((fa, fb));
        out.units.push(Unit {
            key,
            group: g,
            chap: out.chapters.len() - 1,
            a: Vec::new(),
            an: 0.0,
            b: Vec::new(),
            bn: 0.0,
            a_toks: toks[..cut].iter().flatten().copied().collect(),
            b_toks: toks[cut..].iter().flatten().copied().collect(),
            b_len: ws.len() - cut,
        });
    }
    // Each half's count profile, sized once every verse is read.
    let n = out.features.names.len();
    let profile = |ids: &[u32]| -> (Vec<f64>, f64) {
        let mut v = vec![0.0; n];
        for f in ids {
            v[*f as usize] += 1.0;
        }
        let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        (v, norm)
    };
    for (u, (fa, fb)) in out.units.iter_mut().zip(&feature_ids) {
        (u.a, u.an) = profile(fa);
        (u.b, u.bn) = profile(fb);
    }
    out
}

/// Track 36's `read_row`, keeping each content morpheme as a token joined
/// to SDBH by its position.
fn read_word(
    w: &HWord,
    wp: &[Option<u16>],
    key: VerseKey,
    g: Group,
    dict: &Dictionary,
    agreed: bool,
    out: &mut Built,
) -> (Vec<u32>, Vec<u32>) {
    let cs = codes(&w.morph);
    let mut feats = Vec::new();
    let mut toks = Vec::new();
    for code in &cs {
        out.morphemes += 1;
        match morpheme_features(code) {
            Some(fs) => feats.extend(fs.iter().map(|f| out.features.id(f))),
            None => out.unknown_codes += 1,
        }
    }
    let tags: Vec<&str> = w
        .tag
        .split('\\')
        .next()
        .unwrap_or_default()
        .split('/')
        .collect();
    if tags.len() != cs.len() {
        out.mismatched_words += 1;
        return (feats, toks);
    }
    for (k, (tag, code)) in tags.iter().zip(&cs).enumerate() {
        if !code.starts_with(['N', 'A', 'V']) {
            continue;
        }
        let bare = tag.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let Some(l) = tag_base(bare) else {
            continue;
        };
        let pos_senses: Vec<u32> = wp
            .get(k)
            .copied()
            .flatten()
            .and_then(|p| {
                let book = u8::try_from(key.0 + 1).ok()?;
                dict.at.get(&(book, w.source.0, w.source.1, p)).cloned()
            })
            .unwrap_or_default();
        let agree = |s: &u32| {
            let e = &dict.entries[dict.senses[*s as usize].entry as usize];
            e.strongs.contains(&l)
        };
        let agrees = pos_senses.iter().any(agree);
        let senses: Vec<u32> = if agreed {
            pos_senses.iter().copied().filter(agree).collect()
        } else {
            pos_senses.clone()
        };
        let id = u32::try_from(out.toks.len()).unwrap_or(u32::MAX);
        out.toks.push(Tok {
            lemma: out.lemmas.id(&l),
            senses,
            pos_senses,
            agrees,
            book: key.0,
            group: g,
        });
        toks.push(id);
    }
    (feats, toks)
}

/// Which field assignment a score reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The registered level: each listed `DomainCode` as written.
    Full,
    /// Each code cut to at most this many digits.
    Cut(usize),
    /// The registered fields plus each `DomainSourceCode`.
    WithSource,
    /// Every sense of the joined entries, at the registered level.
    Lemma,
    /// B1's position-only join, at the registered level (track B3's D2).
    PositionJoin,
}

impl Mode {
    pub fn name(self) -> String {
        match self {
            Self::PositionJoin => "position-only join (B1's)".into(),
            Self::Full => "registered (full code)".into(),
            Self::Cut(n) => format!("codes cut to {n} digits"),
            Self::WithSource => "with DomainSourceCode".into(),
            Self::Lemma => "lemma level (every sense)".into(),
        }
    }
}

/// Each token's fields under `mode`, as sorted interned code ids.
pub fn fields(built: &Built, dict: &Dictionary, mode: Mode, codes: &mut Interner) -> Vec<Vec<u32>> {
    built
        .toks
        .iter()
        .map(|t| {
            let mut senses: Vec<u32> = if mode == Mode::PositionJoin {
                t.pos_senses.clone()
            } else {
                t.senses.clone()
            };
            if mode == Mode::Lemma {
                let entries: BTreeSet<u32> = t
                    .senses
                    .iter()
                    .map(|s| dict.senses[*s as usize].entry)
                    .collect();
                senses = entries
                    .iter()
                    .flat_map(|e| dict.entries[*e as usize].senses.iter().copied())
                    .collect();
            }
            let mut out: Vec<u32> = Vec::new();
            for s in senses {
                let sense = &dict.senses[s as usize];
                for d in &sense.domains {
                    let c = match mode {
                        Mode::Cut(n) => &d[..d.len().min(n)],
                        _ => d.as_str(),
                    };
                    out.push(codes.id(c));
                }
                if mode == Mode::WithSource {
                    for d in &sense.sources {
                        out.push(codes.id(d));
                    }
                }
            }
            out.sort_unstable();
            out.dedup();
            out
        })
        .collect()
}

pub(crate) fn meet(a: &[u32], b: &[u32]) -> bool {
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => return true,
        }
    }
    false
}

/// `f(v, w)`: pairs (a in A of v, b in B of w) of content tokens of
/// different lemmas sharing at least one field.
pub fn field_score(built: &Built, f: &[Vec<u32>], v: usize, w: usize) -> u32 {
    let mut n = 0;
    for &a in &built.units[v].a_toks {
        for &b in &built.units[w].b_toks {
            let (ta, tb) = (&built.toks[a as usize], &built.toks[b as usize]);
            if ta.lemma != tb.lemma && meet(&f[a as usize], &f[b as usize]) {
                n += 1;
            }
        }
    }
    n
}

/// Track 36's donor pools (every unit a member).
pub fn pools(units: &[Unit]) -> (Vec<Vec<u32>>, usize) {
    let mut by_book: HashMap<(usize, Group), Vec<usize>> = HashMap::new();
    for (j, u) in units.iter().enumerate() {
        by_book.entry((u.key.0, u.group)).or_default().push(j);
    }
    let mut out = vec![Vec::new(); units.len()];
    let mut widened = 0;
    for (i, u) in units.iter().enumerate() {
        let cands: Vec<usize> = by_book
            .get(&(u.key.0, u.group))
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .copied()
            .filter(|&j| units[j].chap != u.chap)
            .collect();
        let max_gap = cands
            .iter()
            .map(|&j| units[j].b_len.abs_diff(u.b_len))
            .max()
            .unwrap_or(0);
        let mut gap = 0;
        loop {
            let pool: Vec<u32> = cands
                .iter()
                .copied()
                .filter(|&j| units[j].b_len.abs_diff(u.b_len) <= gap)
                .filter_map(|j| u32::try_from(j).ok())
                .collect();
            if pool.len() >= MIN_POOL || gap >= max_gap {
                if gap > 0 {
                    widened += 1;
                }
                out[i] = pool;
                break;
            }
            gap += 1;
        }
    }
    (out, widened)
}

/// The registered draws, replayable: one placebo donor per unit (poetry's
/// units, then prose's, in text order), then [`REPLICATES`] replicates each
/// drawing every poetry unit then every prose unit. `on(rep, unit, k)` gets
/// `None` for the placebo, and `k` indexes the unit's pool. Returns the
/// generator, positioned for the bootstraps.
pub fn replay(
    orders: &[Vec<usize>; 2],
    pools: &[Vec<u32>],
    on: impl FnMut(Option<usize>, usize, usize),
) -> Rng {
    replay_seeded(SEED, orders, pools, on)
}

/// [`replay`] from another track's seed.
pub fn replay_seeded(
    seed: u64,
    orders: &[Vec<usize>; 2],
    pools: &[Vec<u32>],
    mut on: impl FnMut(Option<usize>, usize, usize),
) -> Rng {
    let mut rng = Rng::new(seed);
    for order in orders {
        for &i in order {
            let k = rng.below(pools[i].len());
            on(None, i, k);
        }
    }
    for r in 0..REPLICATES {
        for order in orders {
            for &i in order {
                let k = rng.below(pools[i].len());
                on(Some(r), i, k);
            }
        }
    }
    rng
}

/// `p = (1 + reached) / (REPLICATES + 1)`.
#[allow(clippy::cast_precision_loss)]
pub fn p_value(reached: usize) -> f64 {
    (1 + reached) as f64 / (REPLICATES + 1) as f64
}

#[allow(clippy::cast_precision_loss)]
pub(crate) fn nf(n: usize) -> f64 {
    n as f64
}

/// A chapter bootstrap: every replicate resamples each listed group's
/// chapters with replacement to its own count (the groups in order) and asks
/// `wrong` of the resampled `(numerator, denominator)` sums.
pub(crate) fn bootstrap(
    chaps: &[&[(f64, f64)]],
    rng: &mut Rng,
    wrong: impl Fn(&[(f64, f64)]) -> bool,
) -> usize {
    let mut n_wrong = 0;
    let mut sums = vec![(0.0, 0.0); chaps.len()];
    for _ in 0..REPLICATES {
        for (g, cs) in chaps.iter().enumerate() {
            let (mut s, mut d) = (0.0, 0.0);
            for _ in 0..cs.len() {
                let (a, b) = cs[rng.below(cs.len())];
                s += a;
                d += b;
            }
            sums[g] = (s, d);
        }
        if wrong(&sums) {
            n_wrong += 1;
        }
    }
    n_wrong
}

/// One verse's donor values, with repeats: `count[k]` copies of `value[k]`.
pub(crate) fn expand(values: impl Iterator<Item = f64>, count: &[u16]) -> Vec<f64> {
    let mut out = Vec::with_capacity(REPLICATES);
    for (v, c) in values.zip(count) {
        out.extend(std::iter::repeat_n(v, usize::from(*c)));
    }
    out
}

pub(crate) fn ratio(n: f64, d: f64) -> f64 {
    if d == 0.0 {
        f64::NAN
    } else {
        n / d
    }
}

pub(crate) fn f3(x: f64) -> String {
    if x.is_nan() {
        "n/a".into()
    } else {
        format!("{x:.3}")
    }
}

pub(crate) fn f4(x: f64) -> String {
    if x.is_nan() {
        "n/a".into()
    } else {
        format!("{x:.4}")
    }
}

pub(crate) fn pct(n: usize, d: usize) -> String {
    format!("{:.1}%", 100.0 * ratio(nf(n), nf(d)))
}

/// Track 36's 30 classic pairs, copied: label, one side's Strong's numbers,
/// the other side's.
pub const CLASSIC: [(&str, &[&str], &[&str]); 30] = [
    ("heaven, earth", &["H8064"], &["H0776"]),
    ("Jacob, Israel", &["H3290"], &["H3478"]),
    ("day, night", &["H3117"], &["H3915"]),
    ("righteous, wicked", &["H6662"], &["H7563"]),
    ("wise, fool", &["H2450"], &["H3684"]),
    ("father, mother", &["H0001"], &["H0517"]),
    ("silver, gold", &["H3701"], &["H2091"]),
    ("Zion, Jerusalem", &["H6726"], &["H3389"]),
    ("mouth, tongue", &["H6310"], &["H3956"]),
    ("lips, tongue", &["H8193"], &["H3956"]),
    ("hear, give ear", &["H8085"], &["H0238"]),
    ("heart, spirit", &["H3820", "H3824"], &["H7307"]),
    ("people, nations", &["H5971"], &["H1471"]),
    ("nations, peoples", &["H1471"], &["H3816"]),
    ("mountains, hills", &["H2022"], &["H1389"]),
    ("sea, rivers", &["H3220"], &["H5104"]),
    ("light, darkness", &["H0216"], &["H2822"]),
    ("death, Sheol", &["H4194"], &["H7585"]),
    ("love, hate", &["H0157"], &["H8130"]),
    ("iniquity, sin", &["H5771"], &["H2403"]),
    ("transgression, sin", &["H6588"], &["H2403"]),
    ("rejoice, be glad", &["H8055"], &["H1523"]),
    ("justice, righteousness", &["H4941"], &["H6664", "H6666"]),
    (
        "steadfast love, faithfulness",
        &["H2617"],
        &["H0571", "H0530"],
    ),
    ("LORD, Most High", &["H3068"], &["H5945"]),
    ("sing, make music", &["H7891"], &["H2167"]),
    ("wisdom, understanding", &["H2451"], &["H8394", "H0998"]),
    ("poor, needy", &["H6041"], &["H0034"]),
    ("forever, generation", &["H5769"], &["H1755"]),
    ("man, son of man", &["H0582"], &["H0120"]),
];

/// The lexical domains (registered level) of every sense of every entry one
/// of `strongs` matches.
pub fn side_domains(dict: &Dictionary, strongs: &[&str]) -> BTreeSet<String> {
    dict.entries
        .iter()
        .filter(|e| e.strongs.iter().any(|s| strongs.contains(&s.as_str())))
        .flat_map(|e| e.senses.iter())
        .flat_map(|s| dict.senses[*s as usize].domains.iter().cloned())
        .collect()
}

/// What the report reads.
pub struct Inputs<'a> {
    pub verses: &'a BTreeMap<VerseKey, Vec<HWord>>,
    pub dict: &'a Dictionary,
    pub labels: &'a BTreeMap<String, String>,
    pub sources: Vec<(String, String)>,
}

/// Per-mode results, for the main run and each D2 switch.
struct ModeRun {
    real: Vec<u32>,
    expected: Vec<f64>,
    /// Field null: replicate means per group.
    reps: [Vec<f64>; 2],
    placebo: [f64; 2],
    /// Per unit: whether parallel (poetry real halves; F4).
    parallel: Vec<bool>,
    /// Per prose unit with a next unit: whether the adjacent line is parallel.
    adj_parallel: Vec<Option<bool>>,
    rng: Rng,
}

#[allow(clippy::too_many_arguments)]
fn run_mode(
    built: &Built,
    f: &[Vec<u32>],
    pools: &[Vec<u32>],
    orders: &[Vec<usize>; 2],
    next: &[Option<usize>],
    sims_q: &[f64],
    cnt: &[Vec<u16>],
) -> ModeRun {
    let n = built.units.len();
    let pool_f: Vec<Vec<u32>> = (0..n)
        .map(|i| {
            pools[i]
                .iter()
                .map(|&j| field_score(built, f, i, j as usize))
                .collect()
        })
        .collect();
    let real: Vec<u32> = (0..n).map(|i| field_score(built, f, i, i)).collect();
    let mut reps = [vec![0.0; REPLICATES], vec![0.0; REPLICATES]];
    let mut placebo = [0.0; 2];
    let rng = replay(orders, pools, |rep, i, k| {
        let g = built.units[i].group.idx();
        let x = f64::from(pool_f[i][k]);
        match rep {
            None => placebo[g] += x,
            Some(r) => reps[g][r] += x,
        }
    });
    for (g, order) in orders.iter().enumerate() {
        placebo[g] /= nf(order.len());
        for r in &mut reps[g] {
            *r /= nf(order.len());
        }
    }
    let expected: Vec<f64> = (0..n)
        .map(|i| {
            pool_f[i]
                .iter()
                .zip(&cnt[i])
                .map(|(x, c)| f64::from(*x) * f64::from(*c))
                .sum::<f64>()
                / nf(REPLICATES)
        })
        .collect();
    let field_q: Vec<f64> = (0..n)
        .map(|i| {
            let xs = expand(pool_f[i].iter().map(|x| f64::from(*x)), &cnt[i]);
            quantile(&xs, CENTILE).unwrap_or(f64::NAN)
        })
        .collect();
    let parallel: Vec<bool> = (0..n)
        .map(|i| {
            let u = &built.units[i];
            u.sim(u) > sims_q[i] && f64::from(real[i]) > field_q[i]
        })
        .collect();
    let adj_parallel: Vec<Option<bool>> = (0..n)
        .map(|i| {
            next[i].map(|j| {
                let sim = built.units[i].sim(&built.units[j]);
                sim > sims_q[i] && f64::from(field_score(built, f, i, j)) > field_q[i]
            })
        })
        .collect();
    ModeRun {
        real,
        expected,
        reps,
        placebo,
        parallel,
        adj_parallel,
        rng,
    }
}

/// The whole report.
///
/// # Errors
///
/// Track 36's counts not reproduced, or an empty donor pool.
#[allow(clippy::too_many_lines)]
pub fn report(inputs: &Inputs) -> Result<String, String> {
    let dict = inputs.dict;
    let built = build(inputs.verses, dict);
    for (g, verses, clean) in TRACK_36_COUNTS {
        let got = built.verses.get(&g).copied().unwrap_or_default();
        if (got.0, got.1) != (verses, clean) {
            return Err(format!(
                "{}: {} verses, {} split cleanly; track 36 published {verses} and {clean}",
                g.name(),
                got.0,
                got.1
            ));
        }
    }
    let n = built.units.len();
    let (pools, widened) = pools(&built.units);
    if let Some(i) = pools.iter().position(Vec::is_empty) {
        return Err(format!("{} has no donor", built.units[i].label()));
    }
    let orders: [Vec<usize>; 2] = [
        (0..n)
            .filter(|&i| built.units[i].group == Group::Poetry)
            .collect(),
        (0..n)
            .filter(|&i| built.units[i].group == Group::Prose)
            .collect(),
    ];
    let by_key: HashMap<VerseKey, usize> = built
        .units
        .iter()
        .enumerate()
        .map(|(i, u)| (u.key, i))
        .collect();
    let next: Vec<Option<usize>> = built
        .units
        .iter()
        .map(|u| {
            by_key
                .get(&(u.key.0, u.key.1, u.key.2 + 1))
                .copied()
                .filter(|&j| built.units[j].chap == u.chap)
        })
        .collect();

    // Grammar: pool similarities, the null, and each verse's centile.
    let pool_s: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            pools[i]
                .iter()
                .map(|&j| built.units[i].sim(&built.units[j as usize]))
                .collect()
        })
        .collect();
    let mut counts: Vec<Vec<u16>> = pools.iter().map(|p| vec![0; p.len()]).collect();
    let mut g_reps = [vec![0.0; REPLICATES], vec![0.0; REPLICATES]];
    let _ = replay(&orders, &pools, |rep, i, k| {
        if let Some(r) = rep {
            counts[i][k] += 1;
            g_reps[built.units[i].group.idx()][r] += pool_s[i][k];
        }
    });
    let sims_q: Vec<f64> = (0..n)
        .map(|i| {
            quantile(&expand(pool_s[i].iter().copied(), &counts[i]), CENTILE).unwrap_or(f64::NAN)
        })
        .collect();
    let g_real: Vec<f64> = (0..2)
        .map(|g| {
            orders[g]
                .iter()
                .map(|&i| built.units[i].sim(&built.units[i]))
                .sum::<f64>()
                / nf(orders[g].len())
        })
        .collect();
    let g_null: Vec<f64> = (0..2)
        .map(|g| g_reps[g].iter().sum::<f64>() / nf(REPLICATES) / nf(orders[g].len()))
        .collect();

    // The registered fields: the main run.
    let mut codes = Interner::default();
    let f_full = fields(&built, dict, Mode::Full, &mut codes);
    let main = run_mode(&built, &f_full, &pools, &orders, &next, &sims_q, &counts);
    let mut rng = main.rng.clone();

    // V0.
    let joined = |g: Group, book: Option<usize>| -> (usize, usize) {
        let ids: BTreeSet<u32> = built
            .units
            .iter()
            .filter(|u| u.group == g)
            .flat_map(|u| u.a_toks.iter().chain(&u.b_toks).copied())
            .collect();
        let toks: Vec<&Tok> = ids
            .iter()
            .map(|i| &built.toks[*i as usize])
            .filter(|t| book.is_none_or(|b| t.book == b))
            .collect();
        (
            toks.iter().filter(|t| !t.senses.is_empty()).count(),
            toks.len(),
        )
    };
    let v0: Vec<(usize, usize)> = GROUPS.iter().map(|g| joined(*g, None)).collect();
    let v0_ok = v0.iter().all(|(j, t)| ratio(nf(*j), nf(*t)) >= V0_NEED);

    // V1.
    type Sides = (String, BTreeSet<String>, BTreeSet<String>);
    let v1_rows: Vec<Sides> = CLASSIC
        .iter()
        .map(|(label, l, r)| {
            (
                (*label).to_owned(),
                side_domains(dict, l),
                side_domains(dict, r),
            )
        })
        .collect();
    let v1_shared = v1_rows
        .iter()
        .filter(|(_, l, r)| l.intersection(r).next().is_some())
        .count();
    let v1_ok = v1_shared >= V1_NEED;

    // V2 and F1.
    let p_of = |reps: &[f64], t: f64| p_value(reps.iter().filter(|r| **r >= t).count());
    let mean_real = |run: &ModeRun, g: usize| {
        orders[g]
            .iter()
            .map(|&i| f64::from(run.real[i]))
            .sum::<f64>()
            / nf(orders[g].len())
    };
    let v2_p = p_of(&main.reps[0], main.placebo[0]);
    let v2_p_prose = p_of(&main.reps[1], main.placebo[1]);
    let v2_ok = v2_p >= ALPHA;
    let f1_t = mean_real(&main, 0);
    let f1_p = p_of(&main.reps[0], f1_t);

    // Chapters per group.
    let chaps_of = |g: Group| -> Vec<usize> {
        (0..built.chapters.len())
            .filter(|&c| built.chapters[c].0 == g)
            .collect()
    };
    let chap_sums = |g: Group, val: &dyn Fn(usize) -> Option<(f64, f64)>| -> Vec<(f64, f64)> {
        let cs = chaps_of(g);
        let pos: HashMap<usize, usize> = cs.iter().enumerate().map(|(k, c)| (*c, k)).collect();
        let mut out = vec![(0.0, 0.0); cs.len()];
        for (i, u) in built.units.iter().enumerate() {
            if u.group != g {
                continue;
            }
            if let Some((a, b)) = val(i) {
                let s = &mut out[pos[&u.chap]];
                s.0 += a;
                s.1 += b;
            }
        }
        out
    };

    // F2.
    let lift_chaps = |run: &ModeRun, g: Group| {
        chap_sums(g, &|i| Some((f64::from(run.real[i]), run.expected[i])))
    };
    let lift = |cs: &[(f64, f64)]| {
        let (a, b) = cs.iter().fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1));
        ratio(a, b)
    };
    let f2_p = lift_chaps(&main, Group::Poetry);
    let f2_q = lift_chaps(&main, Group::Prose);
    let f2_wrong = bootstrap(&[&f2_p, &f2_q], &mut rng, |s| {
        let (a, b) = (ratio(s[0].0, s[0].1), ratio(s[1].0, s[1].1));
        a.is_nan() || b.is_nan() || a <= b
    });
    let f2_pv = p_value(f2_wrong);

    // F3.
    let f3_chaps = chap_sums(Group::Poetry, &|i| {
        next[i].map(|j| {
            (
                f64::from(main.real[i]) - f64::from(field_score(&built, &f_full, i, j)),
                1.0,
            )
        })
    });
    let f3_diff: f64 = f3_chaps.iter().map(|x| x.0).sum();
    let f3_pairs: f64 = f3_chaps.iter().map(|x| x.1).sum();
    let f3_real_sum: f64 = (0..n)
        .filter(|&i| built.units[i].group == Group::Poetry && next[i].is_some())
        .map(|i| f64::from(main.real[i]))
        .sum();
    let f3_wrong = bootstrap(&[&f3_chaps], &mut rng, |s| s[0].0 <= 0.0);
    let f3_pv = p_value(f3_wrong);

    // F4.
    let f4_chaps = |run: &ModeRun| {
        let p = chap_sums(Group::Poetry, &|i| {
            Some((f64::from(u8::from(run.parallel[i])), 1.0))
        });
        let q = chap_sums(Group::Prose, &|i| {
            run.adj_parallel[i].map(|x| (f64::from(u8::from(x)), 1.0))
        });
        (p, q)
    };
    let (f4_p, f4_q) = f4_chaps(&main);
    let share = |cs: &[(f64, f64)]| lift(cs);
    let f4_diff = share(&f4_p) - share(&f4_q);
    let f4_wrong = bootstrap(&[&f4_p, &f4_q], &mut rng, |s| {
        let d = ratio(s[0].0, s[0].1) - ratio(s[1].0, s[1].1);
        d.is_nan() || d <= 0.0
    });
    let f4_pv = p_value(f4_wrong);

    let adj = holm(&[f1_p, f2_pv, f3_pv, f4_pv]).ok_or("Holm refused the p-values")?;
    let v_ok = v0_ok && v1_ok && v2_ok;
    let pass = |k: usize| v_ok && adj[k] < ALPHA;
    let verdict = |k: usize| {
        if !v_ok {
            "not read (V failed)"
        } else if pass(k) {
            "PASS"
        } else {
            "not shown"
        }
    };
    let wrong_if = if !v_ok {
        "not read: V failed".to_owned()
    } else if f4_diff <= 0.0 {
        "HOLDS: poetry's parallel share is at or below prose's adjacent-line share".to_owned()
    } else if pass(3) {
        "does not hold: F4 shows poetry's parallel share above prose's adjacent lines".to_owned()
    } else {
        "not shown, wrong-if not shown either: F4's difference is above 0 but misses the bar"
            .to_owned()
    };

    // The report.
    let mut rep = Report::new(
        "Track B1: parallel lines in full (grammar AND SDBH meaning fields)",
        &inputs.sources,
    );
    let mut s = String::new();
    let _ = writeln!(
        s,
        "* **V (validation):** {}. V0 join: poetry {} of {} content tokens ({}), prose {} of {} ({}), each must be at least {:.0}%. V1: {} of 30 classic pairs share a field (needs {V1_NEED}). V2: placebo p {} (poetry; must be at least {ALPHA}).",
        if v_ok { "PASS" } else { "FAIL" },
        v0[0].0, v0[0].1, pct(v0[0].0, v0[0].1),
        v0[1].0, v0[1].1, pct(v0[1].0, v0[1].1),
        V0_NEED * 100.0, v1_shared, f4(v2_p),
    );
    let _ = writeln!(
        s,
        "* **F1 (fields stand opposite):** {}. Poetry's mean real f(v, v) {} against a null mean {}; p {}, Holm {}.",
        verdict(0), f3(f1_t), f3(main.reps[0].iter().sum::<f64>() / nf(REPLICATES)), f4(f1_p), f4(adj[0]),
    );
    let _ =
        writeln!(
        s,
        "* **F2 (more than prose):** {}. Field lift: poetry {}, prose {}; bootstrap p {}, Holm {}.",
        verdict(1), f3(lift(&f2_p)), f3(lift(&f2_q)), f4(f2_pv), f4(adj[1]),
    );
    let _ = writeln!(
        s,
        "* **F3 (more than the next line):** {}. Over {} poetic verses with a next verse: summed f(v, v) {} against summed f(v, v+1) {} (difference {}); bootstrap p {}, Holm {}.",
        verdict(2), f3_pairs, f3_real_sum, f3_real_sum - f3_diff, f3_diff, f4(f3_pv), f4(adj[2]),
    );
    let _ = writeln!(
        s,
        "* **F4 (grammar and fields together, the lens's wrong-if):** {}. Parallel share: poetry {} of {} ({}), prose adjacent lines {} of {} ({}); difference {}; bootstrap p {}, Holm {}.",
        verdict(3),
        f4_p.iter().map(|x| x.0).sum::<f64>(), f4_p.iter().map(|x| x.1).sum::<f64>(), f3(share(&f4_p)),
        f4_q.iter().map(|x| x.0).sum::<f64>(), f4_q.iter().map(|x| x.1).sum::<f64>(), f3(share(&f4_q)),
        f3(f4_diff), f4(f4_pv), f4(adj[3]),
    );
    let _ = writeln!(s, "* **The lens's \"wrong if\":** {wrong_if}.");
    rep.section("Summary", &s);

    rep.section(
        "Data",
        &format!(
            "Seed {SEED}; {REPLICATES} replicates. Morphemes read {}; codes with an unknown first letter {}; words whose Strong's and morphology split differently (no content lemma) {}. Grammar features {}. Donor pools widened beyond equal B length: {widened}. SDBH references read {} ({} with a note marker); positions two senses name {}.",
            built.morphemes, built.unknown_codes, built.mismatched_words, built.features.names.len(),
            dict.references, dict.with_marker, dict.shared_positions,
        ),
    );
    let rows: Vec<Vec<String>> = GROUPS
        .iter()
        .map(|g| {
            let v = built.verses.get(g).copied().unwrap_or_default();
            vec![
                g.name().into(),
                v.0.to_string(),
                v.1.to_string(),
                v.2.to_string(),
                chaps_of(*g).len().to_string(),
                f4(g_real[g.idx()]),
                f4(g_null[g.idx()]),
            ]
        })
        .collect();
    rep.table(
        &[
            "group",
            "verses",
            "split cleanly (track 36)",
            "read (ids unique)",
            "chapters",
            "grammar real",
            "grammar null mean",
        ],
        &rows,
    );

    let mut v1t = Vec::new();
    for (label, l, r) in &v1_rows {
        let both: Vec<String> = l
            .intersection(r)
            .map(|c| format!("{c} {}", inputs.labels.get(c).map_or("?", String::as_str)))
            .collect();
        v1t.push(vec![
            label.clone(),
            l.len().to_string(),
            r.len().to_string(),
            if both.is_empty() {
                "no".into()
            } else {
                both.join("; ")
            },
        ]);
    }
    rep.section("V1 and D1: the 30 classic pairs", "Domains each side's senses list (count), and the domains they share at the registered level.");
    rep.table(
        &["pair", "domains, first", "domains, second", "shared"],
        &v1t,
    );

    rep.section(
        "V2: the placebo",
        &format!(
            "Placebo mean field score: poetry {} (p {}), prose {} (p {}, printed only).",
            f3(main.placebo[0]),
            f4(v2_p),
            f3(main.placebo[1]),
            f4(v2_p_prose)
        ),
    );

    // D2: switches.
    let mut d2 = Vec::new();
    for mode in [
        Mode::Cut(3),
        Mode::Cut(6),
        Mode::Cut(9),
        Mode::Cut(12),
        Mode::WithSource,
        Mode::Lemma,
    ] {
        let f = fields(&built, dict, mode, &mut codes);
        let run = run_mode(&built, &f, &pools, &orders, &next, &sims_q, &counts);
        let t = mean_real(&run, 0);
        let (pp, qq) = f4_chaps(&run);
        d2.push(vec![
            mode.name(),
            f3(t),
            f3(run.reps[0].iter().sum::<f64>() / nf(REPLICATES)),
            f4(p_of(&run.reps[0], t)),
            f3(lift(&lift_chaps(&run, Group::Poetry))),
            f3(lift(&lift_chaps(&run, Group::Prose))),
            f3(share(&pp)),
            f3(share(&qq)),
        ]);
    }
    rep.section(
        "D2: switches (decide nothing)",
        "Each switch replays the registered draws under other field assignments.",
    );
    rep.table(
        &[
            "fields",
            "F1 poetry real",
            "F1 null mean",
            "F1 p",
            "F2 lift poetry",
            "F2 lift prose",
            "F4 share poetry",
            "F4 share prose adjacent",
        ],
        &d2,
    );
    rep.section(
        "D3: contextual domains",
        "Not available: no sense in v0.9.4 carries a contextual domain (pre-run amendment 1, item 3).",
    );

    // D4.
    let mut d4 = Vec::new();
    for book in ["Job", "Ps", "Prov"] {
        let b = books::canon_index(book).unwrap_or(usize::MAX);
        let ids: Vec<usize> = (0..n)
            .filter(|&i| built.units[i].key.0 == b && built.units[i].group == Group::Poetry)
            .collect();
        let real: f64 = ids.iter().map(|&i| f64::from(main.real[i])).sum();
        let exp: f64 = ids.iter().map(|&i| main.expected[i]).sum();
        let par = ids.iter().filter(|&&i| main.parallel[i]).count();
        d4.push(vec![
            book.into(),
            ids.len().to_string(),
            f3(real / nf(ids.len())),
            f3(exp / nf(ids.len())),
            f3(ratio(real, exp)),
            f3(ratio(nf(par), nf(ids.len()))),
        ]);
    }
    rep.section("D4: per poetic book", "");
    rep.table(
        &[
            "book",
            "verses",
            "mean real f",
            "mean expected",
            "lift",
            "parallel share",
        ],
        &d4,
    );

    // D5.
    let mut d5 = Vec::new();
    let mut seen: BTreeSet<(Group, usize)> = BTreeSet::new();
    for u in &built.units {
        seen.insert((u.group, u.key.0));
    }
    for (g, b) in &seen {
        let (j, t) = joined(*g, Some(*b));
        let agree = built
            .toks
            .iter()
            .filter(|x| x.group == *g && x.book == *b && !x.senses.is_empty() && x.agrees)
            .count();
        d5.push(vec![
            g.name().into(),
            books::BOOKS[*b].1.into(),
            t.to_string(),
            j.to_string(),
            pct(j, t),
            pct(agree, j),
        ]);
    }
    let collided: Vec<String> = built
        .collided
        .iter()
        .map(|(k, g, clean)| {
            format!(
                "{} {}:{} ({}{})",
                books::BOOKS[k.0].1,
                k.1,
                k.2,
                g.name(),
                if *clean { ", splits cleanly" } else { "" }
            )
        })
        .collect();
    rep.section(
        "D5: the join",
        &format!(
            "Content tokens of the read verses, by group and book: joined to an SDBH sense, and of those, the share whose joined entry lists the token's Strong's number (deciding nothing). Verses left out because two of their TAHOT words share a number ({}): {}.",
            collided.len(),
            collided.join(", ")
        ),
    );
    rep.table(
        &[
            "group",
            "book",
            "content tokens",
            "joined",
            "join rate",
            "Strong's agree",
        ],
        &d5,
    );

    // D6.
    let mut fire: BTreeMap<(u32, u32), (usize, BTreeSet<u32>)> = BTreeMap::new();
    for &i in &orders[0] {
        let u = &built.units[i];
        for &a in &u.a_toks {
            for &b in &u.b_toks {
                let (ta, tb) = (&built.toks[a as usize], &built.toks[b as usize]);
                if ta.lemma == tb.lemma {
                    continue;
                }
                let (fa, fb) = (&f_full[a as usize], &f_full[b as usize]);
                let shared: Vec<u32> = fa
                    .iter()
                    .filter(|x| fb.binary_search(x).is_ok())
                    .copied()
                    .collect();
                if shared.is_empty() {
                    continue;
                }
                let key = (ta.lemma.min(tb.lemma), ta.lemma.max(tb.lemma));
                let e = fire.entry(key).or_default();
                e.0 += 1;
                e.1.extend(shared);
            }
        }
    }
    let mut top: Vec<_> = fire.into_iter().collect();
    top.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(&b.0)));
    let d6: Vec<Vec<String>> = top
        .iter()
        .take(20)
        .map(|((a, b), (c, ds))| {
            vec![
                format!("{} {}", built.lemmas.name(*a), built.lemmas.name(*b)),
                c.to_string(),
                ds.iter()
                    .map(|d| {
                        let code = codes.name(*d);
                        format!(
                            "{code} {}",
                            inputs.labels.get(code).map_or("?", String::as_str)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("; "),
            ]
        })
        .collect();
    rep.section("D6: the field pairs firing most often in poetry's real halves", "Unordered lemma pairs (base Strong's numbers), the number of real-half pairings that fire, and the shared domains.");
    rep.table(&["lemmas", "firings", "shared domains"], &d6);

    rep.section(
        "D7: beside track 72",
        &format!(
            "Track 72 (Clear's Proximity.tsv, a near-neighbour list) published same-field words standing opposite at 0.490 per poetic verse against 0.163 for mismatched halves, and a lift of 3.00 for poetry against 1.34 for prose. B1 (SDBH domains, per occurrence, pairs of different lemmas): {} per poetic verse against a null mean {}; lift {} against {}. The measures differ (track 72 counted per verse, B1 counts token pairs), so only their direction compares.",
            f3(f1_t),
            f3(main.reps[0].iter().sum::<f64>() / nf(REPLICATES)),
            f3(lift(&f2_p)),
            f3(lift(&f2_q)),
        ),
    );
    Ok(rep.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(key: VerseKey, source: (u16, u16), no: u16, morph: &str) -> HWord {
        HWord {
            key,
            source,
            word_no: no,
            raw: String::new(),
            morph: morph.into(),
            tag: String::new(),
            main: true,
        }
    }

    #[test]
    fn the_join_numbers_prefixes_and_stems_and_skips_suffixes() {
        // Gen 1:1's first two words and Ps 3:2's `צָרָי` (a noun with a
        // pronoun suffix), as amendment 1 reads them.
        let g = (0, 1, 1);
        let p = (18, 3, 1);
        let mut v = BTreeMap::new();
        v.insert(
            g,
            vec![
                word(g, (1, 1), 1, "HR/Ncfsa"),
                word(g, (1, 1), 2, "HVqp3ms"),
            ],
        );
        v.insert(
            p,
            vec![
                word(p, (3, 2), 1, "HNpdm"),
                word(p, (3, 2), 2, "HTi"),
                word(p, (3, 2), 3, "HVqp3cp"),
                word(p, (3, 2), 4, "HNcmpc/Sp1cs"),
            ],
        );
        let pos = positions(&v);
        assert_eq!(pos[&g], vec![vec![Some(1), Some(2)], vec![Some(3)]]);
        assert_eq!(pos[&p][3], vec![Some(4), None]);
    }

    #[test]
    fn one_hebrew_verse_over_two_english_verses_numbers_straight_through() {
        let (a, b) = ((18, 51, 0), (18, 51, 1));
        let mut v = BTreeMap::new();
        v.insert(a, vec![word(a, (51, 2), 1, "HC/Vqp3ms")]);
        v.insert(b, vec![word(b, (51, 2), 2, "HNcmsa")]);
        let pos = positions(&v);
        assert_eq!(pos[&b], vec![vec![Some(3)]]);
    }

    #[test]
    fn track_25s_split_is_kept() {
        let a = Some(Accent::Atnach);
        let o = Some(Accent::OlehWeYored);
        assert_eq!(main_cut(&[None, a, None], false), Some(2));
        assert_eq!(main_cut(&[None, o, a, None], true), Some(2));
        assert_eq!(main_cut(&[a, None, a], false), None);
        assert_eq!(main_cut(&[None, None, a], false), None);
    }

    #[test]
    fn groups_are_track_36s() {
        assert_eq!(group("Ps", 3, 0), None);
        assert_eq!(group("Job", 3, 1), None);
        assert_eq!(group("Job", 3, 2), Some(Group::Poetry));
        assert_eq!(group("Gen", 49, 2), None);
        assert_eq!(group("Gen", 49, 28), Some(Group::Prose));
        assert_eq!(group("Ruth", 1, 1), None);
    }

    #[test]
    fn the_replayed_draws_are_identical() {
        let orders = [vec![0, 1], vec![2]];
        let pools = vec![vec![1, 2, 3], vec![0, 2], vec![0, 1, 3, 4]];
        let mut a = Vec::new();
        let mut b = Vec::new();
        let ra = replay(&orders, &pools, |r, i, k| a.push((r, i, k)));
        let rb = replay(&orders, &pools, |r, i, k| b.push((r, i, k)));
        assert_eq!(a, b);
        assert_eq!(a.len(), 3 * (REPLICATES + 1));
        assert_eq!(ra.clone().next_u64(), rb.clone().next_u64());
    }

    #[test]
    fn fields_meet_only_on_a_shared_code() {
        assert!(meet(&[1, 4, 9], &[2, 4]));
        assert!(!meet(&[1, 3], &[2, 4]));
        assert!(!meet(&[], &[1]));
    }
}
