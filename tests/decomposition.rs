//! Fixture replay and route P properties for the Erbs decomposition.
mod common;

use ricemath_solar::decomposition::{clearness_index, erbs, erbs_diffuse_fraction};
use ricemath_solar::{Components, Error, Float};

fn pick<T: Float>(v: &str, c: Components<T>) -> T {
    match v {
        "dni" => c.dni,
        "dhi" => c.dhi,
        _ => T::NAN,
    }
}

fn replay_all<T: Float>() {
    let (rows, errors, _) =
        common::replay::<T, _>("clearness_index", |_, a| clearness_index(a[0], a[1], a[2]));
    assert_eq!((rows, errors), (82, 12));
    let (rows, errors, _) =
        common::replay::<T, _>("erbs_diffuse_fraction", |_, a| erbs_diffuse_fraction(a[0]));
    assert_eq!((rows, errors), (15, 4));
    let (rows, errors, _) =
        common::replay::<T, _>("erbs", |v, a| erbs(a[0], a[1], a[2]).map(|c| pick(v, c)));
    assert_eq!((rows, errors), (92, 12));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

/// Route P: the fraction stays bounded, including the piecewise endpoints.
#[test]
fn diffuse_fraction_bounds_and_limits() {
    for i in 0..=100 {
        let kt = f64::from(i) / 100.0;
        let df = erbs_diffuse_fraction(kt).unwrap();
        assert!((0.1645..=1.0).contains(&df), "f64 i={i} df={df}");
        let df = erbs_diffuse_fraction(f32::from_f64(kt)).unwrap();
        assert!((0.1645..=1.0).contains(&df), "f32 i={i} df={df}");
    }
    // The quartic's minimum lies below the constant high-clearness branch.
    for df in [
        erbs_diffuse_fraction(0.79223_f64).unwrap(),
        f64::from(erbs_diffuse_fraction(0.79223_f32).unwrap()),
    ] {
        assert!((0.1645..0.165).contains(&df), "minimum df={df}");
    }
    assert_eq!(erbs_diffuse_fraction(0.0_f64).unwrap(), 1.0);
    assert_eq!(erbs_diffuse_fraction(1.0_f64).unwrap(), 0.165);
    let low = erbs_diffuse_fraction(0.22_f64).unwrap();
    assert!((low - (1.0 - 0.09 * 0.22)).abs() <= f64::EPSILON);
    let middle = erbs_diffuse_fraction(0.8_f64).unwrap();
    assert!(middle > 0.165 && middle < 0.166);
}

/// Route P: components conserve irradiance and preserve the supplied GHI.
#[test]
fn components_conserve_irradiance() {
    for z in (0..=85).step_by(5) {
        let z = f64::from(z);
        let c = erbs(500.0, z, 1361.0).unwrap();
        let sum = c.dni * Float::cos(z.radians()) + c.dhi;
        assert!((sum - 500.0).abs() <= 1e-12 * 500.0, "z={z}");
        assert_eq!(c.ghi, 500.0);
    }
    for z in [87.0_f64, 89.0, 90.0, 180.0] {
        let c = erbs(500.0, z, 1361.0).unwrap();
        assert_eq!(c.dni, 0.0);
        assert_eq!(c.dhi, 500.0);
        assert_eq!(c.ghi, 500.0);
    }
    let dark = erbs(0.0_f64, 45.0, 1361.0).unwrap();
    assert_eq!((dark.ghi, dark.dni, dark.dhi), (0.0, 0.0, 0.0));
}

/// Route P: the clearness index is bounded and clamps the cosine near the horizon.
#[test]
fn clearness_bounds_and_cosine_clamp() {
    for z in [0.0_f64, 45.0, 85.0, 87.0, 90.0, 180.0] {
        for ghi in [0.0, 50.0, 500.0, 2000.0] {
            let kt = clearness_index(ghi, z, 1361.0).unwrap();
            assert!((0.0..=1.0).contains(&kt));
        }
    }
    let at_horizon = clearness_index(50.0_f64, 90.0, 1361.0).unwrap();
    assert!((at_horizon - 50.0 / (1361.0 * 0.065)).abs() <= f64::EPSILON);
    assert_eq!(clearness_index(2000.0_f64, 0.0, 1361.0).unwrap(), 1.0);
}

/// Route P: both float types agree at the same representable inputs.
#[test]
fn f32_agrees_with_f64() {
    for z in [0.0_f32, 30.0, 60.0, 85.0, 87.0, 90.0] {
        let kt32 = clearness_index(500.0_f32, z, 1361.0).unwrap();
        let kt64 = clearness_index(500.0_f64, f64::from(z), 1361.0).unwrap();
        assert!((f64::from(kt32) - kt64).abs() <= 8.0 * f64::from(f32::EPSILON));
        let df32 = erbs_diffuse_fraction(kt32).unwrap();
        let df64 = erbs_diffuse_fraction(kt64).unwrap();
        assert!((f64::from(df32) - df64).abs() <= 64.0 * f64::from(f32::EPSILON));
        let c32 = erbs(500.0_f32, z, 1361.0).unwrap();
        let c64 = erbs(500.0_f64, f64::from(z), 1361.0).unwrap();
        for (a, b) in [(c32.ghi, c64.ghi), (c32.dni, c64.dni), (c32.dhi, c64.dhi)] {
            assert!((f64::from(a) - b).abs() <= 512.0 * f64::from(f32::EPSILON) * b.max(1.0));
        }
    }
}

/// Invalid inputs report the first argument's name, even on the horizon branch.
#[test]
fn inputs_are_checked_in_order() {
    for result in [
        clearness_index(-1.0_f64, f64::NAN, 0.0),
        erbs(-1.0_f64, f64::NAN, 0.0).map(|c| c.ghi),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "ghi", .. })
        ));
    }
    for result in [
        clearness_index(0.0_f64, 181.0, 0.0),
        erbs(0.0_f64, 181.0, 0.0).map(|c| c.ghi),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "zenith", .. })
        ));
    }
    assert!(matches!(
        erbs(500.0_f64, 90.0, 0.0),
        Err(Error::InvalidInput {
            name: "dni_extra",
            ..
        })
    ));
    assert!(matches!(
        erbs_diffuse_fraction(1.5_f64),
        Err(Error::InvalidInput {
            name: "clearness_index",
            ..
        })
    ));
}
