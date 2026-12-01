//! Replay and property tests for the solar position of a site at an instant.

mod common;

use ricemath_solar::position::solar_position;
use ricemath_solar::spa_geocentric::spa_geocentric;
use ricemath_solar::spa_topocentric::spa_topocentric;
use ricemath_solar::time::julian_day;
use ricemath_solar::{Error, Site, Topocentric};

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
    let (rows, errors, _) = common::replay::<f64, _>("solar_position", |v, a| {
        let s = Site {
            latitude: a[2],
            longitude: a[3],
            elevation: a[4],
            pressure: a[5],
            temperature: a[6],
            atmospheric_refraction: a[7],
        };
        solar_position(a[0], a[1], &s).map(|t| field(v, &t))
    });
    assert_eq!((rows, errors), (291, 32));
}

fn paper_site() -> Site {
    Site {
        latitude: 39.742_476,
        longitude: -105.1786,
        elevation: 1830.14,
        pressure: 820.0,
        temperature: 11.0,
        atmospheric_refraction: 0.5667,
    }
}

fn high_latitude_site() -> Site {
    Site {
        latitude: 78.2,
        longitude: 15.6,
        elevation: 50.0,
        pressure: 1005.0,
        temperature: -10.0,
        atmospheric_refraction: 0.5667,
    }
}

fn assert_same_bits(got: &Topocentric, expected: &Topocentric) {
    for (name, a, b) in [
        ("hour_angle", got.hour_angle, expected.hour_angle),
        (
            "right_ascension",
            got.right_ascension,
            expected.right_ascension,
        ),
        ("declination", got.declination, expected.declination),
        (
            "elevation_uncorrected",
            got.elevation_uncorrected,
            expected.elevation_uncorrected,
        ),
        ("elevation", got.elevation, expected.elevation),
        ("zenith", got.zenith, expected.zenith),
        ("azimuth", got.azimuth, expected.azimuth),
    ] {
        assert_eq!(a.to_bits(), b.to_bits(), "{name}");
    }
}

/// Route P: the one call matches the two parts, bit for bit, at five instants and two sites.
#[test]
fn equals_parts_for_five_instants_and_two_sites() -> Result<(), Error> {
    let instants: [(i32, u32, f64, f64); 5] = [
        (2003, 10, 17.0 + 70_230.0 / 86_400.0, 67.0),
        (2000, 1, 1.5, 64.0),
        (-2000, 1, 1.0, -8_000.0),
        (6000, 1, 1.0, 8_000.0),
        (2024, 6, 21.5, 69.0),
    ];
    let sites = [paper_site(), high_latitude_site()];
    for (year, month, day, delta_t) in instants {
        let jd = julian_day(year, month, day)?;
        for site in &sites {
            let got = solar_position(jd, delta_t, site)?;
            let expected = spa_topocentric(&spa_geocentric(jd, delta_t)?, site)?;
            assert_same_bits(&got, &expected);
            assert!((got.zenith + got.elevation - 90.0).abs() <= 1e-12);
        }
    }
    Ok(())
}

/// Route P: the printed zenith and azimuth of Reda and Andreas (2003-10-17).
#[test]
fn paper_example_zenith_and_azimuth() -> Result<(), Error> {
    let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
    let t = solar_position(jd, 67.0, &paper_site())?;
    assert!((t.zenith - 50.111_62).abs() <= 1e-5);
    assert!((t.azimuth - 194.340_24).abs() <= 1e-5);
    Ok(())
}

/// Route P: an out-of-range Julian day is named `"jd"` even when the site is invalid.
#[test]
fn jd_out_of_range_before_invalid_site() {
    let site = Site {
        latitude: 91.0,
        longitude: 200.0,
        elevation: f64::NAN,
        pressure: 0.0,
        temperature: -300.0,
        atmospheric_refraction: 9.0,
    };
    for jd in [
        990_557.0,
        3_912_881.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(matches!(
            solar_position(jd, 67.0, &site),
            Err(Error::InvalidInput { name, .. }) if name == "jd"
        ));
    }
    assert!(matches!(
        solar_position(2_451_545.0, 8_001.0, &site),
        Err(Error::InvalidInput { name, .. }) if name == "delta_t"
    ));
    assert!(matches!(
        solar_position(2_451_545.0, 67.0, &site),
        Err(Error::InvalidInput { name, .. }) if name == "latitude"
    ));
}
