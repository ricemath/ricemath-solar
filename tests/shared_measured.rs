//! The measured-value type is the shared one of `ricemath-core`: it goes into a `_u` function with
//! no conversion, and `from_fraction` gives an input with no uncertainty.

use ricemath_solar::clearsky::{haurwitz_ghi, haurwitz_ghi_u};
use ricemath_solar::uncertain::UncertainError;

#[test]
fn shared_measured_goes_into_u_function() {
    let m: num_core::measured::Measured<f64> =
        num_core::measured::Measured::new(30.0, 0.3).unwrap();
    let r = haurwitz_ghi_u(m).unwrap();
    let plain: f64 = haurwitz_ghi(30.0).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(r.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_no_uncertainty() {
    let f = num_core::Fraction::new(60, 2).unwrap();
    let m = num_core::measured::Measured::<f64>::from_fraction(f).unwrap();
    assert_eq!(m.value(), 30.0);
    assert_eq!(m.std_dev(), 0.0);
    let r = haurwitz_ghi_u(m).unwrap();
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn reexported_types_are_the_shared_types() {
    let m: num_core::measured::Measured<f64> = ricemath_solar::uncertain::Measured::exact(1.0);
    assert_eq!(m.std_dev(), 0.0);
    let _: num_core::Fraction = ricemath_solar::uncertain::Fraction::new(1, 3).unwrap();
}

#[test]
fn bad_std_dev_error_text_is_the_same() {
    fn make() -> Result<num_core::measured::Measured<f64>, UncertainError> {
        Ok(num_core::measured::Measured::new(1.0, -1.0)?)
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::InvalidStdDev);
    assert_eq!(
        e.to_string(),
        "invalid std_dev: must be finite and not negative"
    );
}
