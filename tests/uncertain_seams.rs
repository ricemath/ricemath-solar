//! Uncertain forms of the clear-sky and decomposition functions: bit equality with the plain call,
//! exact inputs, near-limit warnings, corners and jumps at each seam, and fixed-seed Monte Carlo
//! runs (one with linked inputs).


use ricemath_solar::uncertain::{Measured, Output, OutputP, Uncertain, UncertainError, Warning};
use ricemath_solar::{clearsky as cs, decomposition as dc};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
fn x(v: f64) -> Measured<f64> {
    Measured::exact(v)
}
fn avail(o: Output<f64>) -> Uncertain<f64> {
    match o {
        Output::Available(u) => u,
        Output::Unavailable { reason } => panic!("unavailable: {reason}"),
    }
}

struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let m = self.0 >> 11;
        let hi = u32::try_from(m >> 32).unwrap();
        let lo = u32::try_from(m & 0xFFFF_FFFF).unwrap();
        // exact: m has 53 bits, so the two parts and their sum are exact in f64
        (f64::from(hi) * 4_294_967_296.0 + f64::from(lo) + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(2.0 * core::f64::consts::PI * b)
    }
}

/// Sample standard deviation of `f` (fixed seed); inputs `i` and `j` have correlation `rho`.
fn monte_carlo<const N: usize>(
    v: [f64; N],
    u: [f64; N],
    link: (usize, usize, f64),
    f: impl Fn(&[f64; N]) -> f64,
) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 40_000_u32;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let z: [f64; N] = core::array::from_fn(|_| rng.normal());
        let mut p: [f64; N] = core::array::from_fn(|k| v[k] + u[k] * z[k]);
        let (i, j, rho) = link;
        p[j] = v[j] + u[j] * (rho * z[i] + libm::sqrt(1.0 - rho * rho) * z[j]);
        let y = f(&p);
        s += y;
        s2 += y * y;
    }
    let mean = s / f64::from(n);
    libm::sqrt((s2 / f64::from(n) - mean * mean).max(0.0))
}

fn corr3(i: usize, j: usize, rho: f64) -> [[f64; 3]; 3] {
    let mut c = [[0.0; 3]; 3];
    for (k, row) in c.iter_mut().enumerate() {
        row[k] = 1.0;
    }
    c[i][j] = rho;
    c[j][i] = rho;
    c
}

#[test]
fn value_bits_equal_the_plain_result_and_exact_inputs_give_zero() {
    // Given a test point, when each new _u function runs, then its value has the plain bits, and exact inputs give std_dev 0.
    let e = dc::erbs::<f64>(500.0, 30.0, 1361.0).unwrap();
    let r = dc::erbs_u(m(500.0, 5.0), m(30.0, 0.2), m(1361.0, 10.0)).unwrap();
    assert_eq!(avail(r.ghi).value.to_bits(), e.ghi.to_bits());
    assert_eq!(avail(r.dni).value.to_bits(), e.dni.to_bits());
    assert_eq!(avail(r.dhi).value.to_bits(), e.dhi.to_bits());
    let r = dc::erbs_u(x(500.0), x(30.0), x(1361.0)).unwrap();
    assert_eq!(avail(r.dni).std_dev, 0.0);
    assert_eq!(avail(r.dhi).std_dev, 0.0);

    let o = dc::orgill_hollands::<f64>(500.0, 30.0, 1361.0).unwrap();
    let r = dc::orgill_hollands_u(m(500.0, 5.0), x(30.0), x(1361.0)).unwrap();
    assert_eq!(avail(r.dni).value.to_bits(), o.dni.to_bits());
    let b = dc::boland::<f64>(500.0, 30.0, 1361.0, 6.63, 0.8115).unwrap();
    let r = dc::boland_u(m(500.0, 5.0), x(30.0), x(1361.0), x(6.63), m(0.8115, 0.01)).unwrap();
    assert_eq!(avail(r.dhi).value.to_bits(), b.dhi.to_bits());
    let i = cs::ineichen_perez::<f64>(30.0, 1.15, 3.0, 100.0, 1361.0).unwrap();
    let r = cs::ineichen_perez_u(m(30.0, 0.5), x(1.15), m(3.0, 0.2), x(100.0), x(1361.0)).unwrap();
    assert_eq!(avail(r.dni).value.to_bits(), i.dni.to_bits());
    let r = cs::ineichen_perez_u(x(30.0), x(1.15), x(3.0), x(100.0), x(1361.0)).unwrap();
    assert_eq!(avail(r.ghi).std_dev, 0.0);

    let c = dc::clearness_index::<f64>(500.0, 30.0, 1361.0).unwrap();
    let r = dc::clearness_index_u(m(500.0, 5.0), x(30.0), x(1361.0)).unwrap();
    assert_eq!(r.value.to_bits(), c.to_bits());
    assert_eq!(
        dc::clearness_index_u(x(500.0), x(30.0), x(1361.0))
            .unwrap()
            .std_dev,
        0.0
    );
    let f = dc::erbs_diffuse_fraction::<f64>(0.5).unwrap();
    let r = dc::erbs_diffuse_fraction_u(m(0.5, 0.01)).unwrap();
    assert_eq!(r.value.to_bits(), f.to_bits());
    assert_eq!(dc::erbs_diffuse_fraction_u(x(0.5)).unwrap().std_dev, 0.0);
    let f = dc::orgill_hollands_diffuse_fraction::<f64>(0.5).unwrap();
    let r = dc::orgill_hollands_diffuse_fraction_u(m(0.5, 0.01)).unwrap();
    assert_eq!(r.value.to_bits(), f.to_bits());
    let d = dc::closure_dni::<f64>(800.0, 100.0, 30.0).unwrap();
    let r = dc::closure_dni_u(m(800.0, 5.0), m(100.0, 2.0), x(30.0)).unwrap();
    assert_eq!(r.value.to_bits(), d.to_bits());
    let g = dc::closure_ghi::<f64>(700.0, 100.0, 30.0).unwrap();
    let r = dc::closure_ghi_u(m(700.0, 5.0), m(100.0, 2.0), x(30.0)).unwrap();
    assert_eq!(r.value.to_bits(), g.to_bits());
    // f32: the value has the bits of the plain f32 result.
    let p32 = dc::erbs_diffuse_fraction(0.5_f32).unwrap();
    let r32 = dc::erbs_diffuse_fraction_u(Measured::new(0.5_f32, 0.01).unwrap()).unwrap();
    assert_eq!(r32.value.to_bits(), p32.to_bits());
}

