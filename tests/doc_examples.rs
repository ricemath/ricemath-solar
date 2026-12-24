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

/// Given every README example with a printed result, when it is built and run, then its output equals the text block after it.
#[test]
fn readme_rust_blocks_match_tests() {
    use core::fmt::Write as _;
    let readme = include_str!("../README.md");
    let mut code = String::new();
    let mut expected: Vec<String> = Vec::new();
    for block in readme.split("```rust\n").skip(1) {
        let (body, rest) = block.split_once("```").unwrap();
        let Some(rest) = rest.strip_prefix("\n\nThe program prints:\n\n```text\n") else {
            continue;
        };
        let n = expected.len();
        expected.push(rest.split("```").next().unwrap().trim_end().to_string());
        if body.contains("fn main") {
            let body = body.replace("fn main", "pub fn main");
            let _ = writeln!(code, "mod m{n} {{\n{body}\n}}");
            let _ = writeln!(code, "fn e{n}() {{ let _ = m{n}::main(); }}");
        } else {
            let _ = writeln!(code, "fn e{n}() {{\n{body}\n}}");
        }
    }
    assert!(expected.len() > 50, "too few examples: {}", expected.len());
    code.push_str("fn main() {\n");
    for n in 0..expected.len() {
        let _ = writeln!(code, "println!(\"@@{n}\"); e{n}();");
    }
    code.push_str("}\n");

    let root = env!("CARGO_MANIFEST_DIR");
    let dir = std::path::Path::new(root).join("target/readme-examples");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"readme-examples\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[dependencies]\nricemath-solar = {{ path = \"{root}\" }}\n\n[workspace]\n"
    );
    std::fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    std::fs::write(dir.join("src/main.rs"), code).unwrap();
    let output = std::process::Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--offline"])
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", dir.join("out"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let parts: Vec<&str> = stdout.split("@@").skip(1).collect();
    assert_eq!(parts.len(), expected.len());
    for (n, part) in parts.iter().enumerate() {
        let got = part.split_once('\n').unwrap().1.trim_end();
        assert_eq!(got, expected[n], "example {n}");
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
                assert!(
                    readme.contains(&format!("| [`{name}`](#{name}) |")),
                    "missing {name}"
                );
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
        "sunrise-sunset-and-day-length",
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
            assert!(
                questions.contains(&format!("]({target})")),
                "unmapped {target}"
            );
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
            let prefix = "https://github.com/ricemath/ricemath-solar/blob/main/";
            if file.is_empty() {
                continue;
            }
            let resolved = if let Some(local) = file.strip_prefix(prefix) {
                // The Languages line links to pages of other languages, which other rows own.
                if text.lines().any(|line| {
                    line.starts_with("**Languages:**") && line.contains(&format!("]({file})"))
                }) {
                    continue;
                }
                root.join(local)
            } else if file.starts_with("https://") {
                continue;
            } else {
                assert!(!file.contains("://"), "nonlocal link in {}", page.display());
                page.parent().unwrap().join(file)
            };
            assert!(resolved.exists(), "{} links to {target}", page.display());
            assert!(resolved.canonicalize().unwrap().starts_with(root));
        }
    }
}

/// Given erbs-irradiance-decomposition.md, when its example runs, then its results and edge checks succeed.
#[test]
fn erbs_irradiance_decomposition_block_1() -> Result<(), ricemath_solar::Error> {
    use ricemath_solar::{Error, clearness_index, erbs, erbs_diffuse_fraction};
    let ghi = 500.0_f64; // W/m², measured global horizontal irradiance.
    let zenith = 60.0_f64; // Degrees from vertical.
    let extra = 1361.0_f64; // Extraterrestrial DNI, W/m², supplied for this example.
    let kt = clearness_index(ghi, zenith, extra)?;
    let fraction = erbs_diffuse_fraction(kt)?;
    let c = erbs(ghi, zenith, extra)?;
    println!("Clearness index: {kt}; diffuse fraction: {fraction}");
    println!("GHI: {}; DNI: {}; DHI: {} W/m²", c.ghi, c.dni, c.dhi);
    assert_eq!(c.ghi, ghi);
    assert!((c.dni * 0.5 + c.dhi - ghi).abs() < 1e-10);
    let horizon = erbs(ghi, 87.0, extra)?;
    assert_eq!(horizon.dni, 0.0);
    assert_eq!(horizon.dhi, ghi);
    assert!(matches!(
        erbs(-1.0_f64, zenith, extra),
        Err(Error::InvalidInput { .. })
    ));
    Ok::<(), Error>(())
}

