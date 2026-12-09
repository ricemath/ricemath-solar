//! Tests for mutants of `src/geometry.rs` (see `docs/mutants/4-geometry-float.md`).

use ricemath_solar::geometry::tracker_surface;

// A level axis toward north with the rotation -0.0 has the east component -0.0 and the north
// component +0.0. IEEE 754 gives atan2(-0.0, +0.0) = -0.0, which is not less than zero, so the
// azimuth is not wrapped through 360 and keeps its sign bit.

#[test]
fn tracker_surface_does_not_wrap_a_negative_zero_azimuth_f64() {
    let (tilt, azimuth) = tracker_surface(-0.0_f64, 0.0, 0.0).unwrap();
    assert_eq!(tilt.to_bits(), 0.0_f64.to_bits());
    assert_eq!(azimuth.to_bits(), (-0.0_f64).to_bits());
}

#[test]
fn tracker_surface_does_not_wrap_a_negative_zero_azimuth_f32() {
    let (tilt, azimuth) = tracker_surface(-0.0_f32, 0.0, 0.0).unwrap();
    assert_eq!(tilt.to_bits(), 0.0_f32.to_bits());
    assert_eq!(azimuth.to_bits(), (-0.0_f32).to_bits());
}
