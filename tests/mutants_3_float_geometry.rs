//! Regression checks for mutants of `src/float.rs` and `src/geometry.rs`.
//! The `narrow` checks are in the test module of `src/float.rs`, because `narrow` is private.
//! See `docs/mutants/3-float-geometry.md` for the mutants that no test kills.
use ricemath_solar::Error;
use ricemath_solar::geometry::tracker_surface;

/// A flat panel (rotation 0 on a level axis) has tilt exactly 0, and its azimuth is a value of
/// `[0, 360)` for both signs of a zero rotation and of a zero axis azimuth, in `f64` and `f32`.
/// The azimuth of a flat panel comes from `atan2` of two signed zeros, so it is 0 or 180.
#[test]
fn flat_tracker_surface_has_zero_tilt_and_an_in_range_azimuth() -> Result<(), Error> {
    for rotation in [0.0_f64, -0.0] {
        for axis_azimuth in [0.0_f64, -0.0, 360.0, -360.0] {
            let (tilt, azimuth) = tracker_surface(rotation, 0.0, axis_azimuth)?;
            assert_eq!(tilt.to_bits(), 0, "{rotation:?} {axis_azimuth:?}");
            // `abs` maps -0.0 to 0.0, so either sign of a zero azimuth is accepted.
            let bits = azimuth.abs().to_bits();
            assert!(bits == 0 || bits == 180.0_f64.to_bits(), "{azimuth:?}");
        }
    }
    for rotation in [0.0_f32, -0.0] {
        let (tilt, azimuth) = tracker_surface(rotation, 0.0, 0.0)?;
        assert_eq!(tilt.to_bits(), 0, "{rotation:?}");
        let bits = azimuth.abs().to_bits();
        assert!(bits == 0 || bits == 180.0_f32.to_bits(), "{azimuth:?}");
    }
    Ok(())
}

/// A small negative azimuth is moved into `[0, 360)` by adding 360, and a rotation of 90 on a
/// level north-south axis faces the panel due east (azimuth 90) or, for -90, due west (270).
#[test]
fn tracker_surface_azimuth_wraps_into_the_half_open_range() -> Result<(), Error> {
    let (tilt, azimuth) = tracker_surface(90.0_f64, 0.0, 0.0)?;
    assert!((tilt - 90.0).abs() < 1e-12 && (azimuth - 90.0).abs() < 1e-12);
    let (tilt, azimuth) = tracker_surface(-90.0_f64, 0.0, 0.0)?;
    assert!((tilt - 90.0).abs() < 1e-12 && (azimuth - 270.0).abs() < 1e-12);
    for step in -1800_i32..=1800 {
        let rotation = f64::from(step) / 10.0;
        let (_, azimuth) = tracker_surface(rotation, 20.0, 180.0)?;
        assert!((0.0..360.0).contains(&azimuth), "{rotation} -> {azimuth}");
    }
    Ok(())
}
