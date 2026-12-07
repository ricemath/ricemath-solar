//! Sunrise/transit/sunset: independent fixture replay and day-order properties.
#[path = "common/data.rs"]
mod data;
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

/// The route S check of a sunrise or sunset: the geocentric elevation of the Sun at the
/// event is the standard altitude -0.8333 degrees, within 0.001 degrees (0.002 at 78.2).
fn route_s(jd: f64, delta_t: f64, observer: &Site, y: f64) {
    // The published one-step correction has larger error at high latitude.
    const HIGH_LATITUDE_BOUND: f64 = 0.002;
    let bound = if observer.latitude.to_bits() == 78.2_f64.to_bits() {
        HIGH_LATITUDE_BOUND
    } else {
        0.001
    };
    let g = ricemath_solar::spa_geocentric(jd + y, delta_t).unwrap();
    let phi = observer.latitude.to_radians();
    let d = g.declination.to_radians();
    let h = (g.apparent_sidereal_time + observer.longitude - g.right_ascension).to_radians();
    let elevation = (phi.sin() * d.sin() + phi.cos() * d.cos() * h.cos())
        .asin()
        .to_degrees();
    assert!(
        (elevation + 0.8333).abs() <= bound,
        "{jd} {observer:?}: {elevation}"
    );
}

fn eval(function: &str, variant: &str, a: &[f64]) -> Result<f64, Error> {
    assert_eq!(function, "sun_rise_transit_set");
    let observer = Site {
        latitude: a[2],
        longitude: a[3],
        elevation: a[4],
        pressure: a[5],
        temperature: a[6],
        atmospheric_refraction: a[7],
    };
    let t = sun_rise_transit_set(a[0], a[1], &observer)?;
    let y = match variant {
        "transit" => t.transit,
        "sunrise" => t.sunrise,
        "sunset" => t.sunset,
        other => panic!("unknown variant {other}"),
    };
    if variant != "transit" {
        route_s(a[0], a[1], &observer, y);
    }
    Ok(y)
}

/// Given generated rows, when replayed through `tests/common/data.rs`, then every field meets
/// routes O, X and S and there is an input error row for each argument (f64 only: `Site` is f64).
#[test]
fn replay_fields_and_errors() {
    let seen = data::replay::<f64, _>("sun_times.tsv", eval);
    assert_eq!(seen.keys().collect::<Vec<_>>(), ["sun_rise_transit_set"]);
    let s = &seen["sun_rise_transit_set"];
    assert!(s.value_rows > 100 && s.x_rows > 100);
    let want = [
        "atmospheric_refraction",
        "delta_t",
        "elevation",
        "jd_0h_ut",
        "latitude",
        "longitude",
        "pressure",
        "temperature",
    ];
    assert_eq!(s.invalid.iter().collect::<Vec<_>>(), want);
}
