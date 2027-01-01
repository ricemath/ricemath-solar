//! Regression tests for the remaining uncertainty forms.
use ricemath_solar::uncertain::Measured;
#[test]
fn julian_day_has_the_unit_day_derivative() {
    let day = Measured::new(12.5_f64, 0.02).unwrap();
    let r = ricemath_solar::uncertain_rest::julian_day_u(2026, 6, day).unwrap();
    assert_eq!(r.value.to_bits(), ricemath_solar::julian_day(2026, 6, day.value()).unwrap().to_bits());
    assert_eq!(r.std_dev, day.std_dev());
}
