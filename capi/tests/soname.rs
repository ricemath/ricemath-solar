//! Given a Linux build of the C library, when it is read and linked by a program, then its SONAME is
//! lib<name>.so and the program records only that short name, not the full path of the file.
#![cfg(all(test, target_os = "linux"))]

use std::path::PathBuf;
use std::process::Command;

fn run(cmd: &mut Command) -> String {
    let out = cmd.output().expect("run tool");
    assert!(out.status.success(), "tool failed: {:?}", cmd);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The shared library in the target folder that holds this test binary (target/<profile>/).
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().expect("test binary");
    exe.ancestors()
        .map(|dir| dir.join("libricemath_solar_capi.so"))
        .find(|lib| lib.is_file())
        .expect(
            "libricemath_solar_capi.so: run `cargo build --offline -p ricemath-solar-capi` first",
        )
}

#[test]
fn shared_library_has_short_soname() {
    let lib = shared_library();
    let dynamic = run(Command::new("readelf").arg("-d").arg(&lib));
    let soname = dynamic
        .lines()
        .find(|l| l.contains("Library soname:"))
        .expect("SONAME entry");
    assert!(
        soname.contains("[libricemath_solar_capi.so]"),
        "SONAME is {soname}"
    );
}

#[test]
fn linked_program_needs_only_the_short_name() {
    let lib = shared_library();
    let dir = std::env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    let src = dir.join("main.c");
    std::fs::write(
        &src,
        "extern const char *rm_solar_version(void);\nint main(void) { return rm_solar_version() == 0; }\n",
    )
    .expect("write source");
    let exe = dir.join("prog");
    let status = Command::new("cc")
        .arg(&src)
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()
        .expect("run cc");
    assert!(status.success(), "link failed");
    let dynamic = run(Command::new("readelf").arg("-d").arg(&exe));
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
