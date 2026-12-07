//! Additional SVERIF property checks; independent numerical oracles remain separate.
mod common;

use ricemath_solar::{
    Error, Site, relative_air_mass, solar_position, spa_geocentric, spa_topocentric,
};

/// D2.5: twenty fresh instants must give exactly the same composed SPA result.
#[test]
fn position_equals_parts_at_twenty_fresh_instants() {
    let fixture = common::Table::read::<f64>();
    let function = fixture.col("function");
    let site = Site {
        pressure: 1013.25,
        ..Site::default()
    };
    for index in 0..20 {
        let jd = 2_451_777.125 + f64::from(index) * 19.03125;
        let delta_t = 62.75_f64;
        for row in fixture
            .rows
            .iter()
            .filter(|r| r[function] == "solar_position")
        {
            let args = common::args::<f64>(&fixture, row);
            assert!(
                args[0].to_bits() != jd.to_bits() || args[1].to_bits() != delta_t.to_bits(),
                "point already in fixtures"
            );
        }
        let geocentric = spa_geocentric(jd, delta_t).unwrap();
        let expected = spa_topocentric(&geocentric, &site).unwrap();
        assert_eq!(solar_position(jd, delta_t, &site).unwrap(), expected);
    }
}

/// D3.10 and D1.9: both public errors are reachable and have useful display text.
#[test]
fn both_error_variants_are_reachable() {
    let invalid = relative_air_mass(f64::NAN).unwrap_err();
    assert!(
        matches!(invalid, Error::InvalidInput { name: "zenith", reason } if !reason.is_empty())
    );
    assert!(invalid.to_string().starts_with("invalid"));
    let absent = relative_air_mass(95.0_f64).unwrap_err();
    assert!(matches!(absent, Error::NoValue { reason } if !reason.is_empty()));
    assert_ne!(absent.to_string(), "");
}

/// D4.19: independent calls in two threads retain every topocentric result field.
#[test]
fn position_is_repeatable_across_threads() {
    let run = || {
        solar_position(
            2_451_777.125,
            62.75,
            &Site {
                pressure: 1013.25,
                ..Site::default()
            },
        )
        .unwrap()
    };
    let first = run();
    assert_eq!(first, run());
    assert_eq!(first, std::thread::spawn(run).join().unwrap());
    assert_eq!(first, std::thread::spawn(run).join().unwrap());
}

/// Keep the shared O/X/P replay contract exercised for both caller types.
#[test]
fn air_mass_replays_both_types() {
    assert!(common::replay::<f64, _>("relative_air_mass", |_, a| relative_air_mass(a[0])).0 > 0);
    assert!(common::replay::<f32, _>("relative_air_mass", |_, a| relative_air_mass(a[0])).0 > 0);
}

/// D3.12: the zero-filled default site identifies its first invalid field.
#[test]
fn default_site_names_pressure() {
    assert!(matches!(
        solar_position(2_451_777.125, 62.75, &Site::default()),
        Err(Error::InvalidInput {
            name: "pressure",
            ..
        })
    ));
}

/// D4.17: every tracker orientation must use a half-open azimuth range.
#[test]
#[ignore = "SVERIF F1: tracker_surface returns the excluded azimuth endpoint"]
fn tracker_surface_azimuth_is_below_360() {
    let (_, azimuth) = ricemath_solar::geometry::tracker_surface(0.0_f64, 30.0, 180.0).unwrap();
    assert!((0.0..360.0).contains(&azimuth), "azimuth={azimuth}");
}

fn fresh_eval<T: ricemath_solar::Float>(name: &str, a: &[T]) -> Result<T, Error> {
    use ricemath_solar::{
        cell_temperature as c, decomposition as d, geometry as g, iam, transposition as t,
    };
    match name {
        "relative_air_mass" => relative_air_mass(a[0]),
        "absolute_air_mass" => g::absolute_air_mass(a[0], a[1]),
        "extraterrestrial_irradiance" => g::extraterrestrial_irradiance(a[0], a[1]),
        "cos_angle_of_incidence" => g::cos_angle_of_incidence(a[0], a[1], a[2], a[3]),
        "haurwitz_ghi" => ricemath_solar::haurwitz_ghi(a[0]),
        "clearness_index" => d::clearness_index(a[0], a[1], a[2]),
        "erbs_diffuse_fraction" => d::erbs_diffuse_fraction(a[0]),
        "isotropic_sky_diffuse" => t::isotropic_sky_diffuse(a[0], a[1]),
        "ground_diffuse" => t::ground_diffuse(a[0], a[1], a[2]),
        "ashrae_iam" => iam::ashrae_iam(a[0], a[1]),
        "martin_ruiz_iam" => iam::martin_ruiz_iam(a[0], a[1]),
        "faiman_temperature" => c::faiman_temperature(a[0], a[1], a[2], a[3], a[4]),
        "sandia_module_temperature" => c::sandia_module_temperature(a[0], a[1], a[2], a[3], a[4]),
        _ => panic!("unknown fresh function {name}"),
    }
}

