//! The gate check of the scope page against the C header: it passes for the real header and
//! fails when the forms of an in-scope function are removed.

#![cfg(unix)]

use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn run(header: Option<&std::path::Path>) -> Option<(bool, String)> {
    if !tool_present("python3", "--version") {
        return None;
    }
    let mut c = Command::new("python3");
    c.args(["-I", "tools/check_uncertain_scope.py"]);
    if let Some(h) = header {
        c.arg(h);
    }
    let out = c.output().ok()?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[test]
fn scope_page_and_header_agree() {
    // Given the real header, when the check runs, then it passes.
    if let Some((ok, err)) = run(None) {
        assert!(ok, "{err}");
    }
}

#[test]
fn removing_the_forms_of_spa_topocentric_fails_the_check() {
    // Given a header without the _u and _propagate forms of spa_topocentric, when the check runs, then it fails and names the function.
    let text = std::fs::read_to_string("capi/include/ricemath_solar_uncertain.h").unwrap();
    let kept: Vec<&str> = text
        .lines()
        .filter(|l| !l.contains("rm_solar_spa_topocentric_"))
        .collect();
    let dir = std::env::temp_dir().join(format!("rm_scope_gate_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("header.h");
    std::fs::write(&path, kept.join("\n")).unwrap();
    if let Some((ok, err)) = run(Some(&path)) {
        assert!(!ok);
        assert!(err.contains("spa_topocentric"), "{err}");
    }
}
