//! Runnable README and guide examples and checks for the public function index.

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

/// Given the guide pages, when checked, then each has a runnable block and task guidance.
#[test]
fn guide_pages_have_sections_and_matching_tests() {
    let tests = include_str!("doc_examples.rs");
    for page in [
        "julian-day-from-calendar-date",
        "solar-position-spa",
        "air-mass-and-extraterrestrial-irradiance",
        "clear-sky-irradiance",
        "erbs-irradiance-decomposition",
        "irradiance-on-a-tilted-plane",
        "incidence-angle-modifiers",
        "photovoltaic-cell-temperature",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).unwrap();
        assert!(guide.lines().count() <= 70, "{page} exceeds 70 lines");
        for section in [
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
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
            assert!(
                function
                    .split_whitespace()
                    .collect::<String>()
                    .contains(&normalized_body)
            );
        }
    }
}

/// Given air-mass-and-extraterrestrial-irradiance.md, when its example runs, then its results and edge checks succeed.
#[test]
fn air_mass_and_extraterrestrial_irradiance_block_1() -> Result<(), ricemath_solar::Error> {
    use ricemath_solar::{
        Error, absolute_air_mass, cos_angle_of_incidence, extraterrestrial_irradiance,
        relative_air_mass,
    };
    let cosine = cos_angle_of_incidence(0.0_f64, 180.0, 0.0, 90.0)?;
    let relative = relative_air_mass(60.0_f64)?; // Apparent zenith, degrees.
    let absolute = absolute_air_mass(relative, 101_325.0)?; // Pressure, Pa.
    let extra = extraterrestrial_irradiance(1.0_f64, 1361.0)?; // Day of year; W/m².
    println!(
        "AOI cosine: {cosine}; relative AM: {relative}; absolute AM: {absolute}; DNI extra: {extra} W/m²"
    );
    assert_eq!(cosine, 1.0);
    assert!(absolute.is_finite() && extra > 0.0);
    assert!(matches!(
        relative_air_mass(180.0_f64),
        Err(Error::NoValue { .. })
    ));
    Ok::<(), Error>(())
}

/// Given clear-sky-irradiance.md, when its example runs, then its results and edge checks succeed.
#[test]
fn clear_sky_irradiance_block_1() -> Result<(), ricemath_solar::Error> {
    use ricemath_solar::{
        Error, absolute_air_mass, extraterrestrial_irradiance, haurwitz_ghi, ineichen_perez,
        relative_air_mass,
    };
    let zenith = 60.0_f64; // Apparent zenith, degrees from vertical.
    let am = absolute_air_mass(relative_air_mass(zenith)?, 101_325.0)?; // Pa.
    let extra = extraterrestrial_irradiance(1.0_f64, 1361.0)?; // Day; solar constant W/m².
    let ghi = haurwitz_ghi(zenith)?;
    let c = ineichen_perez(zenith, am, 3.0, 0.0, extra)?; // Linke turbidity; altitude m.
    println!(
        "Haurwitz GHI: {ghi} W/m²; Ineichen-Perez GHI: {}, DNI: {}, DHI: {} W/m²",
        c.ghi, c.dni, c.dhi
    );
    assert!(c.ghi.is_finite() && c.dni.is_finite() && c.dhi.is_finite());
    assert_eq!(haurwitz_ghi(90.0_f32)?, 0.0);
    assert_eq!(ineichen_perez(90.0_f64, am, 3.0, 0.0, extra)?.ghi, 0.0);
    Ok::<(), Error>(())
}

/// Given julian-day-from-calendar-date.md, when its example runs, then its results and edge checks succeed.
#[test]
fn julian_day_from_calendar_date_block_1() -> Result<(), ricemath_solar::Error> {
    use ricemath_solar::{Error, julian_day, unix_to_julian_day};
    let jd = julian_day(2000, 1, 1.5)?; // January 1 at noon, UT.
    let epoch = unix_to_julian_day(0.0)?; // Seconds since 1970-01-01 UTC.
    println!("Calendar JD: {jd} days; Unix epoch JD: {epoch} days");
    assert!(jd.is_finite() && epoch.is_finite());
    assert!(matches!(
        julian_day(2000, 1, 32.0),
        Err(Error::InvalidInput { .. })
    ));
    Ok::<(), Error>(())
}

/// Given solar-position-spa.md, when its example runs, then its results and edge checks succeed.
#[test]
fn solar_position_spa_block_1() -> Result<(), ricemath_solar::Error> {
    use ricemath_solar::{Error, Site, julian_day, spa_geocentric, spa_topocentric};
    let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?; // UT date.
    let site = Site {
        latitude: 39.742_476,
        longitude: -105.1786, // Degrees, north/east positive.
        elevation: 1830.14,
        pressure: 820.0, // Metres and millibar (hPa).
        temperature: 11.0,
        atmospheric_refraction: 0.5667, // Celsius and degrees.
    };
    let geo = spa_geocentric(jd, 67.0)?; // delta-T in seconds.
    let sun = spa_topocentric(&geo, &site)?;
    println!(
        "Zenith: {} deg; azimuth: {} deg; equation of time: {} min",
        sun.zenith, sun.azimuth, geo.equation_of_time
    );
    assert!((0.0..360.0).contains(&sun.azimuth));
    assert_eq!(sun, ricemath_solar::solar_position(jd, 67.0, &site)?);
    Ok::<(), Error>(())
}

/// Given README task links, when opening the guide index, then every task has a mapped page.
#[test]
fn guide_index_covers_readme_tasks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let (_, questions) = index.split_once("## Which function do I need?").unwrap();
    for link in readme.split("](docs/guide/").skip(1) {
        let target = link.split(')').next().unwrap();
        if target != "index.md" {
            assert!(index.contains(&format!("]({target})")), "unlisted {target}");
            assert!(questions.contains(&format!("]({target})")), "unmapped {target}");
        }
    }
}

/// Given README and all guide pages, when resolving their links, then every target exists locally.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let file = target.split('#').next().unwrap();
            assert!(!file.contains("://"), "nonlocal link in {}", page.display());
            let resolved = page.parent().unwrap().join(file);
            assert!(resolved.exists(), "{} links to {target}", page.display());
            assert!(resolved.canonicalize().unwrap().starts_with(root));
        }
    }
}
