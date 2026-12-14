//! Offline checks of the C release workflow and its publication boundary.
use std::path::Path;

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(relative: &str) -> std::io::Result<String> {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(relative),
    )
}

fn valid_pins(workflow: &str) -> bool {
    let mut count = 0;
    for line in workflow.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(action) = line.strip_prefix("uses:") {
            count += 1;
            let Some((_, revision)) = action.trim().split_once('@') else {
                return false;
            };
            let sha = revision.split_whitespace().next().unwrap_or_default();
            if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    count >= 3
}

fn guarded_release(workflow: &str) -> bool {
    let Some((before, release)) = workflow.split_once("\n  release:\n") else {
        return false;
    };
    // Reject a changed condition, extra job, or publication command outside this job.
    let conditions: Vec<_> = release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    conditions == [RELEASE_GUARD]
        && !release.lines().any(|line| {
            line.starts_with("  ") && !line.starts_with("   ") && !line.trim().is_empty()
        })
        && !before.contains("gh release")
        && release.contains("    needs: build\n")
}

/// Given the workflow, when checked, then tags and manual runs build five pinned targets,
/// and only tag pushes can reach publication.
#[test]
fn workflow_builds_archives_and_guards_publication() -> std::io::Result<()> {
    let workflow = read(".github/workflows/c-release.yml")?;
    assert!(workflow.contains("    tags: ['v*', 'c-v*']\n"));
    assert!(workflow.contains("  workflow_dispatch:\n"));
    assert!(workflow.contains("\npermissions:\n  contents: read\n"));
    assert!(workflow.contains("      fail-fast: false\n"));
    assert!(valid_pins(&workflow));
    assert!(guarded_release(&workflow));
    for target in TARGETS {
        assert!(
            workflow.contains(&format!("target: {target}\n")),
            "missing {target}"
        );
    }
    for required in [
        "cargo build --offline --locked --release",
        "-p ricemath-solar-capi",
        "include/ricemath_solar.h",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "libricemath_solar_capi.so",
        "libricemath_solar_capi.dylib",
        "libricemath_solar_capi.a",
        "ricemath_solar_capi.dll.lib",
        "ricemath_solar_capi.lib",
        "sha256sum",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    Ok(())
}

/// Given weakened copies, when checked, then manual publication and missing pins fail.
#[test]
fn check_rejects_manual_release_and_unpinned_actions() -> std::io::Result<()> {
    let workflow = read(".github/workflows/c-release.yml")?;
    for replacement in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "",
    ] {
        assert!(!guarded_release(
            &workflow.replace(RELEASE_GUARD, replacement)
        ));
    }
    assert!(!guarded_release(
        &workflow.replace("  release:", "  other:")
    ));
    assert!(!valid_pins(&workflow.replace(
        "@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "@v7.0.1"
    )));
    assert!(!valid_pins(
        &workflow.replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "")
    ));
    Ok(())
}

/// Given the C page, when read, then it explains the archives and checksum verification.
#[test]
fn page_documents_archives_and_verification() -> std::io::Result<()> {
    let page = read("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-solar/releases",
        "ricemath-solar-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".zip",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(page.contains(required), "missing {required}");
    }
    Ok(())
}
