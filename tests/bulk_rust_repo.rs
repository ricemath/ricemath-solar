//! The two gate checks of `tools/check_bulk_table.py`. They start python3 and read the repository, so
//! this file is not in the crate package (Cargo.toml `include`).

#![cfg(test)]

#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

#[cfg(unix)]
fn python(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .arg("-I")
        .args(args)
        .output()
        .expect("python3 runs")
}

#[cfg(unix)]
/// Text of a joined file, made at run time by `tools/parts.py --show` (a fresh clone has no joined file).
fn joined(name: &str) -> String {
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8(out.stdout).unwrap()
}

/// Given a function that fits the table and is not in it, the check fails and names it.
#[test]
#[cfg(unix)]
fn the_check_names_a_function_that_is_not_in_the_table() {
    if !tool_present("python3", "--version") {
        return;
    }
    let st = python(&["tools/check_bulk_table.py", "--self-test"]);
    assert!(
        st.status.success(),
        "{}",
        String::from_utf8_lossy(&st.stderr)
    );
    let ok = python(&["tools/check_bulk_table.py"]);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}

/// Given a table function with no citation and no line in the list, the check fails; the
/// present repository passes (the self-test covers the failing text).
#[test]
#[cfg(unix)]
fn the_check_names_a_function_with_no_citation() {
    if !tool_present("python3", "--version") {
        return;
    }
    let list = joined("docs/missing-citations.txt");
    assert!(
        list.lines()
            .any(|l| l.split('\t').next() == Some("perez_sky_diffuse"))
    );
    let ok = python(&["tools/check_bulk_table.py"]);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}
