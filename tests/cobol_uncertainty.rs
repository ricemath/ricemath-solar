//! The COBOL -U calls: the generated entries, the page order and (with cobc) the example and the replay.

use std::process::Command;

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
fn the_generator_output_is_current() {
    // Given the generator, when it runs with --check, then the generated COBOL files are current.
    let status = Command::new("python3")
        .args(["-I", "cobol/tools/gen_cobol.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("python3");
    assert!(status.success());
}
