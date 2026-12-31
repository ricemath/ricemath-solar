//! Given a Linux build of the C library, when it is read and linked by a program, then its SONAME is
//! lib<name>.so and the program records only that short name, not the full path of the file.
#![cfg(all(test, target_os = "linux"))]

use std::path::PathBuf;
use std::process::Command;

fn run(cmd: &mut Command) -> Result<String, String> {
    let out = cmd.output().map_err(|e| format!("run tool: {e}"))?;
    if !out.status.success() {
        return Err(format!("tool failed: {cmd:?}"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Find the shared library in Cargo's target folder, including cross-target layouts.
fn shared_library() -> Result<Option<PathBuf>, String> {
    let exe = std::env::current_exe().map_err(|e| format!("test binary: {e}"))?;
    let file = "libricemath_solar_capi.so";
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"));
    let mut roots = vec![target.clone(), PathBuf::from("target")];
    let triple = format!("{}-{}-{}", std::env::consts::ARCH, std::env::consts::OS, std::env::consts::FAMILY);
    roots.push(target.join(&triple));
    roots.push(PathBuf::from("target").join(&triple));
    roots.push(PathBuf::from("release"));
    roots.extend(exe.ancestors().map(PathBuf::from));
    roots.dedup();
    for root in roots {
        let candidate = root.join("release").join(file);
        if candidate.is_file() {
            return Ok(Some(candidate));
        }
        let candidate = root.join(file);
        if candidate.is_file() {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

fn library_or_skip() -> Option<PathBuf> {
    match shared_library() {
        Ok(Some(path)) => Some(path),
        Ok(None) if cfg!(target_env = "musl") || std::env::consts::ARCH != env!("CARGO_CFG_TARGET_ARCH") || std::env::consts::OS != env!("CARGO_CFG_TARGET_OS") => {
            println!("shared C library unavailable for this musl or emulated test target; skipping SONAME inspection");
            None
        }
        Ok(None) => panic!("libricemath_solar_capi.so: build the C library before running this test"),
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn shared_library_has_short_soname() {
    let Some(lib) = library_or_skip() else { return };
    let dynamic =
        run(Command::new("readelf").arg("-d").arg(&lib)).unwrap_or_else(|e| panic!("{e}"));
    let soname = dynamic
        .lines()
        .find(|l| l.contains("Library soname:"))
        .unwrap_or_else(|| panic!("no SONAME entry in {dynamic}"));
    assert!(
        soname.contains("[libricemath_solar_capi.so]"),
        "SONAME is {soname}"
    );
}

#[test]
fn linked_program_needs_only_the_short_name() {
    let Some(lib) = library_or_skip() else { return };
    let dir = std::env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("temp folder: {e}"));
    let src = dir.join("main.c");
    std::fs::write(
        &src,
        "extern const char *rm_solar_version(void);\nint main(void) { return rm_solar_version() == 0; }\n",
    )
    .unwrap_or_else(|e| panic!("write source: {e}"));
    let exe = dir.join("prog");
    let status = Command::new("cc")
        .arg(&src)
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap_or_else(|e| panic!("run cc: {e}"));
    assert!(status.success(), "link failed");
    let dynamic =
        run(Command::new("readelf").arg("-d").arg(&exe)).unwrap_or_else(|e| panic!("{e}"));
    let needed: Vec<&str> = dynamic.lines().filter(|l| l.contains("(NEEDED)")).collect();
    assert!(
        needed
            .iter()
            .any(|l| l.contains("[libricemath_solar_capi.so]")),
        "NEEDED: {needed:?}"
    );
    assert!(
        !needed.iter().any(|l| l.contains('/')),
        "a full path is recorded: {needed:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
