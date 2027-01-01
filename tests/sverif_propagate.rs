//! Independent check (finding F6, D3.17, D3.19): the `_propagate` form with no correlation gives
//! the value and the `std_dev` of the `_u` form, and the `std_dev` of the Ross form equals the
//! root sum of squares of the derivatives of its defining formula, written here from the formula
//! and not taken from the crate gradient.

use ricemath_solar::cell_temperature::{ross_temperature_propagate, ross_temperature_u};
use ricemath_solar::uncertain::Measured;

const CASES: [([f64; 3], [f64; 3]); 4] = [
    ([800.0, 25.0, 45.0], [0.5, 0.5, 0.0]),
    ([1000.0, 10.0, 47.0], [20.0, 1.5, 2.0]),
    ([150.0, -5.0, 41.5], [3.0, 0.2, 0.7]),
    ([0.0, 30.0, 44.0], [0.0, 1.0, 1.0]),
];

#[test]
fn ross_propagate_equals_u_form_without_correlation() {
    for (v, s) in CASES {
        let u = ross_temperature_u(
            Measured::new(v[0], s[0]).unwrap(),
            Measured::new(v[1], s[1]).unwrap(),
            Measured::new(v[2], s[2]).unwrap(),
        )
        .unwrap();
        let p = ross_temperature_propagate(&v, &s, None).unwrap();
        assert_eq!(u.value.to_bits(), p.value.to_bits());
        let rel = (u.std_dev - p.std_dev).abs() / u.std_dev.abs().max(1e-300);
        assert!(rel < 1e-12, "{u:?} {p:?}");
    }
}

#[test]
fn ross_std_dev_matches_derivative_of_formula() {
    for (v, s) in CASES {
        // T = temp_air + poa_global * (noct - 20) / 800
        let d_poa = (v[2] - 20.0) / 800.0;
        let d_air = 1.0;
        let d_noct = v[0] / 800.0;
        let want =
            ((d_poa * s[0]).powi(2) + (d_air * s[1]).powi(2) + (d_noct * s[2]).powi(2)).sqrt();
        let u = ross_temperature_u(
            Measured::new(v[0], s[0]).unwrap(),
            Measured::new(v[1], s[1]).unwrap(),
            Measured::new(v[2], s[2]).unwrap(),
        )
        .unwrap();
        assert!(
            (u.std_dev - want).abs() <= 1e-12 * want.max(1.0),
            "{} vs {want}",
            u.std_dev
        );
    }
}
