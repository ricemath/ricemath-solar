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

fn pick<T>(field: &str, pair: (T, T), first: &str) -> T {
    if field == first { pair.0 } else { pair.1 }
}

fn component<T: Copy>(field: &str, c: &ricemath_solar::Components<T>) -> T {
    match field {
        "ghi" => c.ghi,
        "dni" => c.dni,
        _ => c.dhi,
    }
}

fn fresh_eval<T: ricemath_solar::Float>(name: &str, field: &str, a: &[T]) -> Result<T, Error> {
    use ricemath_solar::{
        cell_temperature as c, decomposition as d, geometry as g, iam, position as p,
        transposition as t,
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
        "ross_temperature" => c::ross_temperature(a[0], a[1], a[2]),
        "noct_simple_temperature" => c::noct_simple_temperature(a[0], a[1], a[2], a[3], a[4]),
        "generic_linear_temperature" => {
            c::generic_linear_temperature(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
        }
        "boland_diffuse_fraction" => d::boland_diffuse_fraction(a[0], a[1], a[2]),
        "boland" => d::boland(a[0], a[1], a[2], a[3], a[4]).map(|r| component(field, &r)),
        "orgill_hollands_diffuse_fraction" => d::orgill_hollands_diffuse_fraction(a[0]),
        "orgill_hollands" => d::orgill_hollands(a[0], a[1], a[2]).map(|r| component(field, &r)),
        "closure_dni" => d::closure_dni(a[0], a[1], a[2]),
        "closure_ghi" => d::closure_ghi(a[0], a[1], a[2]),
        "closure_dhi" => d::closure_dhi(a[0], a[1], a[2]),
        "clearsky_index" => d::clearsky_index(a[0], a[1], a[2]),
        "tracker_ideal_rotation" => g::tracker_ideal_rotation(a[0], a[1], a[2], a[3]),
        "tracker_rotation" => {
            g::tracker_rotation(a[0], a[1], a[2], a[3], a[4], a[5], a[6] != T::ZERO)
        }
        "tracker_surface" => g::tracker_surface(a[0], a[1], a[2]).map(|r| pick(field, r, "tilt")),
        "profile_angle" => g::profile_angle(a[0], a[1], a[2]),
        "masking_angle" => g::masking_angle(a[0], a[1], a[2]),
        "row_shaded_fraction" => g::row_shaded_fraction(a[0], a[1], a[2]),
        "masked_sky_view_factor" => g::masked_sky_view_factor(a[0], a[1]),
        "schlick_iam" => iam::schlick_iam(a[0]),
        "sapm_iam" => iam::sapm_iam(a[0], &[a[1], a[2], a[3], a[4], a[5], a[6]]),
        "table_iam" => iam::table_iam(a[0], &a[1..6], &a[6..11]),
        "hour_angle" => p::hour_angle(a[0], a[1], a[2]),
        "analytic_sun_position" => {
            p::analytic_sun_position(a[0], a[1], a[2]).map(|r| pick(field, r, "zenith"))
        }
        "sunset_hour_angle" => p::sunset_hour_angle(a[0], a[1]),
        "daily_extraterrestrial_horizontal" => {
            p::daily_extraterrestrial_horizontal(a[0], a[1], a[2])
        }
        "reindl_sky_diffuse" => {
            t::reindl_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
        }
        "klucher_sky_diffuse" => t::klucher_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5]),
        "king_sky_diffuse" => t::king_sky_diffuse(a[0], a[1], a[2], a[3]),
        _ => panic!("unknown fresh function {name}"),
    }
}

/// `sun_rise_transit_set` is f64 only: the SunTimes field as a fraction of the day.
fn sun_times_field(field: &str, a: &[f64]) -> f64 {
    let site = Site {
        latitude: a[2],
        longitude: a[3],
        elevation: a[4],
        pressure: a[5],
        temperature: a[6],
        atmospheric_refraction: a[7],
    };
    let times = ricemath_solar::position::sun_rise_transit_set(a[0], a[1], &site).unwrap();
    match field {
        "transit" => times.transit,
        "sunrise" => times.sunrise,
        _ => times.sunset,
    }
}

/// The 29 functions outside the original 25 (docs/sverif/report.md, F3).
const EXTENDED: [&str; 29] = [
    "ross_temperature",
    "noct_simple_temperature",
    "generic_linear_temperature",
    "boland_diffuse_fraction",
    "boland",
    "orgill_hollands_diffuse_fraction",
    "orgill_hollands",
    "closure_dni",
    "closure_ghi",
    "closure_dhi",
    "clearsky_index",
    "tracker_ideal_rotation",
    "tracker_rotation",
    "tracker_surface",
    "profile_angle",
    "masking_angle",
    "row_shaded_fraction",
    "masked_sky_view_factor",
    "schlick_iam",
    "sapm_iam",
    "table_iam",
    "sun_rise_transit_set",
    "hour_angle",
    "analytic_sun_position",
    "sunset_hour_angle",
    "daily_extraterrestrial_horizontal",
    "reindl_sky_diffuse",
    "klucher_sky_diffuse",
    "king_sky_diffuse",
];

