// SPDX-License-Identifier: Apache-2.0
//! Run track B1 and print its report.
//!
//! `b1 <tahot-dir> <sdbh-dir>`: `tahot-dir` holds the three TAHOT files
//! named by their sha256 (Carestead's pinned cache layout), `sdbh-dir` the
//! three SDBH JSON files by their published names. Every file is read
//! through `pin::read_verified` against the sha256 below.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use carestead_research::{b1, pin, sdbh};

/// STEPBible-Data commit `aca7d691414e00b0d669157d98bfd68195e64e1e`, CC BY 4.0.
const TAHOT: [(&str, &str); 3] = [
    (
        "tahot-gen-deu",
        "e9b8546ee48fe0bfc57c3b70f5f40e98d96580e803526d19026224e31753368b",
    ),
    (
        "tahot-jos-est",
        "195fee1dc3653bab33701f170734eb894ed647c10cd08cc61749375fe8b73775",
    ),
    (
        "tahot-job-sng",
        "bb508af3af07822fca84cc43a0eba79eb70eecf672aabc0245b8d8cecf329d96",
    ),
];

/// `bible/share-alike/manifest.toml`.
const SDBH: [(&str, &str, &str); 2] = [
    (
        "sdbh-dictionary-en",
        "UBSHebrewDic-v0.9.4-en.JSON",
        "28d0b53a17240b6225201c4cadcb82718c2761efab309d045018f764cf618217",
    ),
    (
        "sdbh-lexical-domains-en",
        "UBSHebrewDicLexicalDomains-v0.9.4-en.JSON",
        "b5b4eb96bb089fb1b98108e168e37297d0f63130940880e820acdb48f1c516e6",
    ),
];

fn run(tahot_dir: &Path, sdbh_dir: &Path) -> Result<String, String> {
    let mut sources = Vec::new();
    let mut words = Vec::new();
    for (id, sha) in TAHOT {
        let bytes = pin::read_verified(&tahot_dir.join(sha), sha)?;
        let text = String::from_utf8(bytes).map_err(|e| format!("{id}: {e}"))?;
        words.extend(b1::parse_tahot(&text)?);
        sources.push((id.to_owned(), sha.to_owned()));
    }
    let read = |name: &str, sha: &str| pin::read_verified(&sdbh_dir.join(name), sha);
    let dict = sdbh::parse(&read(SDBH[0].1, SDBH[0].2)?)?;
    let labels: BTreeMap<String, String> = sdbh::domain_labels(&read(SDBH[1].1, SDBH[1].2)?)?;
    for (id, _, sha) in SDBH {
        sources.push((id.to_owned(), sha.to_owned()));
    }
    let verses = b1::select(words);
    b1::report(&b1::Inputs {
        verses: &verses,
        dict: &dict,
        labels: &labels,
        sources,
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let [_, tahot_dir, sdbh_dir] = args.as_slice() else {
        eprintln!("usage: b1 <tahot-dir> <sdbh-dir>");
        return ExitCode::from(2);
    };
    match run(Path::new(tahot_dir), Path::new(sdbh_dir)) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("b1: {e}");
            ExitCode::FAILURE
        }
    }
}
