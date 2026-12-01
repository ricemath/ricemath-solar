//! Geocentric SPA fixture replay and independent physical and input properties.
mod common;

use ricemath_solar::spa_geocentric::spa_geocentric;
use ricemath_solar::time::julian_day;
use ricemath_solar::{Error, Geocentric};

fn field(variant: &str, g: &Geocentric) -> f64 {
    match variant {
        "heliocentric_longitude" => g.heliocentric_longitude,
        "heliocentric_latitude" => g.heliocentric_latitude,
        "radius_vector" => g.radius_vector,
        "nutation_longitude" => g.nutation_longitude,
        "nutation_obliquity" => g.nutation_obliquity,
        "true_obliquity" => g.true_obliquity,
        "apparent_longitude" => g.apparent_longitude,
        "apparent_sidereal_time" => g.apparent_sidereal_time,
        "right_ascension" => g.right_ascension,
        "declination" => g.declination,
        "equation_of_time" => g.equation_of_time,
        _ => f64::NAN,
    }
}

#[test]
fn replay_f64() {
    let (rows, errors, _) = common::replay::<f64, _>("spa_geocentric", |v, a| {
        spa_geocentric(a[0], a[1]).map(|g| field(v, &g))
    });
    assert_eq!((rows, errors), (162, 8));
}

#[test]
fn yearly_physical_bounds() -> Result<(), Error> {
    let start = julian_day(2000, 1, 1.0)?;
    for day in (0..=365).step_by(5) {
        let g = spa_geocentric(start + f64::from(day), 64.0)?;
        for angle in [
            g.heliocentric_longitude,
            g.apparent_longitude,
            g.apparent_sidereal_time,
            g.right_ascension,
        ] {
            assert!((0.0..360.0).contains(&angle), "day={day}, angle={angle}");
        }
        assert!(g.declination.abs() <= g.true_obliquity);
        assert!(g.radius_vector > 0.98 && g.radius_vector < 1.02);
        assert!((-17.0..=17.0).contains(&g.equation_of_time));
    }
    Ok(())
}

#[test]
fn invalid_inputs_and_check_order() {
    for (jd, delta_t, expected) in [
        (990_557.0, 0.0, "jd"),
        (3_912_881.0, 0.0, "jd"),
        (2_451_545.0, 8001.0, "delta_t"),
        (2_451_545.0, -8001.0, "delta_t"),
        (f64::NAN, 0.0, "jd"),
        (f64::INFINITY, 0.0, "jd"),
        (2_451_545.0, f64::NAN, "delta_t"),
        (2_451_545.0, f64::NEG_INFINITY, "delta_t"),
        (f64::NAN, f64::NAN, "jd"),
    ] {
        assert!(matches!(spa_geocentric(jd, delta_t),
            Err(Error::InvalidInput { name, .. }) if name == expected));
    }
}

#[test]
fn j2000_and_closed_input_endpoints() -> Result<(), Error> {
    let g = spa_geocentric(2_451_545.0, 64.0)?;
    assert!((-23.1..-22.9).contains(&g.declination));
    assert!((-3.5..-2.9).contains(&g.equation_of_time));
    for jd in [990_557.5, 3_912_880.5] {
        for delta_t in [-8000.0, 8000.0] {
            let g = spa_geocentric(jd, delta_t)?;
            assert!(g.declination.is_finite());
            assert!(g.equation_of_time.is_finite());
        }
    }
    Ok(())
}
