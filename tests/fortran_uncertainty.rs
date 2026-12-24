//! The Fortran user page order and the generated Fortran module (proved without a Fortran compiler).

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("read")
}

#[test]
fn the_page_shows_plain_first_and_uncertainty_later() {
    // Given the Fortran page, when the order is read, then the plain part has no uncertainty talk.
    let page = read("fortran/README.md");
    let quick = page.find("## Quick start").expect("quick start");
    let section = page
        .find("## Numbers with an uncertainty")
        .expect("section");
    let release = page.find("## Release notes").expect("release notes");
    assert!(quick < section && section < release);
    assert!(!page[..section].to_lowercase().contains("uncertain"));
    let part = &page[section..release];
    for needle in [
        "side by side",
        "rm_solar_note_text",
        "note",
        "plain calls above do not change",
    ] {
        assert!(part.contains(needle), "{needle}");
    }
}

#[test]
fn every_propagate_function_has_a_generic() {
    // Given the C header, when the module is read, then each _propagate function has a generic.
    let header = read("capi/include/ricemath_solar_uncertain.h");
    let module = read("fortran/src/ricemath_solar_uncertain.f90");
    let mut count = 0;
    for line in header
        .lines()
        .filter(|l| l.starts_with("int32_t rm_solar_"))
    {
        let Some(end) = line.find("_propagate(") else {
            continue;
        };
        let name = &line["int32_t ".len()..end];
        count += 1;
        assert!(
            module.contains(&format!(
                "interface {name}\n    procedure :: {name}\n    module procedure {name}_measured\n"
            )),
            "{name}"
        );
    }
    assert!(count >= 50, "{count}");
}
