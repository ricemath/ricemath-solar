//! Uncertain forms of `haurwitz_ghi` and `boland_diffuse_fraction`: bit equality with the plain
//! call, exact inputs, corner and limit warnings, and a check of the gradient against a central
//! difference of the plain call (a test check only; the library derivative is exact).

#![expect(
    clippy::cast_possible_truncation,
    clippy::bool_assert_comparison,
    reason = "bit equality is the point of these tests"
)]

use ricemath_solar::clearsky::{haurwitz_ghi, haurwitz_ghi_propagate, haurwitz_ghi_u};
use ricemath_solar::decomposition::{
    boland_diffuse_fraction, boland_diffuse_fraction_propagate, boland_diffuse_fraction_u,
};
use ricemath_solar::uncertain::{Measured, UncertainError, Warning};

#[test]
fn haurwitz_value_bits_and_exact_input() {
    for z in [0.0, 10.0, 45.0, 80.0, 89.9, 90.0, 120.0] {
        let plain: f64 = haurwitz_ghi(z).unwrap();
        let r = haurwitz_ghi_u(Measured::new(z, 0.3).unwrap()).unwrap();
        assert_eq!(r.value.to_bits(), plain.to_bits());
        let e = haurwitz_ghi_u(Measured::exact(z)).unwrap();
        assert_eq!(e.std_dev, 0.0);
        let f: f32 = haurwitz_ghi(z as f32).unwrap();
        let rf = haurwitz_ghi_u(Measured::new(z as f32, 0.3).unwrap()).unwrap();
        assert_eq!(rf.value.to_bits(), f.to_bits());
    }
}

#[test]
fn haurwitz_gradient_matches_central_difference_and_corner_warns() {
    let h: f64 = 1e-5;
    for z in [10.0_f64, 45.0, 80.0] {
        let g = haurwitz_ghi_propagate(&[z], &[0.1], None).unwrap().gradient[0];
        let fd = (haurwitz_ghi(z + h).unwrap() - haurwitz_ghi(z - h).unwrap()) / (2.0 * h);
        assert!((g - fd).abs() <= 1e-6 * fd.abs().max(1.0), "{z}: {g} {fd}");
    }
    let near = haurwitz_ghi_u(Measured::new(89.5, 0.5).unwrap()).unwrap();
    assert_eq!(near.warning, Some(Warning::NearLimit { input: "zenith" }));
    let above = haurwitz_ghi_u(Measured::new(95.0, 0.5).unwrap()).unwrap();
    assert_eq!(
        (above.value, above.std_dev, above.warning),
        (0.0, 0.0, None)
    );
    assert_eq!(
        haurwitz_ghi_u(Measured::new(181.0, 0.5).unwrap())
            .map(|r| r.value)
            .is_err(),
        true
    );
    assert!(matches!(
        haurwitz_ghi_u(Measured::new(30.0, 0.5).unwrap().into_bad()),
        Err(UncertainError::InvalidStdDev)
    ));
}

trait Bad {
    fn into_bad(self) -> Self;
}
impl Bad for Measured<f64> {
    fn into_bad(self) -> Self {
        // SAFETY: `Measured<f64>` is `repr(C)` with two `f64` fields, the layout of `[f64; 2]`.
        // The shared type has no private invariant in memory; the `_u` function checks the value.
        unsafe { core::mem::transmute::<[f64; 2], Self>([self.value(), f64::NAN]) }
    }
}

#[test]
fn boland_bits_gradient_and_limits() {
    let (k, a, b) = (0.4, 6.63, 0.5);
    let plain: f64 = boland_diffuse_fraction(k, a, b).unwrap();
    let r = boland_diffuse_fraction_u(
        Measured::new(k, 0.01).unwrap(),
        Measured::exact(a),
        Measured::exact(b),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert_eq!(r.warning, None);
    let p = boland_diffuse_fraction_propagate(&[k, a, b], &[0.01, 0.1, 0.01], None).unwrap();
    let h = 1e-6;
    let f = |v: [f64; 3]| boland_diffuse_fraction(v[0], v[1], v[2]).unwrap();
    for i in 0..3 {
        let (mut hi, mut lo) = ([k, a, b], [k, a, b]);
        hi[i] += h;
        lo[i] -= h;
        let fd = (f(hi) - f(lo)) / (2.0 * h);
        assert!((p.gradient[i] - fd).abs() < 1e-7, "input {i}");
    }
    let edge = boland_diffuse_fraction_u(
        Measured::new(0.99, 0.01).unwrap(),
        Measured::exact(a),
        Measured::exact(b),
    )
    .unwrap();
    assert_eq!(
        edge.warning,
        Some(Warning::NearLimit {
            input: "clearness_index"
        })
    );
    let exact =
        boland_diffuse_fraction_u(Measured::exact(k), Measured::exact(a), Measured::exact(b))
            .unwrap();
    assert_eq!(exact.std_dev, 0.0);
    assert!(
        boland_diffuse_fraction_u(Measured::exact(1.5), Measured::exact(a), Measured::exact(b))
            .is_err()
    );
}
