// SPDX-License-Identifier: Apache-2.0
//! `oracc_look` over a two-word fixture project.

use std::fs;
use std::process::Command;

fn fixture() -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("oracc-look-test-{}", std::process::id()));
    let p = root.join("x").join("proj").join("sub");
    fs::create_dir_all(p.join("corpusjson")).unwrap();
    fs::write(
        p.join("catalogue.json"),
        r#"{"members":{"Q1":{"designation":"King 1","ruler":"King","provenience":"Kalhu"}}}"#,
    )
    .unwrap();
    fs::write(
        p.join("corpusjson").join("Q1.json"),
        r#"{"cdl":[{"node":"d","type":"line-start","label":"8"},
          {"node":"l","f":{"cf":"maddattu","gw":"payment","pos":"N","form":"ma-da-tu"}},
          {"node":"l","f":{"cf":"Iuʾasu","gw":"Joash, king of Israel","pos":"RN","form":"iu-ʾa-su"}}]}"#,
    )
    .unwrap();
    fs::write(
        p.join("gloss-qpn.json"),
        r#"{"entries":[{"headword":"Iuʾasu[Joash, king of Israel]RN","icount":"1"}]}"#,
    )
    .unwrap();
    root
}

fn run(root: &std::path::Path, args: &[&str]) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_oracc_look"))
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8(o.stdout).unwrap(),
    )
}

#[test]
fn finds_by_citation_form_guide_word_name_and_line() {
    let root = fixture();
    let (c, out) = run(&root, &["cf", "Iuʾasu"]);
    assert_eq!(c, 0);
    assert_eq!(
        out,
        "Q1\tKing 1\tKing\t8\tiu-ʾa-su Iuʾasu[Joash, king of Israel]RN\n"
    );
    let (c, out) = run(&root, &["gw", "PAYMENT"]);
    assert_eq!((c, out.lines().count()), (0, 1));
    let (c, out) = run(&root, &["names", "joash"]);
    assert_eq!(
        (c, out.contains("Iuʾasu[Joash, king of Israel]RN\t1")),
        (0, true)
    );
    let (c, out) = run(&root, &["text", "Q1", "8"]);
    assert_eq!(c, 0);
    assert!(out.starts_with("Q1\tKing 1\tKing\tKalhu\n8\tma-da-tu maddattu[payment]N  "));
    assert_eq!(
        run(&root, &["names", "jeroboam"]).0,
        1,
        "nothing found exits 1"
    );
    assert_eq!(run(&root, &["text", "Q9"]).0, 2, "an unknown text exits 2");
    fs::remove_dir_all(root).unwrap();
}
