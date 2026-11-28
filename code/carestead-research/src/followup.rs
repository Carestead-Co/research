// SPDX-License-Identifier: Apache-2.0
//! Tracks B2 and B3, B1's follow-ups on books B1 never read
//! (`bible/share-alike/registrations/B2-parallel-fields-held-out-poetry.md`
//! and `B3-parallel-fields-agreed-join.md`). Both reuse B1's text, split,
//! grammar, join, pools and draws unchanged; what differs is in [`Spec`].
//!
//! * B2: the Song of Songs and Lamentations, poetry only; V0 at 90%; F1, F3,
//!   and F4' (the real parallel share against the placebo's).
//! * B3: the same poetry against Ruth to Esther (Hebrew verses only), an
//!   agreed join (position AND Strong's number); V0' at 75% per group with
//!   the groups within 10 points; B1's F1 to F4.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use crate::b1::{
    self, bootstrap, expand, f3, f4, field_score, fields, nf, p_value, pct, pools, ratio,
    replay_seeded, side_domains, BuildCfg, Built, Group, HWord, Interner, Mode, Tok, VerseKey,
    ALPHA, CENTILE, CLASSIC, REPLICATES, V1_NEED,
};
use crate::books;
use crate::kernel::v1::{holm, quantile, Report};
use crate::rng::Rng;
use crate::sdbh::Dictionary;

/// Which follow-up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Track {
    B2,
    B3,
}

const POETRY: [&str; 2] = ["Song", "Lam"];
const PROSE: [&str; 6] = ["Ruth", "1Chr", "2Chr", "Ezra", "Neh", "Esth"];

/// B2's group: the Song of Songs and Lamentations are poetry.
pub fn b2_group(book: &str, _chapter: u16, _verse: u16) -> Option<Group> {
    POETRY.contains(&book).then_some(Group::Poetry)
}

/// The two passages of B3's prose books that reproduce a psalm: book,
/// chapter, first and last verse. Left out of prose, not added to poetry.
pub const PSALMS_IN_PROSE: [(&str, u16, u16, u16); 2] = [("1Chr", 16, 8, 36), ("2Chr", 6, 41, 42)];

/// B3's groups: B2's poetry, and Ruth to Esther as prose, less the passages
/// that reproduce a psalm.
pub fn b3_group(book: &str, chapter: u16, verse: u16) -> Option<Group> {
    if POETRY.contains(&book) {
        return Some(Group::Poetry);
    }
    let psalm = PSALMS_IN_PROSE
        .iter()
        .any(|(b, c, from, to)| *b == book && *c == chapter && (*from..=*to).contains(&verse));
    (PROSE.contains(&book) && !psalm).then_some(Group::Prose)
}

/// What a follow-up registers.
#[derive(Debug, Clone, Copy)]
pub struct Spec {
    pub title: &'static str,
    pub seed: u64,
    pub build: BuildCfg,
    /// Each group's minimum join share.
    pub v0_min: f64,
    /// The most the groups' join shares may differ (B3 only).
    pub v0_gap: Option<f64>,
}

impl Track {
    pub const fn spec(self) -> Spec {
        match self {
            Self::B2 => Spec {
                title: "Track B2: parallel fields in held-out poetry (Song of Songs, Lamentations)",
                seed: 20_261_128,
                build: BuildCfg {
                    group: b2_group,
                    hebrew_only: false,
                    agreed: false,
                },
                v0_min: 0.90,
                v0_gap: None,
            },
            Self::B3 => Spec {
                title: "Track B3: parallel fields with an agreed join, on held-out books",
                seed: 20_261_129,
                build: BuildCfg {
                    group: b3_group,
                    hebrew_only: true,
                    agreed: true,
                },
                v0_min: 0.75,
                v0_gap: Some(0.10),
            },
        }
    }
}

/// One field assignment's run.
struct Run {
    real: Vec<u32>,
    expected: Vec<f64>,
    reps: [Vec<f64>; 2],
    placebo: [f64; 2],
    parallel: Vec<bool>,
    placebo_parallel: Vec<bool>,
    adj_parallel: Vec<Option<bool>>,
    rng: Rng,
}

