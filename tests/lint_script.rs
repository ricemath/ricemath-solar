//! Tests of tools/lint.sh in a temporary git repository with a false linter.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The script text, or None when the folder tools/ is absent (the unpacked crate file).
fn script() -> Option<String> {
    let dir = root().join("tools");
    if !dir.is_dir() {
        println!("tools/ is not here (unpacked crate file); test skipped");
        return None;
    }
    Some(fs::read_to_string(dir.join("lint.sh")).expect("tools/lint.sh is missing"))
}

fn run(dir: &Path, program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .expect("program runs")
}

/// A temporary repository with the script, folders `capi` and `go`, and one commit.
fn repository(name: &str, script: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lint-script-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::create_dir_all(dir.join("capi")).unwrap();
    fs::create_dir_all(dir.join("go")).unwrap();
    fs::write(dir.join("tools/lint.sh"), script).unwrap();
    fs::write(dir.join("capi/a.c"), "int a;\n").unwrap();
    fs::write(dir.join("go/a.go"), "package a\n").unwrap();
    run(&dir, "git", &["init", "-q"]);
    run(&dir, "git", &["add", "-A"]);
    run(&dir, "git", &["commit", "-q", "-m", "first"]);
    // No shared branch exists in a new repository: make one at the head.
    run(
        &dir,
        "git",
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    // A false linter folder: every tool the script calls is this one script.
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    for tool in ["cc", "c++", "gofmt", "go", "golangci-lint"] {
        let path = bin.join(tool);
        fs::write(
            &path,
            "#!/bin/sh\n[ -e \"$FALSE_LINT_FAIL\" ] && exit 1\nexit 0\n",
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    dir
}

fn lint(dir: &Path, args: &[&str], fail: bool) -> (i32, String) {
    let path = format!("{}:/usr/bin:/bin", dir.join("bin").display());
    let flag = dir.join("fail-flag");
    if fail {
        fs::write(&flag, "").unwrap();
    } else {
        let _ = fs::remove_file(&flag);
    }
    let out = Command::new("sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir.join("home"))
        .env("FALSE_LINT_FAIL", &flag)
        .output()
        .expect("script runs");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}

#[test]
fn clean_branch_names_no_language() {
    let Some(text) = script() else { return };
    let dir = repository("clean", &text);
    let (code, out) = lint(&dir, &[], false);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("lint:"), "{out}");
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(text) = script() else { return };
    let dir = repository("new", &text);
    fs::write(dir.join("go/b.go"), "package a\n").unwrap();
    let (code, out) = lint(&dir, &[], false);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("lint: go is done"), "{out}");
    assert!(!out.contains("capi"), "{out}");
}

#[test]
fn finding_exits_one_and_names_the_language() {
    let Some(text) = script() else { return };
    let dir = repository("finding", &text);
    let (code, out) = lint(&dir, &["capi"], true);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("lint: capi has findings"), "{out}");
}

#[test]
fn missing_tool_fails() {
    let Some(text) = script() else { return };
    let dir = repository("missing", &text);
    // No false gnatcheck is in the small PATH, so the Ada function needs a tool that is not installed.
    fs::create_dir_all(dir.join("ada")).unwrap();
    fs::write(dir.join("ada/x.gpr"), "project X is end X;\n").unwrap();
    run(&dir, "git", &["add", "-A"]);
    let (code, out) = lint(&dir, &["ada"], false);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("lint: ada has findings"), "{out}");
}
