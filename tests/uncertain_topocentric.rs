//! The uncertain forms of `spa_topocentric`: the gradient is compared with a central difference
//! of the plain function, the value has the bits of the plain result, a correlated case follows
//! the first-order rule, and a point on a wrap seam has an unavailable output.

use ricemath_solar::position::SiteU;
use ricemath_solar::spa_topocentric::{
    spa_topocentric, spa_topocentric_propagate, spa_topocentric_u,
};
use ricemath_solar::uncertain::{Measured, Output, OutputP};
use ricemath_solar::{Geocentric, Site};

const V: [f64; 10] = [
    202.0, -9.3, 0.996, 318.0, 39.74, -105.18, 1830.0, 820.0, 11.0, 0.5667,
];

fn plain(x: &[f64; 10]) -> [f64; 4] {
    let g = Geocentric {
        right_ascension: x[0],
        declination: x[1],
        radius_vector: x[2],
        apparent_sidereal_time: x[3],
        ..Geocentric::default()
    };
    let s = Site {
        latitude: x[4],
        longitude: x[5],
        elevation: x[6],
        pressure: x[7],
        temperature: x[8],
        atmospheric_refraction: x[9],
    };
    let t = spa_topocentric(&g, &s).unwrap();
    [t.zenith, t.azimuth, t.hour_angle, t.declination]
}

fn grad(o: OutputP<f64, 10>) -> [f64; 10] {
    match o {
        OutputP::Available(p) => p.gradient,
        OutputP::Unavailable { reason } => panic!("unavailable: {reason}"),
    }
}

#[test]
fn spa_topocentric_gradient_matches_central_difference() {
    // Given a point away from the seams, when the gradient is compared with a central difference, then they agree.
    let u = [0.01, 0.0, 0.0, 0.0, 0.01, 0.01, 10.0, 5.0, 1.0, 0.1];
    let r = spa_topocentric_propagate(&V, &u, None).unwrap();
    let h = [1e-3, 1e-3, 1e-6, 1e-3, 1e-3, 1e-3, 1.0, 1.0, 0.1, 0.01];
    let outs = [r.zenith, r.azimuth, r.hour_angle, r.declination];
    for i in 0..10 {
        let (mut a, mut b) = (V, V);
        a[i] += h[i];
        b[i] -= h[i];
        let (fa, fb) = (plain(&a), plain(&b));
        for (k, o) in outs.iter().enumerate() {
            let fd = (fa[k] - fb[k]) / (2.0 * h[i]);
            let g = grad(*o)[i];
            assert!(
                (g - fd).abs() <= 1e-4 * fd.abs().max(1e-3),
                "output {k} input {i}: {g} vs {fd}"
            );
        }
    }
    let OutputP::Available(z) = r.zenith else {
        panic!("zenith unavailable")
    };
    assert_eq!(z.value.to_bits(), plain(&V)[0].to_bits());
}

#[test]
fn spa_topocentric_u_exact_inputs_give_zero_std_dev() {
    // Given exact inputs, when the _u form runs, then the std_dev of the zenith is 0 and the value is the plain value.
    let site = Site {
        latitude: V[4],
        longitude: V[5],
        elevation: V[6],
        pressure: V[7],
        temperature: V[8],
        atmospheric_refraction: V[9],
    };
    let e = spa_topocentric_u(
        Measured::exact(V[0]),
        Measured::exact(V[1]),
        Measured::exact(V[2]),
        Measured::exact(V[3]),
        &SiteU::exact(&site),
    )
    .unwrap();
    assert!(matches!(e.zenith, Output::Available(p)
        if p.std_dev == 0.0 && p.value.to_bits() == plain(&V)[0].to_bits()));
}

#[test]
fn spa_topocentric_correlation_follows_the_first_order_rule() {
    // Given a correlation of 0.8 between latitude and longitude, when the zenith std_dev is compared with J C J^T, then they agree.
    let u = [0.0, 0.0, 0.0, 0.0, 0.05, 0.05, 0.0, 0.0, 0.0, 0.0];
    let mut c = [[0.0; 10]; 10];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    c[4][5] = 0.8;
    c[5][4] = 0.8;
    let free = spa_topocentric_propagate(&V, &u, None).unwrap();
    let corr = spa_topocentric_propagate(&V, &u, Some(&c)).unwrap();
    let (OutputP::Available(f), OutputP::Available(k)) = (free.zenith, corr.zenith) else {
        panic!("zenith unavailable")
    };
    let g = f.gradient;
    let var = (g[4] * 0.05).powi(2) + (g[5] * 0.05).powi(2) + 2.0 * 0.8 * g[4] * g[5] * 0.0025;
    assert!((k.std_dev - var.sqrt()).abs() <= 1e-12 * var.sqrt().max(1e-12));
    assert!((k.std_dev - f.std_dev).abs() > 1e-9);
}

#[test]
fn spa_topocentric_hour_angle_seam_is_unavailable() {
    // Given an hour angle of 0 (the wrap seam), when the right ascension has a std_dev, then the hour angle is unavailable.
    let mut v = V;
    v[3] = v[0] - v[5]; // sidereal time + longitude - right ascension = 0
    let u = [0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let r = spa_topocentric_propagate(&v, &u, None).unwrap();
    assert!(matches!(r.hour_angle, OutputP::Unavailable { .. }));
}

#[test]
fn spa_topocentric_rejects_the_plain_errors() {
    // Given a latitude of 91, when the _propagate form runs, then it returns an error.
    let mut v = V;
    v[4] = 91.0;
    assert!(spa_topocentric_propagate(&v, &[0.0; 10], None).is_err());
}
