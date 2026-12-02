//! Independent oracle replay and analytic solar geometry properties.
use ricemath_solar::position::{
    analytic_sun_position, daily_extraterrestrial_horizontal, hour_angle, sunset_hour_angle,
};
use ricemath_solar::{Error, Float};

fn eval<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "hour_angle" => hour_angle(a[0], a[1], a[2]),
        "analytic_sun_position" => analytic_sun_position(a[0], a[1], a[2]).map(|v| v.0),
        "azimuth" => analytic_sun_position(a[0], a[1], a[2]).map(|v| v.1),
        "sunset_hour_angle" => sunset_hour_angle(a[0], a[1]),
        "daily_extraterrestrial_horizontal" => daily_extraterrestrial_horizontal(a[0], a[1], a[2]),
        _ => panic!("unknown function {name}"),
    }
}
fn gap(name: &str, a: f64, b: f64) -> f64 {
    let d = (a - b).abs();
    if name == "azimuth" {
        d.min((360.0 - d).abs())
    } else {
        d
    }
}
fn replay<T: Float>(data: &str) {
    let mut rows = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let c: Vec<_> = line.split('\t').collect();
        let a: Vec<T> = c[1..4]
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let result = eval(c[0], &a);
        if c[4] == "-" {
            let y = result.unwrap().to_f64();
            let o: f64 = c[5].parse().unwrap();
            let scale: f64 = c[6].parse().unwrap();
            let k: f64 = c[7].parse().unwrap();
            let x: f64 = c[8].parse().unwrap();
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!(gap(c[0], y, o) <= bound, "{line}: {y}");
            assert!(
                gap(c[0], y, x) <= bound + gap(c[0], x, o),
                "route X: {line}: {y}"
            );
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if c[4] == name),
                "{line}: {result:?}"
            );
        }
        rows += 1;
    }
    assert!(rows >= 25);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/sun_geometry.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/sun_geometry_f32.tsv"));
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
                assert!(gap("azimuth", a, (360.0 - b) % 360.0) < 1e-10);
            }
            let ws = sunset_hour_angle(phi, d).unwrap();
            if ws > 0.0 && ws < 180.0 {
                assert!(
                    analytic_sun_position(phi, d, ws)
                        .unwrap()
                        .0
                        .to_radians()
                        .cos()
                        .abs()
                        < 1e-14
                );
            }
            let q = daily_extraterrestrial_horizontal(phi, d, 1361.0).unwrap();
            let other = daily_extraterrestrial_horizontal(-phi, -d, 1361.0).unwrap();
            assert!((q - other).abs() < 1e-10 && q >= 0.0);
        }
    }
}
