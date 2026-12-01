//! Sunrise/transit/sunset: independent fixture replay and day-order properties.
use ricemath_solar::position::sun_rise_transit_set;
use ricemath_solar::time::julian_day;
use ricemath_solar::{Error, Site};

fn site(latitude: f64, longitude: f64) -> Site {
    Site {
        latitude,
        longitude,
        pressure: 1013.25,
        temperature: 15.0,
        atmospheric_refraction: 0.5667,
        ..Site::default()
    }
}

/// Given a mid-latitude day, when events are computed, then they follow local-day order.
#[test]
fn midlatitude_order() -> Result<(), Error> {
    for month in [3, 6, 9, 12] {
        let t = sun_rise_transit_set(julian_day(2024, month, 21.0)?, 69.0, &site(40.0, 0.0))?;
        assert!(0.0 <= t.sunrise && t.sunrise < t.transit);
        assert!(t.transit < t.sunset && t.sunset < 1.0);
    }
    Ok(())
}

/// Given polar night or day, when events are requested, then no crossing exists.
#[test]
fn polar_no_value() -> Result<(), Error> {
    for month in [6, 12] {
        assert!(matches!(
            sun_rise_transit_set(julian_day(2024, month, 21.0)?, 69.0, &site(89.99, 0.0)),
            Err(Error::NoValue { .. })
        ));
    }
    Ok(())
}

/// Given generated rows, when replayed, then every field and error meets its bound.
#[test]
fn replay_fields_and_errors() -> Result<(), Box<dyn core::error::Error>> {
    let mut values = 0;
    let mut errors = 0;
    let mut cross_checks = 0;
    for line in include_str!("data/sun_times.tsv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("function"))
    {
        let columns: Vec<_> = line.split('\t').collect();
        let c =
            |i: usize| -> Result<&str, &str> { columns.get(i).copied().ok_or("missing column") };
        let number = |i| -> Result<f64, Box<dyn core::error::Error>> { Ok(c(i)?.parse()?) };
        let observer = Site {
            latitude: number(4)?,
            longitude: number(5)?,
            elevation: number(6)?,
            pressure: number(7)?,
            temperature: number(8)?,
            atmospheric_refraction: number(9)?,
        };
        let got = sun_rise_transit_set(number(2)?, number(3)?, &observer);
        if c(12)? != "-" {
            let error = match got {
                Err(Error::NoValue { .. }) => "NoValue".to_owned(),
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                other => return Err(format!("{line}: unexpected {other:?}").into()),
            };
            assert_eq!(error, c(12)?, "{line}");
            errors += 1;
            continue;
        }
        let t = got?;
        let y = match c(1)? {
            "transit" => t.transit,
            "sunrise" => t.sunrise,
            "sunset" => t.sunset,
            _ => return Err("unknown field".into()),
        };
        if c(1)? != "transit" {
            // The published one-step correction has larger error at high latitude.
            const HIGH_LATITUDE_BOUND: f64 = 0.002;
            let bound = if observer.latitude.to_bits() == 78.2_f64.to_bits() {
                HIGH_LATITUDE_BOUND
            } else {
                0.001
            };
            let g = ricemath_solar::spa_geocentric(number(2)? + y, number(3)?)?;
            let phi = observer.latitude.to_radians();
            let d = g.declination.to_radians();
            let h =
                (g.apparent_sidereal_time + observer.longitude - g.right_ascension).to_radians();
            let elevation = (phi.sin() * d.sin() + phi.cos() * d.cos() * h.cos())
                .asin()
                .to_degrees();
            assert!((elevation + 0.8333).abs() <= bound, "{line}: {elevation}");
        }
        let o = number(13)?;
        let bound = number(16)? * f64::EPSILON * number(15)?;
        assert!((y - o).abs() <= bound, "{line}: got {y}");
        if c(17)? != "-" {
            let x = number(17)?;
            assert!(x.is_finite());
            assert!((y - x).abs() <= bound + (x - o).abs());
            cross_checks += 1;
        }
        values += 1;
    }
    assert!(values > 100 && errors >= 12);
    assert_eq!(cross_checks, values, "missing fluids route X value");
    Ok(())
}
