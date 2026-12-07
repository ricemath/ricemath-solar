//! Independent oracle replay and analytic solar geometry properties.
#[path = "common/data.rs"]
mod data;
use std::collections::{BTreeMap, BTreeSet};

use ricemath_solar::position::{
    analytic_sun_position, daily_extraterrestrial_horizontal, hour_angle, sunset_hour_angle,
};
use ricemath_solar::{Error, Float};

fn eval<T: Float>(function: &str, _: &str, a: &[T]) -> Result<T, Error> {
    match function {
        "hour_angle" => hour_angle(a[0], a[1], a[2]),
        "analytic_sun_position" => analytic_sun_position(a[0], a[1], a[2]).map(|v| v.0),
        "azimuth" => analytic_sun_position(a[0], a[1], a[2]).map(|v| v.1),
        "sunset_hour_angle" => sunset_hour_angle(a[0], a[1]),
        "daily_extraterrestrial_horizontal" => daily_extraterrestrial_horizontal(a[0], a[1], a[2]),
        name => panic!("unknown function {name}"),
    }
}

/// Asserts that every function of `expected` has route O and route X rows and an
/// `InvalidInput` row for each of its arguments, and that the file has no other function.
fn check(file: &str, seen: &BTreeMap<String, data::Seen>, expected: &[(&str, &[&str])]) {
    let names: Vec<&str> = expected.iter().map(|e| e.0).collect();
    assert_eq!(seen.keys().map(String::as_str).collect::<Vec<_>>(), {
        let mut n = names.clone();
        n.sort_unstable();
        n
    });
    for (function, arguments) in expected {
        let s = &seen[*function];
        assert!(
            s.value_rows > 0 && s.x_rows > 0,
            "{file}: {function} has no route O/X rows"
        );
        let want: BTreeSet<String> = arguments.iter().map(|a| (*a).to_string()).collect();
        assert_eq!(s.invalid, want, "{file}: {function}: input error rows");
    }
}

/// `azimuth` is the second output of `analytic_sun_position`, whose rows hold its input errors.
const EXPECTED: [(&str, &[&str]); 5] = [
    (
        "analytic_sun_position",
        &["declination", "hour_angle", "latitude"],
    ),
    ("azimuth", &[]),
    (
        "daily_extraterrestrial_horizontal",
        &["declination", "dni_extra", "latitude"],
    ),
    ("hour_angle", &["equation_of_time", "hours_ut", "longitude"]),
    ("sunset_hour_angle", &["declination", "latitude"]),
];

/// Replays `tests/data/sun_geometry*.tsv` through `tests/common/data.rs` (azimuth modulo 360).
fn routes<T: Float>(file: &str) {
    let seen = data::replay::<T, _>(file, eval);
    check(file, &seen, &EXPECTED);
}

#[test]
fn replay_f64() {
    routes::<f64>("sun_geometry.tsv");
}

#[test]
fn replay_f32() {
    routes::<f32>("sun_geometry_f32.tsv");
}

#[test]
fn route_p() {
    for phi in [-90.0_f64, -70.0, -40.0, 0.0, 40.0, 70.0, 90.0] {
        for d in [-24.0_f64, -10.0, 0.0, 10.0, 24.0] {
            let (z, _) = analytic_sun_position(phi, d, 0.0).unwrap();
            assert!((z - (phi - d).abs()).abs() < 1e-6);
            for h in [20.0, 80.0, 150.0] {
                let a = analytic_sun_position(phi, d, h).unwrap().1;
                let b = analytic_sun_position(phi, d, -h).unwrap().1;
                let difference = (a - (360.0 - b) % 360.0).abs();
                assert!(difference.min((360.0 - difference).abs()) < 1e-10);
            }
            let ws = sunset_hour_angle(phi, d).unwrap();
            if ws > 0.0 && ws < 180.0 {
                let z = analytic_sun_position(phi, d, ws).unwrap().0;
                assert!(z.to_radians().cos().abs() < 1e-14);
            }
            let q = daily_extraterrestrial_horizontal(phi, d, 1361.0).unwrap();
            let other = daily_extraterrestrial_horizontal(-phi, -d, 1361.0).unwrap();
            assert!((q - other).abs() < 1e-10 && q >= 0.0);
        }
    }
}
