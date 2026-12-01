//! Fixture replay and route P checks for tilted-plane irradiance.
mod common;

use ricemath_solar::transposition::{
    beam_component, ground_diffuse, hay_davies_sky_diffuse, isotropic_sky_diffuse,
};
use ricemath_solar::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    let (rows, errors, _) = common::replay::<T, _>("isotropic_sky_diffuse", |_, a| {
        isotropic_sky_diffuse(a[0], a[1])
    });
    let isotropic = (rows, errors);
    let (rows, errors, _) =
        common::replay::<T, _>("ground_diffuse", |_, a| ground_diffuse(a[0], a[1], a[2]));
    let ground = (rows, errors);
    let (rows, errors, _) = common::replay::<T, _>("beam_component", |_, a| {
        beam_component(a[0], a[1], a[2], a[3], a[4])
    });
    let beam = (rows, errors);
    let (rows, errors, _) = common::replay::<T, _>("hay_davies_sky_diffuse", |_, a| {
        hay_davies_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
    });
    [isotropic, ground, beam, (rows, errors)]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [(32, 8), (44, 12), (110, 20), (124, 28)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [(30, 8), (44, 12), (110, 20), (124, 28)]
    );
}

fn properties<T: Float>() -> Result<(), Error> {
    let f = T::from_f64;
    let (dhi, ghi, albedo) = (f(120.0), f(800.0), f(0.25));
    assert_eq!(isotropic_sky_diffuse(T::ZERO, dhi)?, dhi);
    assert_eq!(ground_diffuse(T::ZERO, ghi, albedo)?, T::ZERO);
    let sky_half = dhi / T::TWO;
    let ground_half = ghi * albedo / T::TWO;
    assert!(
        (isotropic_sky_diffuse(f(90.0), dhi)? - sky_half).abs() <= f(4.0) * T::EPSILON * sky_half
    );
    assert!(
        (ground_diffuse(f(90.0), ghi, albedo)? - ground_half).abs()
            <= f(4.0) * T::EPSILON * ground_half
    );
    for tilt in [0.0, 0.000_001, 30.0, 90.0, 179.9999, 180.0] {
        assert_eq!(
            hay_davies_sky_diffuse(f(tilt), f(180.0), f(60.0), T::ZERO, T::ZERO, dhi, f(1361.0))?,
            isotropic_sky_diffuse(f(tilt), dhi)?
        );
    }
    assert_eq!(
        beam_component(f(90.0), f(180.0), f(60.0), T::ZERO, f(900.0))?,
        T::ZERO
    );
    assert!(matches!(
        ground_diffuse(T::ZERO, ghi, f(1.5)),
        Err(Error::InvalidInput { name: "albedo", .. })
    ));
    assert!(matches!(
        hay_davies_sky_diffuse(T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ZERO, dhi, T::ZERO),
        Err(Error::InvalidInput {
            name: "dni_extra",
            ..
        })
    ));
    assert!(matches!(
        isotropic_sky_diffuse(f(181.0), dhi),
        Err(Error::InvalidInput {
            name: "surface_tilt",
            ..
        })
    ));
    // Multiple invalid inputs must report the first argument in signature order.
    assert!(matches!(
        ground_diffuse(f(181.0), -T::ONE, f(1.5)),
        Err(Error::InvalidInput {
            name: "surface_tilt",
            ..
        })
    ));
    assert!(matches!(
        hay_davies_sky_diffuse(
            T::ZERO,
            T::ZERO,
            T::ZERO,
            T::ZERO,
            -T::ONE,
            -T::ONE,
            T::ZERO
        ),
        Err(Error::InvalidInput { name: "dni", .. })
    ));
    assert!(matches!(
        hay_davies_sky_diffuse(
            T::ZERO,
            T::ZERO,
            T::ZERO,
            T::ZERO,
            T::MAX,
            T::MAX,
            T::MIN_POSITIVE
        ),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}

#[test]
fn properties_f64() -> Result<(), Error> {
    properties::<f64>()
}

#[test]
fn properties_f32() -> Result<(), Error> {
    properties::<f32>()
}

#[test]
fn f32_agrees_with_f64() -> Result<(), Error> {
    for tilt in [0.0_f32, 0.000_001, 30.0, 90.0, 179.9999, 180.0] {
        let t = f64::from(tilt);
        let pairs = [
            (
                isotropic_sky_diffuse(tilt, 120.0)?,
                isotropic_sky_diffuse(t, 120.0)?,
            ),
            (
                ground_diffuse(tilt, 800.0, 0.25)?,
                ground_diffuse(t, 800.0, 0.25)?,
            ),
            (
                beam_component(tilt, 180.0, 60.0, 150.0, 800.0)?,
                beam_component(t, 180.0, 60.0, 150.0, 800.0)?,
            ),
        ];
        for (single, double) in pairs {
            assert!(
                (f64::from(single) - double).abs()
                    <= 32.0 * f64::from(f32::EPSILON) * (1.0 + double.abs())
            );
        }
        let single = hay_davies_sky_diffuse(tilt, 180.0, 60.0, 150.0, 800.0, 120.0, 1361.0)?;
        let double = hay_davies_sky_diffuse(t, 180.0, 60.0, 150.0, 800.0, 120.0, 1361.0)?;
        assert!(
            (f64::from(single) - double).abs()
                <= 32.0 * f64::from(f32::EPSILON) * (1.0 + double.abs())
        );
    }
    Ok(())
}
