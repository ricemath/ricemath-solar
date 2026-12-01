//! Replay and route P checks for the three incidence angle modifiers.

mod common;

use ricemath_solar::iam::{ashrae_iam, martin_ruiz_iam, physical_iam};
use ricemath_solar::{Error, Float};

fn replay_all<T: Float>() {
    let (rows, errors, _) = common::replay::<T, _>("ashrae_iam", |_, a| ashrae_iam(a[0], a[1]));
    assert_eq!((rows, errors), (38, 8));
    let (rows, errors, _) =
        common::replay::<T, _>("martin_ruiz_iam", |_, a| martin_ruiz_iam(a[0], a[1]));
    assert_eq!((rows, errors), (53, 8));
    let (rows, errors, _) =
        common::replay::<T, _>("physical_iam", |_, a| physical_iam(a[0], a[1], a[2], a[3]));
    assert_eq!((rows, errors), (75, 16));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn modifiers<T: Float>(aoi: T) -> [T; 3] {
    [
        ashrae_iam(aoi, T::from_f64(0.05)).unwrap(),
        martin_ruiz_iam(aoi, T::from_f64(0.16)).unwrap(),
        physical_iam(
            aoi,
            T::from_f64(1.526),
            T::from_f64(4.0),
            T::from_f64(0.002),
        )
        .unwrap(),
    ]
}

fn limits_and_monotonicity<T: Float>() {
    assert_eq!(modifiers(T::ZERO), [T::ONE; 3]);
    let tolerance = T::from_f64(4.0) * T::EPSILON;
    let mut previous = [T::ONE; 3];
    for degrees in 0..90 {
        let current = modifiers(T::from_f64(f64::from(degrees)));
        for (value, before) in current.into_iter().zip(previous) {
            assert!(value >= T::ZERO && value <= T::ONE + tolerance);
            assert!(
                value <= before + tolerance,
                "aoi={degrees}: {value} > {before}"
            );
        }
        previous = current;
    }
    for degrees in [90.0, 120.0, 180.0] {
        assert_eq!(modifiers(T::from_f64(degrees)), [T::ZERO; 3]);
    }
}

#[test]
fn limits_and_monotonicity_f64() {
    limits_and_monotonicity::<f64>();
}

#[test]
fn limits_and_monotonicity_f32() {
    limits_and_monotonicity::<f32>();
}

fn invalid_name<T: Float>(result: Result<T, Error>, expected: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
}

fn input_checks<T: Float>() {
    let angle = T::from_f64(120.0);
    let negative = -T::ONE;
    invalid_name(martin_ruiz_iam(T::ZERO, T::ZERO), "a_r");
    invalid_name(
        physical_iam(T::ZERO, T::from_f64(0.9), T::ZERO, T::ZERO),
        "n",
    );
    invalid_name(ashrae_iam(negative, negative), "aoi");
    invalid_name(martin_ruiz_iam(negative, T::ZERO), "aoi");
    invalid_name(physical_iam(negative, T::ZERO, negative, negative), "aoi");
    // All arguments are checked before either angular shortcut returns a value.
    invalid_name(ashrae_iam(angle, negative), "b0");
    invalid_name(martin_ruiz_iam(angle, T::ZERO), "a_r");
    for aoi in [T::ZERO, angle] {
        invalid_name(physical_iam(aoi, T::ZERO, negative, negative), "n");
        invalid_name(physical_iam(aoi, T::ONE, negative, negative), "extinction");
        invalid_name(physical_iam(aoi, T::ONE, T::ZERO, negative), "thickness");
    }
}

#[test]
fn input_checks_f64() {
    input_checks::<f64>();
}

#[test]
fn input_checks_f32() {
    input_checks::<f32>();
}

#[test]
fn f32_agrees_with_f64() {
    for degrees in 0..90 {
        let aoi = f64::from(degrees);
        let single = modifiers(f32::from_f64(aoi));
        let double = modifiers(aoi);
        for (a, b) in single.into_iter().zip(double) {
            assert!(
                (f64::from(a) - b).abs() <= 16.0 * f64::from(f32::EPSILON),
                "aoi={aoi}"
            );
        }
    }
}
