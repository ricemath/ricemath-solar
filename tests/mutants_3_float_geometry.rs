//! Regression checks for mutants of `src/float.rs` and `src/geometry.rs`.
//! The `narrow` checks are in the test module of `src/float.rs`, because `narrow` is private.
use ricemath_solar::Error;
use ricemath_solar::geometry::tracker_surface;

/// A flat panel (rotation 0 on a level axis) has tilt 0 and the documented azimuth 0,
/// in the half-open range `[0, 360)`, for both signs of a zero rotation.
#[test]
fn flat_tracker_surface_has_zero_tilt_and_zero_azimuth() -> Result<(), Error> {
    for rotation in [0.0_f64, -0.0] {
        for axis_azimuth in [0.0_f64, -0.0, 360.0, -360.0] {
            let (tilt, azimuth) = tracker_surface(rotation, 0.0, axis_azimuth)?;
            println!("rotation {rotation:?} axis {axis_azimuth:?}: tilt {tilt:?} azimuth {azimuth:?}");
            assert_eq!(tilt, 0.0);
            assert_eq!(azimuth, 0.0);
        }
    }
    for rotation in [0.0_f32, -0.0] {
        let (tilt, azimuth) = tracker_surface(rotation, 0.0, 0.0)?;
        println!("f32 rotation {rotation:?}: tilt {tilt:?} azimuth {azimuth:?}");
        assert_eq!(tilt, 0.0);
        assert_eq!(azimuth, 0.0);
    }
    Ok(())
}
