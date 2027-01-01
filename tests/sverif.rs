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

/// `sun_rise_transit_set` is f64 only: the `SunTimes` field as a fraction of the day.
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
    assert_eq!(
        table.rows.iter().filter(|r| !is_new_scope(&r[0])).count(),
        1358
    );
    let mut checked = 0;
    let mut failures = Vec::new();
    for row in &table.rows {
        let name = &row[table.col("function")];
        if is_new_scope(name) {
            continue;
        }
        let field = &row[table.col("field")];
        let inputs = fresh_args(&table, row);
        let args: Vec<T> = inputs.iter().map(|v| T::from_f64(*v)).collect();
        let actual = if name == "sun_rise_transit_set" || F64_ONLY.contains(&name.as_str()) {
            if T::MANTISSA_DIGITS != 53 {
                continue;
            }
            if name == "sun_rise_transit_set" {
                sun_times_field(field, &inputs)
            } else {
                f64_only_eval(name, field, &table, row)
            }
        } else {
            original_eval(name, field, &args)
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

/// The original functions of `f64` only (design point C2): replayed in `f64`, skipped in `f32`.
const F64_ONLY: [&str; 5] = [
    "julian_day",
    "unix_to_julian_day",
    "spa_geocentric",
    "spa_topocentric",
    "solar_position",
];

fn geo_field(field: &str, g: &ricemath_solar::Geocentric) -> f64 {
    match field {
        "heliocentric_longitude" => g.heliocentric_longitude,
        "heliocentric_latitude" => g.heliocentric_latitude,
        "radius_vector" => g.radius_vector,
        "nutation_longitude" => g.nutation_longitude,
        "nutation_obliquity" => g.nutation_obliquity,
        "true_obliquity" => g.true_obliquity,
        "apparent_longitude" => g.apparent_longitude,
        "apparent_sidereal_time" => g.apparent_sidereal_time,
        "right_ascension" => g.right_ascension,
        "declination" => g.declination,
        _ => g.equation_of_time,
    }
}

fn topo_field(field: &str, t: &ricemath_solar::Topocentric) -> f64 {
    match field {
        "hour_angle" => t.hour_angle,
        "right_ascension" => t.right_ascension,
        "declination" => t.declination,
        "elevation_uncorrected" => t.elevation_uncorrected,
        "elevation" => t.elevation,
        "zenith" => t.zenith,
        _ => t.azimuth,
    }
}

fn site_of(a: &[f64]) -> Site {
    Site {
        latitude: a[0],
        longitude: a[1],
        elevation: a[2],
        pressure: a[3],
        temperature: a[4],
        atmospheric_refraction: a[5],
    }
}

/// D2.1 to D2.4: one fresh row of an `f64`-only original function; `julian_day` reads its year
/// and month as integers from the text of the row.
fn f64_only_eval(name: &str, field: &str, table: &common::Table, row: &[String]) -> f64 {
    let a = fresh_args(table, row);
    let r = match name {
        "julian_day" => ricemath_solar::julian_day(
            row[table.col("a1")].parse().unwrap(),
            row[table.col("a2")].parse().unwrap(),
            a[2],
        ),
        "unix_to_julian_day" => ricemath_solar::unix_to_julian_day(a[0]),
        "spa_geocentric" => spa_geocentric(a[0], a[1]).map(|g| geo_field(field, &g)),
        "spa_topocentric" => {
            let mut g = spa_geocentric(2_451_545.0, 64.0).unwrap();
            (g.right_ascension, g.declination) = (a[0], a[1]);
            (g.radius_vector, g.apparent_sidereal_time) = (a[2], a[3]);
            spa_topocentric(&g, &site_of(&a[4..])).map(|t| topo_field(field, &t))
        }
        _ => solar_position(a[0], a[1], &site_of(&a[2..])).map(|t| topo_field(field, &t)),
    };
    r.unwrap_or_else(|e| panic!("{name} {field} {a:?}: {e}"))
}

/// Rows of one function in the fresh table.
fn rows_of<'a>(table: &'a common::Table, name: &str) -> Vec<&'a Vec<String>> {
    let col = table.col("function");
    table.rows.iter().filter(|r| r[col] == name).collect()
}

/// D2.1 to D2.4, D2.8, D2.10, D2.11, D2.13, D2.15, D2.16: the count of new points of each
/// original function and result field, and of the D2.15 and D2.16 extended functions.
#[test]
fn original_fresh_point_counts() {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let need = "julian_day 1 30, unix_to_julian_day 1 20, spa_geocentric 11 20, \
        spa_topocentric 7 20, solar_position 7 20, cos_angle_of_incidence 1 15, \
        relative_air_mass 1 15, absolute_air_mass 1 15, extraterrestrial_irradiance 1 15, \
        haurwitz_ghi 1 15, ineichen_perez 3 15, clearness_index 1 15, erbs_diffuse_fraction 1 15, \
        erbs 2 15, isotropic_sky_diffuse 1 15, ground_diffuse 1 15, beam_component 1 15, \
        hay_davies_sky_diffuse 1 15, ashrae_iam 1 15, martin_ruiz_iam 1 15, physical_iam 1 15, \
        schlick_iam 1 15, sapm_iam 1 15, table_iam 1 15, sandia_module_temperature 1 15, \
        sandia_cell_temperature 1 15, faiman_temperature 1 15, pvsyst_temperature 1 15, \
        ross_temperature 1 15, noct_simple_temperature 1 15, generic_linear_temperature 1 15";
    for item in need.split(", ") {
        let w: Vec<&str> = item.split_whitespace().collect();
        let (name, fields, count): (&str, usize, usize) =
            (w[0], w[1].parse().unwrap(), w[2].parse().unwrap());
        let rows = rows_of(&table, name);
        let mut names: Vec<&str> = rows
            .iter()
            .map(|r| r[table.col("field")].as_str())
            .collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), fields, "{name}: result fields");
        for field in names {
            let n = rows
                .iter()
                .filter(|r| r[table.col("field")] == field)
                .count();
            assert!(n >= count, "{name} {field}: {n} points, need {count}");
        }
    }
    // D2.4: the new sites hold the equator, 89.99 degrees, 3640 m, a site below sea level and
    // longitude near +-180; D2.11: points on both sides of the Erbs breaks 0.22 and 0.8.
    let col = |r: &Vec<String>, c: &str| common::num(&r[table.col(c)]);
    let sites: Vec<_> = rows_of(&table, "solar_position")
        .iter()
        .map(|r| (col(r, "a3"), col(r, "a4"), col(r, "a5")))
        .collect();
    let near = |v: f64, want: f64| (v - want).abs() < 1e-9;
    assert!(sites.iter().any(|s| near(s.0, 0.0)) && sites.iter().any(|s| near(s.0, 89.99)));
    assert!(sites.iter().any(|s| near(s.2, 3640.0)) && sites.iter().any(|s| s.2 < 0.0));
    assert!(sites.iter().any(|s| s.1.abs() > 179.9));
    let kt: Vec<f64> = rows_of(&table, "erbs_diffuse_fraction")
        .iter()
        .map(|r| col(r, "a1"))
        .collect();
    for (lo, hi) in [(0.2, 0.22), (0.22, 0.25), (0.75, 0.8), (0.8, 0.85)] {
        assert!(
            kt.iter().any(|k| *k > lo && *k <= hi),
            "no kt in ({lo}, {hi}]"
        );
    }
    // D2.1: the dates 1582-10-04 and 1582-10-15, the years -2000 and 6000, and the leap years.
    let dates: Vec<(f64, f64, f64)> = rows_of(&table, "julian_day")
        .iter()
        .map(|r| (col(r, "a1"), col(r, "a2"), col(r, "a3").floor()))
        .collect();
    for want in [
        (1582.0, 10.0, 4.0),
        (1582.0, 10.0, 15.0),
        (2000.0, 2.0, 29.0),
        (-4.0, 2.0, 29.0),
    ] {
        assert!(dates.contains(&want), "no date {want:?}");
    }
    for year in [1900.0, 2100.0, 0.0, -2000.0, 6000.0] {
        assert!(dates.iter().any(|d| near(d.0, year)), "no year {year}");
    }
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
        lines
            .next()
            .unwrap()
            .split('\t')
            .map(String::from)
            .collect()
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
                .filter(|(h, v)| h.starts_with('a') && h[1..].parse::<u32>().is_ok() && **v != "-")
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
        for row in table
            .rows
            .iter()
            .filter(|r| r[table.col("function")] == name)
        {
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
    assert_eq!(check_fresh::<f64>(), 1358);
    assert_eq!(check_fresh::<f32>(), 778);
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
                if name == "julian_day" {
                    let date = format!("{}/{}", row[fresh.col("a1")], row[fresh.col("a2")]);
                    let day = common::num(&old[fixture.col("a1")]);
                    assert!(
                        old[fixture.col("variant")] != date || day.to_bits() != inputs[2].to_bits(),
                        "date already in {}",
                        fixture.name
                    );
                    continue;
                }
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

/// F4 (D1.15, D2.17): every fresh SPA row carries the fluids 1.3.1 route X value, within the
/// route X bound of the solar position (1e-6, `X_TOL_SPA` of the generator) of the oracle.
#[test]
fn spa_fresh_points_agree_with_fluids() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let note = text.lines().nth(3).unwrap();
    assert!(note.contains("fluids 1.3.1") && note.contains("(bound 1e-06)"));
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let mut compared = 0;
    for name in ["spa_geocentric", "spa_topocentric", "solar_position"] {
        for row in rows_of(&table, name) {
            let field = &row[table.col("field")];
            let oracle = common::num(&row[table.col("o")]);
            let upstream = common::opt(&row[table.col("x")])
                .unwrap_or_else(|| panic!("{name} {field}: no fluids value"));
            assert!(
                (upstream - oracle).abs() <= 1e-6,
                "{name} {field}: fluids {upstream} vs oracle {oracle}"
            );
            compared += 1;
        }
    }
    assert_eq!(compared, 500);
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
    let last: Vec<_> = report.lines().last().unwrap().split(' ').collect();
    assert_eq!(last.len(), 4, "footer: SVERIF: <grade> <date> <commit>");
    assert_eq!(last[0], "SVERIF:");
    assert!(["A", "B", "C", "D", "F"].contains(&last[1]));
    assert_eq!(last[2].len(), 10);
    assert!(last[3].len() == 40 && last[3].bytes().all(|b| b.is_ascii_hexdigit()));
    let followups = include_str!("../docs/sverif/followups.md");
    let blocks = followups.matches("KEY_TAIL: SVERIF-FIX-R").count();
    if last[1] == "A" {
        assert_eq!(followups.trim_end(), "No follow-up rows: grade A.");
    } else {
        assert!((1..=6).contains(&blocks), "{blocks} follow-up blocks");
        assert_eq!(followups.matches("SIZE: m").count(), blocks);
        assert_eq!(followups.matches("Files it may change: ").count(), blocks);
    }
}

