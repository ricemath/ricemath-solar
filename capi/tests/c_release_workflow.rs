//! Offline checks of the C release workflow and its publication boundary.
use std::path::Path;

mod tool_present;
use tool_present::tool_present;

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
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
        "LIB_CAPI_PACKAGE: ricemath-solar-capi\n",
        "LIB_CAPI_FILE: ricemath_solar_capi\n",
        "LIB_HEADER: ricemath_solar.h\n",
        "-p \"$LIB_CAPI_PACKAGE\"",
        "include/$LIB_HEADER",
        "LIB_HEADER_UNCERTAIN: ricemath_solar_uncertain.h\n",
        "include/$LIB_HEADER_UNCERTAIN",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "${LIB_CAPI_FILE}.dll.lib",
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

/// Given staged files, when the workflow packs twice, then tar and zip bytes, layout,
/// and recorded checksums match on both runs.
#[test]
fn archive_script_is_repeatable_and_preserves_contents() -> std::io::Result<()> {
    let workflow = read(".github/workflows/c-release.yml")?;
    let script: String = workflow
        .split_once("          python - <<'PY'\n")
        .and_then(|(_, body)| body.split_once("\n          PY"))
        .ok_or_else(|| std::io::Error::other("archive script missing"))?
        .0
        .lines()
        .map(|line| line.strip_prefix("          ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let spawned = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import os
from pathlib import Path
import tarfile
import tempfile
import zipfile

script = os.environ['PACK_SCRIPT']
with tempfile.TemporaryDirectory(prefix='c-release-check-') as directory:
    os.chdir(directory)
    Path('dist').mkdir()
    for system, extension in [('Linux', '.tar.gz'), ('Windows', '.zip')]:
        package = 'ricemath-solar-capi-test-' + system
        os.environ.update(PACKAGE=package, RUNNER_OS=system)
        root = Path(package)
        paths = ['include/ricemath_solar.h', 'include/ricemath_solar_uncertain.h', 'lib/shared', 'lib/static',
                 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']
        for name in reversed(paths):
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(name.encode('ascii'))
        exec(compile(script, '<workflow archive script>', 'exec'), {})
        archive = Path('dist') / (package + extension)
        first = archive.read_bytes()
        # File timestamps must not affect archive bytes.
        for name in paths:
            os.utime(root / name, (1800000000, 1800000000))
        exec(compile(script, '<workflow archive script>', 'exec'), {})
        assert archive.read_bytes() == first
        expected = {package + '/' + name: name.encode('ascii') for name in paths}
        if system == 'Windows':
            with zipfile.ZipFile(archive) as source:
                actual = {name: source.read(name) for name in source.namelist()}
        else:
            with tarfile.open(archive) as source:
                actual = {info.name: source.extractfile(info).read() for info in source if info.isfile()}
        assert actual == expected
",
        ])
        .env("PACK_SCRIPT", script)
        .output();
    let output = match spawned {
        Ok(output) => output,
        Err(error) => {
            println!("SKIP: python3 cannot start: {error}");
            return Ok(());
        }
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

/// Given the staged C package files, when archived, then NOTICE matches the root NOTICE bytes.
#[test]
fn c_archive_notice_matches_root_notice() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let workflow = read(".github/workflows/c-release.yml")?;
    let script: String = workflow
        .split_once("          python - <<'PY'\n")
        .and_then(|(_, body)| body.split_once("\n          PY"))
        .ok_or_else(|| std::io::Error::other("archive script missing"))?
        .0
        .lines()
        .map(|line| line.strip_prefix("          ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            concat!(
                "import os, pathlib, tarfile, tempfile, zipfile\n",
                "script=os.environ['PACK_SCRIPT']\n",
                "notice=pathlib.Path(os.environ['ROOT_NOTICE']).read_bytes()\n",
                "with tempfile.TemporaryDirectory() as d:\n",
                " os.chdir(d); pathlib.Path('dist').mkdir(); p=pathlib.Path('pkg')\n",
                " for n in ['include/ricemath_solar.h','include/ricemath_solar_uncertain.h','lib/shared','lib/static','LICENSE-MIT','LICENSE-APACHE','NOTICE']:\n",
                "  q=p/n; q.parent.mkdir(parents=True,exist_ok=True); q.write_bytes(notice if n=='NOTICE' else n.encode())\n",
                " os.environ.update(PACKAGE='pkg',RUNNER_OS='Linux'); exec(script)\n",
                " with tarfile.open('dist/pkg.tar.gz') as a: assert a.extractfile('pkg/NOTICE').read()==notice\n",
            ),
        ])
        .env("PACK_SCRIPT", script)
        .env("ROOT_NOTICE", root.join("NOTICE"))
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

/// Given the workflow, when read, then it has 10 matrix entries, the level flags without fma,
/// the replay, the cpu check and the archive count 10.
#[test]
fn workflow_has_ten_archives_with_level_flags() -> std::io::Result<()> {
    let workflow = read(".github/workflows/c-release.yml")?;
    let matrix = workflow
        .split_once("        include:\n")
        .and_then(|(_, rest)| rest.split_once("    runs-on:"))
        .ok_or_else(|| std::io::Error::other("matrix missing"))?
        .0;
    assert_eq!(matrix.matches("          - target:").count(), 10);
    assert_eq!(matrix.matches("level: baseline\n").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(matrix.matches(&format!("level: {level}\n")).count(), 2);
    }
    for required in [
        "RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\"",
        "-arch=$arch -host_arch=$arch",
        "Microsoft.VisualStudio.Component.VC.Tools.ARM64",
        "os: windows-11-arm",
        "RICEMATH_SOLAR_LIB=",
        "RICEMATH_SOLAR_RESULTS=",
        "python/tests/test_replay.py",
        "tests/c-archives/cpu.rs",
        "built and not run",
        "-eq 10",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    assert!(!workflow.contains("target-cpu=native"));
    assert!(!workflow.contains("-eq 5"));
    Ok(())
}

/// Given the C page, when read, then the table of archives lists the normal archive first.
#[test]
fn page_lists_normal_archive_before_levels() -> std::io::Result<()> {
    let page = read("docs/c-api.md")?;
    let normal = page.find("| baseline | Normal and recommended.");
    let v3 = page.find("| x86-64-v3 |");
    assert!(normal.is_some() && v3.is_some() && normal < v3);
    assert!(page.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    Ok(())
}

fn public_headers() -> std::io::Result<Vec<String>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("capi/include");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("h"))
        {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// True when the staging step copies every header of capi/include/ and the archive check
/// compares each one with the listing of the archive.
fn stages_every_header(workflow: &str) -> bool {
    workflow.contains("cp capi/include/*.h \"$package/include/\"")
        && workflow.contains("for header in capi/include/*.h; do")
        && workflow.contains("is missing from")
}

/// Given the workflow and capi/include/, when checked, then every public header is staged and
/// checked, including `ricemath_solar_bulk.h`.
#[test]
fn archive_carries_every_public_header() -> std::io::Result<()> {
    let workflow = read(".github/workflows/c-release.yml")?;
    let headers = public_headers()?;
    assert!(headers.iter().any(|name| name == "ricemath_solar_bulk.h"));
    assert!(stages_every_header(&workflow));
    Ok(())
}

/// Given copies of the workflow that name only some headers, when checked, then they fail.
#[test]
fn check_rejects_a_workflow_that_leaves_a_header_out() -> std::io::Result<()> {
    let workflow = read(".github/workflows/c-release.yml")?;
    let named = workflow.replace(
        "cp capi/include/*.h \"$package/include/\"",
        "cp capi/include/ricemath_solar.h capi/include/ricemath_solar_uncertain.h \"$package/include/\"",
    );
    assert!(!stages_every_header(&named));
    let unchecked = workflow.replace(
        "for header in capi/include/*.h; do",
        "for header in capi/include/ricemath_solar.h; do",
    );
    assert!(!stages_every_header(&unchecked));
    Ok(())
}
