// SPDX-License-Identifier: Apache-2.0
//! Run track B4 and print its report.
//!
//! `b4 <oracc-dir>`: the directory holding the five pinned bundles and, under
//! `x/`, their extracted files. Every bundle is checked against the manifest's
//! sha256, and every file read against `b4-files.tsv`.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use carestead_research::b4::{self, Corpus};
use carestead_research::{oracc, pin};

/// `bible/share-alike/manifest.toml`.
const BUNDLES: [(&str, &str); 5] = [
    ("saao-saas2.zip", "ed724a8fd80dcb8d1691e4af6df10d5077360a5df6dffbc51de4adde88d31547"),
    ("riao-ria5.zip", "360910d056d94b49c6d37fdbe8e06b8593b9d2011a892e36503c29e7449e933f"),
    ("rinap-rinap1.zip", "0c3c9f23002e0fed22b6498a898bb1199968be30760d244fdb8e0c3ed877c124"),
    ("rinap-rinap2.zip", "fc753e90bb736479354bdc80ccf013053585786cd5755e6fc6ef8fd6838cf2b1"),
    ("rinap-rinap3.zip", "d8041d9c9fdef51402d7470b0b64993545dda65a1838f3a389620d9e548fc98c"),
];

const FILES: &str = include_str!("../../b4-files.tsv");

const PROJECTS: [&str; 4] = ["riao/ria5", "rinap/rinap1", "rinap/rinap2", "rinap/rinap3"];

fn main() -> ExitCode {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: b4 <oracc-dir>");
        return ExitCode::from(2);
    };
    match go(Path::new(&dir)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("b4: {e}");
            ExitCode::FAILURE
        }
    }
}

fn go(dir: &Path) -> Result<(), String> {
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
    let mut unreadable = 0;
    let text = |p: &str| -> Result<Vec<oracc::Line>, String> { oracc::lines(get(p)?) };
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
    let n = texts.len();
    let run = b4::run(&Corpus {
        list,
        chronicle,
        manuscripts,
        texts,
    });
    println!("Inputs: 5 bundles and {} files verified; {n} royal inscriptions read, {unreadable} empty or unreadable.\n", files.len());
    print!("{}", run.report);
    Ok(())
}
