//! Sunrise/transit/sunset: independent fixture replay and day-order properties.
use ricemath_solar::position::sun_rise_transit_set;
use ricemath_solar::time::julian_day;
use ricemath_solar::{Error, Site};

fn site(latitude: f64, longitude: f64) -> Site {
    Site {
        latitude,
        longitude,
        elevation: 0.0,
        pressure: 1013.25,
        temperature: 15.0,
        atmospheric_refraction: 0.5667,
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