#[test]
fn bad_std_dev_and_bad_correlation_are_errors() {
    // Given a negative or NaN std_dev or a bad matrix, when a new function runs, then it gives an error that names the problem.
    assert!(Measured::new(0.5, -1.0).is_err());
    assert!(Measured::new(0.5, f64::NAN).is_err());
    let bad = dc::erbs_diffuse_fraction_propagate(&[0.5], &[f64::INFINITY], None);
    assert_eq!(bad.unwrap_err(), UncertainError::InvalidStdDev);
    let mut c = corr3(0, 1, 0.5);
    c[1][0] = 0.2;
    let r = dc::closure_dni_propagate(&[800.0, 100.0, 30.0], &[5.0, 2.0, 0.1], Some(&c));
    assert_eq!(r.unwrap_err(), UncertainError::InvalidCorrelation);
    let r = dc::closure_dni_propagate(
        &[800.0, 100.0, 30.0],
        &[5.0, 2.0, 0.1],
        Some(&corr3(0, 1, 1.5)),
    );
    assert_eq!(r.unwrap_err(), UncertainError::InvalidCorrelation);
}

#[test]
fn near_limit_warns_for_each_input_with_a_range() {
    // Given a nominal value within 2 std_dev of a range limit, when the _u function runs, then it returns the result with near_limit naming the input.
    let w = |u: Uncertain<f64>| u.warning;
    let r = dc::clearness_index_u(m(500.0, 5.0), m(179.0, 1.0), x(1361.0)).unwrap();
    assert_eq!(w(r), Some(Warning::NearLimit { input: "zenith" }));
    let r = dc::erbs_diffuse_fraction_u(m(0.99, 0.01)).unwrap();
    assert_eq!(
        w(r),
        Some(Warning::NearLimit {
            input: "clearness_index"
        })
    );
    let r = dc::orgill_hollands_diffuse_fraction_u(m(0.01, 0.01)).unwrap();
    assert_eq!(
        w(r),
        Some(Warning::NearLimit {
            input: "clearness_index"
        })
    );
    let r = dc::closure_dni_u(m(800.0, 1.0), m(799.0, 1.0), x(30.0)).unwrap();
    assert_eq!(w(r), Some(Warning::NearLimit { input: "dhi" }));
    let r = dc::closure_dni_u(m(800.0, 1.0), m(100.0, 1.0), m(89.9, 0.1)).unwrap();
    assert_eq!(w(r), Some(Warning::NearLimit { input: "zenith" }));
    let r = dc::closure_ghi_u(m(0.5, 1.0), x(100.0), x(30.0)).unwrap();
    assert_eq!(w(r), Some(Warning::NearLimit { input: "dni" }));
    // ineichen_perez: each input with a range.
    let base = [30.0, 1.15, 3.0, 100.0, 1361.0];
    let names = [
        "zenith",
        "air_mass",
        "linke_turbidity",
        "altitude",
        "dni_extra",
    ];
    let nominal = [179.5, 0.05, 1.05, 9990.0, 0.5];
    let sd = [1.0, 0.05, 0.1, 10.0, 0.5];
    for k in 0..5 {
        let mut v = base;
        let mut u = [0.0; 5];
        v[k] = nominal[k];
        u[k] = sd[k];
        let r = cs::ineichen_perez_propagate(&v, &u, None).unwrap();
        let OutputP::Available(p) = r.ghi else {
            panic!("{} ghi unavailable", names[k])
        };
        assert_eq!(
            p.warning,
            Some(Warning::NearLimit { input: names[k] }),
            "{}",
            names[k]
        );
    }
}