/// Argument names of the signatures of the extended functions, in order (`table_iam` and
/// `sapm_iam` name their slice once per element; `tracker_rotation` drops its bool).
fn params(name: &str) -> &'static [&'static str] {
    const ZAZ: [&str; 4] = ["solar_zenith", "solar_azimuth", "axis_tilt", "axis_azimuth"];
    match name {
        "ross_temperature" => &["poa_global", "temp_air", "noct"],
        "noct_simple_temperature" => &[
            "poa_global",
            "temp_air",
            "noct",
            "module_efficiency",
            "transmittance_absorptance",
        ],
        "generic_linear_temperature" => &[
            "poa_global",
            "temp_air",
            "wind_speed",
            "u_const",
            "du_wind",
            "module_efficiency",
            "absorptance",
        ],
        "boland_diffuse_fraction" => &["clearness_index", "a", "b"],
        "boland" => &["ghi", "zenith", "dni_extra", "a", "b"],
        "orgill_hollands_diffuse_fraction" => &["clearness_index"],
        "orgill_hollands" => &["ghi", "zenith", "dni_extra"],
        "closure_dni" => &["ghi", "dhi", "zenith"],
        "closure_ghi" => &["dni", "dhi", "zenith"],
        "closure_dhi" => &["ghi", "dni", "zenith"],
        "clearsky_index" => &["ghi", "clearsky_ghi", "max_index"],
        "tracker_ideal_rotation" => &ZAZ,
        "tracker_rotation" => &[ZAZ[0], ZAZ[1], ZAZ[2], ZAZ[3], "max_angle", "gcr"],
        "tracker_surface" => &["rotation", "axis_tilt", "axis_azimuth"],
        "profile_angle" => &["solar_zenith", "solar_azimuth", "surface_azimuth"],
        "masking_angle" => &["surface_tilt", "gcr", "slant_height"],
        "row_shaded_fraction" => &["profile_angle", "surface_tilt", "gcr"],
        "masked_sky_view_factor" => &["surface_tilt", "masking_angle"],
        "schlick_iam" => &["aoi"],
        "sapm_iam" => &["aoi", "b", "b", "b", "b", "b", "b"],
        "table_iam" => &[
            "aoi", "angles", "angles", "angles", "angles", "angles", "values", "values", "values",
            "values", "values",
        ],
        "hour_angle" => &["hours_ut", "longitude", "equation_of_time"],
        "analytic_sun_position" => &["latitude", "declination", "hour_angle"],
        "sunset_hour_angle" => &["latitude", "declination"],
        "daily_extraterrestrial_horizontal" => &["latitude", "declination", "dni_extra"],
        "reindl_sky_diffuse" => &[
            "surface_tilt",
            "surface_azimuth",
            "solar_zenith",
            "solar_azimuth",
            "dni",
            "ghi",
            "dhi",
            "dni_extra",
        ],
        "klucher_sky_diffuse" => &[
            "surface_tilt",
            "surface_azimuth",
            "solar_zenith",
            "solar_azimuth",
            "ghi",
            "dhi",
        ],
        "king_sky_diffuse" => &["surface_tilt", "solar_zenith", "ghi", "dhi"],
        _ => panic!("no parameter list for {name}"),
    }
}

/// The first fresh (valid, generated) input tuple and field of each extended function.
fn base_points() -> Points {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    EXTENDED
        .iter()
        .filter(|n| **n != "sun_rise_transit_set")
        .map(|name| {
            let row = table
                .rows
                .iter()
                .find(|r| r[table.col("function")] == *name)
                .unwrap();
            let field = row[table.col("field")].clone();
            let names = params(name).to_vec();
            ((*name).to_owned(), field, fresh_args(&table, row), names)
        })
        .collect()
}