struct Ctx<'a> {
    built: &'a Built,
    pools: &'a [Vec<u32>],
    orders: &'a [Vec<usize>; 2],
    next: &'a [Option<usize>],
    sims_q: &'a [f64],
    counts: &'a [Vec<u16>],
    seed: u64,
}

fn run(cx: &Ctx, f: &[Vec<u32>]) -> Run {
    let built = cx.built;
    let n = built.units.len();
    let pool_f: Vec<Vec<u32>> = (0..n)
        .map(|i| {
            cx.pools[i]
                .iter()
                .map(|&j| field_score(built, f, i, j as usize))
                .collect()
        })
        .collect();
    let real: Vec<u32> = (0..n).map(|i| field_score(built, f, i, i)).collect();
    let mut reps = [vec![0.0; REPLICATES], vec![0.0; REPLICATES]];
    let mut placebo = [0.0; 2];
    let mut placebo_k = vec![0usize; n];
    let rng = replay_seeded(cx.seed, cx.orders, cx.pools, |rep, i, k| {
        let g = usize::from(built.units[i].group == Group::Prose);
        let x = f64::from(pool_f[i][k]);
        match rep {
            None => {
                placebo[g] += x;
                placebo_k[i] = k;
            }
            Some(r) => reps[g][r] += x,
        }
    });
    for (g, order) in cx.orders.iter().enumerate() {
        placebo[g] /= nf(order.len());
        for r in &mut reps[g] {
            *r /= nf(order.len());
        }
    }
    let expected: Vec<f64> = (0..n)
        .map(|i| {
            pool_f[i]
                .iter()
                .zip(&cx.counts[i])
                .map(|(x, c)| f64::from(*x) * f64::from(*c))
                .sum::<f64>()
                / nf(REPLICATES)
        })
        .collect();
    let field_q: Vec<f64> = (0..n)
        .map(|i| {
            let xs = expand(pool_f[i].iter().map(|x| f64::from(*x)), &cx.counts[i]);
            quantile(&xs, CENTILE).unwrap_or(f64::NAN)
        })
        .collect();
    let judge =
        |i: usize, sim: f64, field: u32| sim > cx.sims_q[i] && f64::from(field) > field_q[i];
    let parallel = (0..n)
        .map(|i| judge(i, built.units[i].sim(&built.units[i]), real[i]))
        .collect();
    let placebo_parallel = (0..n)
        .map(|i| {
            let k = placebo_k[i];
            let d = cx.pools[i][k] as usize;
            judge(i, built.units[i].sim(&built.units[d]), pool_f[i][k])
        })
        .collect();
    let adj_parallel = (0..n)
        .map(|i| {
            cx.next[i].map(|j| {
                judge(
                    i,
                    built.units[i].sim(&built.units[j]),
                    field_score(built, f, i, j),
                )
            })
        })
        .collect();
    Run {
        real,
        expected,
        reps,
        placebo,
        parallel,
        placebo_parallel,
        adj_parallel,
        rng,
    }
}

/// What the report reads.
pub struct Inputs<'a> {
    pub verses: &'a BTreeMap<VerseKey, Vec<HWord>>,
    pub dict: &'a Dictionary,
    pub labels: &'a BTreeMap<String, String>,
    pub sources: Vec<(String, String)>,
}

/// B1's printed poetry figures (Psalms, Proverbs, Job), which decide nothing
/// in B1: F1 real and null mean, F2 lifts, F4 shares.
const B1_PRINTED: (f64, f64, f64, f64, f64, f64) = (0.508, 0.101, 5.023, 1.808, 0.136, 0.059);