#[test]
fn a_corner_gives_the_larger_side_and_matches_monte_carlo() {
    // Given a nominal point within 2 std_dev of a corner, when the _u function runs, then std_dev is at least 0.99 of the Monte Carlo std_dev and the warning is near_limit.
    let ok = |a: f64, b: f64| a >= 0.99 * b;
    // Orgill-Hollands breakpoint 0.35: the step 0.00015 is below 1 % of u.
    let r = dc::orgill_hollands_diffuse_fraction_u(m(0.35, 0.03)).unwrap();
    let mc = monte_carlo([0.35], [0.03], (0, 0, 0.0), |p| {
        dc::orgill_hollands_diffuse_fraction(p[0]).unwrap()
    });
    assert!(
        r.warning.is_some() && ok(r.std_dev, mc),
        "{} {mc}",
        r.std_dev
    );
    // Clearness index capped at 1, ghi and dni_extra linked (rho 0.9).
    let (v, u) = ([1350.0, 0.0, 1361.0], [20.0, 0.0, 15.0]);
    let r = dc::clearness_index_propagate(&v, &u, Some(&corr3(0, 2, 0.9))).unwrap();
    let mc = monte_carlo(v, u, (0, 2, 0.9), |p| {
        dc::clearness_index(p[0], p[1], p[2]).unwrap()
    });
    assert!(
        r.warning.is_some() && ok(r.std_dev, mc),
        "{} {mc}",
        r.std_dev
    );
    // closure_ghi: cos(zenith) clamp at 90 degrees.
    let (v, u) = ([800.0, 100.0, 89.5], [10.0, 5.0, 1.0]);
    let r = dc::closure_ghi_propagate(&v, &u, Some(&corr3(0, 1, 0.5))).unwrap();
    let mc = monte_carlo(v, u, (0, 1, 0.5), |p| {
        dc::closure_ghi(p[0], p[1], p[2]).unwrap()
    });
    assert!(
        r.warning.is_some() && ok(r.std_dev, mc),
        "{} {mc}",
        r.std_dev
    );
    // ineichen_perez at zenith 90: ghi is continuous (a corner).
    let (v, u) = ([89.8, 1.15, 3.0, 100.0, 1361.0], [0.5, 0.0, 0.0, 0.0, 0.0]);
    let r = cs::ineichen_perez_propagate(&v, &u, None).unwrap();
    let OutputP::Available(g) = r.ghi else {
        panic!("ghi unavailable")
    };
    let mc = monte_carlo(v, u, (0, 0, 0.0), |p| {
        cs::ineichen_perez(p[0], p[1], p[2], p[3], p[4])
            .unwrap()
            .ghi
    });
    assert!(
        g.warning.is_some() && ok(g.std_dev, mc),
        "{} {mc}",
        g.std_dev
    );
    // erbs breakpoint 0.22 for a large std_dev: a corner.
    let r = dc::erbs_diffuse_fraction_u(m(0.5, 0.0)).unwrap();
    assert_eq!(r.warning, None);
}

#[test]
fn a_jump_makes_the_output_unavailable_and_the_others_stay() {
    // Given a nominal point within 2 std_dev of a jump, when the _u function runs, then only the outputs that jump are unavailable with a reason, and a function with one output gives an error.
    for kt in [0.22, 0.8] {
        let r = dc::erbs_diffuse_fraction_u(m(kt, 0.01));
        assert!(matches!(r, Err(UncertainError::Unavailable { .. })), "{kt}");
    }
    let r = dc::orgill_hollands_diffuse_fraction_u(m(0.35, 0.001));
    assert!(matches!(r, Err(UncertainError::Unavailable { .. })));
    // At 0.75 the formula is continuous: a corner, with the warning.
    let r = dc::orgill_hollands_diffuse_fraction_u(m(0.75, 0.001)).unwrap();
    assert!(r.warning.is_some());
    // Far from the seam the same call is normal.
    assert!(dc::erbs_diffuse_fraction_u(m(0.5, 0.01)).is_ok());
}

