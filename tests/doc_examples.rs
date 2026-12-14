//! Runnable README and guide examples and checks for the public function index.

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
    for link in readme.split("/blob/main/docs/guide/").skip(1) {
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
        // The Languages line links to the pages of other languages, which other rows own.
        let text: String = text
            .lines()
            .filter(|line| !line.starts_with("**Languages:**"))
            .collect::<Vec<_>>()
            .join("\n");
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let file = target.split('#').next().unwrap();
            let base = "https://github.com/ricemath/ricemath-solar/blob/main/";
            if file.starts_with("https://justanyone.com")
                || file == "https://github.com/ricemath/ricemath-solar/issues"
            {
                continue;
            }
            let resolved = match file.strip_prefix(base) {
                Some(local) => root.join(local),
                None => {
                    assert!(!file.contains("://"), "nonlocal link in {}", page.display());
                    page.parent().unwrap().join(file)
                }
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
const MODULE_SOURCES: [(&str, &str); 10] = [
    ("time", include_str!("../src/time.rs")),
    ("spa_geocentric", include_str!("../src/spa_geocentric.rs")),
    ("spa_topocentric", include_str!("../src/spa_topocentric.rs")),
    ("position", include_str!("../src/position.rs")),
    ("geometry", include_str!("../src/geometry.rs")),
    ("clearsky", include_str!("../src/clearsky.rs")),
    ("decomposition", include_str!("../src/decomposition.rs")),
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

/// Given the crate modules, when the README scope is read, then 25 root and 29 module-path functions agree.
#[test]
fn readme_scope_matches_root_and_module_functions() {
    let readme = include_str!("../README.md");
    let lib = include_str!("../src/lib.rs");
    let functions = public_functions();
    let root = root_functions();
    assert_eq!(functions.len(), 54);
    assert_eq!(root.len(), 25);
    assert!(readme.contains("The crate has 54 public functions. The 25 functions"));
    assert!(readme.contains("The other 29 are reached by their module path only"));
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

// BEGIN README EXAMPLES
mod readme_examples {
    //! Tested copies of the README examples. Each prints through a shared buffer.

    use core::cell::RefCell;
    use core::fmt::Write as _;
    use ricemath_solar::Error;

    thread_local! {
        static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    /// Appends a line to the buffer, as `println!` does for the README text.
    macro_rules! println {
        ($($arg:tt)*) => {{
            OUT.with(|out| writeln!(out.borrow_mut(), $($arg)*).unwrap());
        }};
    }

    /// README example for `quick_start`.
    fn ex_quick_start() -> Result<(), Error> {
        use ricemath_solar::{Error, Site, julian_day, solar_position};
        let site = Site {
            latitude: 39.742_476,
            longitude: -105.1786,
            pressure: 820.0,
            ..Site::default()
        };
        let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
        let sun = solar_position(jd, 67.0, &site)?;
        println!(
            "Zenith: {:.3} deg, azimuth: {:.3} deg",
            sun.zenith, sun.azimuth
        );
        Ok::<(), Error>(())
    }

    /// README example for `quick_start_error`.
    fn ex_quick_start_error() -> Result<(), Error> {
        use ricemath_solar::{Error, julian_day};
        match julian_day(2003, 13, 1.0) {
            Ok(jd) => println!("Julian day: {jd}"),
            Err(error) => println!("Error: {error}"),
        }
        Ok::<(), Error>(())
    }

    /// README example for `julian_day`.
    fn ex_julian_day() -> Result<(), Error> {
        use ricemath_solar::{Error, julian_day};
        let jd = julian_day(2000, 1, 1.5)?;
        println!("Julian day: {jd}");
        Ok::<(), Error>(())
    }

    /// README example for `unix_to_julian_day`.
    fn ex_unix_to_julian_day() -> Result<(), Error> {
        use ricemath_solar::{Error, unix_to_julian_day};
        let jd = unix_to_julian_day(1_000_000_000.0)?;
        println!("Julian day: {jd}");
        Ok::<(), Error>(())
    }

    /// README example for `spa_geocentric`.
    fn ex_spa_geocentric() -> Result<(), Error> {
        use ricemath_solar::{Error, julian_day, spa_geocentric};
        let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
        let g = spa_geocentric(jd, 67.0)?;
        println!("Distance: {:.6} AU", g.radius_vector);
        println!("Equation of time: {:.3} min", g.equation_of_time);
        Ok::<(), Error>(())
    }

    /// README example for `spa_topocentric`.
    fn ex_spa_topocentric() -> Result<(), Error> {
        use ricemath_solar::{Error, Site, julian_day, spa_geocentric, spa_topocentric};
        let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
        let site = Site {
            latitude: 39.742_476,
            longitude: -105.1786,
            pressure: 820.0,
            ..Site::default()
        };
        let g = spa_geocentric(jd, 67.0)?;
        let t = spa_topocentric(&g, &site)?;
        println!("Zenith: {:.3} deg, azimuth: {:.3} deg", t.zenith, t.azimuth);
        Ok::<(), Error>(())
    }

    /// README example for `solar_position`.
    fn ex_solar_position() -> Result<(), Error> {
        use ricemath_solar::{Error, Site, julian_day, solar_position};
        let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
        let site = Site {
            latitude: 39.742_476,
            longitude: -105.1786,
            pressure: 820.0,
            ..Site::default()
        };
        let t = solar_position(jd, 67.0, &site)?;
        println!("Zenith: {:.3} deg, azimuth: {:.3} deg", t.zenith, t.azimuth);
        Ok::<(), Error>(())
    }

    /// README example for `sun_rise_transit_set`.
    fn ex_sun_rise_transit_set() -> Result<(), Error> {
        use ricemath_solar::position::sun_rise_transit_set;
        use ricemath_solar::{Error, Site, julian_day};
        let jd = julian_day(2003, 10, 17.0)?;
        let site = Site {
            latitude: 39.742_476,
            longitude: -105.1786,
            pressure: 820.0,
            ..Site::default()
        };
        let times = sun_rise_transit_set(jd, 67.0, &site)?;
        println!("Sunrise: {:.3}", times.sunrise);
        println!("Transit: {:.3}", times.transit);
        println!("Sunset: {:.3}", times.sunset);
        Ok::<(), Error>(())
    }

    /// README example for `hour_angle`.
    fn ex_hour_angle() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::position::hour_angle;
        let h = hour_angle(18.0_f64, -105.0, 14.2)?;
        println!("Hour angle: {h} deg");
        Ok::<(), Error>(())
    }

    /// README example for `analytic_sun_position`.
    fn ex_analytic_sun_position() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::position::analytic_sun_position;
        let (zenith, azimuth) = analytic_sun_position(40.0_f64, 10.0, 30.0)?;
        println!("Zenith: {zenith:.3} deg, azimuth: {azimuth:.3} deg");
        Ok::<(), Error>(())
    }

    /// README example for `sunset_hour_angle`.
    fn ex_sunset_hour_angle() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::position::sunset_hour_angle;
        let h = sunset_hour_angle(40.0_f64, 10.0)?;
        println!("Sunset hour angle: {h:.3} deg");
        Ok::<(), Error>(())
    }

    /// README example for `daily_extraterrestrial_horizontal`.
    fn ex_daily_extraterrestrial_horizontal() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::position::daily_extraterrestrial_horizontal;
        let h = daily_extraterrestrial_horizontal(40.0_f64, 10.0, 1361.0)?;
        println!("Daily energy: {h:.1} Wh/m2");
        Ok::<(), Error>(())
    }

    /// README example for `cos_angle_of_incidence`.
    fn ex_cos_angle_of_incidence() -> Result<(), Error> {
        use ricemath_solar::{Error, cos_angle_of_incidence};
        let c = cos_angle_of_incidence(30.0_f64, 180.0, 40.0, 170.0)?;
        println!("Cosine of AOI: {c:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `relative_air_mass`.
    fn ex_relative_air_mass() -> Result<(), Error> {
        use ricemath_solar::{Error, relative_air_mass};
        let m = relative_air_mass(60.0_f64)?;
        println!("Relative air mass: {m:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `absolute_air_mass`.
    fn ex_absolute_air_mass() -> Result<(), Error> {
        use ricemath_solar::{Error, absolute_air_mass};
        let m = absolute_air_mass(2.0_f64, 101_325.0)?;
        println!("Absolute air mass: {m:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `extraterrestrial_irradiance`.
    fn ex_extraterrestrial_irradiance() -> Result<(), Error> {
        use ricemath_solar::{Error, extraterrestrial_irradiance};
        let e = extraterrestrial_irradiance(172.0_f64, 1361.0)?;
        println!("Irradiance: {e:.2} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `tracker_ideal_rotation`.
    fn ex_tracker_ideal_rotation() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::geometry::tracker_ideal_rotation;
        let r = tracker_ideal_rotation(40.0_f64, 100.0, 0.0, 180.0)?;
        println!("Rotation: {r:.3} deg");
        Ok::<(), Error>(())
    }

    /// README example for `tracker_rotation`.
    fn ex_tracker_rotation() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::geometry::tracker_rotation;
        let r = tracker_rotation(40.0_f64, 100.0, 0.0, 180.0, 60.0, 0.4, true)?;
        println!("Rotation: {r:.3} deg");
        Ok::<(), Error>(())
    }

    /// README example for `tracker_surface`.
    fn ex_tracker_surface() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::geometry::tracker_surface;
        let (tilt, azimuth) = tracker_surface(20.0_f64, 0.0, 180.0)?;
        println!("Tilt: {tilt:.3} deg, azimuth: {azimuth:.3} deg");
        Ok::<(), Error>(())
    }

    /// README example for `profile_angle`.
    fn ex_profile_angle() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::geometry::profile_angle;
        let p = profile_angle(40.0_f64, 100.0, 180.0)?;
        println!("Profile angle: {p:.3} deg");
        Ok::<(), Error>(())
    }

    /// README example for `masking_angle`.
    fn ex_masking_angle() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::geometry::masking_angle;
        let m = masking_angle(30.0_f64, 0.4, 1.0)?;
        println!("Masking angle: {m:.3} deg");
        Ok::<(), Error>(())
    }

    /// README example for `row_shaded_fraction`.
    fn ex_row_shaded_fraction() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::geometry::row_shaded_fraction;
        let f = row_shaded_fraction(30.0_f64, 30.0, 0.4)?;
        println!("Shaded fraction: {f:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `masked_sky_view_factor`.
    fn ex_masked_sky_view_factor() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::geometry::masked_sky_view_factor;
        let f = masked_sky_view_factor(30.0_f64, 10.0)?;
        println!("Sky view factor: {f:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `haurwitz_ghi`.
    fn ex_haurwitz_ghi() -> Result<(), Error> {
        use ricemath_solar::{Error, haurwitz_ghi};
        let ghi = haurwitz_ghi(40.0_f64)?;
        println!("GHI: {ghi:.1} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `ineichen_perez`.
    fn ex_ineichen_perez() -> Result<(), Error> {
        use ricemath_solar::{Error, ineichen_perez};
        let c = ineichen_perez(40.0_f64, 1.3, 3.0, 0.0, 1361.0)?;
        println!(
            "GHI: {:.1}, DNI: {:.1}, DHI: {:.1} W/m2",
            c.ghi, c.dni, c.dhi
        );
        Ok::<(), Error>(())
    }

    /// README example for `clearness_index`.
    fn ex_clearness_index() -> Result<(), Error> {
        use ricemath_solar::{Error, clearness_index};
        let kt = clearness_index(500.0_f64, 60.0, 1361.0)?;
        println!("Clearness index: {kt:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `erbs_diffuse_fraction`.
    fn ex_erbs_diffuse_fraction() -> Result<(), Error> {
        use ricemath_solar::{Error, erbs_diffuse_fraction};
        let f = erbs_diffuse_fraction(0.4_f64)?;
        println!("Diffuse fraction: {f:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `erbs`.
    fn ex_erbs() -> Result<(), Error> {
        use ricemath_solar::{Error, erbs};
        let c = erbs(500.0_f64, 60.0, 1361.0)?;
        println!(
            "GHI: {:.1}, DNI: {:.1}, DHI: {:.1} W/m2",
            c.ghi, c.dni, c.dhi
        );
        Ok::<(), Error>(())
    }

    /// README example for `boland_diffuse_fraction`.
    fn ex_boland_diffuse_fraction() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::decomposition::boland_diffuse_fraction;
        let f = boland_diffuse_fraction(0.4_f64, 8.6, 0.6)?;
        println!("Diffuse fraction: {f:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `boland`.
    fn ex_boland() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::decomposition::boland;
        let c = boland(500.0_f64, 60.0, 1361.0, 8.6, 0.6)?;
        println!(
            "GHI: {:.1}, DNI: {:.1}, DHI: {:.1} W/m2",
            c.ghi, c.dni, c.dhi
        );
        Ok::<(), Error>(())
    }

    /// README example for `orgill_hollands_diffuse_fraction`.
    fn ex_orgill_hollands_diffuse_fraction() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::decomposition::orgill_hollands_diffuse_fraction;
        let f = orgill_hollands_diffuse_fraction(0.4_f64)?;
        println!("Diffuse fraction: {f:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `orgill_hollands`.
    fn ex_orgill_hollands() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::decomposition::orgill_hollands;
        let c = orgill_hollands(500.0_f64, 60.0, 1361.0)?;
        println!(
            "GHI: {:.1}, DNI: {:.1}, DHI: {:.1} W/m2",
            c.ghi, c.dni, c.dhi
        );
        Ok::<(), Error>(())
    }

    /// README example for `closure_dni`.
    fn ex_closure_dni() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::decomposition::closure_dni;
        let dni = closure_dni(500.0_f64, 150.0, 60.0)?;
        println!("DNI: {dni:.1} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `closure_ghi`.
    fn ex_closure_ghi() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::decomposition::closure_ghi;
        let ghi = closure_ghi(700.0_f64, 150.0, 60.0)?;
        println!("GHI: {ghi:.1} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `closure_dhi`.
    fn ex_closure_dhi() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::decomposition::closure_dhi;
        let dhi = closure_dhi(500.0_f64, 700.0, 60.0)?;
        println!("DHI: {dhi:.1} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `clearsky_index`.
    fn ex_clearsky_index() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::decomposition::clearsky_index;
        let k = clearsky_index(450.0_f64, 600.0, 1.1)?;
        println!("Clear-sky index: {k:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `isotropic_sky_diffuse`.
    fn ex_isotropic_sky_diffuse() -> Result<(), Error> {
        use ricemath_solar::{Error, isotropic_sky_diffuse};
        let d = isotropic_sky_diffuse(30.0_f64, 150.0)?;
        println!("Sky diffuse: {d:.2} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `ground_diffuse`.
    fn ex_ground_diffuse() -> Result<(), Error> {
        use ricemath_solar::{Error, ground_diffuse};
        let g = ground_diffuse(30.0_f64, 500.0, 0.2)?;
        println!("Ground diffuse: {g:.2} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `beam_component`.
    fn ex_beam_component() -> Result<(), Error> {
        use ricemath_solar::{Error, beam_component};
        let b = beam_component(30.0_f64, 180.0, 40.0, 170.0, 700.0)?;
        println!("Beam: {b:.2} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `hay_davies_sky_diffuse`.
    fn ex_hay_davies_sky_diffuse() -> Result<(), Error> {
        use ricemath_solar::{Error, hay_davies_sky_diffuse};
        let d = hay_davies_sky_diffuse(30.0_f64, 180.0, 40.0, 170.0, 700.0, 150.0, 1361.0)?;
        println!("Sky diffuse: {d:.2} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `reindl_sky_diffuse`.
    fn ex_reindl_sky_diffuse() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::transposition::reindl_sky_diffuse;
        let d = reindl_sky_diffuse(30.0_f64, 180.0, 40.0, 170.0, 700.0, 690.0, 150.0, 1361.0)?;
        println!("Sky diffuse: {d:.2} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `klucher_sky_diffuse`.
    fn ex_klucher_sky_diffuse() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::transposition::klucher_sky_diffuse;
        let d = klucher_sky_diffuse(30.0_f64, 180.0, 40.0, 170.0, 690.0, 150.0)?;
        println!("Sky diffuse: {d:.2} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `king_sky_diffuse`.
    fn ex_king_sky_diffuse() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::transposition::king_sky_diffuse;
        let d = king_sky_diffuse(30.0_f64, 40.0, 690.0, 150.0)?;
        println!("Sky diffuse: {d:.2} W/m2");
        Ok::<(), Error>(())
    }

    /// README example for `ashrae_iam`.
    fn ex_ashrae_iam() -> Result<(), Error> {
        use ricemath_solar::{Error, ashrae_iam};
        let m = ashrae_iam(40.0_f64, 0.05)?;
        println!("IAM: {m:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `martin_ruiz_iam`.
    fn ex_martin_ruiz_iam() -> Result<(), Error> {
        use ricemath_solar::{Error, martin_ruiz_iam};
        let m = martin_ruiz_iam(40.0_f64, 0.16)?;
        println!("IAM: {m:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `physical_iam`.
    fn ex_physical_iam() -> Result<(), Error> {
        use ricemath_solar::{Error, physical_iam};
        let m = physical_iam(40.0_f64, 1.526, 4.0, 0.002)?;
        println!("IAM: {m:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `schlick_iam`.
    fn ex_schlick_iam() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::iam::schlick_iam;
        let m = schlick_iam(40.0_f64)?;
        println!("IAM: {m:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `sapm_iam`.
    fn ex_sapm_iam() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::iam::sapm_iam;
        let b = [1.0_f64, -0.002, 3.0e-4, -1.2e-5, 2.0e-7, -1.3e-9];
        let m = sapm_iam(40.0_f64, &b)?;
        println!("IAM: {m:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `table_iam`.
    fn ex_table_iam() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::iam::table_iam;
        let angles = [0.0_f64, 30.0, 60.0, 90.0];
        let values = [1.0_f64, 0.99, 0.9, 0.0];
        let m = table_iam(45.0, &angles, &values)?;
        println!("IAM: {m:.4}");
        Ok::<(), Error>(())
    }

    /// README example for `sandia_module_temperature`.
    fn ex_sandia_module_temperature() -> Result<(), Error> {
        use ricemath_solar::{Error, sandia_module_temperature};
        let t = sandia_module_temperature(800.0_f64, 20.0, 2.0, -3.47, -0.0594)?;
        println!("Module: {t:.2} C");
        Ok::<(), Error>(())
    }

    /// README example for `sandia_cell_temperature`.
    fn ex_sandia_cell_temperature() -> Result<(), Error> {
        use ricemath_solar::{Error, sandia_cell_temperature};
        let t = sandia_cell_temperature(800.0_f64, 20.0, 2.0, -3.47, -0.0594, 3.0)?;
        println!("Cell: {t:.2} C");
        Ok::<(), Error>(())
    }

    /// README example for `faiman_temperature`.
    fn ex_faiman_temperature() -> Result<(), Error> {
        use ricemath_solar::{Error, faiman_temperature};
        let t = faiman_temperature(800.0_f64, 20.0, 2.0, 25.0, 6.84)?;
        println!("Module: {t:.2} C");
        Ok::<(), Error>(())
    }

    /// README example for `pvsyst_temperature`.
    fn ex_pvsyst_temperature() -> Result<(), Error> {
        use ricemath_solar::{Error, pvsyst_temperature};
        let t = pvsyst_temperature(800.0_f64, 20.0, 2.0, 29.0, 0.0, 0.15, 0.9)?;
        println!("Cell: {t:.2} C");
        Ok::<(), Error>(())
    }

    /// README example for `ross_temperature`.
    fn ex_ross_temperature() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::cell_temperature::ross_temperature;
        let t = ross_temperature(800.0_f64, 20.0, 45.0)?;
        println!("Cell: {t:.2} C");
        Ok::<(), Error>(())
    }

    /// README example for `noct_simple_temperature`.
    fn ex_noct_simple_temperature() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::cell_temperature::noct_simple_temperature;
        let t = noct_simple_temperature(800.0_f64, 20.0, 45.0, 0.15, 0.9)?;
        println!("Cell: {t:.2} C");
        Ok::<(), Error>(())
    }

    /// README example for `generic_linear_temperature`.
    fn ex_generic_linear_temperature() -> Result<(), Error> {
        use ricemath_solar::Error;
        use ricemath_solar::cell_temperature::generic_linear_temperature;
        let t = generic_linear_temperature(800.0_f64, 20.0, 2.0, 25.0, 6.84, 0.15, 0.9)?;
        println!("Cell: {t:.2} C");
        Ok::<(), Error>(())
    }

    /// README example for `from_f64`.
    fn ex_from_f64() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", <f32 as Float>::from_f64(16_777_217.0));
        Ok::<(), Error>(())
    }

    /// README example for `to_f64`.
    fn ex_to_f64() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::to_f64(0.5_f32));
        Ok::<(), Error>(())
    }

    /// README example for `abs`.
    fn ex_abs() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::abs(-2.5_f64));
        Ok::<(), Error>(())
    }

    /// README example for `min`.
    fn ex_min() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::min(3.0_f64, 2.0));
        Ok::<(), Error>(())
    }

    /// README example for `max`.
    fn ex_max() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::max(3.0_f64, 2.0));
        Ok::<(), Error>(())
    }

    /// README example for `floor`.
    fn ex_floor() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::floor(2.7_f64));
        Ok::<(), Error>(())
    }

    /// README example for `sqrt`.
    fn ex_sqrt() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::sqrt(2.0_f64));
        Ok::<(), Error>(())
    }

    /// README example for `powf`.
    fn ex_powf() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::powf(2.0_f64, 10.0));
        Ok::<(), Error>(())
    }

    /// README example for `exp`.
    fn ex_exp() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::exp(1.0_f64));
        Ok::<(), Error>(())
    }

    /// README example for `exp_m1`.
    fn ex_exp_m1() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::exp_m1(1.0e-10_f64));
        Ok::<(), Error>(())
    }

    /// README example for `ln`.
    fn ex_ln() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::ln(10.0_f64));
        Ok::<(), Error>(())
    }

    /// README example for `ln_1p`.
    fn ex_ln_1p() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::ln_1p(1.0e-10_f64));
        Ok::<(), Error>(())
    }

    /// README example for `sin`.
    fn ex_sin() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::sin(0.5_f64));
        Ok::<(), Error>(())
    }

    /// README example for `cos`.
    fn ex_cos() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::cos(0.5_f64));
        Ok::<(), Error>(())
    }

    /// README example for `tan`.
    fn ex_tan() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::tan(0.5_f64));
        Ok::<(), Error>(())
    }

    /// README example for `asin`.
    fn ex_asin() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::asin(0.5_f64));
        Ok::<(), Error>(())
    }

    /// README example for `acos`.
    fn ex_acos() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::acos(0.5_f64));
        Ok::<(), Error>(())
    }

    /// README example for `atan`.
    fn ex_atan() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::atan(1.0_f64));
        Ok::<(), Error>(())
    }

    /// README example for `atan2`.
    fn ex_atan2() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::atan2(1.0_f64, -1.0));
        Ok::<(), Error>(())
    }

    /// README example for `radians`.
    fn ex_radians() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::radians(180.0_f64));
        Ok::<(), Error>(())
    }

    /// README example for `degrees`.
    fn ex_degrees() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::degrees(1.0_f64));
        Ok::<(), Error>(())
    }

    /// README example for `is_nan`.
    fn ex_is_nan() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::is_nan(f64::NAN));
        Ok::<(), Error>(())
    }

    /// README example for `is_finite`.
    fn ex_is_finite() -> Result<(), Error> {
        use ricemath_solar::{Error, Float};
        println!("{}", Float::is_finite(1.0_f64 / 3.0));
        Ok::<(), Error>(())
    }

    /// Type of one example function.
    type Example = fn() -> Result<(), Error>;

    /// Every example, in README order.
    const EXAMPLES: &[Example] = &[
        ex_quick_start,
        ex_quick_start_error,
        ex_julian_day,
        ex_unix_to_julian_day,
        ex_spa_geocentric,
        ex_spa_topocentric,
        ex_solar_position,
        ex_sun_rise_transit_set,
        ex_hour_angle,
        ex_analytic_sun_position,
        ex_sunset_hour_angle,
        ex_daily_extraterrestrial_horizontal,
        ex_cos_angle_of_incidence,
        ex_relative_air_mass,
        ex_absolute_air_mass,
        ex_extraterrestrial_irradiance,
        ex_tracker_ideal_rotation,
        ex_tracker_rotation,
        ex_tracker_surface,
        ex_profile_angle,
        ex_masking_angle,
        ex_row_shaded_fraction,
        ex_masked_sky_view_factor,
        ex_haurwitz_ghi,
        ex_ineichen_perez,
        ex_clearness_index,
        ex_erbs_diffuse_fraction,
        ex_erbs,
        ex_boland_diffuse_fraction,
        ex_boland,
        ex_orgill_hollands_diffuse_fraction,
        ex_orgill_hollands,
        ex_closure_dni,
        ex_closure_ghi,
        ex_closure_dhi,
        ex_clearsky_index,
        ex_isotropic_sky_diffuse,
        ex_ground_diffuse,
        ex_beam_component,
        ex_hay_davies_sky_diffuse,
        ex_reindl_sky_diffuse,
        ex_klucher_sky_diffuse,
        ex_king_sky_diffuse,
        ex_ashrae_iam,
        ex_martin_ruiz_iam,
        ex_physical_iam,
        ex_schlick_iam,
        ex_sapm_iam,
        ex_table_iam,
        ex_sandia_module_temperature,
        ex_sandia_cell_temperature,
        ex_faiman_temperature,
        ex_pvsyst_temperature,
        ex_ross_temperature,
        ex_noct_simple_temperature,
        ex_generic_linear_temperature,
        ex_from_f64,
        ex_to_f64,
        ex_abs,
        ex_min,
        ex_max,
        ex_floor,
        ex_sqrt,
        ex_powf,
        ex_exp,
        ex_exp_m1,
        ex_ln,
        ex_ln_1p,
        ex_sin,
        ex_cos,
        ex_tan,
        ex_asin,
        ex_acos,
        ex_atan,
        ex_atan2,
        ex_radians,
        ex_degrees,
        ex_is_nan,
        ex_is_finite,
    ];

    /// Given the README examples, when each runs, then its printed text equals the block after it.
    #[test]
    fn readme_examples_print_their_results() {
        let readme = include_str!("../README.md");
        let source: String = include_str!("doc_examples.rs").split_whitespace().collect();
        let mut shown = Vec::new();
        for block in readme.split("```rust\n").skip(1) {
            let (code, rest) = block.split_once("```\n").unwrap();
            let rest = rest.trim_start().strip_prefix("Printed result:").unwrap();
            let rest = rest.trim_start().strip_prefix("```text\n").unwrap();
            shown.push((code, rest.split_once("```").unwrap().0));
        }
        assert_eq!(shown.len(), EXAMPLES.len());
        let mut failures = String::new();
        for (i, ((code, expected), run)) in shown.iter().zip(EXAMPLES).enumerate() {
            let flat: String = code.split_whitespace().collect();
            if !source.contains(&flat) {
                writeln!(failures, "@@{i} code differs @@end").unwrap();
            }
            OUT.with(|out| out.borrow_mut().clear());
            let result = run();
            let actual = OUT.with(|out| out.borrow().clone());
            if result.is_err() || actual != *expected {
                writeln!(failures, "@@{i}\n{actual}@@end {result:?}").unwrap();
            }
        }
        assert!(failures.is_empty(), "{failures}");
    }
}
// END README EXAMPLES
