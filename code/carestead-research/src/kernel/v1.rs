// SPDX-License-Identifier: Apache-2.0
//! Version 1 of the research kernel (ADR 0182): the statistics, the parallel map
//! and the report a new track calls instead of copying them.
//!
//! This file is immutable. A registered track's published numbers depend on the
//! exact behaviour of what it calls, so a correction here would move them. A
//! change is a new `v2` beside this one, and tracks already on `v1` stay on it.
//! `kernel/mod.rs` pins this file's sha256 and a test fails if the bytes move.
//!
//! Every statistic returns `None` for input it has no answer for, so a track
//! must decide what an empty sample means instead of printing `NaN`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The arithmetic mean, or `None` when `xs` is empty or holds a non-finite value.
#[must_use]
pub fn mean(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() || xs.iter().any(|x| !x.is_finite()) {
        return None;
    }
    Some(xs.iter().sum::<f64>() / xs.len() as f64)
}

/// The `q` quantile by linear interpolation between order statistics (R's type 7).
/// `xs` need not be sorted. `None` when `xs` is empty or holds a non-finite value,
/// or `q` is outside `0..=1`.
#[must_use]
pub fn quantile(xs: &[f64], q: f64) -> Option<f64> {
    if xs.is_empty() || xs.iter().any(|x| !x.is_finite()) || !(0.0..=1.0).contains(&q) {
        return None;
    }
    let mut sorted = xs.to_vec();
    sorted.sort_by(f64::total_cmp);
    let last = sorted.len() - 1;
    let h = last as f64 * q;
    let lo = floor_index(h, last);
    let hi = (lo + 1).min(last);
    let fraction = h - lo as f64;
    Some(sorted[lo].mul_add(1.0 - fraction, sorted[hi] * fraction))
}

/// The median: [`quantile`] at one half.
#[must_use]
pub fn median(xs: &[f64]) -> Option<f64> {
    quantile(xs, 0.5)
}

/// The largest index in `0..=last` not above `x`, by bisection rather than a cast.
fn floor_index(x: f64, last: usize) -> usize {
    let (mut lo, mut hi) = (0, last);
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        if mid as f64 <= x {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

/// The Wilson score interval `(low, high)` for `successes` of `n` at critical value
/// `z`. `None` when `n` is 0, `successes` exceeds `n`, or `z` is not positive and finite.
#[must_use]
pub fn wilson(successes: u64, n: u64, z: f64) -> Option<(f64, f64)> {
    if n == 0 || successes > n || !z.is_finite() || z <= 0.0 {
        return None;
    }
    let total = n as f64;
    let share = successes as f64 / total;
    let z2 = z * z;
    let denominator = 1.0 + z2 / total;
    let centre = (share + z2 / (2.0 * total)) / denominator;
    let half =
        z * (share * (1.0 - share) / total + z2 / (4.0 * total * total)).sqrt() / denominator;
    Some(((centre - half).max(0.0), (centre + half).min(1.0)))
}

/// Cohen's kappa between two readers' labels of the same items. `None` when the
/// slices differ in length or are empty, or when chance agreement is certain
/// (every label the same on both sides), where kappa is undefined.
#[must_use]
pub fn kappa<T: Ord>(a: &[T], b: &[T]) -> Option<f64> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    let total = a.len() as f64;
    let agreed = a.iter().zip(b).filter(|(x, y)| x == y).count() as f64 / total;
    let mut counts: BTreeMap<&T, (u64, u64)> = BTreeMap::new();
    for label in a {
        counts.entry(label).or_default().0 += 1;
    }
    for label in b {
        counts.entry(label).or_default().1 += 1;
    }
    let chance = counts
        .values()
        .map(|&(x, y)| (x as f64 / total) * (y as f64 / total))
        .sum::<f64>();
    if (1.0 - chance).abs() < f64::EPSILON {
        return None;
    }
    Some((agreed - chance) / (1.0 - chance))
}

/// Holm's step-down adjusted p-values, in input order. Equal p-values keep their
/// input order, and an adjusted p is capped at 1 and never below the one before
/// it. `None` when any input is outside `0..=1` or is NaN.
#[must_use]
pub fn holm(p: &[f64]) -> Option<Vec<f64>> {
    if p.iter().any(|x| !(0.0..=1.0).contains(x)) {
        return None;
    }
    let m = p.len();
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by(|&a, &b| p[a].total_cmp(&p[b]).then(a.cmp(&b)));
    let mut out = vec![0.0; m];
    let mut running = 0.0_f64;
    for (rank, &i) in order.iter().enumerate() {
        running = running.max(((m - rank) as f64 * p[i]).min(1.0));
        out[i] = running;
    }
    Some(out)
}

/// `f(0..n)` on every core, results in index order, so the output does not depend
/// on the thread count or on scheduling.
///
/// # Panics
///
/// Raises the panic of a worker on the calling thread, with its original payload.
pub fn par_map<T: Send, F: Fn(usize) -> T + Sync>(n: usize, f: F) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .min(n.max(1));
    let mut done: Vec<(usize, T)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= n {
                            break out;
                        }
                        out.push((i, f(i)));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });
    done.sort_unstable_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, value)| value).collect()
}

/// A track's Markdown report: a title, the inputs it read, then sections.
#[derive(Debug, Default)]
pub struct Report {
    buf: String,
}

impl Report {
    /// Start a report naming its inputs as `(id, sha256)`.
    #[must_use]
    pub fn new(title: &str, inputs: &[(String, String)]) -> Self {
        let mut report = Self::default();
        let _ = writeln!(report.buf, "# {title}\n");
        report.buf.push_str(if inputs.is_empty() {
            "Generated by `flock-scripture-research`. It reads no dataset.\n\n"
        } else {
            "Generated by `flock-scripture-research`. Inputs:\n\n"
        });
        for (id, sha) in inputs {
            let _ = writeln!(
                report.buf,
                "* `{id}` sha256 `{}`",
                sha.get(..12).unwrap_or(sha)
            );
        }
        report.buf.push('\n');
        report
    }

    /// A `##` heading and a paragraph (empty for none).
    pub fn section(&mut self, heading: &str, text: &str) {
        let _ = writeln!(self.buf, "## {heading}\n");
        if !text.is_empty() {
            let _ = writeln!(self.buf, "{text}\n");
        }
    }

    /// A Markdown table. Cells are escaped, so a `|` or a line break in one
    /// cannot move the columns after it.
    pub fn table(&mut self, header: &[&str], rows: &[Vec<String>]) {
        let row = |cells: Vec<String>| format!("| {} |\n", cells.join(" | "));
        self.buf
            .push_str(&row(header.iter().map(|cell| escape(cell)).collect()));
        let _ = writeln!(self.buf, "|{}|", vec!["---"; header.len()].join("|"));
        for cells in rows {
            self.buf
                .push_str(&row(cells.iter().map(|cell| escape(cell)).collect()));
        }
        self.buf.push('\n');
    }

    /// The finished Markdown.
    #[must_use]
    pub fn finish(self) -> String {
        self.buf
    }
}

/// A table cell with its pipes escaped and its line breaks made spaces.
fn escape(cell: &str) -> String {
    cell.replace('|', "\\|").replace(['\r', '\n'], " ")
}
