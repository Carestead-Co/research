// SPDX-License-Identifier: Apache-2.0
//! The versioned research kernel. A study calls `kernel::v1` rather than
//! carrying its own copy of a statistic.
//!
//! `v1.rs` is Carestead's `research/scripture/src/kernel/v1.rs` at product
//! commit `33f04d8d5`, with only its first line (the SPDX licence identifier)
//! changed. Its lines 2 to the end hash to `V1_BODY_SHA256` in both places, so
//! a study here computes exactly what the same call computes there.

pub mod v1;

/// The sha256 of this crate's `kernel/v1.rs`. Changing that file is changing
/// what every study on `v1` computes: add a `v2` instead.
#[cfg(test)]
const V1_SHA256: &str = "4c61ff3ef31cc4dbbe9f31142d8becd75e8ab3c977caca813bd3f50a67814b9a";

/// The sha256 of `v1.rs` from its second line on, the same in the product.
#[cfg(test)]
const V1_BODY_SHA256: &str = "eb8071f23062662b5777572712830855bb8e3267a4424fe30d3e177cceb63ca1";

#[cfg(test)]
mod v1_tests;
