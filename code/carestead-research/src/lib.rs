// SPDX-License-Identifier: Apache-2.0
//! The research code Carestead's share-alike (Tier B) studies run on.
//!
//! Carestead's own research tracks run inside its commercial product
//! repository, whose binaries refuse every licence but public domain and
//! CC BY 4.0 by design. A study over a ShareAlike source runs here instead, on
//! this crate, so nothing it reads or writes ever passes through the product.
//!
//! * [`kernel::v1`]: the statistics, the parallel map and the report. Frozen:
//!   a change is a `v2` beside it.
//! * [`tahot`]: STEPBible's TAHOT Hebrew, one token per morpheme, no English.
//! * [`rng`]: the product's seeded SplitMix64 generator, copied exactly, so a
//!   study's nulls draw what a registered track's would.
//! * [`pin`]: refuse an input whose sha256 is not the pinned one.
//! * [`sdbh`]: the UBS Dictionary of Biblical Hebrew's JSON (track B1).
//! * [`b1`]: track B1, parallel lines with SDBH's meaning fields.
//! * [`followup`]: tracks B2 and B3, B1's follow-ups on held-out books.
//! * [`oracc`]: ORACC's lemmatised JSON, read as lines (track B4).
//! * [`b4`]: track B4, the years the Assyrian sources give (and B5).
//! * [`b6`]: track B6, an audit of B5's non-adjacent manuscript pairs.

pub mod b1;
pub mod b4;
pub mod b6;
pub mod books;
pub mod followup;
pub mod kernel;
pub mod oracc;
pub mod pin;
pub mod rng;
pub mod sdbh;
pub mod tahot;