fn check_fresh<T: ricemath_solar::Float>() {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    assert_eq!(table.rows.len(), 74);
    for row in &table.rows {
        let name = &row[table.col("function")];
        let args: Vec<T> = (1..=5)
            .filter_map(|i| common::opt(&row[table.col(&format!("a{i}"))]).map(T::from_f64))
            .collect();
        let actual = fresh_eval(name, &args).unwrap().to_f64();
        let oracle = common::num(&row[table.col("o")]);
        let k = common::num(
            &row[table.col(if T::MANTISSA_DIGITS == 53 {
                "k64"
            } else {
                "k32"
            })],
        );
        let bound = k * T::EPSILON.to_f64() * common::num(&row[table.col("scale")]);
        assert!(
            (actual - oracle).abs() <= bound,
            "{name} {args:?}: {actual} vs {oracle}, bound {bound}"
        );
        if let Some(upstream) = common::opt(&row[table.col("x")]) {
            assert!(
                (actual - upstream).abs() <= bound + (upstream - oracle).abs(),
                "route X {name}"
            );
        }
    }
}

/// Fresh route O and available X points use the shared replay inequality.
#[test]
fn fresh_points_both_types() {
    check_fresh::<f64>();
    check_fresh::<f32>();
}

/// The generator header and inputs remain independently traceable and fresh in both types.
#[test]
fn fresh_points_header_and_non_overlap() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let header = text.lines().next().unwrap();
    assert!(header.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(header.contains(" mpmath ") && header.contains(" upstream "));
    let fresh = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    for fixture in [common::Table::read::<f64>(), common::Table::read::<f32>()] {
        for row in &fresh.rows {
            let name = &row[fresh.col("function")];
            let inputs: Vec<f64> = (1..=5)
                .filter_map(|i| common::opt(&row[fresh.col(&format!("a{i}"))]))
                .collect();
            for old in fixture
                .rows
                .iter()
                .filter(|r| &r[fixture.col("function")] == name)
            {
                let args = common::args::<f32>(&fixture, old);
                let same32 = args.iter().map(|v| v.to_bits()).eq(inputs
                    .iter()
                    .map(|v| <f32 as ricemath_solar::Float>::from_f64(*v).to_bits()));
                let same64 = common::args::<f64>(&fixture, old)
                    .iter()
                    .map(|v| v.to_bits())
                    .eq(inputs.iter().map(|v| v.to_bits()));
                assert!(
                    !same32 && !same64,
                    "input already in {}: {name}",
                    fixture.name
                );
            }
        }
    }
}

/// Every checklist statement has a verdict/evidence row and the report has its grade footer.
#[test]
fn report_covers_checklist_and_followups() {
    let report = include_str!("../docs/sverif/report.md");
    for row in include_str!("../docs/sverif/dod.md")
        .lines()
        .filter(|s| s.starts_with("| D"))
    {
        let id = row.split('|').nth(1).unwrap().trim();
        let prefix = format!("| {id} |");
        let evidence = report.lines().find(|s| s.starts_with(&prefix)).unwrap();
        let columns: Vec<_> = evidence.split('|').collect();
        assert!(["yes", "no", "SKIPPED"].contains(&columns[2].trim()));
        assert!(!columns[3].trim().is_empty(), "{id}");
    }
    assert_eq!(
        report.lines().last().unwrap(),
        "SVERIF: C 2026-12-06 981513e701959ccc30f2e691c4a18d5c8549adc0"
    );
    let followups = include_str!("../docs/sverif/followups.md");
    assert_eq!(followups.matches("KEY_TAIL: SVERIF-FIX-").count(), 6);
    assert!(followups.contains("Finding F1 (C)"));
}