/// Given irradiance-on-a-tilted-plane.md, when its example runs, then its results and edge checks succeed.
#[test]
fn irradiance_on_a_tilted_plane_block_1() -> Result<(), ricemath_solar::Error> {
    use ricemath_solar::{
        Error, beam_component, ground_diffuse, hay_davies_sky_diffuse, isotropic_sky_diffuse,
    };
    let tilt = 30.0_f64; // Degrees from horizontal.
    let azimuth = 180.0_f64; // Degrees eastward from north.
    let beam = beam_component(tilt, azimuth, 60.0, 180.0, 600.0)?;
    let ground = ground_diffuse(tilt, 500.0, 0.2)?; // GHI W/m²; albedo fraction.
    let isotropic = isotropic_sky_diffuse(tilt, 200.0)?; // DHI W/m².
    let hay = hay_davies_sky_diffuse(tilt, azimuth, 60.0, 180.0, 600.0, 200.0, 1361.0)?;
    println!(
        "Isotropic POA: {}; Hay-Davies POA: {} W/m²",
        beam + isotropic + ground,
        beam + hay + ground
    );
    assert!(beam + hay + ground > 0.0);
    assert_eq!(ground_diffuse(0.0_f64, 500.0, 0.2)?, 0.0);
    assert_eq!(isotropic_sky_diffuse(0.0_f64, 200.0)?, 200.0);
    assert_eq!(beam_component(180.0_f64, 0.0, 0.0, 0.0, 600.0)?, 0.0);
    Ok::<(), Error>(())
}

