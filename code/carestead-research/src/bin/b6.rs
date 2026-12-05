// SPDX-License-Identifier: Apache-2.0
//! Track B6: `b6 <oracc-dir>` runs it; `b6 --count <oracc-dir>` prints its
//! unit count only (no class). The inputs and pins are B4's.

use std::path::Path;
use std::process::ExitCode;

use carestead_research::{b4, b6};

/// The registered unit count: (candidates, found, non-adjacent) for the
/// List and the Chronicle manuscripts.
const REGISTERED: [(usize, usize, usize); 2] = [(830, 817, 51), (252, 247, 13)];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (count, dir) = match args.as_slice() {
        [flag, d] if flag == "--count" => (true, d),
        [d] => (false, d),
        _ => {
            eprintln!("usage: b6 [--count] <oracc-dir>");
            return ExitCode::from(2);
        }
    };
    match b4::load(Path::new(dir)) {
        Ok((c, files, _)) => {
            println!("Inputs: 5 bundles and {files} files verified.\n");
            if count {
                print!("{}", b6::units(&c));
            } else {
                print!("{}", b6::run(&c, &REGISTERED));
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("b6: {e}");
            ExitCode::FAILURE
        }
    }
}
