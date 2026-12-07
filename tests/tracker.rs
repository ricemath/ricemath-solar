//! Reference replay and route P checks for the single-axis tracker functions.
#[path = "common/data.rs"]
mod data;
use std::collections::{BTreeMap, BTreeSet};

use ricemath_solar::geometry::{tracker_ideal_rotation, tracker_rotation, tracker_surface};
use ricemath_solar::{Error, Float, cos_angle_of_incidence};

/// `a7` of `tracker_rotation` is the flag `backtrack` (1 or 0).
fn eval<T: Float>(function: &str, _: &str, a: &[T]) -> Result<T, Error> {
    match function {
        "tracker_ideal_rotation" => tracker_ideal_rotation(a[0], a[1], a[2], a[3]),
        "tracker_rotation" => tracker_rotation(a[0], a[1], a[2], a[3], a[4], a[5], a[6] != T::ZERO),
        "tracker_surface" => tracker_surface(a[0], a[1], a[2]).map(|s| s.0),
        "tracker_surface_azimuth" => tracker_surface(a[0], a[1], a[2]).map(|s| s.1),
        other => panic!("unknown function {other}"),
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

/// The flag `backtrack` of `tracker_rotation` is a `bool` and has no input error.
const EXPECTED: [(&str, &[&str]); 4] = [
    (
        "tracker_ideal_rotation",
        &["axis_azimuth", "axis_tilt", "solar_azimuth", "solar_zenith"],
    ),
    (
        "tracker_rotation",
        &[
            "axis_azimuth",
            "axis_tilt",
            "gcr",
            "max_angle",
            "solar_azimuth",
            "solar_zenith",
        ],
    ),
    (
        "tracker_surface",
        &["axis_azimuth", "axis_tilt", "rotation"],
    ),
    (
        "tracker_surface_azimuth",
        &["axis_azimuth", "axis_tilt", "rotation"],
    ),
];

/// Replays `tests/data/tracker*.tsv` through `tests/common/data.rs` (azimuth modulo 360).
fn routes<T: Float>(file: &str) {
    let seen = data::replay::<T, _>(file, eval);
    check(file, &seen, &EXPECTED);
    assert!(seen.values().map(|s| s.value_rows).sum::<usize>() > 1000);
}

#[test]
fn replay_f64() {
    routes::<f64>("tracker.tsv");
}

#[test]
fn replay_f32() {
    routes::<f32>("tracker_f32.tsv");
}

#[test]
fn route_p_noon_is_zero() {
    let r = tracker_ideal_rotation(40.0_f64, 180.0, 0.0, 180.0).unwrap();
    assert!(r.abs() < 1e-12);
    let r = tracker_rotation(40.0_f64, 180.0, 0.0, 180.0, 60.0, 0.4, true).unwrap();
    assert!(r.abs() < 1e-12);
}

#[test]
fn route_p_ideal_maximizes_cos_aoi() {
    for (tilt, az) in [(0.0_f64, 180.0), (10.0, 180.0), (20.0, 200.0)] {
        for (zen, sun_az) in [
            (30.0_f64, 100.0),
            (50.0, 140.0),
            (70.0, 250.0),
            (80.0, 290.0),
        ] {
            let ideal = tracker_ideal_rotation(zen, sun_az, tilt, az).unwrap();
            let cos_at = |rot: f64| {
                let (t, a) = tracker_surface(rot, tilt, az).unwrap();
                cos_angle_of_incidence(t, a, zen, sun_az).unwrap()
            };
            let best = cos_at(ideal);
            for d in [-20.0, -5.0, -0.5, 0.5, 5.0, 20.0] {
                assert!(best >= cos_at(ideal + d) - 1e-12, "{tilt} {zen} {d}");
            }
        }
    }
}

#[test]
fn route_p_backtracking_leaves_no_shade() {
    // Row spacing: gcr cos(ideal - theta) <= cos(ideal), with no travel limit.
    for gcr in [0.3_f64, 0.5, 1.0] {
        for (zen, sun_az) in [
            (20.0_f64, 100.0),
            (60.0, 110.0),
            (80.0, 95.0),
            (75.0, 265.0),
        ] {
            let ideal = tracker_ideal_rotation(zen, sun_az, 0.0, 180.0).unwrap();
            let theta = tracker_rotation(zen, sun_az, 0.0, 180.0, 90.0, gcr, true).unwrap();
            let lhs = gcr * (ideal - theta).to_radians().cos();
            assert!(lhs <= ideal.to_radians().cos().abs() + 1e-12, "{gcr} {zen}");
        }
    }
}

#[test]
fn surface_and_errors() {
    let (tilt, az) = tracker_surface(0.0_f64, 10.0, 180.0).unwrap();
    assert!((tilt - 10.0).abs() < 1e-12 && az.min(360.0 - az) < 1e-9);
    assert!(matches!(
        tracker_rotation(90.0_f64, 100.0, 0.0, 180.0, 60.0, 0.5, true),
        Err(Error::NoValue { .. })
    ));
    assert!(tracker_surface(0.0_f32, 90.0, 180.0).is_err());
}

/// Azimuths near the 0/360 seam stay in the half-open range [0, 360).
fn azimuth_seam<T: Float>() {
    let rotations = [0.0, 1e-12, -1e-12, 1e-6, -1e-6, 1e-3, -1e-3, 0.5, -0.5];
    let tilts = [0.0, 1e-6, 10.0, 30.0, 60.0, 89.0];
    let axes = [
        -360.0, -180.0, -1e-6, 0.0, 1e-6, 179.999, 180.0, 180.001, 359.999, 360.0,
    ];
    for &r in &rotations {
        for &b in &tilts {
            for &g in &axes {
                let (_, az) =
                    tracker_surface(T::from_f64(r), T::from_f64(b), T::from_f64(g)).unwrap();
                assert!(
                    az >= T::ZERO && az < T::from_f64(360.0),
                    "r={r} b={b} g={g} az={az}"
                );
            }
        }
    }
}

#[test]
fn surface_azimuth_below_360_f64() {
    azimuth_seam::<f64>();
}

#[test]
fn surface_azimuth_below_360_f32() {
    azimuth_seam::<f32>();
}