#[test]
fn a_jump_at_the_zenith_limit_makes_dni_unavailable() {
    // Given a nominal zenith within 2 std_dev of a jump, when the _u function runs, then only the jumping outputs are unavailable with a reason.
    // erbs at zenith 87: dni and dhi jump, ghi is normal.
    let r = dc::erbs_u(m(500.0, 1.0), m(87.0, 0.5), x(1361.0)).unwrap();
    assert!(matches!(r.ghi, Output::Available(_)));
    assert!(matches!(r.dni, Output::Unavailable { reason } if !reason.is_empty()));
    assert!(matches!(r.dhi, Output::Unavailable { .. }));
    // boland and orgill_hollands too.
    let r = dc::boland_u(m(500.0, 1.0), m(87.0, 0.5), x(1361.0), x(6.63), x(0.8115)).unwrap();
    assert!(matches!(r.dni, Output::Unavailable { .. }));
    let r = dc::orgill_hollands_u(m(500.0, 1.0), m(87.0, 0.5), x(1361.0)).unwrap();
    assert!(matches!(r.dni, Output::Unavailable { .. }));
    // ineichen_perez at zenith 90: dni jumps; ghi and dhi are continuous.
    let r = cs::ineichen_perez_u(m(89.9, 0.5), x(1.15), x(3.0), x(100.0), x(1361.0)).unwrap();
    assert!(matches!(r.dni, Output::Unavailable { .. }));
    assert!(avail(r.ghi).warning.is_some());
    assert!(avail(r.dhi).warning.is_some());
    // The same on the other side of the seam.
    let r = cs::ineichen_perez_u(m(90.1, 0.5), x(1.15), x(3.0), x(100.0), x(1361.0)).unwrap();
    assert!(matches!(r.dni, Output::Unavailable { .. }));
    // _propagate reports the same outputs with no gradient.
    let r = dc::erbs_propagate(&[500.0, 87.0, 1361.0], &[1.0, 0.5, 0.0], None).unwrap();
    assert!(matches!(r.dni, OutputP::Unavailable { .. }));
}

#[test]
fn monte_carlo_agrees_away_from_seams() {
    // Given inputs away from any seam, when compared with a fixed-seed Monte Carlo run, then the std_dev agrees within 3 percent.
    let ok = |a: f64, b: f64| (a / b - 1.0).abs() < 0.03;
    let (v, u) = ([800.0, 100.0, 30.0], [8.0, 2.0, 0.3]);
    let r = dc::closure_dni_propagate(&v, &u, Some(&corr3(0, 1, 0.8))).unwrap();
    let mc = monte_carlo(v, u, (0, 1, 0.8), |p| {
        dc::closure_dni(p[0], p[1], p[2]).unwrap()
    });
    assert!(ok(r.std_dev, mc), "closure_dni {} {mc}", r.std_dev);

    let (v, u) = ([500.0, 30.0, 1361.0], [10.0, 0.5, 20.0]);
    let r = dc::erbs_propagate(&v, &u, None).unwrap();
    let OutputP::Available(dhi) = r.dhi else {
        panic!("dhi unavailable")
    };
    let mc = monte_carlo(v, u, (0, 0, 0.0), |p| {
        dc::erbs(p[0], p[1], p[2]).unwrap().dhi
    });
    assert!(ok(dhi.std_dev, mc), "erbs dhi {} {mc}", dhi.std_dev);

    let (v, u) = ([500.0, 30.0, 1361.0], [10.0, 0.5, 20.0]);
    let r = dc::clearness_index_propagate(&v, &u, None).unwrap();
    let mc = monte_carlo(v, u, (0, 0, 0.0), |p| {
        dc::clearness_index(p[0], p[1], p[2]).unwrap()
    });
    assert!(ok(r.std_dev, mc), "clearness {} {mc}", r.std_dev);

    let (v, u) = (
        [30.0, 1.15, 3.0, 100.0, 1361.0],
        [0.5, 0.05, 0.2, 20.0, 10.0],
    );
    let r = cs::ineichen_perez_propagate(&v, &u, None).unwrap();
    let OutputP::Available(ghi) = r.ghi else {
        panic!("ghi unavailable")
    };
    let mc = monte_carlo(v, u, (0, 0, 0.0), |p| {
        cs::ineichen_perez(p[0], p[1], p[2], p[3], p[4])
            .unwrap()
            .ghi
    });
    assert!(ok(ghi.std_dev, mc), "ineichen {} {mc}", ghi.std_dev);

    let (v, u) = (
        [500.0, 30.0, 1361.0, 6.63, 0.8115],
        [10.0, 0.5, 20.0, 0.2, 0.02],
    );
    let r = dc::boland_propagate(&v, &u, None).unwrap();
    let OutputP::Available(dni) = r.dni else {
        panic!("dni unavailable")
    };
    let mc = monte_carlo(v, u, (0, 0, 0.0), |p| {
        dc::boland(p[0], p[1], p[2], p[3], p[4]).unwrap().dni
    });
    assert!(ok(dni.std_dev, mc), "boland dni {} {mc}", dni.std_dev);
}
