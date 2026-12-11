//! Tests for mutants of `src/float.rs` and `src/geometry.rs` (see `docs/mutants/5-float-geometry.md`).

use ricemath_solar::geometry::tracker_rotation;

#[test]
fn backtrack_at_ratio_one_keeps_zero_rotation() {
    let r = tracker_rotation(0.0_f64, 0.0, 0.0, 0.0, 90.0, 1.0, true).unwrap();
    assert_eq!(r.abs().to_bits(), 0);
}
