//! The uncertain forms of `perez_components`: the gradient is compared with a central difference
//! of the plain function, the value has the bits of the plain result, and a point on a clearness
//! bin bound has unavailable outputs.

use ricemath_solar::transposition::{
    perez_components, perez_components_propagate, perez_components_u,
};
use ricemath_solar::uncertain::{Measured, Output, OutputP, UncertainError};

const V: [f64; 8] = [30.0, 180.0, 40.0, 150.0, 800.0, 100.0, 1361.0, 1.3];

fn plain(x: &[f64; 8]) -> [f64; 3] {
    let p = perez_components(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]).unwrap();
    [p.isotropic, p.circumsolar, p.horizon]
}

fn grad(o: OutputP<f64, 8>) -> [f64; 8] {
    match o {
        OutputP::Available(p) => p.gradient,
        OutputP::Unavailable { reason } => panic!("unavailable: {reason}"),
    }
}

#[test]
fn perez_components_gradient_matches_central_difference() {
    // Given a point inside a bin, when the gradient is compared with a central difference, then they agree.
    let u = [0.5, 1.0, 0.5, 1.0, 5.0, 2.0, 2.0, 0.05];
    let r = perez_components_propagate(&V, &u, None).unwrap();
    let h = [1e-3, 1e-3, 1e-3, 1e-3, 1e-2, 1e-3, 1e-2, 1e-4];
    let outs = [r.isotropic, r.circumsolar, r.horizon];
    for i in 0..8 {
        let (mut a, mut b) = (V, V);
        a[i] += h[i];
        b[i] -= h[i];
        let (fa, fb) = (plain(&a), plain(&b));
        for (k, o) in outs.iter().enumerate() {
            let fd = (fa[k] - fb[k]) / (2.0 * h[i]);
            let g = grad(*o)[i];
            assert!(
                (g - fd).abs() <= 1e-4 * fd.abs().max(1e-2),
                "output {k} input {i}: {g} vs {fd}"
            );
        }
    }
    let OutputP::Available(c) = r.circumsolar else {
        panic!("circumsolar unavailable")
    };
    assert_eq!(c.value.to_bits(), plain(&V)[1].to_bits());
}

#[test]
fn perez_components_u_exact_inputs_give_zero_std_dev() {
    // Given exact inputs, when the _u form runs, then the std_dev is 0.
    let m = Measured::exact;
    let r = perez_components_u(
        m(V[0]),
        m(V[1]),
        m(V[2]),
        m(V[3]),
        m(V[4]),
        m(V[5]),
        m(V[6]),
        m(V[7]),
    )
    .unwrap();
    assert!(matches!(r.horizon, Output::Available(p) if p.std_dev == 0.0));
}

#[test]
fn perez_components_clearness_bin_bound_is_unavailable() {
    // Given dni so that the clearness is on the first bin bound, when dni has a std_dev, then the outputs are unavailable.
    let bound = 1.065;
    let kz3 = 1.041 * 40.0_f64.to_radians().powi(3);
    // e = ((dhi + dni) / dhi + kz3) / (1 + kz3) = bound
    let mut v = V;
    v[4] = (bound * (1.0 + kz3) - kz3 - 1.0) * v[5];
    let mut u = [0.0; 8];
    u[4] = 10.0;
    // Every output jumps there, so no output is left.
    let r = perez_components_propagate(&v, &u, None);
    assert!(
        matches!(r, Err(UncertainError::Unavailable { .. })),
        "{r:?}"
    );
}

#[test]
fn perez_components_rejects_the_plain_errors() {
    // Given a negative dhi, when the _propagate form runs, then it returns an error.
    let mut v = V;
    v[5] = -1.0;
    assert!(perez_components_propagate(&v, &[0.0; 8], None).is_err());
}
