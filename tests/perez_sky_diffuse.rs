//! Reference replay and route P checks for the Perez 1990 sky diffuse model.
//!
//! Replays `tests/data/perez_sky_diffuse.tsv` (f64) and `perez_sky_diffuse_f32.tsv` (f32), made by
//! `tools/oracle/gen_perez.py` (routes O and X, and the input error rows).
use ricemath_solar::transposition::{perez_components, perez_sky_diffuse};
use ricemath_solar::{Error, Float};

const DATA_F64: &str = include_str!("data/perez_sky_diffuse.tsv");
const DATA_F32: &str = include_str!("data/perez_sky_diffuse_f32.tsv");

fn replay<T: Float>(data: &str, eps: f64) -> usize {
    let mut rows = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let a: Vec<T> = c[1..=8]
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let part = |i: usize| {
            let p = perez_components(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])?;
            Ok([p.isotropic, p.circumsolar, p.horizon][i])
        };
        let result = match c[0] {
            "perez_sky_diffuse" => perez_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]),
            "perez_isotropic" => part(0),
            "perez_circumsolar" => part(1),
            "perez_horizon" => part(2),
            other => panic!("unknown function {other}"),
        };
        if c[9] == "-" {
            let y = result.unwrap_or_else(|e| panic!("{line}: {e}")).to_f64();
            let [o, scale, k, x]: [f64; 4] = core::array::from_fn(|i| c[10 + i].parse().unwrap());
            assert!((y - o).abs() <= k * eps * scale, "{line}: y {y}");
            assert!(
                (y - x).abs() <= k * eps * scale + (x - o).abs(),
                "{line}: route X y {y}"
            );
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if c[9] == format!("InvalidInput:{name}"))
                    || matches!(result, Err(Error::NoValue { .. }) if c[9] == "NoValue"),
                "{line}: {result:?}"
            );
        }
        rows += 1;
    }
    rows
}

#[test]
fn replay_both_types() {
    assert!(replay::<f64>(DATA_F64, 2.0_f64.powi(-52)) >= 500);
    assert!(replay::<f32>(DATA_F32, 2.0_f64.powi(-23)) >= 500);
}

/// Route P: horizontal plane below 85 degrees gives DHI, the parts add up, DHI = 0 gives 0.
fn properties<T: Float>() {
    let t = T::from_f64;
    let tol = t(2000.0) * T::EPSILON * t(100.0);
    for zen in [0.0, 30.0, 60.0, 84.9] {
        let y = perez_sky_diffuse(t(0.0), t(180.0), t(zen), t(180.0), t(800.0), t(100.0), t(1361.0), t(1.3))
            .unwrap();
        assert!((y - t(100.0)).abs() <= tol, "zenith {zen}: {}", y.to_f64());
    }
    for tilt in [0.0, 30.0, 90.0, 150.0] {
        let args = (t(tilt), t(180.0), t(40.0), t(150.0), t(500.0), t(120.0), t(1361.0), t(2.0));
        let p = perez_components(args.0, args.1, args.2, args.3, args.4, args.5, args.6, args.7)
            .unwrap();
        let y = perez_sky_diffuse(args.0, args.1, args.2, args.3, args.4, args.5, args.6, args.7)
            .unwrap();
        assert!((p.isotropic + p.circumsolar + p.horizon - y).abs() <= tol);
    }
    let zero = perez_sky_diffuse(t(30.0), t(180.0), t(40.0), t(150.0), t(800.0), t(0.0), t(1361.0), t(1.3));
    assert_eq!(zero, Ok(T::ZERO));
}

#[test]
fn properties_both_types() {
    properties::<f64>();
    properties::<f32>();
}

/// A negative sum gives 0 (large air mass in bin 8 at a vertical tilt), and the model jumps at a
/// bound: the value at 1.065 uses the row of bin 2, the value just below uses bin 1.
#[test]
fn clamp_and_bin_jump() {
    let args = (90.0_f64, 180.0, 40.0, 150.0, 3000.0, 500.0, 1361.0, 10.0);
    let p = perez_components(args.0, args.1, args.2, args.3, args.4, args.5, args.6, args.7).unwrap();
    assert!(p.isotropic + p.circumsolar + p.horizon < 0.0);
    let y = perez_sky_diffuse(args.0, args.1, args.2, args.3, args.4, args.5, args.6, args.7).unwrap();
    assert_eq!(y, 0.0);
    let at = perez_sky_diffuse(45.0, 180.0, 0.0, 180.0, 6.5, 100.0, 1361.0, 1.0).unwrap();
    let below = perez_sky_diffuse(45.0, 180.0, 0.0, 180.0, 6.49, 100.0, 1361.0, 1.0).unwrap();
    assert!((at - below).abs() > 0.1,"at {at} below {below}");
}