/// Given incidence-angle-modifiers.md, when its example runs, then its results and edge checks succeed.
#[test]
fn incidence_angle_modifiers_block_1() -> Result<(), ricemath_solar::Error> {
    use ricemath_solar::{Error, ashrae_iam, martin_ruiz_iam, physical_iam};
    let aoi = 60.0_f64; // Angle of incidence in degrees, not its cosine.
    let ashrae = ashrae_iam(aoi, 0.05)?;
    let martin_ruiz = martin_ruiz_iam(aoi, 0.16)?;
    let physical = physical_iam(aoi, 1.526, 4.0, 0.002)?; // n; extinction 1/m; thickness m.
    println!("IAM: ASHRAE {ashrae}; Martin-Ruiz {martin_ruiz}; physical {physical}");
    assert!((0.0..=1.0).contains(&physical));
    assert_eq!(ashrae_iam(0.0_f64, 0.05)?, 1.0);
    assert_eq!(martin_ruiz_iam(90.0_f64, 0.16)?, 0.0);
    assert_eq!(physical_iam(180.0_f64, 1.526, 4.0, 0.002)?, 0.0);
    assert!(matches!(
        martin_ruiz_iam(aoi, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    Ok::<(), Error>(())
}

/// Given photovoltaic-cell-temperature.md, when its example runs, then its results and edge checks succeed.
#[test]
fn photovoltaic_cell_temperature_block_1() -> Result<(), ricemath_solar::Error> {
    use ricemath_solar::{
        Error, faiman_temperature, pvsyst_temperature, sandia_cell_temperature,
        sandia_module_temperature,
    };
    let poa = 800.0_f64; // W/m² on the module plane.
    let air = 25.0_f64; // Ambient air temperature, °C.
    let wind = 2.0_f64; // m/s.
    let module = sandia_module_temperature(poa, air, wind, -3.56, -0.075)?;
    let cell = sandia_cell_temperature(poa, air, wind, -3.56, -0.075, 3.0)?;
    let faiman = faiman_temperature(poa, air, wind, 25.0, 6.84)?;
    let pvsyst = pvsyst_temperature(poa, air, wind, 29.0, 0.0, 0.2, 0.9)?;
    println!(
        "Sandia module: {module}; cell: {cell}; Faiman module: {faiman}; PVsyst cell: {pvsyst} °C"
    );
    assert!(cell > module);
    assert_eq!(faiman_temperature(0.0_f64, air, wind, 25.0, 6.84)?, air);
    assert!(matches!(
        faiman_temperature(poa, air, wind, 0.0, 6.84),
        Err(Error::InvalidInput { .. })
    ));
    Ok::<(), Error>(())
}

/// Module sources with their public module names, read as text for the scope checks below.
const MODULE_SOURCES: [(&str, &str); 11] = [
    ("time", include_str!("../src/time.rs")),
    ("spa_geocentric", include_str!("../src/spa_geocentric.rs")),
    ("spa_topocentric", include_str!("../src/spa_topocentric.rs")),
    ("position", include_str!("../src/position.rs")),
    ("geometry", include_str!("../src/geometry.rs")),
    ("clearsky", include_str!("../src/clearsky.rs")),
    ("decomposition", include_str!("../src/decomposition.rs")),
    ("delta_t", include_str!("../src/delta_t.rs")),
    ("transposition", include_str!("../src/transposition.rs")),
    ("iam", include_str!("../src/iam.rs")),
    (
        "cell_temperature",
        include_str!("../src/cell_temperature.rs"),
    ),
];

/// Returns (module, name, takes a type parameter) for each `pub fn` at the start of a line.
fn public_functions() -> Vec<(&'static str, String, bool)> {
    let mut found = Vec::new();
    for (module, source) in MODULE_SOURCES {
        for rest in source.split("\npub fn ").skip(1) {
            let end = rest.find(['(', '<']).unwrap();
            // The uncertain forms are described on their own page, not in the plain README count.
            if rest[..end].ends_with("_u") || rest[..end].ends_with("_propagate") {
                continue;
            }
            found.push((
                module,
                rest[..end].to_string(),
                rest[end..].starts_with('<'),
            ));
        }
    }
    found
}

/// Returns the function names re-exported at the crate root by `src/lib.rs`.
fn root_functions() -> Vec<String> {
    let root = include_str!("../src/lib.rs");
    let mut names = Vec::new();
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        if ["error::", "float::", "types::"]
            .iter()
            .any(|prefix| declaration.starts_with(prefix))
        {
            continue;
        }
        let (_, list) = declaration.split_once("::").unwrap();
        for name in list.trim_matches(['{', '}']).split(',') {
            let name = name.trim();
            if !name.is_empty() {
                names.push(name.to_string());
            }
        }
    }
    names
}

/// Given the crate modules, when the README scope is read, then 25 root and 30 module-path functions agree.
#[test]
fn readme_scope_matches_root_and_module_functions() {
    let readme = include_str!("../README.md");
    let lib = include_str!("../src/lib.rs");
    let functions = public_functions();
    let root = root_functions();
    assert_eq!(functions.len(), 55);
    assert_eq!(root.len(), 25);
    assert!(readme.contains("The crate has 55 public functions. The 25 functions"));
    assert!(readme.contains("The other 30 are reached by their module path only"));
    let table = readme
        .split("## Reach the other functions by module path")
        .nth(1)
        .unwrap()
        .split("\n## ")
        .next()
        .unwrap();
    for (module, name, _) in &functions {
        assert!(
            lib.contains(&format!("pub mod {module};")),
            "{module} is not public"
        );
        let in_root = root.contains(name);
        let row = table
            .lines()
            .find(|line| line.starts_with(&format!("| `{module}` |")));
        let in_table = row.is_some_and(|line| line.contains(&format!("`{name}`")));
        assert!(
            in_root != in_table,
            "{module}::{name}: root {in_root}, table {in_table}"
        );
    }
}

/// Given the six non-generic functions, when the README and Go docs are read, then both name them as f64-only.
#[test]
fn docs_name_the_six_f64_only_functions() {
    let readme = include_str!("../README.md");
    let go = include_str!("../docs/go.md");
    let mut f64_only: Vec<String> = public_functions()
        .into_iter()
        .filter(|(_, _, generic)| !generic)
        .map(|(_, name, _)| name)
        .collect();
    f64_only.sort();
    let expected = [
        "julian_day",
        "solar_position",
        "spa_geocentric",
        "spa_topocentric",
        "sun_rise_transit_set",
        "unix_to_julian_day",
    ];
    assert_eq!(f64_only, expected);
    let readme_line = readme
        .split("Six functions use `f64` only:")
        .nth(1)
        .unwrap()
        .split("The other 48 functions")
        .next()
        .unwrap();
    for name in expected {
        assert!(
            readme_line.contains(&format!("{name}`")),
            "README misses {name}"
        );
    }
    let go_line = go
        .split("Six functions take `float64` only")
        .nth(1)
        .unwrap()
        .split("are generic")
        .next()
        .unwrap();
    for name in [
        "`JulianDay`",
        "`UnixToJulianDay`",
        "`SpaGeocentric`",
        "`SpaTopocentric`",
        "`Position`",
        "`SunRiseTransitSet`",
    ] {
        assert!(go_line.contains(name), "docs/go.md misses {name}");
    }
    assert!(!go.contains("The 5 functions"));
}

/// Given the module path, when the f64-only module function is called, then it is reachable outside the root.
#[test]
fn module_path_function_is_reachable() {
    let site = ricemath_solar::Site {
        latitude: 39.742_476,
        longitude: -105.1786,
        pressure: 820.0,
        ..ricemath_solar::Site::default()
    };
    let jd = ricemath_solar::julian_day(2003, 10, 17.0).unwrap();
    let times = ricemath_solar::position::sun_rise_transit_set(jd, 67.0, &site);
    assert!(times.is_ok(), "{times:?}");
}

/// Given sunrise-sunset-and-day-length.md, when its example runs, then its results and edge checks succeed.
#[test]
fn sunrise_sunset_and_day_length_block_1() -> Result<(), ricemath_solar::Error> {
    use ricemath_solar::delta_t::delta_t;
    use ricemath_solar::position::{sun_rise_transit_set, sunset_hour_angle};
    use ricemath_solar::time::julian_day;
    use ricemath_solar::{Error, Site};
    let midnight = julian_day(2024, 6, 21.0)?; // 0h UT: the Julian day ends in .5.
    let dt = delta_t(2024.5_f64)?; // TT minus UT, seconds.
    let site = Site {
        latitude: 40.0,
        pressure: 1013.25, // Millibar (hPa).
        ..Site::default()
    };
    let t = sun_rise_transit_set(midnight, dt, &site)?;
    let half_day = sunset_hour_angle(40.0_f64, 23.44)?; // Degrees; declination in degrees.
    println!(
        "Sunrise {}; transit {}; sunset {} (UT days); half day {half_day} deg",
        t.sunrise, t.transit, t.sunset
    );
    assert!(t.sunrise < t.transit && t.transit < t.sunset);
    assert_eq!(sunset_hour_angle(80.0_f64, 23.44)?, 180.0);
    let polar = Site {
        latitude: 80.0,
        ..site
    };
    assert!(matches!(
        sun_rise_transit_set(midnight, dt, &polar),
        Err(Error::NoValue { .. })
    ));
    Ok::<(), Error>(())
}
