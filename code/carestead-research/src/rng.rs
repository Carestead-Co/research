// SPDX-License-Identifier: Apache-2.0
//! The research generator: SplitMix64 (Steele, Lea and Flood, 2014).
//!
//! This is the product's `flock_core::scripture_connections::eval::Rng` at
//! commit `33f04d8d5`, copied exactly, so a study here draws the same stream,
//! the same `below` indices and the same shuffles from a seed as a registered
//! track does there. `below` takes exactly one output per call (Lemire's
//! multiply-shift, no rejection), which is what makes `advance` exact. Never
//! change it: a different draw changes every permutation p-value built on it.

/// The product's evaluation seed, used here only by the tests.
#[cfg(test)]
const SEED: u64 = 0x5c21_9e7a_c0de_2026;

/// SplitMix64: small, seedable, no dependency. Statistical quality is ample
/// for resampling indices.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    /// A generator at `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in `0..n` (Lemire's multiply-shift; `n` > 0).
    pub fn below(&mut self, n: usize) -> usize {
        let n64 = u64::try_from(n).unwrap_or(u64::MAX);
        let wide = u128::from(self.next_u64()) * u128::from(n64);
        usize::try_from(wide >> 64).unwrap_or(0)
    }

    /// Skips `draws` outputs in O(1): the same state as `draws` calls of
    /// [`Self::next_u64`] (or of [`Self::below`], which takes exactly one
    /// output per call), because each output adds the same increment to the
    /// state. A parallel caller uses it to start a worker where a serial run
    /// of a known number of draws would have left the stream.
    pub fn advance(&mut self, draws: u64) {
        self.0 = self
            .0
            .wrapping_add(draws.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    }

    /// Fisher-Yates, in place.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exact stream is a contract, not a detail: the research tracks
    /// (`flock-scripture-research`, ADR 0170) draw from this generator, so
    /// changing it silently changes every published permutation p-value.
    ///
    /// Expected values come from Vigna's reference `splitmix64.c`, compiled
    /// apart from this code. Seed 1234567 is also the vector Rosetta Code
    /// publishes for its SplitMix64 task.
    #[test]
    fn next_u64_is_the_published_splitmix64_stream() {
        let vectors: [(u64, [u64; 5]); 2] = [
            (
                0,
                [
                    0xe220_a839_7b1d_cdaf,
                    0x6e78_9e6a_a1b9_65f4,
                    0x06c4_5d18_8009_454f,
                    0xf88b_b8a8_724c_81ec,
                    0x1b39_896a_51a8_749b,
                ],
            ),
            (
                1_234_567,
                [
                    6_457_827_717_110_365_317,
                    3_203_168_211_198_807_973,
                    9_817_491_932_198_370_423,
                    4_593_380_528_125_082_431,
                    16_408_922_859_458_223_821,
                ],
            ),
        ];
        for (seed, expected) in vectors {
            let mut rng = Rng::new(seed);
            let got: [u64; 5] = std::array::from_fn(|_| rng.next_u64());
            assert_eq!(got, expected, "seed {seed}");
        }
    }

    /// `below` is what the tracks actually call. Expected values are the same
    /// reference generator with Lemire's `(next * n) >> 64` applied in C.
    #[test]
    fn below_is_the_multiply_shift_of_the_published_stream() {
        let vectors: [(u64, usize, [usize; 5]); 8] = [
            (0, 2, [1, 0, 0, 1, 0]),
            (0, 7, [6, 3, 0, 6, 0]),
            (0, 1_000, [883, 431, 26, 970, 106]),
            (0, 1_000_003, [883_313, 431_529, 26_433, 970_884, 106_347]),
            (1_234_567, 2, [0, 0, 1, 0, 1]),
            (1_234_567, 7, [2, 1, 3, 1, 6]),
            (1_234_567, 1_000, [350, 173, 532, 249, 889]),
            (
                1_234_567,
                1_000_003,
                [350_080, 173_644, 532_208, 249_008, 889_532],
            ),
        ];
        for (seed, n, expected) in vectors {
            let mut rng = Rng::new(seed);
            let got: [usize; 5] = std::array::from_fn(|_| rng.below(n));
            assert_eq!(got, expected, "seed {seed}, n {n}");
        }
    }

    /// `advance(k)` lands where `k` draws land. The published vectors above
    /// pin the third and fifth outputs, and every count up to 300 and a few
    /// large ones are checked against the draws themselves, through `below`
    /// as well as `next_u64`.
    #[test]
    fn advance_is_the_state_after_that_many_draws() {
        let mut a = Rng::new(0);
        a.advance(2);
        assert_eq!(a.next_u64(), 0x06c4_5d18_8009_454f);
        let mut b = Rng::new(1_234_567);
        b.advance(4);
        assert_eq!(b.next_u64(), 16_408_922_859_458_223_821);
        for seed in [0, 1, 1_234_567, SEED, u64::MAX] {
            let mut serial = Rng::new(seed);
            for k in 0..=300_u64 {
                let mut jumped = Rng::new(seed);
                jumped.advance(k);
                let mut probe = serial.clone();
                assert_eq!(jumped.next_u64(), probe.next_u64(), "seed {seed}, k {k}");
                let _ = serial.below(2);
            }
            for k in [1_000_u64, 65_536, 660_000, 1_200_000] {
                let mut walked = Rng::new(seed);
                for _ in 0..k {
                    let _ = walked.below(10_000);
                }
                let mut jumped = Rng::new(seed);
                jumped.advance(k);
                assert_eq!(jumped.next_u64(), walked.next_u64(), "seed {seed}, k {k}");
            }
            let mut split = Rng::new(seed);
            split.advance(u64::MAX);
            split.advance(2);
            let mut whole = Rng::new(seed);
            whole.advance(1);
            assert_eq!(split.next_u64(), whole.next_u64(), "wrapping, seed {seed}");
        }
    }

    #[test]
    fn a_shuffle_is_a_permutation_and_the_same_seed_gives_the_same_one() {
        let mut a: Vec<u32> = (0..50).collect();
        let mut b = a.clone();
        Rng::new(42).shuffle(&mut a);
        Rng::new(42).shuffle(&mut b);
        assert_eq!(a, b);
        let mut sorted = a.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..50).collect::<Vec<_>>());
        assert_ne!(a, sorted);
    }
}
