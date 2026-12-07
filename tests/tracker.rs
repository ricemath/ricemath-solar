//! Reference replay and route P checks for the single-axis tracker functions.
use ricemath_solar::geometry::{tracker_ideal_rotation, tracker_rotation, tracker_surface};
use ricemath_solar::{Error, Float, cos_angle_of_incidence};

const DATA_F64: &str = include_str!("data/tracker.tsv");
const DATA_F32: &str = include_str!("data/tracker_f32.tsv");

fn arity(function: &str) -> usize {
    match function {
        "tracker_ideal_rotation" => 4,
        "tracker_rotation" => 7,
        "tracker_surface" | "tracker_surface_azimuth" => 3,
        other => panic!("unknown function {other}"),
    }
}

fn eval<T: Float>(function: &str, a: &[T]) -> Result<T, Error> {
    match function {
        "tracker_ideal_rotation" => tracker_ideal_rotation(a[0], a[1], a[2], a[3]),
        "tracker_rotation" => tracker_rotation(a[0], a[1], a[2], a[3], a[4], a[5], a[6] != T::ZERO),
        "tracker_surface" => tracker_surface(a[0], a[1], a[2]).map(|s| s.0),
        _ => tracker_surface(a[0], a[1], a[2]).map(|s| s.1),
    }
}

/// Distance between two results; azimuth rows compare modulo 360.
fn gap(function: &str, y: f64, o: f64) -> f64 {
    let d = (y - o).abs();
    if function == "tracker_surface_azimuth" {
        d.min(360.0 - d)
    } else {
        d
    }
}

fn replay<T: Float>(data: &str, eps: f64) -> usize {
    let mut rows = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let n = arity(c[0]);
        let args: Vec<T> = c[1..=n]
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap_or(0.0)))
            .collect();
        let result = eval(c[0], &args);
        if c[8] == "-" {
            let y = result.unwrap_or_else(|e| panic!("{line}: {e}")).to_f64();
            let o: f64 = c[9].parse().unwrap();
            let scale: f64 = c[10].parse().unwrap();
            let k: f64 = c[11].parse().unwrap();
            let x: f64 = c[12].parse().unwrap();
            assert!(gap(c[0], y, o) <= k * eps * scale, "{line}: y {y}");
            assert!(
                gap(c[0], y, x) <= k * eps * scale + gap(c[0], x, o),
                "{line}: route X y {y}"
            );
        } else if c[8] == "NoValue" {
            assert!(matches!(result, Err(Error::NoValue { .. })), "{line}");
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if c[8] == format!("InvalidInput:{name}")),
                "{line}: {result:?}"
            );
        }
        rows += 1;
    }
    rows
}

#[test]
fn replay_f64() {
    assert!(replay::<f64>(DATA_F64, 2.0_f64.powi(-52)) > 1000);
}

#[test]
fn replay_f32() {
    assert!(replay::<f32>(DATA_F32, 2.0_f64.powi(-23)) > 1000);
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
