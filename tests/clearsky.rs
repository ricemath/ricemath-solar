//! Clear-sky fixture replay and independent model properties.

mod common;

use ricemath_solar::clearsky::{haurwitz_ghi, ineichen_perez};
use ricemath_solar::geometry::relative_air_mass;
use ricemath_solar::{Components, Error, Float};

fn pick<T: Float>(v: &str, c: Components<T>) -> T {
    match v {
        "ghi" => c.ghi,
        "dni" => c.dni,
        "dhi" => c.dhi,
        _ => T::NAN,
    }
}

fn replay_all<T: Float>() {
    let (rows, errors, _) = common::replay::<T, _>("haurwitz_ghi", |_, a| haurwitz_ghi(a[0]));
    assert_eq!((rows, errors), (19, 4));
    let (rows, errors, _) = common::replay::<T, _>("ineichen_perez", |v, a| {
        ineichen_perez(a[0], a[1], a[2], a[3], a[4]).map(|c| pick(v, c))
    });
    assert_eq!((rows, errors), (272, 20));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

#[test]
fn components_conserve_irradiance() {
    for z in (0..=85).step_by(5).map(f64::from) {
        let am = relative_air_mass(z).unwrap();
        let c = ineichen_perez(z, am, 3.0, 0.0, 1361.0).unwrap();
        let sum = c.dni * z.to_radians().cos() + c.dhi;
        assert!((sum - c.ghi).abs() <= 1e-12 * c.ghi, "z={z}");
        assert!(c.ghi >= 0.0 && c.dni >= 0.0 && c.dhi >= 0.0);
    }
}

#[test]
fn ghi_falls_with_turbidity() {
    let am = relative_air_mass(30.0_f64).unwrap();
    let mut previous = f64::INFINITY;
    for tl in [2.0, 3.0, 4.0, 5.0] {
        let c = ineichen_perez(30.0, am, tl, 0.0, 1361.0).unwrap();
        assert!(c.ghi < previous, "tl={tl}");
        previous = c.ghi;
    }
}

#[test]
fn horizon_and_night_are_zero() {
    for z in [90.0, 100.0, 180.0] {
        let c = ineichen_perez(z, 1.0, 3.0, 0.0, 1361.0).unwrap();
        assert_eq!(
            c,
            Components {
                ghi: 0.0,
                dni: 0.0,
                dhi: 0.0
            }
        );
        assert_eq!(haurwitz_ghi(z).unwrap(), 0.0);
    }
}

#[test]
fn haurwitz_falls_with_zenith() {
    let mut previous = f64::INFINITY;
    for z in (0..=89).map(f64::from) {
        let ghi = haurwitz_ghi(z).unwrap();
        assert!(ghi < previous, "z={z}");
        previous = ghi;
    }
}

#[test]
fn f32_agrees_with_f64() {
    let am32 = relative_air_mass(30.0_f32).unwrap();
    let c32 = ineichen_perez(30.0_f32, am32, 3.0, 0.0, 1361.0).unwrap();
    let c64 = ineichen_perez(30.0_f64, f64::from(am32), 3.0, 0.0, 1361.0).unwrap();
    for (a, b) in [
        (c32.ghi, c64.ghi),
        (c32.dni, c64.dni),
        (c32.dhi, c64.dhi),
        (
            haurwitz_ghi(30.0_f32).unwrap(),
            haurwitz_ghi(30.0_f64).unwrap(),
        ),
    ] {
        assert!((f64::from(a) - b).abs() <= 1e-5 * b);
    }
}

#[test]
fn inputs_are_checked_in_order_even_at_night() {
    for z in [30.0_f64, 100.0] {
        assert!(matches!(
            ineichen_perez(z, 0.0, 0.5, 0.0, 1361.0),
            Err(Error::InvalidInput {
                name: "air_mass",
                ..
            })
        ));
        assert!(matches!(
            ineichen_perez(z, 1.0, 0.5, 0.0, 1361.0),
            Err(Error::InvalidInput {
                name: "linke_turbidity",
                ..
            })
        ));
        assert!(matches!(
            ineichen_perez(z, 1.0, 3.0, -1001.0, 0.0),
            Err(Error::InvalidInput {
                name: "altitude",
                ..
            })
        ));
        assert!(matches!(
            ineichen_perez(z, 1.0, 3.0, 0.0, 0.0),
            Err(Error::InvalidInput {
                name: "dni_extra",
                ..
            })
        ));
    }
    assert!(matches!(
        ineichen_perez(f64::NAN, 0.0, 0.5, 0.0, 0.0),
        Err(Error::InvalidInput { name: "zenith", .. })
    ));
}
