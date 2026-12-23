//! The uncertain forms of `spa_geocentric`, `solar_position` and `sun_rise_transit_set`: the
//! gradient is compared with a central difference of the plain function, the value has the bits of
//! the plain result and exact inputs give std_dev 0.

#![expect(clippy::float_cmp, reason = "bit equality is the point of the test")]

use ricemath_solar::Site;
use ricemath_solar::position::{
    SiteU, solar_position, solar_position_propagate, solar_position_u, sun_rise_transit_set,
    sun_rise_transit_set_propagate,
};
use ricemath_solar::spa_geocentric::{spa_geocentric, spa_geocentric_propagate, spa_geocentric_u};
use ricemath_solar::uncertain::{Measured, Output, OutputP};

fn site_of(v: &[f64; 8]) -> Site {
    Site {
        latitude: v[2],
        longitude: v[3],
        elevation: v[4],
        pressure: v[5],
        temperature: v[6],
        atmospheric_refraction: v[7],
    }
}

fn near(a: f64, b: f64, scale: f64) -> bool {
    (a - b).abs() <= 1e-5 * scale.max(1e-3)
}

fn grad_of<const N: usize>(o: OutputP<f64, N>) -> [f64; N] {
    match o {
        OutputP::Available(p) => p.gradient,
        OutputP::Unavailable { reason } => panic!("unavailable: {reason}"),
    }
}

#[test]
fn spa_geocentric_gradient_matches_central_difference() {
    // Given a point away from the seams, when the gradient is compared with a central difference, then they agree.
    let v = [2_458_000.3, 69.0];
    let r = spa_geocentric_propagate(&v, &[0.001, 1.0], None).unwrap();
    let h = [1e-3, 1.0];
    let f = |x: [f64; 2]| {
        let g = spa_geocentric(x[0], x[1]).unwrap();
        [
            g.declination,
            g.radius_vector,
            g.right_ascension,
            g.apparent_sidereal_time,
        ]
    };
    let outs = [
        r.declination,
        r.radius_vector,
        r.right_ascension,
        r.apparent_sidereal_time,
    ];
    for i in 0..2 {
        let (mut a, mut b) = (v, v);
        a[i] += h[i];
        b[i] -= h[i];
        let (fa, fb) = (f(a), f(b));
        for (k, o) in outs.iter().enumerate() {
            let fd = (fa[k] - fb[k]) / (2.0 * h[i]);
            let g = grad_of(*o)[i];
            assert!(near(g, fd, fd.abs()), "output {k} input {i}: {g} vs {fd}");
        }
    }
    let g = spa_geocentric(v[0], v[1]).unwrap();
    let OutputP::Available(d) = r.declination else {
        panic!("declination unavailable")
    };
    assert_eq!(d.value.to_bits(), g.declination.to_bits());
}

#[test]
fn solar_position_gradient_matches_central_difference() {
    // Given a daytime point, when the gradient is compared with a central difference, then they agree.
    let v = [
        2_458_000.3,
        69.0,
        40.0,
        -105.0,
        1800.0,
        840.0,
        11.0,
        0.5667,
    ];
    let u = [0.001, 1.0, 0.01, 0.01, 10.0, 5.0, 1.0, 0.1];
    let r = solar_position_propagate(&v, &u, None).unwrap();
    let h = [1e-4, 0.5, 1e-3, 1e-3, 1.0, 1.0, 0.1, 0.01];
    let f = |x: [f64; 8]| {
        let t = solar_position(x[0], x[1], &site_of(&x)).unwrap();
        [t.zenith, t.azimuth, t.hour_angle, t.declination]
    };
    let outs = [r.zenith, r.azimuth, r.hour_angle, r.declination];
    for i in 0..8 {
        let (mut a, mut b) = (v, v);
        a[i] += h[i];
        b[i] -= h[i];
        let (fa, fb) = (f(a), f(b));
        for (k, o) in outs.iter().enumerate() {
            let fd = (fa[k] - fb[k]) / (2.0 * h[i]);
            let g = grad_of(*o)[i];
            assert!(
                near(g, fd, fd.abs().max(1e-4)),
                "output {k} input {i}: {g} vs {fd}"
            );
        }
    }
    let t = solar_position(v[0], v[1], &site_of(&v)).unwrap();
    let OutputP::Available(z) = r.zenith else {
        panic!("zenith unavailable")
    };
    assert_eq!(z.value.to_bits(), t.zenith.to_bits());
    let e = solar_position_u(
        Measured::exact(v[0]),
        Measured::exact(v[1]),
        &SiteU::exact(&site_of(&v)),
    )
    .unwrap();
    assert!(matches!(e.zenith, Output::Available(p) if p.std_dev == 0.0));
}

#[test]
fn sun_times_gradient_matches_central_difference() {
    // Given a mid-latitude day, when the gradient is compared with a central difference, then they agree.
    let v = [
        2_458_849.5,
        69.0,
        39.74,
        -105.18,
        1830.0,
        820.0,
        11.0,
        0.5667,
    ];
    let u = [0.0, 1.0, 0.01, 0.01, 10.0, 5.0, 1.0, 0.1];
    let r = sun_rise_transit_set_propagate(&v, &u, None).unwrap();
    let h = [1e-3, 1.0, 1e-3, 1e-3, 1.0, 1.0, 0.1, 0.01];
    let f = |x: [f64; 8]| {
        let t = sun_rise_transit_set(x[0], x[1], &site_of(&x)).unwrap();
        [t.transit, t.sunrise, t.sunset]
    };
    let outs = [r.transit, r.sunrise, r.sunset];
    for i in 1..8 {
        let (mut a, mut b) = (v, v);
        a[i] += h[i];
        b[i] -= h[i];
        let (fa, fb) = (f(a), f(b));
        for (k, o) in outs.iter().enumerate() {
            let fd = (fa[k] - fb[k]) / (2.0 * h[i]);
            let g = grad_of(*o)[i];
            assert!(
                near(g, fd, fd.abs().max(1e-6)),
                "output {k} input {i}: {g} vs {fd}"
            );
        }
    }
}

#[test]
fn spa_geocentric_u_value_bits_and_exact_inputs() {
    // Given exact inputs, when spa_geocentric_u runs, then std_dev is 0 and the value has the plain bits.
    let g = spa_geocentric(2_451_545.0, 64.0).unwrap();
    let r = spa_geocentric_u(Measured::exact(2_451_545.0), Measured::exact(64.0)).unwrap();
    assert!(matches!(r.equation_of_time, Output::Available(p)
        if p.std_dev == 0.0 && p.value.to_bits() == g.equation_of_time.to_bits()));
}
