//! Runnable README examples and checks that the public function index stays complete.

/// Given the README quick start, when run through root imports, then it returns a solar position.
#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_solar::Error> {
    use ricemath_solar::{Error, Site, julian_day, solar_position};
    let site = Site {
        latitude: 39.742_476,
        longitude: -105.1786,
        pressure: 820.0,
        ..Site::default()
    };
    let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
    let sun = solar_position(jd, 67.0, &site)?;
    assert!(sun.zenith.is_finite() && (0.0..360.0).contains(&sun.azimuth));
    Ok::<(), Error>(())
}

/// Given the documented block, when compared with its test, then both contain the same Rust body.
#[test]
fn readme_rust_blocks_match_tests() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let body = block.split("```").next().unwrap();
        let normalized = body.split_whitespace().collect::<String>();
        assert!(
            tests
                .split_whitespace()
                .collect::<String>()
                .contains(&normalized)
        );
    }
}

/// Given root function re-exports, when reading the README index, then every function has a row.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        if declaration.starts_with("error::")
            || declaration.starts_with("float::")
            || declaration.starts_with("types::")
        {
            continue;
        }
        let (_, names) = declaration.split_once("::").unwrap();
        for name in names.trim_matches(['{', '}']).split(',') {
            let name = name.trim();
            if !name.is_empty() {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}

/// Given the four guide pages, when checked, then each has a runnable block and task guidance.
#[test]
fn guide_pages_have_sections_and_matching_tests() {
    let tests = include_str!("doc_examples.rs");
    let normalized_tests = tests.split_whitespace().collect::<String>();
    for page in [
        "julian-day-from-calendar-date",
        "solar-position-spa",
        "air-mass-and-extraterrestrial-irradiance",
        "clear-sky-irradiance",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).unwrap();
        assert!(guide.lines().count() <= 70, "{page} exceeds 70 lines");
        for section in ["## Inputs", "## Handle errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(guide.contains(section), "{page} lacks {section}");
        }
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "{page} needs one complete example");
        for (index, block) in blocks.iter().enumerate() {
            let body = block.split("```").next().unwrap();
            let name = format!("{}_block_{}", page.replace('-', "_"), index + 1);
            let function = tests.split(&format!("fn {name}()")).nth(1).unwrap();
            let function = function.split("\n}\n").next().unwrap();
            let normalized_body = body.split_whitespace().collect::<String>();
            assert!(function.split_whitespace().collect::<String>().contains(&normalized_body));
            assert!(normalized_tests.contains(&normalized_body));
        }
    }
}
