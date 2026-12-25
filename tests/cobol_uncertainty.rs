//! The COBOL -U calls: the generated entries, the page order and (with cobc) the example and the replay.

#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("read")
}

#[test]
fn every_propagate_function_has_a_u_entry() {
    // Given the C header, when the COBOL program is read, then each _propagate function has a -U entry.
    let header = read("capi/include/ricemath_solar_uncertain.h");
    let program = read("cobol/src/rmsolar_u.cob");
    let mut count = 0;
    for line in header
        .lines()
        .filter(|l| l.starts_with("int32_t rm_solar_"))
    {
        let Some(end) = line.find("_propagate(") else {
            continue;
        };
        let name = &line["int32_t rm_solar_".len()..end];
        assert!(
            program.contains(&format!("CALL \"rm_solar_{name}_propagate\"")),
            "{name}"
        );
        count += 1;
    }
    let entries: Vec<&str> = program
        .lines()
        .filter_map(|l| l.trim().strip_prefix("ENTRY \""))
        .collect();
    assert_eq!(
        entries.len(),
        count + 1,
        "one entry per function plus the note text"
    );
    for entry in entries {
        let name = entry.split('"').next().unwrap();
        assert!(name.ends_with("-U") && name.len() <= 31, "{name}");
    }
}

#[test]
fn the_page_shows_plain_first_and_uncertainty_later() {
    // Given the COBOL page, when the order is read, then the plain part has no uncertainty talk.
    let page = read("cobol/README.md");
    let quick = page.find("## Quick start").expect("quick start");
    let section = page
        .find("## Numbers with an uncertainty")
        .expect("section");
    assert!(quick < section);
    assert!(!page[..section].to_lowercase().contains("uncertain"));
    for needle in [
        "side by side",
        "RM-NOTE-TEXT-U",
        "note",
        "plain calls above do not change",
    ] {
        assert!(page[section..].contains(needle), "{needle}");
    }
}

#[test]
#[cfg(unix)]
fn the_example_and_the_reference_replay_run_with_cobc() {
    // Given cobc and the C archive, when the -U example and the reference replay run, then output and rows agree.
    let root = env!("CARGO_MANIFEST_DIR");
    let lib = format!("{root}/target/release/libricemath_solar_capi.a");
    let have_cobc = tool_present("cobc", "--version");
    if !have_cobc || !std::path::Path::new(&lib).exists() {
        eprintln!("skipped: cobc or the C archive is missing");
        return;
    }
    let out = format!("{root}/target/cobol-u-test");
    std::fs::create_dir_all(&out).expect("out folder");
    for (src, name) in [
        ("cobol/examples/uncertain_example.cob", "uexample"),
        ("cobol/tests/uncertain_reference.cob", "ureference"),
    ] {
        let exe = format!("{out}/{name}");
        let built = Command::new("cobc")
            .args([
                "-x",
                "-free",
                "-I",
                "cobol/copy",
                "-static",
                "-o",
                &exe,
                src,
            ])
            .args(["cobol/src/rmsolar_u.cob", &lib, "-ldl", "-lpthread", "-lm"])
            .current_dir(root)
            .status()
            .expect("cobc");
        assert!(built.success(), "{name} build");
        let mut run = Command::new(&exe);
        if name == "ureference" {
            run.arg("tests/data/uncertain_reference.tsv");
        }
        let output = run.current_dir(root).output().expect("run");
        assert!(output.status.success(), "{name} run");
        if name == "uexample" {
            let expected =
                std::fs::read(format!("{root}/cobol/examples/uncertain_example.expected"))
                    .expect("expected");
            assert_eq!(output.stdout, expected);
        }
    }
}

#[test]
#[cfg(unix)]
fn the_generator_output_is_current() {
    // Given the generator, when it runs with --check, then the generated COBOL files are current.
    if !tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "cobol/tools/gen_cobol.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("python3");
    assert!(status.success());
}
