// SPDX-License-Identifier: Apache-2.0
//! Tests of `kernel::v1`, in their own file so that adding one does not move the
//! pinned bytes of `v1.rs`. Carried from the product's `kernel/v1_tests.rs`,
//! less its check over the product's track directory, which does not exist here.

use proptest::prelude::*;

use super::v1::{holm, kappa, mean, median, par_map, quantile, wilson, Report};
use super::{V1_BODY_SHA256, V1_SHA256};

fn sha(s: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(s.as_bytes()))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn the_v1_file_has_the_pinned_bytes() {
    let text = include_str!("v1.rs");
    assert_eq!(
        sha(text),
        V1_SHA256,
        "kernel/v1.rs changed. It is immutable: add a v2 instead"
    );
    let body = text.split_once('\n').map_or("", |(_, rest)| rest);
    assert_eq!(
        sha(body),
        V1_BODY_SHA256,
        "kernel/v1.rs no longer matches the product's v1"
    );
}

#[test]
fn the_statistics_match_worked_examples() {
    assert!(close(mean(&[1.0, 2.0, 6.0]).unwrap(), 3.0));
    assert!(close(median(&[4.0, 1.0, 3.0, 2.0]).unwrap(), 2.5));
    assert!(close(quantile(&[1.0, 2.0, 3.0, 4.0], 0.25).unwrap(), 1.75));
    let (low, high) = wilson(5, 10, 1.96).unwrap();
    assert!(
        (low - 0.236_6).abs() < 1e-4 && (high - 0.763_4).abs() < 1e-4,
        "{low} {high}"
    );
    assert!(close(kappa(&[1, 1, 0, 0], &[1, 0, 0, 0]).unwrap(), 0.5));
    let adjusted = holm(&[0.01, 0.04, 0.03, 0.005]).unwrap();
    for (got, want) in adjusted.iter().zip([0.03, 0.06, 0.06, 0.02]) {
        assert!(close(*got, want), "{adjusted:?}");
    }
}

#[test]
fn input_with_no_answer_is_none_rather_than_nan() {
    assert_eq!(mean(&[]), None);
    assert_eq!(mean(&[f64::NAN]), None);
    assert_eq!(quantile(&[], 0.5), None);
    assert_eq!(quantile(&[1.0], 1.5), None);
    assert_eq!(quantile(&[f64::INFINITY], 0.5), None);
    assert_eq!(wilson(0, 0, 1.96), None);
    assert_eq!(wilson(2, 1, 1.96), None);
    assert_eq!(wilson(1, 2, -1.0), None);
    assert_eq!(kappa::<i32>(&[], &[]), None);
    assert_eq!(kappa(&[1], &[1, 2]), None);
    assert_eq!(kappa(&[1, 1], &[1, 1]), None);
    assert_eq!(holm(&[f64::NAN]), None);
    assert_eq!(holm(&[1.5]), None);
    assert_eq!(holm(&[]), Some(vec![]));
}

#[test]
fn a_panicking_worker_stops_the_map_with_its_own_message() {
    let panic = std::panic::catch_unwind(|| {
        par_map(64, |i| {
            assert!(i != 7, "worker seven failed");
            i
        })
    })
    .expect_err("the map raises the panic");
    let message = *panic
        .downcast_ref::<&str>()
        .expect("a literal panic message");
    assert!(message.contains("worker seven failed"), "{message:?}");
}

#[test]
fn the_report_renders_and_a_pipe_cannot_move_a_column() {
    let mut report = Report::new("T", &[("web".into(), "674fb7eeffa9d64b".into())]);
    report.section("S", "text");
    report.table(&["a|b", "c"], &[vec!["1|2".into(), "x\ny".into()]]);
    let text = report.finish();
    assert!(text.starts_with("# T\n"));
    assert!(text.contains("* `web` sha256 `674fb7eeffa9`"));
    assert!(text.contains("## S\n\ntext\n"));
    assert!(
        text.contains("| a\\|b | c |\n|---|---|\n| 1\\|2 | x y |\n"),
        "{text}"
    );
}

proptest! {
    #[test]
    fn a_quantile_lies_inside_the_sample_and_rises_with_q(
        xs in prop::collection::vec(-1e6..1e6_f64, 1..40), p in 0.0..=1.0_f64, q in 0.0..=1.0_f64,
    ) {
        let (low, high) = if p <= q { (p, q) } else { (q, p) };
        let a = quantile(&xs, low).unwrap();
        let b = quantile(&xs, high).unwrap();
        let min = xs.iter().copied().fold(f64::INFINITY, f64::min);
        let max = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        prop_assert!(a <= b + 1e-6);
        prop_assert!(a >= min - 1e-6 && b <= max + 1e-6);
    }

    #[test]
    fn a_wilson_interval_holds_its_share_and_stays_a_probability(
        n in 1u64..100_000, part in 0.0..=1.0_f64, z in 0.1..5.0_f64,
    ) {
        let successes = (0..=n).find(|k| *k as f64 >= part * n as f64).unwrap_or(n);
        let (low, high) = wilson(successes, n, z).unwrap();
        let share = successes as f64 / n as f64;
        prop_assert!((0.0..=1.0).contains(&low) && (0.0..=1.0).contains(&high));
        prop_assert!(low <= share + 1e-12 && share <= high + 1e-12);
    }

    #[test]
    fn holm_never_lowers_a_p_value_and_keeps_their_order(
        p in prop::collection::vec(0.0..=1.0_f64, 0..30),
    ) {
        let adjusted = holm(&p).unwrap();
        prop_assert_eq!(adjusted.len(), p.len());
        for (i, a) in adjusted.iter().enumerate() {
            prop_assert!(*a >= p[i] && *a <= 1.0);
            for (j, b) in adjusted.iter().enumerate() {
                if p[i] < p[j] {
                    prop_assert!(a <= b);
                }
            }
        }
    }

    #[test]
    fn kappa_does_not_depend_on_which_reader_is_first(
        pairs in prop::collection::vec((0u8..4, 0u8..4), 1..60),
    ) {
        let (a, b): (Vec<u8>, Vec<u8>) = pairs.into_iter().unzip();
        prop_assert_eq!(kappa(&a, &b).map(f64::to_bits), kappa(&b, &a).map(f64::to_bits));
    }

    #[test]
    fn par_map_returns_what_a_loop_returns_in_order(n in 0usize..500) {
        prop_assert_eq!(par_map(n, |i| i * 3), (0..n).map(|i| i * 3).collect::<Vec<_>>());
    }
}
