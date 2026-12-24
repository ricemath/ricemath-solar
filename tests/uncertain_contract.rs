//! Contract checks of the `_propagate` and `_u` forms that the Python and R bindings rely on:
//! errors that name `std_dev`, a corner with u = 0, a single-output jump that is an error.

use ricemath_solar::decomposition as dc;
use ricemath_solar::uncertain::{Measured, UncertainError};

#[test]
fn bad_std_dev_error_names_std_dev() {
    // Given a negative, infinite or NaN std_dev, when propagation runs, then the error names std_dev.
    for s in [-1.0, f64::INFINITY, f64::NAN] {
        let e = dc::erbs_diffuse_fraction_propagate(&[0.5], &[s], None).unwrap_err();
        assert!(matches!(e, UncertainError::InvalidStdDev));
        assert!(e.to_string().contains("std_dev"), "{e}");
    }
}

#[test]
fn corner_with_zero_std_dev_has_no_division_error() {
    // Given a nominal value on a corner with u = 0, when propagation runs, then std_dev is zero and finite.
    let r = dc::orgill_hollands_diffuse_fraction_propagate(&[0.75_f64], &[0.0_f64], None).unwrap();
    assert!(r.std_dev == 0.0 && r.value.is_finite());
    let plain = dc::orgill_hollands_diffuse_fraction(0.75_f64).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
}

#[test]
fn single_output_jump_is_an_error() {
    // Given a jump within two std_dev on a one-output function, when it runs, then it fails with a reason.
    let e = dc::erbs_diffuse_fraction_u(Measured::new(0.22, 0.01).unwrap()).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable { reason } if !reason.is_empty()));
}
