//! Regression checks for exact boundaries and observable floating-point results.
use ricemath_solar::cell_temperature::noct_simple_temperature;
use ricemath_solar::geometry::{profile_angle, tracker_rotation, tracker_surface};
use ricemath_solar::iam::table_iam;
use ricemath_solar::position::{analytic_sun_position, hour_angle};
use ricemath_solar::{Error, Geocentric, Site, spa_topocentric};

#[test]
fn noct_requires_a_temperature_above_twenty() {
    // Given NOCT at or below the reference temperature, when evaluated, then it is invalid.
    for noct in [20_i16, 0, -1] {
        assert!(matches!(
            noct_simple_temperature(800.0_f64, 25.0, f64::from(noct), 0.0, 1.0),
            Err(Error::InvalidInput { name: "noct", .. })
        ));
        assert!(matches!(
            noct_simple_temperature(800.0_f32, 25.0, f32::from(noct), 0.0, 1.0),
            Err(Error::InvalidInput { name: "noct", .. })
        ));
    }
}

#[test]
fn hour_angle_preserves_a_small_noon_offset() -> Result<(), Error> {
    // Given local noon plus an exactly representable time correction, then retain its bits.
    assert_eq!(
        hour_angle(12.0_f64, 0.0, 4.0 * f64::EPSILON)?.to_bits(),
        f64::EPSILON.to_bits()
    );
    assert_eq!(
        hour_angle(12.0_f32, 0.0, 4.0 * f32::EPSILON)?.to_bits(),
        f32::EPSILON.to_bits()
    );
    assert_eq!(hour_angle(12.0_f64, 1.0, 0.0)?.to_bits(), 1.0_f64.to_bits());
    Ok(())
}

#[test]
fn north_facing_sun_wraps_to_zero() -> Result<(), Error> {
    // Given a sun due north, when azimuth wraps through 360, then return zero.
    assert_eq!(
        analytic_sun_position(0.0_f64, 20.0, 0.0)?.1.to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        analytic_sun_position(0.0_f32, 20.0, 0.0)?.1.to_bits(),
        0.0_f32.to_bits()
    );
    Ok(())
}

#[test]
fn profile_angle_is_invariant_under_common_azimuth_rotation() -> Result<(), Error> {
    // Given aligned sun and rows, when both rotate, then the profile stays at 45 degrees.
    for azimuth in [0.0, 45.0, 90.0, 135.0] {
        assert!((profile_angle(45.0_f64, azimuth, azimuth)? - 45.0).abs() < 1e-12);
    }
    Ok(())
}

#[test]
fn tracker_north_azimuth_is_zero() -> Result<(), Error> {
    // Given a signed-zero axis tilt and zero rotation, then zero azimuth is retained.
    assert_eq!(
        tracker_surface(0.0_f64, -0.0, 0.0)?.1.to_bits(),
        0.0_f64.to_bits()
    );
    Ok(())
}

#[test]
fn backtracking_tangent_keeps_rotation() -> Result<(), Error> {
    // Given overhead sun and full coverage, when backtracking is enabled, then retain zero.
    let plain = tracker_rotation(0.0_f64, 0.0, 0.0, 0.0, 90.0, 1.0, false)?;
    let corrected = tracker_rotation(0.0_f64, 0.0, 0.0, 0.0, 90.0, 1.0, true)?;
    assert_eq!(corrected.to_bits(), plain.to_bits());
    Ok(())
}

#[test]
fn table_accepts_two_knots_and_preserves_interior_knot_bits() -> Result<(), Error> {
    // Given two knots, then interpolation is valid; at an interior knot retain the supplied bits.
    assert_eq!(
        table_iam(45.0_f64, &[0.0, 90.0], &[1.0, 0.0])?.to_bits(),
        0.5_f64.to_bits()
    );
    let small = f64::EPSILON / 4.0;
    assert_eq!(
        table_iam(45.0, &[0.0, 45.0, 90.0], &[1.0, small, 0.0])?.to_bits(),
        small.to_bits()
    );
    let small = f32::EPSILON / 4.0;
    assert_eq!(
        table_iam(45.0, &[0.0, 45.0, 90.0], &[1.0, small, 0.0])?.to_bits(),
        small.to_bits()
    );
    Ok(())
}

#[test]
fn refraction_is_applied_at_the_exact_cutoff() -> Result<(), Error> {
    // Given a cutoff equal to geometric elevation, then refraction is included at equality.
    let g = Geocentric {
        radius_vector: 1.0,
        apparent_sidereal_time: 91.0,
        ..Geocentric::default()
    };
    let mut site = Site {
        pressure: 1010.0,
        temperature: 10.0,
        atmospheric_refraction: -5.0,
        ..Site::default()
    };
    let below = spa_topocentric(&g, &site)?;
    site.atmospheric_refraction = -below.elevation_uncorrected - 0.266_67;
    assert_eq!(
        (-(0.266_67 + site.atmospheric_refraction)).to_bits(),
        below.elevation_uncorrected.to_bits()
    );
    let at = spa_topocentric(&g, &site)?;
    assert!(at.elevation > at.elevation_uncorrected);
    Ok(())
}

#[test]
fn polar_azimuth_retains_the_hour_angle_offset() -> Result<(), Error> {
    // At the north pole with zero declination, azimuth is the hour angle plus 180 degrees.
    let hour = -77.215_379_066_879_25_f64;
    assert_eq!(
        analytic_sun_position(90.0, 0.0, hour)?.1.to_bits(),
        (180.0 + hour).to_bits()
    );
    Ok(())
}

#[test]
fn topocentric_polar_azimuth_retains_the_sidereal_offset() -> Result<(), Error> {
    // With vanishing parallax at the north pole, the azimuth follows sidereal rotation.
    let sidereal = 282.784_620_933_120_75_f64;
    let g = Geocentric {
        radius_vector: f64::MAX,
        apparent_sidereal_time: sidereal,
        ..Geocentric::default()
    };
    let site = Site {
        latitude: 90.0,
        pressure: 1010.0,
        temperature: 10.0,
        ..Site::default()
    };
    assert_eq!(
        spa_topocentric(&g, &site)?.azimuth.to_bits(),
        (sidereal - 180.0).to_bits()
    );
    Ok(())
}
