//! Tests of the sun-surface geometry, the air mass and the extraterrestrial irradiance (seed):
//! the replay of every fixture row with the routes O, X and P, and properties.

mod common;

use ricemath_solar::geometry::{
    absolute_air_mass, cos_angle_of_incidence, extraterrestrial_irradiance, relative_air_mass,
};
use ricemath_solar::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    let mut out = [(0, 0); 4];
    let r = common::replay::<T, _>("cos_angle_of_incidence", |_, a| {
        cos_angle_of_incidence(a[0], a[1], a[2], a[3])
    });
    out[0] = (r.0, r.1);
    let r = common::replay::<T, _>("relative_air_mass", |_, a| relative_air_mass(a[0]));
    out[1] = (r.0, r.1);
    let r = common::replay::<T, _>("absolute_air_mass", |_, a| absolute_air_mass(a[0], a[1]));
    out[2] = (r.0, r.1);
    let r = common::replay::<T, _>("extraterrestrial_irradiance", |_, a| {
        extraterrestrial_irradiance(a[0], a[1])
    });
    out[3] = (r.0, r.1);
    out
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(576, 16), (19, 6), (24, 8), (30, 8)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(509, 16), (19, 6), (24, 8), (30, 8)]);
}

/// Route P: on a horizontal plane the cosine of the angle of incidence is the cosine of the
/// zenith angle; the formula is symmetric in (tilt, surface azimuth) and (zenith, azimuth).
#[test]
fn incidence_properties() {
    for z in [0.0_f64, 10.0, 45.0, 80.0, 120.0] {
        let c = cos_angle_of_incidence(0.0, 180.0, z, 37.0).unwrap();
        assert!(
            (c - z.to_radians().cos()).abs() <= 4.0 * f64::EPSILON,
            "z={z}"
        );
        for (t, s, a) in [(30.0, 180.0, 135.0), (75.0, 90.0, 300.0)] {
            let p = cos_angle_of_incidence(t, s, z, a).unwrap();
            let q = cos_angle_of_incidence(z, a, t, s).unwrap();
            assert!((p - q).abs() <= 8.0 * f64::EPSILON, "t={t} z={z}");
            assert!((-1.0..=1.0).contains(&p));
        }
    }
}

/// Route P: the air mass is about 1 at the zenith, about 2 at 60 degrees, and the absolute air
/// mass scales with the pressure; the extraterrestrial irradiance is within 3.6 % of the solar
/// constant and largest in January.
#[test]
fn air_mass_and_extraterrestrial_properties() {
    let at_zenith = relative_air_mass(0.0_f64).unwrap();
    assert!((at_zenith - 1.0).abs() < 1e-3);
    let am60 = relative_air_mass(60.0_f64).unwrap();
    assert!((am60 - 2.0).abs() < 1e-2);
    let half = absolute_air_mass(am60, 101_325.0 / 2.0).unwrap();
    assert!((2.0 * half - am60).abs() <= 4.0 * f64::EPSILON * am60);
    let jan = extraterrestrial_irradiance(3.0_f64, 1361.0).unwrap();
    let jul = extraterrestrial_irradiance(185.0_f64, 1361.0).unwrap();
    assert!(jan > jul);
    for d in [1.0_f64, 60.0, 120.0, 200.0, 300.0, 366.5] {
        let e = extraterrestrial_irradiance(d, 1361.0).unwrap();
        assert!((e / 1361.0 - 1.0).abs() < 0.036, "d={d}");
    }
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for z in [0.0_f32, 20.0, 50.0, 70.0, 85.0] {
        let a = f64::from(relative_air_mass(z).unwrap());
        let b = relative_air_mass(f64::from(z)).unwrap();
        assert!((a - b).abs() <= 64.0 * f64::from(f32::EPSILON) * b, "z={z}");
        let a = f64::from(cos_angle_of_incidence(30.0_f32, 180.0, z, 150.0).unwrap());
        let b = cos_angle_of_incidence(30.0, 180.0, f64::from(z), 150.0).unwrap();
        assert!((a - b).abs() <= 16.0 * f64::from(f32::EPSILON), "z={z}");
    }
}

/// Owner decision D45: `relative_air_mass` evaluates its published `f64` coefficients in `f64`
/// and rounds once, so the `f32` result is the `f64` result rounded once to `f32`, bit for bit,
/// at 200 pseudo-random zenith angles in `[0, 90]` (a fixed linear congruential sequence).
#[test]
fn relative_air_mass_f32_is_f64_rounded_once() {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for i in 0..200 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        #[expect(clippy::cast_precision_loss, reason = "a 24-bit value is exact in f32")]
        let u = (state >> 40) as f32 / 16_777_216.0;
        let z = if i == 0 { 90.0_f32 } else { u * 90.0 };
        let a = relative_air_mass(z).unwrap();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "D45 rounds the f64 result once"
        )]
        let b = relative_air_mass(f64::from(z)).unwrap() as f32;
        assert_eq!(a.to_bits(), b.to_bits(), "z={z}");
    }
}

/// The input checks come first, in the order of the arguments.
#[test]
fn inputs_are_checked_in_order() {
    assert!(matches!(
        cos_angle_of_incidence(f64::NAN, 400.0, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "surface_tilt",
            ..
        })
    ));
    assert!(matches!(
        absolute_air_mass(-1.0_f32, 0.0),
        Err(Error::InvalidInput {
            name: "relative_air_mass",
            ..
        })
    ));
}