/// A follow-up's whole report.
///
/// # Errors
///
/// A group with no read verse, or an empty donor pool.
#[allow(clippy::too_many_lines)]
pub fn report(track: Track, inputs: &Inputs) -> Result<String, String> {
    let spec = track.spec();
    let dict = inputs.dict;
    let built = b1::build_with(inputs.verses, dict, &spec.build);
    let n = built.units.len();
    let groups: Vec<Group> = match track {
        Track::B2 => vec![Group::Poetry],
        Track::B3 => vec![Group::Poetry, Group::Prose],
    };
    let orders: [Vec<usize>; 2] = [
        (0..n)
            .filter(|&i| built.units[i].group == Group::Poetry)
            .collect(),
        (0..n)
            .filter(|&i| built.units[i].group == Group::Prose)
            .collect(),
    ];
    for g in &groups {
        if orders[usize::from(*g == Group::Prose)].is_empty() {
            return Err(format!("{g:?}: no verse is read"));
        }
    }
    let (pools, widened) = pools(&built.units);
    if let Some(i) = pools.iter().position(Vec::is_empty) {
        let k = built.units[i].key;
        return Err(format!(
            "{} {}:{} has no donor",
            books::BOOKS[k.0].1,
            k.1,
            k.2
        ));
    }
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

    // Grammar, the draw counts and each verse's grammar centile.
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
    let _ = replay_seeded(spec.seed, &orders, &pools, |rep, i, k| {
        if let Some(r) = rep {
            counts[i][k] += 1;
            g_reps[usize::from(built.units[i].group == Group::Prose)][r] += pool_s[i][k];
        }
    });
    let sims_q: Vec<f64> = (0..n)
        .map(|i| {
            quantile(&expand(pool_s[i].iter().copied(), &counts[i]), CENTILE).unwrap_or(f64::NAN)
        })
        .collect();
    let cx = Ctx {
        built: &built,
        pools: &pools,
        orders: &orders,
        next: &next,
        sims_q: &sims_q,
        counts: &counts,
        seed: spec.seed,
    };
    let mut codes = Interner::default();
    let f_full = fields(&built, dict, Mode::Full, &mut codes);
    let main = run(&cx, &f_full);
    let mut rng = main.rng.clone();

    // V0.
    let tokens_of = |g: Group, book: Option<usize>| -> Vec<&Tok> {
        let ids: BTreeSet<u32> = built
            .units
            .iter()
            .filter(|u| u.group == g)
            .flat_map(|u| u.a_toks.iter().chain(&u.b_toks).copied())
            .collect();
        ids.iter()
            .map(|i| &built.toks[*i as usize])
            .filter(|t| book.is_none_or(|b| t.book == b))
            .collect()
    };
    let rate = |ts: &[&Tok]| (ts.iter().filter(|t| !t.senses.is_empty()).count(), ts.len());
    let v0: Vec<(usize, usize)> = groups.iter().map(|g| rate(&tokens_of(*g, None))).collect();
    let shares: Vec<f64> = v0.iter().map(|(j, t)| ratio(nf(*j), nf(*t))).collect();
    let gap = if shares.len() == 2 {
        (shares[0] - shares[1]).abs()
    } else {
        0.0
    };
    let v0_ok = shares.iter().all(|s| *s >= spec.v0_min) && spec.v0_gap.is_none_or(|m| gap <= m);

    // V1 and V2.
    let v1: Vec<(&str, BTreeSet<String>, BTreeSet<String>)> = CLASSIC
        .iter()
        .map(|(l, a, b)| (*l, side_domains(dict, a), side_domains(dict, b)))
        .collect();
    let v1_shared = v1
        .iter()
        .filter(|(_, a, b)| a.intersection(b).next().is_some())
        .count();
    let v1_ok = v1_shared >= V1_NEED;
    let p_of = |reps: &[f64], t: f64| p_value(reps.iter().filter(|r| **r >= t).count());
    let v2_p = p_of(&main.reps[0], main.placebo[0]);
    let v2_ok = v2_p >= ALPHA;
    let v_ok = v0_ok && v1_ok && v2_ok;

    let mean_real = |r: &Run, g: usize| {
        orders[g].iter().map(|&i| f64::from(r.real[i])).sum::<f64>() / nf(orders[g].len())
    };
    let null_mean = |r: &Run, g: usize| r.reps[g].iter().sum::<f64>() / nf(REPLICATES);
    let chap_sums = |g: Group, val: &dyn Fn(usize) -> Option<(f64, f64)>| -> Vec<(f64, f64)> {
        let cs: Vec<usize> = (0..built.chapters.len())
            .filter(|&c| built.chapters[c].0 == g)
            .collect();
        let at: HashMap<usize, usize> = cs.iter().enumerate().map(|(k, c)| (*c, k)).collect();
        let mut out = vec![(0.0, 0.0); cs.len()];
        for (i, u) in built.units.iter().enumerate() {
            if u.group == g {
                if let Some((a, b)) = val(i) {
                    let s = &mut out[at[&u.chap]];
                    s.0 += a;
                    s.1 += b;
                }
            }
        }
        out
    };
    let total = |cs: &[(f64, f64)]| {
        let (a, b) = cs.iter().fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1));
        ratio(a, b)
    };
    let b01 = |x: bool| f64::from(u8::from(x));

    // The claims, in the registered bootstrap order.
    let f1_t = mean_real(&main, 0);
    let f1_p = p_of(&main.reps[0], f1_t);
    let lift_chaps =
        |r: &Run, g: Group| chap_sums(g, &|i| Some((f64::from(r.real[i]), r.expected[i])));
    let (f2_line, f2_pv) = if track == Track::B3 {
        let (lp, lq) = (
            lift_chaps(&main, Group::Poetry),
            lift_chaps(&main, Group::Prose),
        );
        let wrong = bootstrap(&[&lp, &lq], &mut rng, |s| {
            let (a, b) = (ratio(s[0].0, s[0].1), ratio(s[1].0, s[1].1));
            a.is_nan() || b.is_nan() || a <= b
        });
        (
            format!(
                "Field lift: poetry {}, prose {}",
                f3(total(&lp)),
                f3(total(&lq))
            ),
            Some(p_value(wrong)),
        )
    } else {
        (String::new(), None)
    };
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
    let f3_real: f64 = orders[0]
        .iter()
        .filter(|&&i| next[i].is_some())
        .map(|&i| f64::from(main.real[i]))
        .sum();
    let f3_pv = p_value(bootstrap(&[&f3_chaps], &mut rng, |s| s[0].0 <= 0.0));
    type Sides = (Vec<(f64, f64)>, Vec<(f64, f64)>);
    let f4_sides = |r: &Run| -> Sides {
        let p = chap_sums(Group::Poetry, &|i| Some((b01(r.parallel[i]), 1.0)));
        let q = match track {
            Track::B2 => chap_sums(Group::Poetry, &|i| Some((b01(r.placebo_parallel[i]), 1.0))),
            Track::B3 => chap_sums(Group::Prose, &|i| r.adj_parallel[i].map(|x| (b01(x), 1.0))),
        };
        (p, q)
    };
    let (f4_p, f4_q) = f4_sides(&main);
    let f4_diff = total(&f4_p) - total(&f4_q);
    let f4_wrong = match track {
        // F4' pairs each verse's real and placebo verdicts, so its
        // chapters resample both together.
        Track::B2 => {
            let paired: Vec<(f64, f64)> = f4_p
                .iter()
                .zip(&f4_q)
                .map(|(a, b)| (a.0 - b.0, a.1))
                .collect();
            bootstrap(&[&paired], &mut rng, |s| {
                let d = ratio(s[0].0, s[0].1);
                d.is_nan() || d <= 0.0
            })
        }
        Track::B3 => bootstrap(&[&f4_p, &f4_q], &mut rng, |s| {
            let d = ratio(s[0].0, s[0].1) - ratio(s[1].0, s[1].1);
            d.is_nan() || d <= 0.0
        }),
    };
    let f4_pv = p_value(f4_wrong);
    let mut ps = vec![f1_p];
    ps.extend(f2_pv);
    ps.push(f3_pv);
    ps.push(f4_pv);
    let adj = holm(&ps).ok_or("Holm refused the p-values")?;
    let adj_of = |k: usize| adj[k];
    let (k2, k3, k4) = match track {
        Track::B2 => (usize::MAX, 1, 2),
        Track::B3 => (1, 2, 3),
    };
    let verdict = |k: usize| {
        if !v_ok {
            "not read (V failed)"
        } else if adj_of(k) < ALPHA {
            "PASS"
        } else {
            "not shown"
        }
    };

    // The report.
    let mut rep = Report::new(spec.title, &inputs.sources);
    let mut s = String::new();
    let v0_text: Vec<String> = groups
        .iter()
        .zip(&v0)
        .map(|(g, (j, t))| format!("{g:?} {j} of {t} content tokens ({})", pct(*j, *t)))
        .collect();
    let _ = writeln!(
        s,
        "* **V (validation):** {}. V0{}: {}; each must be at least {:.0}%{}. V1: {v1_shared} of 30 classic pairs share a field (needs {V1_NEED}). V2: placebo p {} (poetry; must be at least {ALPHA}).",
        if v_ok { "PASS" } else { "FAIL" },
        if spec.build.agreed { "' (agreed join)" } else { "" },
        v0_text.join(", "),
        spec.v0_min * 100.0,
        spec.v0_gap.map_or(String::new(), |m| format!(", and the groups within {:.0} points (they differ by {:.1})", m * 100.0, gap * 100.0)),
        f4(v2_p),
    );
    let _ = writeln!(
        s,
        "* **F1 (fields stand opposite):** {}. Poetry's mean real f(v, v) {} against a null mean {}; p {}, Holm {}.",
        verdict(0), f3(f1_t), f3(null_mean(&main, 0)), f4(f1_p), f4(adj_of(0)),
    );
    if let Some(p) = f2_pv {
        let _ = writeln!(
            s,
            "* **F2 (more than prose):** {}. {f2_line}; bootstrap p {}, Holm {}.",
            verdict(k2),
            f4(p),
            f4(adj_of(k2))
        );
    }
    let _ = writeln!(
        s,
        "* **F3 (more than the next line):** {}. Over {f3_pairs} poetic verses with a next verse: summed f(v, v) {f3_real} against summed f(v, v+1) {} (difference {f3_diff}); bootstrap p {}, Holm {}.",
        verdict(k3), f3_real - f3_diff, f4(f3_pv), f4(adj_of(k3)),
    );
    let against = match track {
        Track::B2 => "the placebo halves",
        Track::B3 => "prose adjacent lines",
    };
    let _ = writeln!(
        s,
        "* **F4{} (grammar and fields together):** {}. Parallel share: poetry {} of {} ({}), {against} {} of {} ({}); difference {}; bootstrap p {}, Holm {}.",
        if track == Track::B2 { "'" } else { "" },
        verdict(k4),
        f4_p.iter().map(|x| x.0).sum::<f64>(), f4_p.iter().map(|x| x.1).sum::<f64>(), f3(total(&f4_p)),
        f4_q.iter().map(|x| x.0).sum::<f64>(), f4_q.iter().map(|x| x.1).sum::<f64>(), f3(total(&f4_q)),
        f3(f4_diff), f4(f4_pv), f4(adj_of(k4)),
    );
    if track == Track::B3 {
        let w = if !v_ok {
            "not read: V failed"
        } else if f4_diff <= 0.0 {
            "HOLDS: poetry's parallel share is at or below prose's adjacent-line share"
        } else if adj_of(k4) < ALPHA {
            "does not hold: F4 shows poetry's parallel share above prose's adjacent lines"
        } else {
            "not shown, wrong-if not shown either: F4's difference is above 0 but misses the bar"
        };
        let _ = writeln!(s, "* **The lens's \"wrong if\":** {w}.");
    }
    rep.section("Summary", &s);

    rep.section(
        "Data",
        &format!(
            "Seed {}; {REPLICATES} replicates. Morphemes read {}; unknown codes {}; words whose Strong's and morphology split differently {}. Grammar features {}. Pools widened beyond equal B length: {widened}. Verses left out for an Aramaic morpheme: {}. Verses left out for colliding TAHOT ids: {}.",
            spec.seed, built.morphemes, built.unknown_codes, built.mismatched_words, built.features.names.len(), built.aramaic, built.collided.len(),
        ),
    );
    let gm = |g: usize| {
        let real = orders[g]
            .iter()
            .map(|&i| built.units[i].sim(&built.units[i]))
            .sum::<f64>()
            / nf(orders[g].len());
        (
            real,
            g_reps[g].iter().sum::<f64>() / nf(REPLICATES) / nf(orders[g].len()),
        )
    };
    let rows: Vec<Vec<String>> = groups
        .iter()
        .map(|g| {
            let v = built.verses.get(g).copied().unwrap_or_default();
            let (r, m) = gm(usize::from(*g == Group::Prose));
            vec![
                format!("{g:?}"),
                v.0.to_string(),
                v.1.to_string(),
                v.2.to_string(),
                f4(r),
                f4(m),
            ]
        })
        .collect();
    rep.table(
        &[
            "group",
            "verses",
            "split cleanly",
            "read",
            "grammar real",
            "grammar null mean",
        ],
        &rows,
    );

    // D1: the join by book.
    let mut d1 = Vec::new();
    let bset: BTreeSet<(Group, usize)> = built.units.iter().map(|u| (u.group, u.key.0)).collect();
    for (g, b) in &bset {
        let ts = tokens_of(*g, Some(*b));
        let pos = ts.iter().filter(|t| !t.pos_senses.is_empty()).count();
        let (j, t) = rate(&ts);
        let agree = ts
            .iter()
            .filter(|t| !t.pos_senses.is_empty() && t.agrees)
            .count();
        d1.push(vec![
            format!("{g:?}"),
            books::BOOKS[*b].1.into(),
            t.to_string(),
            pct(pos, t),
            pct(agree, pos),
            pct(j, t),
        ]);
    }
    rep.section("D1: the join, by book", "Position join (B1's rule); of those, the share whose entry lists the token's Strong's number; and the join this track reads.");
    rep.table(
        &[
            "group",
            "book",
            "content tokens",
            "position join",
            "Strong's agree",
            "this track's join",
        ],
        &d1,
    );
    let v1t: Vec<Vec<String>> = v1
        .iter()
        .map(|(l, a, b)| {
            let both: Vec<String> = a
                .intersection(b)
                .map(|c| format!("{c} {}", inputs.labels.get(c).map_or("?", String::as_str)))
                .collect();
            vec![
                (*l).to_owned(),
                if both.is_empty() {
                    "no".into()
                } else {
                    both.join("; ")
                },
            ]
        })
        .collect();
    rep.section("V1: the classic pairs", "");
    rep.table(&["pair", "shared domains"], &v1t);

    // D2: switches.
    let mut modes = vec![
        Mode::Cut(3),
        Mode::Cut(6),
        Mode::Cut(9),
        Mode::Cut(12),
        Mode::Lemma,
    ];
    if track == Track::B3 {
        modes.push(Mode::PositionJoin);
    }
    let mut d2 = Vec::new();
    for mode in modes {
        let f = fields(&built, dict, mode, &mut codes);
        let r = run(&cx, &f);
        let t = mean_real(&r, 0);
        let (pp, qq) = f4_sides(&r);
        let mut row = vec![
            mode.name(),
            f3(t),
            f3(null_mean(&r, 0)),
            f4(p_of(&r.reps[0], t)),
        ];
        if track == Track::B3 {
            row.push(f3(total(&lift_chaps(&r, Group::Poetry))));
            row.push(f3(total(&lift_chaps(&r, Group::Prose))));
        }
        row.push(f3(total(&pp)));
        row.push(f3(total(&qq)));
        d2.push(row);
    }
    rep.section(
        "D2: switches (decide nothing)",
        "Each switch replays the registered draws under other field assignments.",
    );
    let mut head = vec!["fields", "F1 poetry real", "F1 null mean", "F1 p"];
    if track == Track::B3 {
        head.extend(["F2 lift poetry", "F2 lift prose"]);
    }
    head.extend(["F4 share poetry", against]);
    rep.table(&head, &d2);

    // D3: per poetic book.
    let mut d3 = Vec::new();
    for book in POETRY {
        let b = books::canon_index(book).unwrap_or(usize::MAX);
        let ids: Vec<usize> = orders[0]
            .iter()
            .copied()
            .filter(|&i| built.units[i].key.0 == b)
            .collect();
        let real: f64 = ids.iter().map(|&i| f64::from(main.real[i])).sum();
        let exp: f64 = ids.iter().map(|&i| main.expected[i]).sum();
        let par = ids.iter().filter(|&&i| main.parallel[i]).count();
        d3.push(vec![
            book.into(),
            ids.len().to_string(),
            f3(real / nf(ids.len())),
            f3(exp / nf(ids.len())),
            f3(ratio(real, exp)),
            f3(ratio(nf(par), nf(ids.len()))),
        ]);
    }
    rep.section("D3: per poetic book", "");
    rep.table(
        &[
            "book",
            "verses",
            "mean real f",
            "mean expected",
            "lift",
            "parallel share",
        ],
        &d3,
    );

    let (r1, m1, lp1, lq1, sp1, sq1) = B1_PRINTED;
    rep.section(
        "D4: beside B1's printed figures",
        &format!(
            "B1 printed, deciding nothing (its V failed), for Psalms, Proverbs and Job: real f {r1} against a null mean {m1}; lift {lp1} against prose's {lq1}; parallel share {sp1} against prose adjacent lines {sq1}. This track: real f {} against {}; parallel share {} against {against} {}.",
            f3(f1_t), f3(null_mean(&main, 0)), f3(total(&f4_p)), f3(total(&f4_q)),
        ),
    );
    Ok(rep.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_groups_are_the_registered_held_out_books() {
        assert_eq!(b2_group("Song", 1, 1), Some(Group::Poetry));
        assert_eq!(b2_group("Lam", 5, 22), Some(Group::Poetry));
        assert_eq!(b2_group("Ps", 1, 1), None);
        assert_eq!(b2_group("Ruth", 1, 1), None);
        assert_eq!(b3_group("Ruth", 1, 1), Some(Group::Prose));
        assert_eq!(b3_group("Esth", 1, 1), Some(Group::Prose));
        assert_eq!(b3_group("Gen", 1, 1), None);
        assert_eq!(b3_group("1Chr", 16, 7), Some(Group::Prose));
        assert_eq!(b3_group("1Chr", 16, 8), None);
        assert_eq!(b3_group("1Chr", 16, 36), None);
        assert_eq!(b3_group("1Chr", 16, 37), Some(Group::Prose));
        assert_eq!(b3_group("2Chr", 6, 41), None);
        assert_eq!(b3_group("Job", 3, 2), None);
    }

    #[test]
    fn the_specs_carry_the_registered_seeds_and_bars() {
        let (b2, b3) = (Track::B2.spec(), Track::B3.spec());
        assert_eq!((b2.seed, b3.seed), (20_261_128, 20_261_129));
        assert!(!b2.build.agreed && b3.build.agreed && b3.build.hebrew_only);
        assert!((b2.v0_min - 0.90).abs() < 1e-12 && (b3.v0_min - 0.75).abs() < 1e-12);
        assert_eq!(b3.v0_gap, Some(0.10));
    }

    #[test]
    fn an_agreed_join_keeps_only_agreeing_senses() {
        let json = r#"[
          {"Lemma":"a","StrongCodes":["H0001"],"BaseForms":[{"LEXMeanings":[
            {"LEXDomains":[{"DomainCode":"001","DomainSourceCode":""}],"LEXReferences":["02200100100002"]}]}]},
          {"Lemma":"b","StrongCodes":["H0002"],"BaseForms":[{"LEXMeanings":[
            {"LEXDomains":[{"DomainCode":"002","DomainSourceCode":""}],"LEXReferences":["02200100100002","02200100100004"]}]}]}]"#;
        let dict = crate::sdbh::parse(json.as_bytes()).unwrap();
        let key = (21, 1, 1);
        let w = |no: u16, tag: &str| HWord {
            key,
            source: (1, 1),
            word_no: no,
            raw: "\u{05d0}\u{0591}".into(),
            morph: "HNcmsa".into(),
            tag: tag.into(),
            main: true,
        };
        let b3 = BuildCfg {
            group: b2_group,
            hebrew_only: true,
            agreed: true,
        };
        let mut v2 = BTreeMap::new();
        let mut first = w(1, "H0001");
        first.raw = "\u{05d0}\u{0591}".into();
        let mut second = w(2, "H0001");
        second.raw = "\u{05d1}".into();
        v2.insert(key, vec![first, second]);
        let built = b1::build_with(&v2, &dict, &b3);
        assert_eq!(built.toks.len(), 2);
        // Word 1 (position 1): both entries name it; only H0001's agrees.
        assert_eq!(built.toks[0].pos_senses.len(), 2);
        assert_eq!(built.toks[0].senses, vec![0]);
        // Word 2 (position 2): only H0002's entry names it, so no agreed sense.
        assert_eq!(built.toks[1].pos_senses, vec![1]);
        assert!(built.toks[1].senses.is_empty());
    }
}
