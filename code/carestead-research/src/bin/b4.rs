// SPDX-License-Identifier: Apache-2.0
//! Run track B4 and print its report.
//!
//! `b4 <oracc-dir>`: the directory holding the five pinned bundles and, under
//! `x/`, their extracted files. Every bundle is checked against the manifest's
//! sha256, and every file read against `b4-files.tsv`.

use std::path::Path;
use std::process::ExitCode;

use carestead_research::b4;

fn main() -> ExitCode {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: b4 <oracc-dir>");
        return ExitCode::from(2);
    };
    match b4::load(Path::new(&dir)) {
        Ok((c, files, unreadable)) => {
            let n = c.texts.len();
            let run = b4::run(&c);
            println!("Inputs: 5 bundles and {files} files verified; {n} royal inscriptions read, {unreadable} empty or unreadable.\n");
            print!("{}", run.report);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("b4: {e}");
            ExitCode::FAILURE
        }
    }
}