fn fresh_args(table: &common::Table, row: &[String]) -> Vec<f64> {
    (1..=11)
        .filter_map(|i| common::opt(&row[table.col(&format!("a{i}"))]))
        .collect()
}

fn check_fresh<T: ricemath_solar::Float>() -> usize {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    assert_eq!(table.rows.len(), 484);
    let mut checked = 0;
    let mut failures = Vec::new();
    for row in &table.rows {
        let name = &row[table.col("function")];
        let field = &row[table.col("field")];
        let inputs = fresh_args(&table, row);
        let args: Vec<T> = inputs.iter().map(|v| T::from_f64(*v)).collect();
        let actual = if name == "sun_rise_transit_set" {
            if T::MANTISSA_DIGITS != 53 {
                continue;
            }
            sun_times_field(field, &inputs)
        } else {
            fresh_eval(name, field, &args)
                .unwrap_or_else(|e| panic!("{name} {field} {args:?}: {e}"))
                .to_f64()
        };
        let oracle = common::num(&row[table.col("o")]);
        let k = common::num(
            &row[table.col(if T::MANTISSA_DIGITS == 53 {
                "k64"
            } else {
                "k32"
            })],
        );
        let bound = k * T::EPSILON.to_f64() * common::num(&row[table.col("scale")]);
        if (actual - oracle).abs() > bound {
            failures.push(format!(
                "{name} {field} {args:?}: {actual} vs {oracle}, bound {bound}"
            ));
        }
        if let Some(upstream) = common::opt(&row[table.col("x")]) {
            assert!(
                (actual - upstream).abs() <= bound + (upstream - oracle).abs(),
                "route X {name}"
            );
        }
        checked += 1;
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    checked
}

/// D2.7, D2.9, D2.12, D2.14: each extended function has its count of new points per field.
#[test]
fn extended_fresh_point_counts() {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    for name in EXTENDED {
        let rows: Vec<_> = table
            .rows
            .iter()
            .filter(|r| r[table.col("function")] == name)
            .collect();
        let need = if [
            "tracker_ideal_rotation",
            "tracker_rotation",
            "tracker_surface",
            "profile_angle",
            "masking_angle",
            "row_shaded_fraction",
            "masked_sky_view_factor",
        ]
        .contains(&name)
        {
            15
        } else {
            10
        };
        let mut fields: Vec<&str> = rows
            .iter()
            .map(|r| r[table.col("field")].as_str())
            .collect();
        fields.sort_unstable();
        fields.dedup();
        assert!(!fields.is_empty(), "{name} has no fresh point");
        for field in fields {
            let n = rows
                .iter()
                .filter(|r| r[table.col("field")] == field)
                .count();
            assert!(n >= need, "{name} {field}: {n} points, need {need}");
        }
    }
}

/// The input tuples of an extended data file (`tests/data`, read only) for one function.
fn data_inputs(stem: &str, name: &str) -> Vec<Vec<f64>> {
    let path = format!("{}/tests/data/{stem}.tsv", env!("CARGO_MANIFEST_DIR"));
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut lines = text.lines().filter(|s| !s.starts_with('#')).peekable();
    let header: Vec<String> = if lines.peek().is_some_and(|s| s.starts_with("function")) {
        lines.next().unwrap().split('\t').map(String::from).collect()
    } else {
        ["function", "a1", "a2", "a3", "error"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect()
    };
    lines
        .map(|s| s.split('\t').collect::<Vec<_>>())
        .filter(|c| c[0] == name)
        .map(|c| {
            header
                .iter()
                .zip(&c)
                .filter(|(h, v)| {
                    h.starts_with('a') && h[1..].parse::<u32>().is_ok() && **v != "-"
                })
                .map(|(_, v)| v.parse::<f64>().unwrap())
                .collect()
        })
        .collect()
}

/// D2 non-overlap for the extended functions: no fresh tuple is a `tests/data` input tuple,
/// before or after rounding to f32.
#[test]
fn extended_fresh_points_are_new() {
    let stems = [
        "cell_temperature_more",
        "closure",
        "decomposition_more",
        "iam_more",
        "row_shading",
        "sun_geometry",
        "sun_times",
        "tracker",
        "transposition_more",
    ];
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    for name in EXTENDED {
        let mut old = Vec::new();
        for stem in stems {
            old.extend(data_inputs(stem, name));
            old.extend(data_inputs(&format!("{stem}_f32"), name));
        }
        for row in table.rows.iter().filter(|r| r[table.col("function")] == name) {
            let inputs = fresh_args(&table, row);
            let round = |v: &[f64]| -> Vec<u32> {
                v.iter()
                    .map(|x| <f32 as ricemath_solar::Float>::from_f64(*x).to_bits())
                    .collect()
            };
            for previous in &old {
                assert!(previous != &inputs, "{name}: {inputs:?} in tests/data");
                assert!(round(previous) != round(&inputs), "{name}: f32 overlap");
            }
        }
    }
}

/// Fresh route O and available X points use the shared replay inequality.
#[test]
fn fresh_points_both_types() {
    assert_eq!(check_fresh::<f64>(), 484);
    assert_eq!(check_fresh::<f32>(), 454);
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
            let inputs = fresh_args(&fresh, row);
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