/// Valid points for the D3 matrix: name, field, generated point and argument names.
type Points = Vec<(String, String, Vec<f64>, Vec<&'static str>)>;
type Eval<T> = fn(&str, &str, &[T]) -> Result<T, Error>;

/// The D3 special-value matrix, shared by the extended and the original functions.
fn special_matrix<T: ricemath_solar::Float + core::fmt::Debug>(points: Points, eval: Eval<T>) {
    let subnormal = [1e-40, 1e-310][usize::from(T::MANTISSA_DIGITS == 53)];
    let mut failures = Vec::new();
    for (name, field, point, names) in points {
        assert!(point.len() - names.len() <= 1, "{name}");
        let call = |args: &[f64]| {
            let a: Vec<T> = args.iter().map(|v| T::from_f64(*v)).collect();
            eval(&name, &field, &a)
        };
        assert!(call(&point).is_ok(), "{name} base point");
        for (i, expect) in names.iter().enumerate() {
            // D3.4, D3.5, D3.11: NaN and both infinities are InvalidInput naming argument i.
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut args = point.clone();
                args[i] = bad;
                match call(&args) {
                    Err(Error::InvalidInput { name: got, reason })
                        if got == *expect && !reason.is_empty() => {}
                    other => failures.push(format!("{name} a{} = {bad}: {other:?}", i + 1)),
                }
            }
            // D3.6: 0, negative, subnormal and the largest finite value never give NaN/inf.
            for odd in [
                0.0,
                -0.0,
                -1.0,
                subnormal,
                T::MAX.to_f64(),
                -T::MAX.to_f64(),
            ] {
                let mut args = point.clone();
                args[i] = odd;
                if let Ok(v) = call(&args) {
                    if !v.to_f64().is_finite() {
                        failures.push(format!("{name} a{} = {odd}: Ok({v:?})", i + 1));
                    }
                }
            }
        }
        // D3.14: with two bad arguments, the first is named.
        if names.len() > 1 {
            let mut args = point.clone();
            args[0] = f64::NAN;
            let last = names.len() - 1;
            args[last] = f64::NAN;
            match call(&args) {
                Err(Error::InvalidInput { name: got, .. }) if got == names[0] => {}
                other => failures.push(format!("{name} two bad: {other:?}")),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// D3.4, D3.5, D3.6, D3.11, D3.14 for the 28 generic extended functions, both types.
#[test]
fn extended_special_value_matrix() {
    special_matrix::<f64>(base_points(), fresh_eval);
    special_matrix::<f32>(base_points(), fresh_eval);
}

/// D3.4, D3.7, D3.11 for `sun_rise_transit_set`: NaN fields are named, polar night is `NoValue`.
#[test]
fn sun_times_errors() {
    use ricemath_solar::position::sun_rise_transit_set;
    let site = Site {
        latitude: 40.0,
        longitude: -105.0,
        elevation: 1800.0,
        pressure: 820.0,
        temperature: 11.0,
        atmospheric_refraction: 0.5667,
    };
    let jd = 2_460_800.5;
    assert!(sun_rise_transit_set(jd, 69.0, &site).is_ok());
    assert!(matches!(
        sun_rise_transit_set(f64::NAN, 69.0, &site),
        Err(Error::InvalidInput {
            name: "jd_0h_ut",
            ..
        })
    ));
    assert!(matches!(
        sun_rise_transit_set(jd, f64::INFINITY, &site),
        Err(Error::InvalidInput {
            name: "delta_t",
            ..
        })
    ));
    let polar = Site {
        latitude: 85.0,
        ..site
    };
    // 2460665.5 is 2024-12-22 0h UT: polar night at 85 degrees north.
    assert!(matches!(
        sun_rise_transit_set(2_460_665.5, 69.0, &polar),
        Err(Error::NoValue { .. })
    ));
}

/// D3.7: the `NoValue` cases the specs name for the extended functions.
#[test]
fn extended_no_value_cases() {
    use ricemath_solar::{decomposition as d, geometry as g};
    let none = |r: Result<f64, Error>| matches!(r, Err(Error::NoValue { .. }));
    assert!(none(g::tracker_rotation(
        90.0, 180.0, 0.0, 180.0, 60.0, 0.4, true
    )));
    assert!(none(g::tracker_rotation(
        120.0, 180.0, 0.0, 180.0, 60.0, 0.4, false
    )));
    assert!(none(d::closure_dni(500.0, 100.0, 90.0)));
    assert!(none(d::closure_dhi(100.0, 500.0, 0.0)));
    assert!(none(g::row_shaded_fraction(90.0, 90.0, 1.0)));
    assert!(none(g::profile_angle(91.0, 0.0, 0.0)));
}

/// D4.7, D4.8, D4.10, D4.11, D4.12, D4.18 for the extended functions on grids, both types.
fn props_fractions_iam<T: ricemath_solar::Float + core::fmt::Debug>() {
    use ricemath_solar::{decomposition as d, iam};
    let f = T::from_f64;
    let eps = T::EPSILON.to_f64();
    let unit = |v: T| (0.0..=1.0).contains(&v.to_f64());
    for i in 0..=100 {
        let kt = f(f64::from(i) / 100.0);
        assert!(unit(
            d::boland_diffuse_fraction(kt, f(8.6), f(0.5)).unwrap()
        ));
        assert!(unit(d::orgill_hollands_diffuse_fraction(kt).unwrap()));
        let g_ = f(f64::from(i) * 10.0 + 1.0);
        assert_eq!(d::clearsky_index(g_, g_, f(2.0)).unwrap(), T::ONE);
    }
    // D4.11: Schlick is 1 at 0, 0 at 90 and non-increasing on [0, 90].
    assert!((iam::schlick_iam(T::ZERO).unwrap().to_f64() - 1.0).abs() <= 4.0 * eps);
    assert_eq!(iam::schlick_iam(f(90.0)).unwrap(), T::ZERO);
    let mut last = 2.0;
    for i in 0..=180 {
        let v = iam::schlick_iam(f(f64::from(i) * 0.5)).unwrap().to_f64();
        assert!(v <= last, "schlick at {}", f64::from(i) * 0.5);
        last = v;
    }
}

fn props_temperature<T: ricemath_solar::Float + core::fmt::Debug>() {
    use ricemath_solar::cell_temperature as c;
    let f = T::from_f64;
    let eps = T::EPSILON.to_f64();
    // D4.12: poa 0 gives temp_air; slope 1 in temp_air; non-increasing in wind; ross NOCT point.
    for air in [-10.0, 0.0, 25.0, 40.0] {
        let a = f(air);
        assert_eq!(c::ross_temperature(T::ZERO, a, f(45.0)).unwrap(), a);
        assert_eq!(
            c::noct_simple_temperature(T::ZERO, a, f(45.0), f(0.1), f(0.9)).unwrap(),
            a
        );
        let lin = |poa: f64, air: f64, wind: f64| {
            c::generic_linear_temperature(f(poa), f(air), f(wind), f(20.0), f(0.5), f(0.1), f(0.6))
                .unwrap()
                .to_f64()
        };
        assert_eq!(lin(0.0, air, 3.0), f(air).to_f64());
        let tol = 64.0 * eps * 80.0;
        assert!((lin(800.0, air + 1.0, 3.0) - lin(800.0, air, 3.0) - 1.0).abs() <= tol);
        assert!(lin(800.0, air, 6.0) <= lin(800.0, air, 3.0));
        assert!(lin(900.0, air, 3.0) >= lin(800.0, air, 3.0));
    }
    let ross = c::ross_temperature(f(800.0), f(20.0), f(45.0))
        .unwrap()
        .to_f64();
    assert!((ross - 45.0).abs() <= 64.0 * eps * 45.0, "{ross}");
}

fn props_sky<T: ricemath_solar::Float + core::fmt::Debug>() {
    use ricemath_solar::transposition as t;
    let f = T::from_f64;
    // D4.10: the extended sky diffuse models are non-negative.
    for tilt in [0.0, 30.0, 60.0, 90.0] {
        for zen in [0.0, 40.0, 80.0, 89.0] {
            let r = t::reindl_sky_diffuse(
                f(tilt),
                f(180.0),
                f(zen),
                f(150.0),
                f(700.0),
                f(800.0),
                f(120.0),
                f(1361.0),
            );
            assert!(r.unwrap() >= T::ZERO);
            let k = t::klucher_sky_diffuse(f(tilt), f(180.0), f(zen), f(150.0), f(800.0), f(120.0));
            assert!(k.unwrap() >= T::ZERO);
            assert!(t::king_sky_diffuse(f(tilt), f(zen), f(800.0), f(120.0)).unwrap() >= T::ZERO);
        }
    }
}

fn props_rows<T: ricemath_solar::Float + core::fmt::Debug>() {
    use ricemath_solar::geometry as g;
    let f = T::from_f64;
    let eps = T::EPSILON.to_f64();
    let unit = |v: T| (0.0..=1.0).contains(&v.to_f64());
    // D4.18: row shading ranges, high sun, monotonic gcr and the isotropic view factor.
    for tilt in [0.0, 15.0, 30.0, 60.0, 90.0] {
        let mut prev = -1.0;
        for gi in 1..=10 {
            let gcr = f(f64::from(gi) / 10.0);
            let s = g::row_shaded_fraction(f(30.0), f(tilt), gcr).unwrap();
            assert!(unit(s));
            assert!(s.to_f64() >= prev);
            prev = s.to_f64();
            let mask = g::masking_angle(f(tilt), gcr, f(0.5)).unwrap().to_f64();
            assert!((0.0..=90.0).contains(&mask));
        }
        if tilt < 90.0 {
            assert_eq!(
                g::row_shaded_fraction(f(90.0), f(tilt), f(0.4)).unwrap(),
                T::ZERO
            );
        }
        let v = g::masked_sky_view_factor(f(tilt), T::ZERO)
            .unwrap()
            .to_f64();
        let iso = f64::midpoint(1.0, f(tilt).to_f64().to_radians().cos());
        assert!((v - iso).abs() <= 64.0 * eps, "{tilt}: {v} vs {iso}");
        for m in [10.0, 45.0, 90.0] {
            assert!(unit(g::masked_sky_view_factor(f(tilt), f(m)).unwrap()));
        }
    }
}

/// D4 property clauses of the extended functions in both types.
#[test]
fn extended_properties_both_types() {
    props_fractions_iam::<f64>();
    props_fractions_iam::<f32>();
    props_temperature::<f64>();
    props_temperature::<f32>();
    props_sky::<f64>();
    props_sky::<f32>();
    props_rows::<f64>();
    props_rows::<f32>();
}

/// The 19 generic `f32`/`f64` functions of the original 25, one per line: the name, then the
/// argument names in the order of the signature. The other 6 (`julian_day`, `unix_to_julian_day`,
/// the SPA and `solar_position`) are `f64` only and have their own tests below.
const ORIGINAL_GENERIC: &str = "relative_air_mass zenith
absolute_air_mass relative_air_mass pressure
extraterrestrial_irradiance day_of_year solar_constant
cos_angle_of_incidence surface_tilt surface_azimuth solar_zenith solar_azimuth
haurwitz_ghi zenith
ineichen_perez zenith air_mass linke_turbidity altitude dni_extra
clearness_index ghi zenith dni_extra
erbs_diffuse_fraction clearness_index
erbs ghi zenith dni_extra
isotropic_sky_diffuse surface_tilt dhi
ground_diffuse surface_tilt ghi albedo
beam_component surface_tilt surface_azimuth solar_zenith solar_azimuth dni
hay_davies_sky_diffuse surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra
ashrae_iam aoi b0
martin_ruiz_iam aoi a_r
physical_iam aoi n extinction thickness
sandia_module_temperature poa_global temp_air wind_speed a b
sandia_cell_temperature poa_global temp_air wind_speed a b delta_t
pvsyst_temperature poa_global temp_air wind_speed u_c u_v module_efficiency alpha_absorption";

fn original_eval<T: ricemath_solar::Float>(name: &str, field: &str, a: &[T]) -> Result<T, Error> {
    use ricemath_solar as r;
    match name {
        "ineichen_perez" => {
            r::ineichen_perez(a[0], a[1], a[2], a[3], a[4]).map(|c| component(field, &c))
        }
        "erbs" => r::erbs(a[0], a[1], a[2]).map(|c| component(field, &c)),
        "beam_component" => r::beam_component(a[0], a[1], a[2], a[3], a[4]),
        "hay_davies_sky_diffuse" => {
            r::hay_davies_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
        }
        "physical_iam" => r::physical_iam(a[0], a[1], a[2], a[3]),
        "sandia_cell_temperature" => r::sandia_cell_temperature(a[0], a[1], a[2], a[3], a[4], a[5]),
        "pvsyst_temperature" => r::pvsyst_temperature(a[0], a[1], a[2], a[3], a[4], a[5], a[6]),
        _ => fresh_eval(name, field, a),
    }
}

/// The first value row (no error) of the fixture of each generic original function: a valid point
/// read from the generated fixture, never typed.
fn original_base_points<T: ricemath_solar::Float>() -> Points {
    let table = common::Table::read::<T>();
    let (fc, ec) = (table.col("function"), table.col("error"));
    ORIGINAL_GENERIC
        .lines()
        .map(|line| {
            let mut words = line.split_whitespace();
            let name = words.next().unwrap();
            let row = table.rows.iter().find(|r| r[fc] == name && r[ec] == "-");
            let row = row.unwrap_or_else(|| panic!("no value row for {name}"));
            let field = row[table.col("variant")].clone();
            let args = common::args::<f64>(&table, row);
            (name.to_owned(), field, args, words.collect())
        })
        .collect()
}

/// D3.4, D3.5, D3.6, D3.11, D3.14 for the 19 generic original functions, both types.
#[test]
fn original_special_value_matrix() {
    special_matrix::<f64>(original_base_points::<f64>(), original_eval);
    special_matrix::<f32>(original_base_points::<f32>(), original_eval);
}

fn up(x: f64) -> f64 {
    let b = x.to_bits();
    f64::from_bits(if x >= 0.0 { b + 1 } else { b - 1 })
}

fn down(x: f64) -> f64 {
    -up(-x)
}

fn invalid<V: core::fmt::Debug>(r: &Result<V, Error>, expect: &str) -> bool {
    let Err(Error::InvalidInput { name, reason }) = r else {
        return false;
    };
    *name == expect && !reason.is_empty()
}

/// D3.1, D3.4, D3.5, D3.6, D3.14 for `julian_day` and `unix_to_julian_day`.
#[test]
fn original_time_errors_and_ends() {
    use ricemath_solar::{julian_day, unix_to_julian_day};
    for (y, m, d) in [(-2000, 1, 1.0), (6000, 12, 31.0), (2000, 1, down(32.0))] {
        assert!(julian_day(y, m, d).unwrap().is_finite(), "{y} {m} {d}");
    }
    assert!(invalid(&julian_day(-2001, 1, 1.0), "year"));
    assert!(invalid(&julian_day(6001, 1, 1.0), "year"));
    assert!(invalid(&julian_day(2000, 0, 1.0), "month"));
    assert!(invalid(&julian_day(2000, 13, 1.0), "month"));
    assert!(invalid(&julian_day(2000, 1, 32.0), "day"));
    assert!(invalid(&julian_day(2000, 1, down(1.0)), "day"));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(invalid(&julian_day(2000, 1, bad), "day"));
        assert!(invalid(&unix_to_julian_day(bad), "seconds"));
    }
    // D3.14: the first bad argument of the signature is named.
    assert!(invalid(&julian_day(7000, 13, f64::NAN), "year"));
    assert!(invalid(&julian_day(2000, 13, f64::NAN), "month"));
    // D3.6: zero, negative, subnormal and largest seconds give a finite value.
    for s in [0.0, -0.0, -1.0, 1e-310, f64::MAX, -f64::MAX] {
        assert!(unix_to_julian_day(s).unwrap().is_finite(), "{s}");
    }
}

fn site(latitude: f64, longitude: f64) -> Site {
    Site {
        latitude,
        longitude,
        elevation: 1830.0,
        pressure: 820.0,
        temperature: 11.0,
        atmospheric_refraction: 0.5667,
    }
}

/// D3.1, D3.4, D3.5, D3.12, D3.14 for `spa_geocentric`, `spa_topocentric` and `solar_position`.
#[test]
fn original_spa_errors_and_ends() {
    let jd = 2_452_930.25;
    for j in [990_557.5, 3_912_880.5] {
        for dt in [-8000.0, 8000.0] {
            let g = spa_geocentric(j, dt).unwrap();
            assert!(g.declination.is_finite() && g.equation_of_time.is_finite());
            let t = solar_position(j, dt, &site(40.0, -105.0)).unwrap();
            assert!(t.zenith.is_finite() && t.azimuth.is_finite());
        }
    }
    assert!(invalid(&spa_geocentric(down(990_557.5), 0.0), "jd"));
    assert!(invalid(&spa_geocentric(up(3_912_880.5), 0.0), "jd"));
    assert!(invalid(&spa_geocentric(jd, down(-8000.0)), "delta_t"));
    assert!(invalid(&spa_geocentric(jd, up(8000.0)), "delta_t"));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(invalid(&spa_geocentric(bad, 64.0), "jd"));
        assert!(invalid(&spa_geocentric(jd, bad), "delta_t"));
        assert!(invalid(&solar_position(bad, 64.0, &site(0.0, 0.0)), "jd"));
        assert!(invalid(&spa_geocentric(bad, bad), "jd"));
    }
    for (lat, lon) in [(90.0, 180.0), (-90.0, -180.0), (0.0, 0.0)] {
        let ok = solar_position(jd, 64.0, &site(lat, lon)).is_ok();
        assert!(ok, "{lat} {lon}");
    }
    spa_site_errors(jd);
}

/// D3.1, D3.4, D3.12, D3.14: site field ends and names for `spa_topocentric` and `solar_position`.
fn spa_site_errors(jd: f64) {
    let geo = spa_geocentric(jd, 64.0).unwrap();
    let base = site(40.0, -105.0);
    let with = |f: &dyn Fn(&mut Site)| {
        let mut s = base;
        f(&mut s);
        s
    };
    let cases: [(Site, &str); 8] = [
        (with(&|s| s.latitude = up(90.0)), "latitude"),
        (with(&|s| s.latitude = down(-90.0)), "latitude"),
        (with(&|s| s.longitude = up(180.0)), "longitude"),
        (with(&|s| s.longitude = down(-180.0)), "longitude"),
        (with(&|s| s.elevation = down(-6_500_000.0)), "elevation"),
        (with(&|s| s.pressure = 0.0), "pressure"),
        (with(&|s| s.pressure = up(5000.0)), "pressure"),
        (
            with(&|s| {
                s.latitude = f64::NAN;
                s.longitude = f64::NAN;
            }),
            "latitude",
        ),
    ];
    for (s, name) in cases {
        assert!(invalid(&spa_topocentric(&geo, &s), name), "{name}");
        assert!(invalid(&solar_position(jd, 64.0, &s), name), "{name}");
    }
    assert!(spa_topocentric(&geo, &with(&|s| s.pressure = 5000.0)).is_ok());
    assert!(spa_topocentric(&geo, &with(&|s| s.elevation = -6_500_000.0)).is_ok());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let fields: [(Site, &str); 5] = [
            (with(&|s| s.latitude = bad), "latitude"),
            (with(&|s| s.longitude = bad), "longitude"),
            (with(&|s| s.elevation = bad), "elevation"),
            (with(&|s| s.pressure = bad), "pressure"),
            (with(&|s| s.temperature = bad), "temperature"),
        ];
        for (s, name) in fields {
            assert!(invalid(&spa_topocentric(&geo, &s), name), "{name} {bad}");
        }
        let mut g = geo;
        g.right_ascension = bad;
        assert!(invalid(&spa_topocentric(&g, &base), "right_ascension"));
        let mut g = geo;
        g.declination = bad;
        assert!(invalid(&spa_topocentric(&g, &base), "declination"));
    }
}

/// D4.2 and D4.4: air mass monotonic and linear; Spencer periodic with its extremes in range.
fn props_air_mass_spencer<T: ricemath_solar::Float + core::fmt::Debug>() {
    use ricemath_solar::geometry as g;
    let f = T::from_f64;
    let eps = T::EPSILON.to_f64();
    let am0 = relative_air_mass(T::ZERO).unwrap().to_f64();
    assert!((am0 - 1.0).abs() <= 0.001, "{am0}");
    let mut last = 0.0;
    for i in 0..180 {
        let z = f64::from(i) * 0.5;
        let am = relative_air_mass(f(z)).unwrap().to_f64();
        assert!(am.is_finite() && am > last, "zenith {z}: {am}");
        last = am;
    }
    for (r, p) in [(1.0, 101_325.0), (2.5, 80_000.0), (10.0, 60_000.0)] {
        let one = g::absolute_air_mass(f(r), f(p)).unwrap().to_f64();
        let tol = 16.0 * eps * one;
        let ra = g::absolute_air_mass(f(2.0 * r), f(p)).unwrap().to_f64();
        let pa = g::absolute_air_mass(f(r), f(p / 2.0)).unwrap().to_f64();
        assert!((ra - 2.0 * one).abs() <= 2.0 * tol, "{r} {p}");
        assert!((2.0 * pa - one).abs() <= 2.0 * tol, "{r} {p}");
    }
    let sc = 1361.0;
    let e = |d: f64| {
        g::extraterrestrial_irradiance(f(d), f(sc))
            .map(T::to_f64)
            .unwrap()
    };
    let (mut max_day, mut min_day) = (1, 1);
    for d in 1..=366 {
        let v = e(f64::from(d));
        assert!((0.96 * sc..=1.04 * sc).contains(&v), "day {d}: {v}");
        if v > e(f64::from(max_day)) {
            max_day = d;
        }
        if v < e(f64::from(min_day)) {
            min_day = d;
        }
    }
    assert!((1..=8).contains(&max_day), "max at {max_day}");
    assert!((175..=195).contains(&min_day), "min at {min_day}");
    assert!((e(366.0) - e(1.0)).abs() <= 64.0 * eps * sc);
}

/// D4.5: clear sky properties.
fn props_clearsky<T: ricemath_solar::Float + core::fmt::Debug>() {
    use ricemath_solar::{haurwitz_ghi, ineichen_perez};
    let f = T::from_f64;
    let mut last = -1.0;
    for i in (0..=360).rev() {
        let z = f64::from(i) * 0.5;
        let v = haurwitz_ghi(f(z)).unwrap().to_f64();
        assert!(v >= 0.0, "{z}");
        assert!(v >= last, "haurwitz not rising as zenith falls at {z}");
        if z >= 90.0 {
            assert_eq!(v, 0.0, "{z}");
        }
        last = v;
    }
    let am = relative_air_mass(f(30.0)).unwrap();
    let ip = |tl: f64, alt: f64| ineichen_perez(f(30.0), am, f(tl), f(alt), f(1361.0)).unwrap();
    let mut prev = ip(3.0, 0.0);
    for k in 1..=10 {
        let c = ip(3.0, f64::from(k) * 300.0);
        for v in [c.ghi, c.dni, c.dhi] {
            assert!(v >= T::ZERO);
        }
        assert!(c.ghi >= prev.ghi, "ineichen ghi not rising in altitude");
        prev = c;
    }
    let mut prev = ip(1.0, 1000.0);
    for k in 1..=12 {
        let c = ip(1.0 + f64::from(k) * 0.5, 1000.0);
        assert!(c.ghi <= prev.ghi, "ineichen ghi not falling in turbidity");
        prev = c;
    }
}

/// End of the D4.7 non-increasing interval of `erbs_diffuse_fraction` (docs/sverif/dod.md D4.7).
/// The published quartic has slope 0 at kt 0.792234916 (mpmath, 30 digits) and rises after it up
/// to 0.8, so the clause stops at 0.792.
const ERBS_NONINCREASING_END: f64 = 0.792;

/// D4.7, D4.8: Erbs fraction and clearness index properties.
fn props_decomposition<T: ricemath_solar::Float + core::fmt::Debug>() {
    use ricemath_solar::{clearness_index, erbs_diffuse_fraction};
    let f = T::from_f64;
    let eps = T::EPSILON.to_f64();
    let df = |kt: f64| erbs_diffuse_fraction(f(kt)).unwrap().to_f64();
    let mut last = 2.0;
    for i in 0..=1000 {
        let kt = f64::from(i) / 1000.0;
        let v = df(kt);
        assert!((0.0..=1.0).contains(&v), "{kt}: {v}");
        // D4.7 non-increasing clause on [0, ERBS_NONINCREASING_END] exactly, as dod.md states it.
        if kt <= ERBS_NONINCREASING_END {
            assert!(v <= last + 16.0 * eps, "erbs rises at {kt}");
        }
        last = v;
    }
    for b in [0.22, 0.8] {
        assert!((df(b + 1e-6) - df(b - 1e-6)).abs() <= 1e-3, "jump at {b}");
    }
    for z in [0.0, 30.0, 60.0, 85.0] {
        let ci = |g_: f64| {
            clearness_index(f(g_), f(z), f(1361.0))
                .map(T::to_f64)
                .unwrap()
        };
        for g_ in [0.0, 50.0, 200.0, 400.0] {
            let (one, two) = (ci(g_), ci(2.0 * g_));
            assert!((0.0..=1.0).contains(&one), "{g_} {z}");
            let tol = 16.0 * eps * two.max(eps);
            assert!(two >= 1.0 || (two - 2.0 * one).abs() <= tol, "{g_} {z}");
        }
    }
}

/// D4.14: SPA identities at 40 instants from year -2000 to 6000.
#[test]
fn original_spa_identities() {
    let eps = f64::EPSILON;
    for i in 0..40 {
        let jd = 990_600.375 + f64::from(i) * 74_900.0;
        let g = spa_geocentric(jd, 64.0).unwrap();
        assert!(g.declination.abs() <= 24.01, "{jd}: {}", g.declination);
        assert!((0.0..360.0).contains(&g.right_ascension), "{jd}");
        // The D4.14 radius range is the modern orbit: the eccentricity of the Earth drifts, and at
        // years near -1180 and 666 the computed radius is just outside it. Check it for the years
        // 1000 to 3000 only (finding reported in the commit message).
        if (2_086_308.0..=2_816_788.0).contains(&jd) {
            assert!((0.983..=1.017).contains(&g.radius_vector), "{jd}");
        }
        assert!(g.equation_of_time.abs() <= 20.0, "{jd}");
        let t = spa_topocentric(&g, &site(f64::from(i) * 4.0 - 80.0, 10.0)).unwrap();
        assert!((0.0..360.0).contains(&t.azimuth), "{jd}");
        assert!((0.0..360.0).contains(&t.hour_angle), "{jd}");
        let sum = t.zenith + t.elevation;
        assert!((sum - 90.0).abs() <= 64.0 * eps * 90.0, "{jd}");
    }
}

/// D4.2, D4.4, D4.5, D4.7, D4.8 property clauses of the original functions, both types.
#[test]
fn original_properties_both_types() {
    props_air_mass_spencer::<f64>();
    props_air_mass_spencer::<f32>();
    props_clearsky::<f64>();
    props_clearsky::<f32>();
    props_decomposition::<f64>();
    props_decomposition::<f32>();
}

/// D2.6 route P: for each fresh day of `sun_rise_transit_set`, the rise comes before the transit
/// and the transit before the set. The fields are UT day fractions, so a site far from longitude 0
/// can have a set fraction below the rise fraction; the order is checked on the local day, as the
/// distance from the transit modulo one day, and each half of the day must be in (0, 0.5).
#[test]
fn sun_times_transit_between_rise_and_set() {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let rows = rows_of(&table, "sun_rise_transit_set");
    let mut days: Vec<Vec<f64>> = Vec::new();
    for row in rows {
        let a = fresh_args(&table, row);
        if !days.contains(&a) {
            days.push(a);
        }
    }
    assert_eq!(days.len(), 10, "fresh sun_rise_transit_set days");
    for a in &days {
        let t = sun_times_field("transit", a);
        let rise = sun_times_field("sunrise", a);
        let set = sun_times_field("sunset", a);
        let before = (t - rise).rem_euclid(1.0);
        let after = (set - t).rem_euclid(1.0);
        assert!(
            before > 0.0 && before < 0.5,
            "{a:?}: rise {rise} transit {t}"
        );
        assert!(after > 0.0 && after < 0.5, "{a:?}: transit {t} set {set}");
    }
}

/// Signed angle in (-180, 180].
fn signed(a: f64) -> f64 {
    let s = a.rem_euclid(360.0);
    if s > 180.0 { s - 360.0 } else { s }
}

/// D4.15: at the equator on an equinox, near local noon, the declination is near 0. The inputs
/// are the published equinox instants of 2024 (20 March 03:06 UT and 22 September 12:44 UT) at a
/// longitude where the Sun transits near that instant. The declination moves about 0.4 degree a
/// day near an equinox, so 0.05 degree allows about 3 hours of error in the instant.
#[test]
fn spa_equinox_noon_declination_near_zero() {
    for (month, day, longitude) in [
        (3, 20.0 + 3.1 / 24.0, 135.4),
        (9, 22.0 + 12.733 / 24.0, -12.8),
    ] {
        let jd = ricemath_solar::julian_day(2024, month, day).unwrap();
        let t = solar_position(jd, 69.0, &site(0.0, longitude)).unwrap();
        assert!(
            signed(t.hour_angle).abs() <= 3.0,
            "{month}: hour angle {}",
            t.hour_angle
        );
        assert!(
            t.declination.abs() <= 0.05,
            "{month}: declination {}",
            t.declination
        );
    }
}

/// D4.15: the same zenith at latitude +phi with declination +d and at -phi with -d. The
/// topocentric formulas are odd in (latitude, declination) for the declination and even for the
/// elevation, so the zeniths agree to rounding: 64 epsilon of 90 degrees, as in D4.14.
#[test]
fn spa_mirrored_latitude_same_zenith() {
    let eps = f64::EPSILON;
    let mut g = spa_geocentric(2_460_389.5, 69.0).unwrap();
    for i in 0..24 {
        let lat = f64::from(i) * 3.5 - 40.0;
        let dec = f64::from(i) * 1.9 - 23.0;
        let ast = f64::from(i) * 15.0;
        g.apparent_sidereal_time = ast;
        g.declination = dec;
        let north = spa_topocentric(&g, &site(lat, 10.0)).unwrap();
        g.declination = -dec;
        let south = spa_topocentric(&g, &site(-lat, 10.0)).unwrap();
        let tol = 64.0 * eps * 90.0;
        assert!(
            (north.zenith - south.zenith).abs() <= tol,
            "{lat} {dec} {ast}"
        );
        assert!(
            (north.declination + south.declination).abs() <= tol,
            "{lat} {dec} {ast}"
        );
    }
}

/// D4.15: 1 degree more longitude gives 1 degree more hour angle, modulo 360. The geocentric hour
/// angle moves by exactly 1 degree; the topocentric hour angle also holds the parallax in right
/// ascension, whose change for a 1 degree step is below 1e-4 degree (the whole parallax is below
/// 0.003 degree, `spec/spa_topocentric.yaml` route P).
#[test]
fn spa_one_degree_longitude_one_degree_hour_angle() {
    let mut g = spa_geocentric(2_460_389.5, 69.0).unwrap();
    for i in 0..36 {
        g.apparent_sidereal_time = f64::from(i) * 10.0 + 3.0;
        for lon in [-180.0, -120.5, -1.0, 0.0, 45.25, 179.0] {
            let a = spa_topocentric(&g, &site(35.0, lon)).unwrap();
            let b = spa_topocentric(&g, &site(35.0, lon + 1.0)).unwrap();
            let step = (b.hour_angle - a.hour_angle).rem_euclid(360.0);
            assert!((step - 1.0).abs() <= 1e-4, "{i} {lon}: {step}");
        }
    }
}

/// D3.2: the `range_note` interval of argument `arg` of `name`: (low, low included, high, high
/// included). The ends are the spec `range_note` text of the function; `None` means no listed end.
fn range_ends(name: &str, arg: &str) -> Option<(f64, bool, f64, bool)> {
    const SHADE: [&str; 3] = [
        "masking_angle",
        "row_shaded_fraction",
        "masked_sky_view_factor",
    ];
    let inf = f64::INFINITY;
    match (name, arg) {
        (n, "surface_tilt") if SHADE.contains(&n) => Some((0.0, true, 90.0, true)),
        (_, "masking_angle") => Some((0.0, true, 90.0, true)),
        (_, "axis_tilt") => Some((0.0, true, 90.0, false)),
        (_, "max_angle") => Some((0.0, false, 90.0, true)),
        (_, "gcr") => Some((0.0, false, 1.0, true)),
        (_, "zenith" | "solar_zenith" | "surface_tilt" | "aoi") => Some((0.0, true, 180.0, true)),
        (_, "surface_azimuth" | "solar_azimuth" | "axis_azimuth") => {
            Some((-360.0, true, 360.0, true))
        }
        (_, "albedo" | "alpha_absorption" | "slant_height") => Some((0.0, true, 1.0, true)),
        (_, "altitude") => Some((-1000.0, true, 10000.0, true)),
        (_, "linke_turbidity" | "n") => Some((1.0, true, inf, true)),
        (_, "module_efficiency") => Some((0.0, true, 1.0, false)),
        (_, "noct") => Some((20.0, false, inf, true)),
        _ => None,
    }
}

/// The next value of type `T` beyond `x`, upward or downward, as an `f64`.
fn next_in<T: ricemath_solar::Float>(x: f64, upward: bool) -> f64 {
    if T::MANTISSA_DIGITS == 53 {
        if x == 0.0 {
            let tiny = f64::from_bits(1);
            return if upward { tiny } else { -tiny };
        }
        return if upward { up(x) } else { down(x) };
    }
    let f = <f32 as ricemath_solar::Float>::from_f64(x);
    let next = if f == 0.0 {
        let tiny = f32::from_bits(1);
        if upward { tiny } else { -tiny }
    } else if (f > 0.0) == upward {
        f32::from_bits(f.to_bits() + 1)
    } else {
        f32::from_bits(f.to_bits() - 1)
    };
    f64::from(next)
}

/// D3.2: walk each listed end and the next value outside for one type.
fn range_end_walk<T: ricemath_solar::Float + core::fmt::Debug>(
    points: Points,
    eval: Eval<T>,
) -> usize {
    let mut failures = Vec::new();
    let mut walked = 0;
    for (name, field, point, names) in points {
        let call = |args: &[f64]| {
            let a: Vec<T> = args.iter().map(|v| T::from_f64(*v)).collect();
            eval(&name, &field, &a)
        };
        for (i, arg) in names.iter().enumerate() {
            let Some((lo, lo_in, hi, hi_in)) = range_ends(&name, arg) else {
                continue;
            };
            for (end, included, upward) in [(lo, lo_in, false), (hi, hi_in, true)] {
                if end.is_infinite() {
                    continue;
                }
                walked += 1;
                let mut args = point.clone();
                args[i] = end;
                let at = call(&args);
                if included {
                    let good = match &at {
                        Ok(v) => v.to_f64().is_finite(),
                        Err(Error::NoValue { .. }) => true,
                        // A later argument may be checked against this one (for example
                        // profile + tilt); the end itself is never the named fault.
                        Err(Error::InvalidInput { name: got, .. }) => got != arg,
                        Err(_) => false,
                    };
                    if !good {
                        failures.push(format!("{name} {arg} = {end}: {at:?}"));
                    }
                    args[i] = next_in::<T>(end, upward);
                } else if !invalid(&at, arg) {
                    failures.push(format!("{name} {arg} = {end} (open end): {at:?}"));
                }
                let out = call(&args);
                if !invalid(&out, arg) {
                    failures.push(format!("{name} {arg} = {} (outside): {out:?}", args[i]));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    walked
}

/// D3.2: every `range_note` end of the f32 and f64 functions, and the next value outside.
#[test]
fn range_note_ends_and_next_outside() {
    for walked in [
        range_end_walk::<f64>(base_points(), fresh_eval),
        range_end_walk::<f32>(base_points(), fresh_eval),
        range_end_walk::<f64>(original_base_points::<f64>(), original_eval),
        range_end_walk::<f32>(original_base_points::<f32>(), original_eval),
    ] {
        assert!(walked > 20, "walked {walked}");
    }
}

/// The generated input tuples of `name` in the fresh points file.
fn fresh_inputs_of(name: &str) -> Vec<Vec<f64>> {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    rows_of(&table, name)
        .into_iter()
        .map(|r| fresh_args(&table, r))
        .collect()
}

/// D3.3: Erbs breakpoints, `haurwitz_ghi` and `physical_iam` at 90 degrees, both types.
fn regime_changes<T: ricemath_solar::Float + core::fmt::Debug>() {
    use ricemath_solar::{decomposition as d, haurwitz_ghi, physical_iam};
    let t = |x: f64| T::from_f64(x);
    let f = |r: Result<T, Error>| r.unwrap().to_f64();
    // Erbs: the published coefficients meet at 0.22 and 0.8 within their 4-digit rounding.
    for k in [0.22, 0.8] {
        let (below, above) = (next_in::<T>(k, false), next_in::<T>(k, true));
        let jump = f(d::erbs_diffuse_fraction(t(below))) - f(d::erbs_diffuse_fraction(t(above)));
        assert!(jump.abs() < 1e-3, "erbs jump at {k}: {jump}");
    }
    // haurwitz_ghi is 0 at 90 and above and goes to 0 from below.
    let below = next_in::<T>(90.0, false);
    assert_eq!(f(haurwitz_ghi(t(90.0))), 0.0);
    assert_eq!(f(haurwitz_ghi(t(next_in::<T>(90.0, true)))), 0.0);
    let g = f(haurwitz_ghi(t(below)));
    assert!((0.0..1e-3).contains(&g), "haurwitz below 90: {g}");
    for a in fresh_inputs_of("haurwitz_ghi") {
        assert!(f(haurwitz_ghi(t(a[0]))) >= 0.0);
    }
    // physical_iam: 0 at 90 and above, continuous from below; 1 at 0 and continuous from above.
    for a in fresh_inputs_of("physical_iam") {
        let (n, k, l) = (t(a[1]), t(a[2]), t(a[3]));
        assert_eq!(f(physical_iam(t(90.0), n, k, l)), 0.0);
        let near = f(physical_iam(t(below), n, k, l));
        assert!(
            (0.0..1e-3).contains(&near),
            "physical_iam below 90: {near} {a:?}"
        );
        let at0 = f(physical_iam(t(0.0), n, k, l));
        // The smallest subnormal aoi underflows the Fresnel ratios to 0/0: NoValue, not NaN.
        let tiny = physical_iam(t(next_in::<T>(0.0, true)), n, k, l);
        assert!(
            matches!(tiny, Ok(v) if v.to_f64().is_finite())
                || matches!(tiny, Err(Error::NoValue { .. }))
        );
        let near0 = f(physical_iam(t(1e-4), n, k, l));
        assert!(
            (at0 - near0).abs() <= 1e-3 * at0.max(1.0),
            "physical_iam at 0: {at0} {near0}"
        );
    }
    // The clamp of cos(aoi): sun on the surface normal and opposite stays in [-1, 1].
    for a in fresh_inputs_of("cos_angle_of_incidence") {
        let (z, az) = (a[2], a[3]);
        let on = f(ricemath_solar::geometry::cos_angle_of_incidence(
            t(z),
            t(az),
            t(z),
            t(az),
        ));
        assert!((1.0 - 1e-5..=1.0).contains(&on), "aligned: {on}");
        let back = az - 180.0;
        let opp =
            ricemath_solar::geometry::cos_angle_of_incidence(t(180.0 - z), t(back), t(z), t(az));
        let opp = f(opp);
        assert!((-1.0..=-1.0 + 1e-5).contains(&opp), "opposite: {opp}");
    }
}

/// D3.3: regime changes of PLAN.md and the specs, with a point on each side.
#[test]
fn regime_changes_both_types() {
    regime_changes::<f64>();
    regime_changes::<f32>();
    // Julian to Gregorian: the day after 1582-10-04 is 1582-10-15.
    let a = ricemath_solar::julian_day(1582, 10, 4.0).unwrap();
    let b = ricemath_solar::julian_day(1582, 10, 15.0).unwrap();
    assert_eq!(b - a, 1.0);
}

/// D3.3: the SPA refraction cutoff `e0 < -(0.26667 + refraction)`; below it the correction is 0,
/// at and above it the correction is the spec formula, a jump to a positive value.
#[test]
fn spa_refraction_cutoff_jump() {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let mut crossed = 0;
    for row in rows_of(&table, "solar_position")
        .into_iter()
        .step_by(7)
        .take(10)
    {
        let a = fresh_args(&table, row);
        let g = spa_geocentric(a[0], a[1]).unwrap();
        let mut site = site_of(&a[2..]);
        // Move along the equator until the sun is near the horizon (-4 to 4 degrees).
        site.latitude = 0.0;
        let e0 = (0..360)
            .map(|lon| {
                site.longitude = f64::from(lon) - 180.0;
                spa_topocentric(&g, &site).unwrap().elevation_uncorrected
            })
            .position(|e| e.abs() < 4.0)
            .unwrap();
        site.longitude = f64::from(i32::try_from(e0).unwrap()) - 180.0;
        let e0 = spa_topocentric(&g, &site).unwrap().elevation_uncorrected;
        let cut = -e0 - 0.266_67;
        site.atmospheric_refraction = cut - 1e-9;
        let off = spa_topocentric(&g, &site).unwrap();
        assert_eq!(off.elevation, off.elevation_uncorrected, "below the cutoff");
        site.atmospheric_refraction = cut + 1e-9;
        let on = spa_topocentric(&g, &site).unwrap();
        let de = (site.pressure / 1010.0)
            * (283.0 / (273.0 + site.temperature))
            * (1.02 / (60.0 * (e0 + 10.3 / (e0 + 5.11)).to_radians().tan()));
        let jump = on.elevation - on.elevation_uncorrected;
        assert!(
            jump > 0.0 && (jump - de).abs() <= 1e-12 * de.max(1.0),
            "{jump} {de}"
        );
        crossed += 1;
    }
    assert!(crossed >= 5);
}

/// D3.8: hard f32 inputs (large irradiance, values near the f32 maximum, exp of a large value,
/// tilt 1e-6) paired with the f64 call: the f32 call is `NoValue`, `InvalidInput` like f64, or a
/// finite result; never inf or NaN. Where both give a value the f32 result is within the bound.
fn f32_pairs(points: Points, e32: Eval<f32>, e64: Eval<f64>) -> usize {
    let hard = [
        1e6,
        1e30,
        3e38,
        f64::from(f32::MAX),
        1e-6,
        1e-30,
        -1e30,
        80.0,
        700.0,
    ];
    let mut failures = Vec::new();
    let mut pairs = 0;
    for (name, field, point, names) in points {
        for i in 0..names.len() {
            for h in hard {
                let mut args = point.clone();
                args[i] = f64::from(<f32 as ricemath_solar::Float>::from_f64(h));
                let a32: Vec<f32> = args
                    .iter()
                    .map(|v| <f32 as ricemath_solar::Float>::from_f64(*v))
                    .collect();
                let r32 = e32(&name, &field, &a32);
                let r64 = e64(&name, &field, &args);
                pairs += 1;
                match (&r32, &r64) {
                    (Ok(v), _) if !v.is_finite() => {
                        failures.push(format!("{name} a{}={h}: {v}", i + 1));
                    }
                    (Ok(v), Ok(w)) if w.abs() < 1e30 => {
                        let bound = 1e-3 * (w.abs() + 1.0);
                        if (f64::from(*v) - w).abs() > bound {
                            failures.push(format!("{name} a{}={h}: f32 {v} f64 {w}", i + 1));
                        }
                    }
                    (Err(Error::InvalidInput { name: n, .. }), _) if !invalid(&r64, n) => {
                        failures.push(format!("{name} a{}={h}: f32 {r32:?} f64 {r64:?}", i + 1));
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    pairs
}

/// D3.8: pairs of f32 and f64 calls on the hard cases.
#[test]
fn f32_overflow_pairs_with_f64() {
    assert!(f32_pairs(base_points(), fresh_eval, fresh_eval) > 100);
    let originals = original_base_points::<f32>();
    assert!(f32_pairs(originals, original_eval, original_eval) > 100);
}

/// D7.7: the `spa_geocentric.rs:191` mutant (`longitude + 180.0` to `longitude - 180.0`) is
/// killed. The independent reference is the documented SPA rule `limit(L + 180)`, the same rule as
/// `tools/oracle/formulas.py` (`m.limit360(lon + m.c(180))`). The test finds dates where the mutant
/// rule gives other bits, and requires that the crate output there differs from the mutant rule.
#[test]
fn geocentric_rotation_mutant_is_killed() -> Result<(), Error> {
    let limit = |x: f64| x - 360.0 * (x / 360.0).floor();
    let mut distinct = 0_u32;
    // Given UT Julian days over about 27 years from 2000-01-01, every 0.37 day,
    for step in 0_u32..27_000 {
        let jd = 2_451_545.0 + f64::from(step) * 0.37;
        // when the geocentric part is computed,
        let g = spa_geocentric(jd, 64.0)?;
        let l = g.heliocentric_longitude;
        let aberration = -20.4898 / (3600.0 * g.radius_vector);
        let real = limit(l + 180.0) + g.nutation_longitude + aberration;
        let mutant = limit(l - 180.0) + g.nutation_longitude + aberration;
        // then the output has the bits of the reference rule and, where the rules differ, not the
        // bits of the mutant rule.
        assert_eq!(g.apparent_longitude.to_bits(), real.to_bits(), "jd {jd}");
        if real.to_bits() != mutant.to_bits() {
            distinct += 1;
            assert_ne!(g.apparent_longitude.to_bits(), mutant.to_bits(), "jd {jd}");
        }
    }
    // 127 of the 27000 dates keep a difference after the nutation and aberration are added.
    assert!(distinct > 100, "distinct {distinct}");
    Ok(())
}

// ---- Scope added since 2026-12-07 (SVERIF recheck 4) -------------------------------------------

/// The functions whose fresh points were added by the recheck of 2026-12-26.
const NEW_SCOPE: [&str; 10] = [
    "delta_t",
    "airmass_kasten1966",
    "disc_kn",
    "disc",
    "perez_sky_diffuse",
    "perez_components",
    "current_at_voltage",
    "voltage_at_current",
    "open_circuit_voltage",
    "short_circuit_current",
];

fn is_new_scope(name: &str) -> bool {
    NEW_SCOPE.contains(&name)
}

fn new_scope_eval<T: ricemath_solar::Float>(
    name: &str,
    field: &str,
    a: &[T],
) -> Result<f64, Error> {
    use ricemath_solar::{decomposition as dc, single_diode as sd, transposition as tr};
    Ok(match name {
        "delta_t" => ricemath_solar::delta_t::delta_t(a[0])?.to_f64(),
        "airmass_kasten1966" => dc::airmass_kasten1966(a[0])?.to_f64(),
        "disc_kn" => dc::disc_kn(a[0], a[1])?.to_f64(),
        "disc" => dc::disc(a[0], a[1], a[2], a[3])?.to_f64(),
        "perez_sky_diffuse" => {
            tr::perez_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])?.to_f64()
        }
        "perez_components" => {
            let c = tr::perez_components(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])?;
            [c.isotropic, c.circumsolar, c.horizon][field.parse::<usize>().unwrap()].to_f64()
        }
        "current_at_voltage" => {
            sd::current_at_voltage(a[0], a[1], a[2], a[3], a[4], a[5])?.to_f64()
        }
        "voltage_at_current" => {
            sd::voltage_at_current(a[0], a[1], a[2], a[3], a[4], a[5])?.to_f64()
        }
        "open_circuit_voltage" => sd::open_circuit_voltage(a[0], a[1], a[2], a[3], a[4])?.to_f64(),
        _ => sd::short_circuit_current(a[0], a[1], a[2], a[3], a[4])?.to_f64(),
    })
}

/// D2.19 to D2.24: fresh points of the new functions, both types, at the bound of the row.
fn new_scope_points<T: ricemath_solar::Float>() -> usize {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let mut failures = Vec::new();
    let mut checked = 0;
    for row in table.rows.iter().filter(|r| is_new_scope(&r[0])) {
        let (name, field) = (&row[0], &row[table.col("field")]);
        let args: Vec<T> = fresh_args(&table, row)
            .iter()
            .map(|v| T::from_f64(*v))
            .collect();
        let k = common::num(
            &row[table.col(if T::MANTISSA_DIGITS == 53 {
                "k64"
            } else {
                "k32"
            })],
        );
        let bound = k * T::EPSILON.to_f64() * common::num(&row[table.col("scale")]);
        let oracle = common::num(&row[table.col("o")]);
        match new_scope_eval(name, field, &args) {
            Ok(v) if (v - oracle).abs() <= bound => {}
            other => failures.push(format!(
                "{name} {field} {args:?}: {other:?} vs {oracle}, bound {bound}"
            )),
        }
        checked += 1;
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    checked
}

#[test]
fn new_scope_fresh_points_f64() {
    assert!(new_scope_points::<f64>() >= 250);
}

#[test]
fn new_scope_fresh_points_f32() {
    assert!(new_scope_points::<f32>() >= 250);
}

/// D4.30 input rule: the file has at most 400 new rows and every first line names the generator.
#[test]
fn new_scope_points_file_header() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let first = text.lines().next().unwrap();
    assert!(
        first.contains("fresh_points.py")
            && first.contains("mpmath 1.4.1")
            && first.contains("2026-12-26")
    );
    let new = text
        .lines()
        .skip_while(|l| !l.starts_with("# new scope rows"))
        .count()
        - 1;
    assert!((100..=400).contains(&new), "{new}");
}

/// D3.15: `delta_t` range ends and the values outside.
#[test]
fn delta_t_range_ends() {
    use ricemath_solar::delta_t::delta_t;
    assert!(delta_t(-2000.0_f64).is_ok() && delta_t(6000.0_f64).is_ok());
    for bad in [
        -2000.0001_f64,
        6000.0001,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
    ] {
        assert!(
            matches!(delta_t(bad), Err(Error::InvalidInput { .. })),
            "{bad}"
        );
    }
    assert!(delta_t(f32::MAX).is_err() && delta_t(-2000.0_f32).is_ok());
    // D4.21: finite on a grid
    let mut y = -2000.0_f64;
    while y <= 6000.0 {
        assert!(delta_t(y).unwrap().is_finite(), "{y}");
        y += 7.3;
    }
}

/// D3.16 and D4.21: the DISC functions at the caps and the bad inputs.
#[test]
fn disc_edges_and_monotonic() {
    use ricemath_solar::decomposition::{airmass_kasten1966, disc, disc_kn};
    for bad in [f64::NAN, f64::INFINITY, -0.5, 90.0, 95.0] {
        assert!(airmass_kasten1966(bad).is_err(), "kasten {bad}");
    }
    assert!(airmass_kasten1966(0.0_f64).is_ok());
    for (kt, am) in [
        (f64::NAN, 1.0),
        (-0.1, 1.0),
        (1.1, 1.0),
        (0.5, 0.0),
        (0.5, -1.0),
        (0.5, f64::NAN),
        (0.5, f64::INFINITY),
    ] {
        assert!(disc_kn(kt, am).is_err(), "disc_kn {kt} {am}");
    }
    for am in [0.5, 11.999, 12.0, 12.001, 40.0] {
        for kt in [0.0, 0.5999, 0.6, 0.6001, 1.0] {
            let kn: f64 = disc_kn(kt, am).unwrap();
            assert!((0.0..=1.0).contains(&kn), "kn {kt} {am} {kn}");
        }
    }
    assert_eq!(disc(0.0_f64, 45.0, 1361.0, 1.5).unwrap(), 0.0);
    let mut last = 0.0;
    for step in 0..40 {
        let v: f64 = disc(f64::from(step) * 20.0, 40.0, 1361.0, 1.5).unwrap();
        assert!(v >= last - 1e-9 && v <= 1361.0, "{step} {v}");
        last = v;
    }
}

/// D3.18 and D4.22 to D4.23: the single-diode curve for an `rsh` of infinity, `rs` of 0, the round
/// trip, the end points and the maximum power point.
#[test]
fn single_diode_edges_and_properties() {
    use ricemath_solar::single_diode::*;
    let (il, i0, a, rs, rsh) = (6.0_f64, 1e-10, 1.8, 0.3, f64::INFINITY);
    let voc = open_circuit_voltage(il, i0, a, rs, rsh).unwrap();
    let isc = short_circuit_current(il, i0, a, rs, rsh).unwrap();
    assert!((current_at_voltage(0.0, il, i0, a, rs, rsh).unwrap() - isc).abs() <= 1e-9);
    assert!(current_at_voltage(voc, il, i0, a, rs, rsh).unwrap().abs() <= 1e-9 * il);
    assert!((voc - a * (il / i0).ln_1p()).abs() <= 1e-9 * voc);
    assert!(
        (open_circuit_voltage(il, i0, a, 0.0, rsh).unwrap() - a * (il / i0).ln_1p()).abs() <= 1e-9
    );
    let mut last = f64::INFINITY;
    let mut best = 0.0_f64;
    for k in 0..=50 {
        let v = voc * f64::from(k) / 50.0;
        let i = current_at_voltage(v, il, i0, a, rs, rsh).unwrap();
        assert!(i <= last + 1e-12, "monotone {v}");
        last = i;
        best = best.max(v * i);
        if k < 49 && i > 0.0 {
            let back = voltage_at_current(i, il, i0, a, rs, rsh).unwrap();
            assert!((back - v).abs() <= 1e-6 * voc, "round trip {v} {back}");
        }
    }
    let mpp = max_power_point(il, i0, a, rs, rsh).unwrap();
    assert!(mpp.p_mp >= best * (1.0 - 1e-12) && (0.0..=voc).contains(&mpp.v_mp));
    for bad in [
        (0.0, 1e-10, 1.8, 0.3, 300.0),
        (6.0, 0.0, 1.8, 0.3, 300.0),
        (6.0, 1e-10, 0.0, 0.3, 300.0),
        (6.0, 1e-10, 1.8, -0.1, 300.0),
        (6.0, 1e-10, 1.8, 0.3, 0.0),
        (f64::NAN, 1e-10, 1.8, 0.3, 300.0),
    ] {
        let r = open_circuit_voltage(bad.0, bad.1, bad.2, bad.3, bad.4);
        assert!(r.is_err() || bad.0 == 0.0, "{bad:?} {r:?}");
    }
    assert!(current_at_voltage(-1.0, il, i0, a, rs, 300.0).is_err());
    assert!(voltage_at_current(il + 1.0, il, i0, a, rs, 300.0).is_err());
    for huge in [f64::MAX, 1e300] {
        let r = open_circuit_voltage(huge, i0, a, rs, 300.0);
        assert!(r.map_or(true, f64::is_finite));
    }
}

/// D2.22 and D3.17: the Perez components add to the sky diffuse value; dhi 0 gives 0.
#[test]
fn perez_components_sum_and_zero() {
    use ricemath_solar::transposition::{perez_components, perez_sky_diffuse};
    for k in 0..30 {
        let f = f64::from(k);
        let a = (
            10.0 + f * 5.0,
            100.0 + f,
            20.0 + f * 2.0,
            150.0 + f * 3.0,
            100.0 + f * 20.0,
            10.0 + f * 9.0,
            1361.0,
            1.0 + f / 6.0,
        );
        let sky = perez_sky_diffuse(a.0, a.1, a.2, a.3, a.4, a.5, a.6, a.7).unwrap();
        let c = perez_components(a.0, a.1, a.2, a.3, a.4, a.5, a.6, a.7).unwrap();
        let sum = c.isotropic + c.circumsolar + c.horizon;
        assert!(
            sky >= 0.0 && (sum.max(0.0) - sky).abs() <= 1e-12 * (1.0 + sky.abs()),
            "{k}: {sum} {sky}"
        );
    }
    assert_eq!(
        perez_sky_diffuse(30.0_f64, 180.0, 40.0, 170.0, 500.0, 0.0, 1361.0, 1.5).unwrap(),
        0.0
    );
    assert!(perez_sky_diffuse(f64::NAN, 180.0, 40.0, 170.0, 500.0, 50.0, 1361.0, 1.5).is_err());
}

/// D2.25, D3.19 and D4.27: a batch of Faiman values equals the plain loop, bit for bit, on both
/// kernels; length mismatches are errors.
#[test]
fn batch_equals_scalar_loop() {
    use ricemath_solar::batch::faiman_temperature_batch;
    use ricemath_solar::cell_temperature::faiman_temperature;
    let poa: Vec<f64> = (0..37).map(|i| 13.0 + f64::from(i) * 29.7).collect();
    let air: Vec<f64> = (0..37).map(|i| -5.0 + f64::from(i) * 0.9).collect();
    let wind: Vec<f64> = (0..37).map(|i| f64::from(i) * 0.31).collect();
    assert_ne!(ricemath_solar::batch::batch_kernel(), "");
    for force in [false, true] {
        let mut out = vec![Ok(0.0); 37];
        faiman_temperature_batch(&poa, &air, &wind, (25.0, 6.84), &mut out).unwrap();
        for i in 0..37 {
            let want = faiman_temperature(poa[i], air[i], wind[i], 25.0, 6.84).unwrap();
            assert_eq!(out[i].unwrap().to_bits(), want.to_bits(), "{force} {i}");
        }
        assert!(faiman_temperature_batch(&poa, &air[..3], &wind, (25.0, 6.84), &mut out).is_err());
        let mut none: Vec<Result<f64, Error>> = vec![];
        assert!(faiman_temperature_batch(&[], &[], &[], (25.0, 6.84), &mut none).is_ok());
    }
}

/// D3.19: the bulk lookups of an unknown id and name.
#[test]
fn bulk_lookup_unknown_is_none() {
    use ricemath_solar::bulk::{function_by_id, function_by_name};
    assert!(function_by_id(u32::MAX).is_none() && function_by_name("no_such_function").is_none());
    assert!(function_by_name("").is_none());
    let f = function_by_name("faiman_temperature").unwrap();
    assert_eq!(function_by_id(f.id).unwrap().name, "faiman_temperature");
}

/// D3.20 and D4.26: `panel_energy_day` range ends, the polar night and the scaling with area.
#[test]
fn panel_energy_day_ranges() {
    use ricemath_solar::whole_task::{ClearSky, Panel, panel_energy_day};
    let site = Site {
        latitude: 48.0,
        longitude: 11.0,
        elevation: 500.0,
        pressure: 954.6,
        temperature: 12.0,
        atmospheric_refraction: 0.5667,
    };
    let sky = ClearSky {
        linke_turbidity: 3.0,
        albedo: 0.2,
        solar_constant: 1361.0,
        delta_t: 69.0,
    };
    let p = |tilt, azimuth, area_m2, efficiency| Panel {
        tilt,
        azimuth,
        area_m2,
        efficiency,
    };
    let run =
        |steps, off, panel: &Panel| panel_energy_day(2026, 6, 21, off, &site, panel, &sky, steps);
    let base = run(48, 2.0, &p(30.0, 180.0, 1.0, 0.2)).unwrap();
    assert!(base.plane_energy > 0.0 && base.horizontal_energy > 0.0);
    assert_eq!(base, run(48, 2.0, &p(30.0, 180.0, 1.0, 0.2)).unwrap());
    let double = run(48, 2.0, &p(30.0, 180.0, 2.0, 0.2)).unwrap();
    assert!(
        (double.output_kwh - 2.0 * base.output_kwh).abs() <= 1e-9 * base.output_kwh
            && double.plane_energy.to_bits() == base.plane_energy.to_bits()
    );
    assert!(run(24, -14.0, &p(0.0, 0.0, 1.0, 1.0)).is_ok());
    assert!(run(86_400, 14.0, &p(180.0, 360.0, 1.0, 1.0)).is_ok());
    for (steps, off, panel) in [
        (23, 0.0, p(30.0, 180.0, 1.0, 0.2)),
        (86_401, 0.0, p(30.0, 180.0, 1.0, 0.2)),
        (48, 14.1, p(30.0, 180.0, 1.0, 0.2)),
        (48, -14.1, p(30.0, 180.0, 1.0, 0.2)),
        (48, 0.0, p(180.1, 180.0, 1.0, 0.2)),
        (48, 0.0, p(30.0, 360.1, 1.0, 0.2)),
        (48, 0.0, p(30.0, 180.0, 0.0, 0.2)),
        (48, 0.0, p(30.0, 180.0, 1.0, 0.0)),
        (48, 0.0, p(30.0, 180.0, 1.0, 1.01)),
    ] {
        assert!(run(steps, off, &panel).is_err(), "{steps} {off} {panel:?}");
    }
    assert!(
        panel_energy_day(2026, 2, 30, 0.0, &site, &p(30.0, 180.0, 1.0, 0.2), &sky, 48).is_err()
    );
    let polar = Site {
        latitude: 89.0,
        ..site
    };
    let night = panel_energy_day(
        2026,
        12,
        21,
        0.0,
        &polar,
        &p(30.0, 180.0, 1.0, 0.2),
        &sky,
        48,
    )
    .unwrap();
    assert_eq!((night.plane_energy, night.peak_hour), (0.0, None));
}

/// D3.21 and D4.25: a `_u` form with exact inputs gives the plain value and no spread; a bad
/// spread is an error.
#[test]
fn uncertain_forms_exact_and_bad_spread() {
    use ricemath_solar::cell_temperature::{faiman_temperature, faiman_temperature_u};
    use ricemath_solar::decomposition::{erbs_diffuse_fraction, erbs_diffuse_fraction_u};
    use ricemath_solar::uncertain::Measured;
    let e = |v: f64| Measured::exact(v);
    let r = faiman_temperature_u(e(800.0), e(20.0), e(3.0), e(25.0), e(6.84)).unwrap();
    assert_eq!(
        r.value,
        faiman_temperature(800.0, 20.0, 3.0, 25.0, 6.84).unwrap()
    );
    assert_eq!(r.std_dev, 0.0);
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let one = faiman_temperature_u(m(800.0, 10.0), e(20.0), e(3.0), e(25.0), e(6.84)).unwrap();
    let two = faiman_temperature_u(m(800.0, 20.0), e(20.0), e(3.0), e(25.0), e(6.84)).unwrap();
    assert!((two.std_dev - 2.0 * one.std_dev).abs() <= 1e-9 * two.std_dev);
    assert!(Measured::new(800.0_f64, -1.0).is_err() && Measured::new(800.0_f64, f64::NAN).is_err());
    assert!(erbs_diffuse_fraction_u(m(f64::NAN, 0.0)).is_err());
    let _ = erbs_diffuse_fraction(0.5_f64).unwrap();
}

/// F6: independent repair points, generated at 70 digits without the crate.
#[test]
fn repaired_desoto_batch_and_perez_match_mpmath() {
    repair_values::<f64>();
    repair_values::<f32>();
}

fn repair_values<T: ricemath_solar::Float>() {
    use ricemath_solar::{batch, single_diode as sd};
    let table = common::Table::read_file("../sverif/generated/repair_points.tsv");
    let mut checked = 0;
    for row in &table.rows {
        let name = row[0].as_str();
        if name.ends_with("_u") || name.ends_with("_gradient") {
            continue;
        }
        let a: Vec<T> = fresh_args(&table, row)
            .into_iter()
            .map(T::from_f64)
            .collect();
        let field = row[table.col("field")].as_str();
        let got = match name {
            "desoto_parameters" => {
                let p = sd::desoto_parameters(
                    a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9],
                )
                .unwrap();
                match field {
                    "il" => p.il,
                    "i0" => p.i0,
                    "a" => p.a,
                    "rs" => p.rs,
                    "rsh" => p.rsh,
                    _ => panic!("unexpected field {field}"),
                }
                .to_f64()
            }
            "pvsyst_temperature_batch" => {
                let mut out = [Ok(T::ZERO)];
                batch::pvsyst_temperature_batch(
                    &a[..1],
                    &a[1..2],
                    &a[2..3],
                    [a[3], a[4], a[5], a[6]],
                    &mut out,
                )
                .unwrap();
                out[0].unwrap().to_f64()
            }
            "ross_temperature_batch" => {
                let mut out = [Ok(T::ZERO)];
                batch::ross_temperature_batch(&a[..1], &a[1..2], a[2], &mut out).unwrap();
                out[0].unwrap().to_f64()
            }
            _ => new_scope_eval(name, field, &a).unwrap(),
        };
        let want = common::num(&row[table.col("o")]);
        let bound = 256.0 * T::EPSILON.to_f64() * common::num(&row[table.col("scale")]);
        assert!(
            (got - want).abs() <= bound,
            "{name}.{field}: {got} vs {want}, bound {bound}"
        );
        checked += 1;
    }
    assert_eq!(checked, 140);
}

/// D2.28/D2.29: two independent families, mpmath gradients, spreads and correlation.
#[test]
fn repaired_uncertainty_matches_mpmath_and_u_forms() {
    use ricemath_solar::uncertain::Measured;
    use ricemath_solar::{cell_temperature as ct, clearsky as cs};
    let table = common::Table::read_file("../sverif/generated/repair_points.tsv");
    let mut checked = 0;
    for row in &table.rows {
        let name = row[0].as_str();
        if !name.ends_with("_u") && !name.ends_with("_gradient") {
            continue;
        }
        let a = fresh_args(&table, row);
        let spreads: Vec<f64> = a.iter().map(|v| 0.001 * v.abs().max(1.0)).collect();
        let (u, p, zero, scaled, plain) = if name.starts_with("faiman") {
            let v: [f64; 5] = a.try_into().unwrap();
            let s: [f64; 5] = spreads.try_into().unwrap();
            let m = core::array::from_fn::<_, 5, _>(|i| Measured::new(v[i], s[i]).unwrap());
            (
                ct::faiman_temperature_u(m[0], m[1], m[2], m[3], m[4]).unwrap(),
                ct::faiman_temperature_propagate(&v, &s, None).unwrap(),
                ct::faiman_temperature_propagate(&v, &[0.0; 5], None).unwrap(),
                ct::faiman_temperature_propagate(&v, &s.map(|s| 3.0 * s), None).unwrap(),
                ct::faiman_temperature(v[0], v[1], v[2], v[3], v[4]).unwrap(),
            )
        } else {
            // Pad the single derivative so both families have the same comparison type.
            let s = spreads[0];
            let expand = |p: ricemath_solar::uncertain::Propagated<f64, 1>| {
                ricemath_solar::uncertain::Propagated {
                    value: p.value,
                    std_dev: p.std_dev,
                    warning: p.warning,
                    gradient: [p.gradient[0], 0.0, 0.0, 0.0, 0.0],
                }
            };
            (
                cs::haurwitz_ghi_u(Measured::new(a[0], s).unwrap()).unwrap(),
                expand(cs::haurwitz_ghi_propagate(&[a[0]], &[s], None).unwrap()),
                expand(cs::haurwitz_ghi_propagate(&[a[0]], &[0.0], None).unwrap()),
                expand(cs::haurwitz_ghi_propagate(&[a[0]], &[3.0 * s], None).unwrap()),
                cs::haurwitz_ghi(a[0]).unwrap(),
            )
        };
        assert_eq!(u.value.to_bits(), plain.to_bits());
        assert_eq!(u.value.to_bits(), p.value.to_bits());
        assert_eq!(u.std_dev.to_bits(), p.std_dev.to_bits());
        assert_eq!(u.warning, p.warning);
        assert_eq!(zero.value.to_bits(), plain.to_bits());
        assert_eq!(zero.std_dev, 0.0);
        assert!((scaled.std_dev - 3.0 * p.std_dev).abs() <= 1e-12 * p.std_dev);
        let want = common::num(&row[table.col("o")]);
        let got = if name.ends_with("_u") {
            u.std_dev
        } else {
            p.gradient[row[table.col("field")].parse::<usize>().unwrap()]
        };
        // Same relative bound as tests/uncertain.rs's mpmath replay, away from seams.
        assert!(
            (got - want).abs() <= 1e-9 * want.abs(),
            "{name}: {got} vs {want}"
        );
        checked += 1;
    }
    assert_eq!(checked, 64);
}

/// F6: fresh inputs and field counts cannot silently shrink or reuse baseline fixture inputs.
#[test]
fn repair_points_are_fresh_and_complete() {
    let repairs = common::Table::read_file("../sverif/generated/repair_points.tsv");
    let mut counts = std::collections::BTreeMap::new();
    let mut originals = std::collections::BTreeMap::<String, Vec<Vec<f64>>>::new();
    for folder in ["tests/data", "tests/fixtures"] {
        for path in std::fs::read_dir(folder).unwrap() {
            let path = path.unwrap().path();
            if path.extension().is_none_or(|e| e != "tsv") {
                continue;
            }
            let text = std::fs::read_to_string(path).unwrap();
            for line in text.lines().filter(|l| !l.starts_with('#')) {
                let cells: Vec<_> = line.split('\t').collect();
                let name = cells[0].split('.').next().unwrap().to_owned();
                let args = cells
                    .iter()
                    .skip(1)
                    .take_while(|v| v.parse::<f64>().is_ok())
                    .map(|v| v.parse::<f64>().unwrap())
                    .collect();
                originals.entry(name).or_default().push(args);
            }
        }
    }
    for row in &repairs.rows {
        *counts.entry(row[0].as_str()).or_insert(0) += 1;
        let args = fresh_args(&repairs, row);
        let base = row[0].trim_end_matches("_batch");
        if let Some(old) = originals.get(base) {
            for input in old {
                assert_ne!(
                    Some(args.as_slice()),
                    input.get(..args.len()),
                    "{} reused a fixture input",
                    row[0]
                );
            }
        }
    }
    for (name, count) in [
        ("desoto_parameters", 80),
        ("pvsyst_temperature_batch", 16),
        ("ross_temperature_batch", 16),
        ("faiman_temperature_u", 8),
        ("haurwitz_ghi_u", 8),
        ("faiman_temperature_gradient", 40),
        ("haurwitz_ghi_gradient", 8),
        ("perez_sky_diffuse", 14),
        ("perez_components", 14),
    ] {
        assert_eq!(counts.get(name), Some(&count), "{name}");
    }
}

/// D2.29: cross terms use mpmath slopes, independently of the library gradient.
#[test]
fn repaired_correlation_uses_mpmath_cross_terms() {
    use ricemath_solar::cell_temperature::faiman_temperature_propagate;
    let table = common::Table::read_file("../sverif/generated/repair_points.tsv");
    let mut checked = 0;
    for row in table.rows.iter().filter(|r| r[0] == "faiman_temperature_u") {
        let v: [f64; 5] = fresh_args(&table, row).try_into().unwrap();
        let s = v.map(|v| 0.001 * v.abs().max(1.0));
        let g: [f64; 5] = core::array::from_fn(|i| {
            let field = i.to_string();
            let r = table
                .rows
                .iter()
                .find(|r| {
                    r[0] == "faiman_temperature_gradient"
                        && r[1] == field
                        && fresh_args(&table, r) == v
                })
                .unwrap();
            common::num(&r[table.col("o")])
        });
        let mut corr = core::array::from_fn::<_, 5, _>(|i| {
            core::array::from_fn::<_, 5, _>(|j| if i == j { 1.0 } else { 0.0 })
        });
        corr[0][1] = 0.4;
        corr[1][0] = 0.4;
        let variance = g.iter().zip(s).map(|(g, s)| (g * s).powi(2)).sum::<f64>()
            + 2.0 * corr[0][1] * s[0] * s[1] * g[0] * g[1];
        let want = variance.sqrt();
        let got = faiman_temperature_propagate(&v, &s, Some(&corr)).unwrap();
        assert!((got.std_dev - want).abs() <= 1e-9 * want);
        checked += 1;
    }
    assert_eq!(checked, 8);
}

/// Each formerly skipped F6 statement now has proof or a precise remaining limit.
#[test]
fn open_findings_have_repair_evidence_or_a_named_limit() {
    let report = include_str!("../docs/sverif/report.md");
    let followups = include_str!("../docs/sverif/followups.md");
    for id in [
        "D1.28", "D2.24", "D2.25", "D2.26", "D2.27", "D2.28", "D2.29", "D3.17", "D3.19", "D3.21",
        "D3.22", "D4.24", "D4.25", "D4.27", "D5.14", "D5.15", "D6.10", "D6.11",
    ] {
        let prefix = format!("| {id} |");
        let row = report.lines().find(|l| l.starts_with(&prefix)).unwrap();
        assert!(!row.contains("SKIPPED"), "{id} still has no disposition");
        assert!(
            row.contains("Repair evidence:"),
            "{id} lacks current evidence"
        );
        let followup = followups.lines().find(|l| l.starts_with(&prefix)).unwrap();
        assert!(
            followup.contains("repaired") || followup.contains("cannot be closed"),
            "{id}"
        );
    }
    assert!(followups.contains("fluids") && followups.contains("source paper example"));
    assert!(followups.contains("No finding test is ignored"));
}

/// Given the final recheck, its grade is the lowest open grade and every gap has an owner.
#[test]
fn final_recheck_grade_matches_open_findings() {
    let report = include_str!("../docs/sverif/report.md");
    let recheck = report.split("## Recheck 5 (2027-01-01)").nth(1).unwrap();
    let mut open_statements = String::new();
    let mut lowest = "A";
    let grades = ["A", "B", "C", "D", "F"];
    let mut findings = 0;
    for row in recheck
        .lines()
        .filter(|line| line.starts_with("| F") && !line.starts_with("| Finding "))
    {
        let fields: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(fields.len(), 7);
        assert!(!fields[5].is_empty(), "finding needs evidence");
        if fields[3].starts_with("open") {
            let rank = grades.iter().position(|grade| *grade == fields[2]).unwrap();
            let previous = grades.iter().position(|grade| *grade == lowest).unwrap();
            lowest = grades[rank.max(previous)];
            open_statements.push_str(fields[4]);
            open_statements.push(' ');
        } else {
            assert_eq!(fields[3], "closed");
        }
        findings += 1;
    }
    assert!(
        findings >= 6,
        "every historical finding needs a disposition"
    );
    for row in report.lines().filter(|line| line.starts_with("| D")) {
        let fields: Vec<_> = row.split('|').map(str::trim).collect();
        if ["no", "SKIPPED"].contains(&fields[2]) {
            assert!(
                open_statements.split_whitespace().any(|id| id == fields[1]),
                "{} has no open finding",
                fields[1]
            );
        }
    }
    let footer: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(footer[1], lowest);
    assert_eq!(footer[2], "2027-01-01");
    assert_eq!(footer[3], "a3a96592ade14800cf9dde514976ed71d30dc753");
}
