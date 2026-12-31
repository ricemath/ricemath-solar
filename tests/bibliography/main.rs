//! Tests of `tools/bibliography.py --check`: each failure on a small sample tree.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WORKS: &str = "[w1]\nkind = \"paper\"\nauthors = [\"Aa, B.\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{work = \"w1\", locator = \"eq. 1\", read = \"direct\", role = \"formula\"}]\n";

fn python_present() -> bool {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir() {
        eprintln!("tools/ is absent from this unpacked crate; bibliography checks are unavailable");
        return false;
    }
    Command::new("python3").arg("--version").output().is_ok()
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn tool(root: &Path, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/bibliography.py", flag, "--root"])
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A sample tree with one complete function; the generated files are written.
fn sample(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("bib-{name}"));
    let _ = fs::remove_dir_all(&root);
    put(
        &root,
        "src/lib.rs",
        "pub fn alpha(x: f64) -> f64 {\n    x\n}\n",
    );
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", FUNCS);
    put(&root, "docs/bibliography/first-gaps.txt", "# first\n");
    put(&root, "docs/missing-citations.txt", "# gaps\n");
    put(&root, "docs/methods/m.md", "# M\n\n## alpha\n\ntext\n");
    put(&root, "README.md", "readme\n");
    let (ok, err) = tool(&root, "--write");
    assert!(ok, "{err}");
    root
}

/// Change a file of the sample, write the generated files again, run the check.
fn fails_with(name: &str, change: impl Fn(&Path), rewrite: bool, needle: &str) {
    if !python_present() {
        return;
    }
    let root = sample(name);
    let (ok, err) = tool(&root, "--check");
    assert!(ok, "the clean sample must pass: {err}");
    change(&root);
    if rewrite {
        let _ = tool(&root, "--write");
    }
    let (ok, err) = tool(&root, "--check");
    assert!(!ok, "the check must fail for {name}");
    assert!(err.contains(needle), "{name}: {err}");
}

#[test]
fn new_public_function_without_entry_fails_and_is_named() {
    fails_with(
        "noentry",
        |r| {
            put(
                r,
                "src/lib.rs",
                "pub fn alpha(x: f64) -> f64 {\n    x\n}\npub fn beta() {}\n",
            );
        },
        false,
        "beta: no entry",
    );
}

#[test]
fn complete_function_in_gap_list_fails() {
    fails_with(
        "completegap",
        |r| {
            put(r, "docs/missing-citations.txt", "alpha\twhy\n");
            put(r, "docs/bibliography/first-gaps.txt", "alpha\n");
        },
        false,
        "alpha: is complete",
    );
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    fails_with(
        "newgap",
        |r| {
            put(
                r,
                "src/lib.rs",
                "pub fn alpha(x: f64) -> f64 {\n    x\n}\npub fn beta() {}\n",
            );
            put(r, "docs/missing-citations.txt", "beta\tnext part\n");
        },
        false,
        "beta: gap name is not in first-gaps.txt",
    );
}

#[test]
fn listed_gap_with_unread_work_passes() {
    if !python_present() {
        return;
    }
    let root = sample("unread");
    put(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCS.replace(
            "\"eq. 1\", read = \"direct\"",
            "\"missing\", read = \"none\"",
        ),
    );
    put(&root, "docs/bibliography/first-gaps.txt", "alpha\n");
    put(
        &root,
        "docs/missing-citations.txt",
        "alpha\twork not read\n",
    );
    let _ = tool(&root, "--write");
    let (ok, err) = tool(&root, "--check");
    assert!(ok, "{err}");
}

#[test]
fn unread_work_missing_from_gap_list_fails() {
    fails_with(
        "unreadnogap",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCS.replace(
                    "\"eq. 1\", read = \"direct\"",
                    "\"missing\", read = \"none\"",
                ),
            );
        },
        true,
        "alpha: is not complete",
    );
}

#[test]
fn entry_for_missing_function_fails() {
    fails_with(
        "ghost",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &format!("{FUNCS}\n[\"gamma\"]\nkind = \"same-as\"\nof = \"alpha\"\n"),
            );
        },
        true,
        "gamma: does not exist in src/",
    );
}

#[test]
fn ref_with_no_work_fails() {
    fails_with(
        "nowork",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCS.replace("w1", "w9"),
            );
        },
        false,
        "ref names no work (w9)",
    );
}

#[test]
fn via_without_key_fails() {
    fails_with(
        "novia",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCS.replace("read = \"direct\"", "read = \"via\""),
            );
        },
        false,
        "read = via",
    );
}

#[test]
fn direct_ref_without_locator_fails() {
    fails_with(
        "noloc",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCS.replace("\"eq. 1\"", "\"missing\""),
            );
        },
        false,
        "needs a locator",
    );
}

#[test]
fn missing_heading_fails() {
    fails_with(
        "nohead",
        |r| put(r, "docs/methods/m.md", "# M\n"),
        false,
        "heading #alpha is missing",
    );
}

#[test]
fn generated_file_that_differs_fails() {
    fails_with(
        "stale",
        |r| put(r, "src/lib.rs", "pub fn alpha(x: f64) -> f64 {\n    x\n}\n"),
        false,
        "src/lib.rs: differs",
    );
}

#[test]
fn made_files_are_written_and_not_compared() {
    if !python_present() {
        return;
    }
    let root = sample("made");
    put(&root, "docs/bibliography/works.bib", "changed\n");
    let (ok, err) = tool(&root, "--check");
    assert!(ok, "{err}");
    let text = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert_ne!(text, "changed\n");
}

#[test]
fn generated_forms_inherit_citations_but_handwritten_forms_need_entries() {
    if !python_present() {
        return;
    }
    let root = sample("generated-forms");
    put(
        &root,
        "src/generated/forms.rs",
        "pub fn alpha_ratio() {}\npub fn alpha_f32() {}\n",
    );
    let (ok, err) = tool(&root, "--check");
    assert!(ok, "generated forms inherit citations: {err}");
    put(&root, "src/manual.rs", "pub fn beta_ratio() {}\n");
    let (ok, err) = tool(&root, "--check");
    assert!(!ok, "handwritten forms still need citations");
    assert!(err.contains("beta_ratio: no entry"), "{err}");
}
