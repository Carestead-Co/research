// SPDX-License-Identifier: Apache-2.0
//! Track B5: `b5 <oracc-dir>` runs it; `b5 --count <oracc-dir>` prints its
//! unit count only (no outcome). The inputs and pins are B4's.

use std::path::Path;
use std::process::ExitCode;

use carestead_research::b4;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (count, dir) = match args.as_slice() {
        [flag, d] if flag == "--count" => (true, d),
        [d] => (false, d),
        _ => {
            eprintln!("usage: b5 [--count] <oracc-dir>");
            return ExitCode::from(2);
        }
    };
    match b4::load(Path::new(dir)) {
        Ok((c, files, unreadable)) => {
            let n = c.texts.len();
            println!("Inputs: 5 bundles and {files} files verified; {n} royal inscriptions read, {unreadable} empty or unreadable.\n");
            if count {
                print!("{}", b4::units(&c, b4::B5));
            } else {
                print!("{}", b4::run_with(&c, b4::B5).report);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("b5: {e}");
            ExitCode::FAILURE
        }
    }
}
