//! Given release-ci.yml, when its jobs are read, then the jobs native, Alpine and emulated test the
//! unpacked crate package, and the other crates keep their function tests.
#![cfg(test)]

use std::path::Path;

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The text of one job: from `  <name>:` to the next line with a two-space key.
fn job(text: &str, name: &str) -> String {
    let header = format!("  {name}:");
    let mut lines = text.lines().skip_while(|l| *l != header);
    assert!(lines.next().is_some(), "job {name} missing");
    let body: Vec<&str> = lines
        .take_while(|l| !(l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':')))
        .collect();
    body.join("\n")
}

fn check(path: &str) {
    let text = read(path);
    assert!(text.contains(
        "LIB_CORE_PATCH: 'patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"'"
    ));
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains(
                "cargo package --no-verify --allow-dirty --locked --config \"$LIB_CORE_PATCH\""
            ),
            "{path}: job {name} packages with --locked and the patch"
        );
        assert!(
            body.contains("exactly one .crate file"),
            "{path}: job {name} checks one .crate"
        );
        assert!(
            body.contains("vendor/generated/num-core"),
            "{path}: job {name} copies the core"
        );
        assert!(
            body.contains("--config \"$LIB_CORE_PATCH\""),
            "{path}: job {name}"
        );
    }
    let native = job(&text, "native");
    assert!(native.contains("cargo test --release --locked --workspace --exclude"));
    assert!(native.contains("cygpath -u"));
    assert!(native.contains("cargo test --release --config"));
    let alpine = job(&text, "musl");
    assert!(alpine.contains("sh -eu -c"));
    assert!(alpine.contains("${CARGO_TARGET_DIR:-target}\"/package/"));
    assert!(alpine.contains("--workspace --exclude"));
    let emulated = job(&text, "emulated");
    assert!(emulated.contains("cross test --release --target ${{ matrix.target }}"));
    assert!(emulated.contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\""));
}

#[test]
fn release_ci_tests_the_unpacked_package() {
    check(".github/workflows/release-ci.yml");
}

#[test]
fn the_ci_template_has_the_same_package_test() {
    check("docs/sources/ci-template/release-ci.yml");
}

#[test]
fn cross_toml_has_a_table_for_each_matrix_target() {
    let ci = read(".github/workflows/release-ci.yml");
    let cross = read(".github/cross.toml");
    let emulated = job(&ci, "emulated");
    let mut count = 0;
    for line in emulated.lines() {
        if let Some(target) = line
            .trim()
            .strip_prefix("- ")
            .filter(|t| t.contains("-unknown-linux-"))
        {
            count += 1;
            assert!(cross.contains(&format!("[target.{target}]")), "{target}");
        }
    }
    assert_eq!(count, 5);
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = cross.find(&format!("[target.{target}]")).unwrap();
        assert!(
            cross[at..]
                .lines()
                .nth(1)
                .unwrap()
                .contains("runner = \"native\""),
            "{target}"
        );
    }
}
