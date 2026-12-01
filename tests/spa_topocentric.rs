//! Replay and property tests for the topocentric solar position algorithm.

mod common;

use ricemath_solar::spa_topocentric::spa_topocentric;
use ricemath_solar::{Error, Geocentric, Site, Topocentric};

fn field(variant: &str, t: &Topocentric) -> f64 {
    match variant {
        "hour_angle" => t.hour_angle,
        "right_ascension" => t.right_ascension,
        "declination" => t.declination,
        "elevation_uncorrected" => t.elevation_uncorrected,
        "elevation" => t.elevation,
        "zenith" => t.zenith,
        "azimuth" => t.azimuth,
        _ => f64::NAN,
    }
}

#[test]
fn replay_f64() {
    let (rows, errors, _) = common::replay::<f64, _>("spa_topocentric", |v, a| {
        let g = Geocentric {
            right_ascension: a[0],
            declination: a[1],
            radius_vector: a[2],
            apparent_sidereal_time: a[3],
            ..Geocentric::default()
        };
        let s = Site {
            latitude: a[4],
            longitude: a[5],
            elevation: a[6],
            pressure: a[7],
            temperature: a[8],
            atmospheric_refraction: a[9],
        };
        spa_topocentric(&g, &s).map(|t| field(v, &t))
    });
    assert_eq!((rows, errors), (379, 36));
}

fn inputs() -> (Geocentric, Site) {
    (
        Geocentric {
            right_ascension: 200.0,
            declination: -9.9,
            radius_vector: 0.9965,
            apparent_sidereal_time: 0.0,
            ..Geocentric::default()
        },
        Site {
            latitude: 39.74,
            longitude: -105.18,
            elevation: 1830.0,
            pressure: 820.0,
            temperature: 11.0,
            atmospheric_refraction: 0.5667,
        },
    )
}

/// Route P: zenith complements elevation, azimuth wraps, and refraction respects its cutoff.
#[test]
fn horizon_and_refraction_properties() {
    let (mut g, s) = inputs();
    let mut below = 0;
    let mut above = 0;
    for sidereal in (0..360).step_by(10) {
        g.apparent_sidereal_time = f64::from(sidereal);
        let t = spa_topocentric(&g, &s).unwrap();
        assert!((t.zenith + t.elevation - 90.0).abs() <= 1e-12);
        assert!((0.0..360.0).contains(&t.azimuth));
        let correction = t.elevation - t.elevation_uncorrected;
        if t.elevation_uncorrected < -(0.26667 + s.atmospheric_refraction) {
            assert_eq!(correction.to_bits(), 0.0_f64.to_bits());
            below += 1;
        } else {
            assert!(correction >= 0.0);
            above += 1;
        }
    }
    assert!(below > 0 && above > 0);
}

/// Route P: sea-level parallax changes declination by less than 0.003 degrees.
#[test]
fn sea_level_parallax_is_small() {
    let (mut g, mut s) = inputs();
    s.elevation = 0.0;
    for sidereal in (0..360).step_by(10) {
        g.apparent_sidereal_time = f64::from(sidereal);
        let t = spa_topocentric(&g, &s).unwrap();
        assert!((t.declination - g.declination).abs() < 0.003);
    }
}

/// Route P: errors identify the first invalid field, geocentric fields before site fields.
#[test]
fn input_error_names_and_order() {
    let (mut g, mut s) = inputs();
    s.pressure = 0.0;
    s.latitude = 90.5;
    g.radius_vector = 0.0;
    g.declination = 91.0;
    g.right_ascension = f64::NAN;
    assert_invalid(&g, &s, "right_ascension");
    g.right_ascension = 200.0;
    assert_invalid(&g, &s, "declination");
    g.declination = -9.9;
    assert_invalid(&g, &s, "radius_vector");
    g.radius_vector = 0.9965;
    g.apparent_sidereal_time = f64::INFINITY;
    assert_invalid(&g, &s, "apparent_sidereal_time");
    g.apparent_sidereal_time = 0.0;
    assert_invalid(&g, &s, "latitude");
    s.latitude = 39.74;
    assert_invalid(&g, &s, "pressure");
}

fn assert_invalid(g: &Geocentric, s: &Site, expected: &str) {
    assert!(matches!(
        spa_topocentric(g, s),
        Err(Error::InvalidInput { name, .. }) if name == expected
    ));
}
