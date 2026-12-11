// SPDX-License-Identifier: Apache-2.0
//! Look things up in the held ORACC bundles, read-only, for private answers.
//!
//! `oracc_look <oracc-dir> <command> ...`, where `<oracc-dir>` holds the
//! extracted bundles under `x/` (as track B4 reads them). Every project
//! folder under `x/` with a `catalogue.json` and a `corpusjson/` is read.
//!
//! * `text <id> [<label>]`: a text's lines (or the one line with that label),
//!   each word as `form cf[gw]POS`.
//! * `cf <citation form>`: every word with exactly that citation form.
//! * `gw <words>`: every word whose guide word holds these words (any case).
//! * `names <words>`: proper-noun glossary headwords holding these words,
//!   with their counts. Guide words here are the edition's: a year in one
//!   is the editor's dating, not a reading of the text.
//!
//! Hits print as `<text id>  <designation>  <ruler>  <line label>  <form>
//! <cf>[<gw>]<pos>`. Nothing is written. It checks no sha256: a study pins
//! its inputs (`pin`), a lookup only reads what is there and says which
//! folder it read.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use carestead_research::oracc::{self, Entry, Line, Word};

struct Project {
    dir: PathBuf,
    cat: std::collections::BTreeMap<String, Entry>,
}

fn projects(root: &Path) -> Result<Vec<Project>, String> {
    let mut out = Vec::new();
    let mut stack = vec![root.join("x")];
    while let Some(d) = stack.pop() {
        let rd = fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        let mut subs: Vec<PathBuf> = rd
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir() && p.file_name().is_some_and(|n| n != "corpusjson"))
            .collect();
        subs.sort();
        stack.extend(subs.into_iter().rev());
        let cat = d.join("catalogue.json");
        if cat.is_file() && d.join("corpusjson").is_dir() {
            let bytes = fs::read(&cat).map_err(|e| format!("{}: {e}", cat.display()))?;
            out.push(Project {
                dir: d,
                cat: oracc::catalogue(&bytes)?,
            });
        }
    }
    out.sort_by(|a, b| a.dir.cmp(&b.dir));
    Ok(out)
}

fn texts(p: &Project) -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = fs::read_dir(p.dir.join("corpusjson"))
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|f| f.extension().is_some_and(|x| x == "json"))
                .filter_map(|f| Some((f.file_stem()?.to_str()?.to_string(), f)))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

fn word(w: &Word) -> String {
    format!("{} {}[{}]{}", w.form, w.cf(), w.gw, w.pos)
}

fn read(f: &Path) -> Vec<Line> {
    fs::read(f)
        .ok()
        .and_then(|b| oracc::lines(&b).ok())
        .unwrap_or_default()
}

fn hits(ps: &[Project], pred: &dyn Fn(&Word) -> bool) -> usize {
    let mut n = 0;
    for p in ps {
        for (id, f) in texts(p) {
            let e = p.cat.get(&id).cloned().unwrap_or_default();
            for l in read(&f) {
                for w in l.words.iter().filter(|w| pred(w)) {
                    n += 1;
                    println!(
                        "{id}\t{}\t{}\t{}\t{}",
                        e.designation,
                        e.ruler,
                        l.label,
                        word(w)
                    );
                }
            }
        }
    }
    n
}

fn names(ps: &[Project], q: &str) -> Result<usize, String> {
    let mut n = 0;
    for p in ps {
        let g = p.dir.join("gloss-qpn.json");
        let Ok(bytes) = fs::read(&g) else { continue };
        let v: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", g.display()))?;
        for e in v
            .get("entries")
            .and_then(|x| x.as_array())
            .into_iter()
            .flatten()
        {
            let h = e.get("headword").and_then(|x| x.as_str()).unwrap_or("");
            if h.to_lowercase().contains(q) {
                n += 1;
                let c = e.get("icount").and_then(|x| x.as_str()).unwrap_or("");
                let rel = p
                    .dir
                    .strip_prefix(p.dir.ancestors().nth(2).unwrap_or(&p.dir))
                    .unwrap_or(&p.dir);
                println!("{}\t{h}\t{c}", rel.display());
            }
        }
    }
    Ok(n)
}

fn run(args: &[String]) -> Result<usize, String> {
    let [dir, cmd, rest @ ..] = args else {
        return Err("usage: oracc_look <oracc-dir> text|cf|gw|names ...".into());
    };
    let ps = projects(Path::new(dir))?;
    if ps.is_empty() {
        return Err(format!("{dir}: no ORACC project under x/"));
    }
    let q = rest.join(" ");
    match cmd.as_str() {
        "text" => {
            let id = rest.first().ok_or("text <id> [<label>]")?;
            let label = rest.get(1..).map(|r| r.join(" ")).filter(|s| !s.is_empty());
            let p = ps
                .iter()
                .find(|p| {
                    p.dir
                        .join("corpusjson")
                        .join(format!("{id}.json"))
                        .is_file()
                })
                .ok_or(format!("{id}: no such text"))?;
            let e = p.cat.get(id).cloned().unwrap_or_default();
            println!("{id}\t{}\t{}\t{}", e.designation, e.ruler, e.provenience);
            let mut n = 0;
            for l in read(&p.dir.join("corpusjson").join(format!("{id}.json"))) {
                if label.as_deref().is_some_and(|x| x != l.label) {
                    continue;
                }
                n += 1;
                let ws: Vec<String> = l.words.iter().map(word).collect();
                println!("{}\t{}", l.label, ws.join("  "));
            }
            Ok(n)
        }
        "cf" if !q.is_empty() => Ok(hits(&ps, &|w| w.cf() == q)),
        "gw" if !q.is_empty() => {
            let q = q.to_lowercase();
            Ok(hits(&ps, &|w| {
                w.cf.is_some() && w.gw.to_lowercase().contains(&q)
            }))
        }
        "names" if !q.is_empty() => names(&ps, &q.to_lowercase()),
        _ => Err(format!("unknown or empty command: {cmd}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(0) => {
            eprintln!("oracc_look: nothing found");
            ExitCode::from(1)
        }
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("oracc_look: {e}");
            ExitCode::from(2)
        }
    }
}
