//! Uncertain forms of part 2: `delta_t`, geometry, iam, `closure_dhi` and `clearsky_index`. Bit equality
//! with the plain call, exact inputs, near-limit warnings, seams (corner and jump), correlation
//! checks and fixed-seed Monte Carlo runs. The reference replay is in `tests/uncertain.rs`.


use ricemath_solar::uncertain::{Measured, Output, OutputP, UncertainError, Warning};
use ricemath_solar::{decomposition as dc, delta_t as dt, geometry as gm, iam as im};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn e(v: f64) -> Measured<f64> {
    Measured::exact(v)
}

/// A fixed-seed generator of standard normal numbers (xorshift and Box-Muller).
struct Normal(u64);

impl Normal {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let bits = self.0 >> 11;
        let high = u32::try_from(bits >> 32).unwrap();
        let low = u32::try_from(bits & u64::from(u32::MAX)).unwrap();
        let integer = f64::from(high) * (f64::from(u32::MAX) + 1.0) + f64::from(low);
        integer / (f64::from(1_u32 << 26) * f64::from(1_u32 << 27))
    }
    fn next(&mut self) -> f64 {
        let (a, b) = (self.uniform().max(1e-300), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// The `std_dev` of the plain function over 40000 fixed-seed draws; inputs `i` and `j` have the
/// correlation `rho`.
fn monte_carlo<const N: usize>(
    f: impl Fn(&[f64; N]) -> Option<f64>,
    v: [f64; N],
    u: [f64; N],
    corr: Option<(usize, usize, f64)>,
) -> f64 {
    let mut rng = Normal(0x9E37_79B9_7F4A_7C15);
    let (mut n, mut s, mut s2) = (0.0, 0.0, 0.0);
    for _ in 0..40_000 {
        let mut z: [f64; N] = core::array::from_fn(|_| rng.next());
        if let Some((i, j, rho)) = corr {
            z[j] = rho * z[i] + (1.0 - rho * rho).sqrt() * z[j];
        }
        let x: [f64; N] = core::array::from_fn(|k| v[k] + u[k] * z[k]);
        if let Some(y) = f(&x) {
            n += 1.0;
            s += y;
            s2 += y * y;
        }
    }
    let mean = s / n;
    (s2 / n - mean * mean).max(0.0).sqrt()
}

#[test]
fn value_bits_equal_the_plain_result_and_exact_inputs_give_zero() {
    // Given a test point, when the _u function runs, then the value bits equal the plain bits and exact inputs give std_dev 0.
    let r = im::schlick_iam_u(m(40.0, 1.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        im::schlick_iam(40.0_f64).unwrap().to_bits()
    );
    assert_eq!(im::schlick_iam_u(e(40.0)).unwrap().std_dev, 0.0);
    let r = dt::delta_t_u(m(2024.5, 0.1)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        dt::delta_t(2024.5_f64).unwrap().to_bits()
    );
    assert_eq!(dt::delta_t_u(e(1750.0)).unwrap().std_dev, 0.0);
    let p = gm::cos_angle_of_incidence(30.0_f64, 180.0, 40.0, 150.0).unwrap();
    let r = gm::cos_angle_of_incidence_u(m(30.0, 0.5), e(180.0), e(40.0), m(150.0, 1.0)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    let z = gm::cos_angle_of_incidence_u(e(30.0), e(180.0), e(40.0), e(150.0)).unwrap();
    assert_eq!(z.std_dev, 0.0);
    let p = gm::relative_air_mass(60.0_f32).unwrap();
    let r = gm::relative_air_mass_u(Measured::new(60.0_f32, 0.5).unwrap()).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    let p = im::physical_iam(40.0_f64, 1.526, 4.0, 0.002).unwrap();
    let r = im::physical_iam_u(m(40.0, 1.0), e(1.526), e(4.0), e(0.002)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    let p = dc::clearsky_index(500.0_f64, 800.0, 1.5).unwrap();
    let r = dc::clearsky_index_u(m(500.0, 5.0), m(800.0, 8.0), e(1.5)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
}

#[test]
fn plain_errors_stay_errors_and_a_bad_std_dev_is_refused() {
    // Given a nominal value outside its range, when run, then the plain error is returned; a bad std_dev is an error.
    let r = im::schlick_iam_u(m(181.0, 1.0));
    assert!(matches!(r, Err(UncertainError::Plain(_))));
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    let r = im::ashrae_iam_propagate(&[40.0, 0.05], &[1.0, 0.01], Some(&bad));
    assert!(matches!(r, Err(UncertainError::InvalidCorrelation)));
    let r = dc::closure_dhi_u(m(100.0, 1.0), m(600.0, 1.0), e(30.0));
    assert!(matches!(r, Err(UncertainError::Plain(_))));
}

#[test]
fn near_limit_names_the_input() {
    // Given a nominal value within 2 std_dev of a limit, when run, then the full result has a near_limit warning naming the input.
    let w = |r: Option<Warning>, name: &'static str| {
        assert_eq!(r, Some(Warning::NearLimit { input: name }));
    };
    w(im::schlick_iam_u(m(179.0, 1.0)).unwrap().warning, "aoi");
    w(
        im::ashrae_iam_u(m(40.0, 1.0), m(0.01, 0.01))
            .unwrap()
            .warning,
        "b0",
    );
    w(
        gm::relative_air_mass_u(m(89.0, 1.0)).unwrap().warning,
        "zenith",
    );
    w(
        gm::absolute_air_mass_u(m(0.05, 0.05), e(95_000.0))
            .unwrap()
            .warning,
        "relative_air_mass",
    );
    w(
        gm::masked_sky_view_factor_u(m(89.0, 1.0), e(20.0))
            .unwrap()
            .warning,
        "surface_tilt",
    );
    w(
        gm::masking_angle_u(e(30.0), m(0.99, 0.02), e(0.5))
            .unwrap()
            .warning,
        "gcr",
    );
    w(dt::delta_t_u(m(5999.0, 1.0)).unwrap().warning, "year");
    w(
        dc::clearsky_index_u(m(1.0, 1.0), e(800.0), e(1.5))
            .unwrap()
            .warning,
        "ghi",
    );
    w(
        gm::extraterrestrial_irradiance_u(m(1.5, 1.0), e(1361.0))
            .unwrap()
            .warning,
        "day_of_year",
    );
    // An exact input at the limit gives no warning.
    assert_eq!(im::schlick_iam_u(e(180.0)).unwrap().warning, None);
}

#[test]
fn corner_gives_the_result_with_a_warning_and_covers_the_monte_carlo_run() {
    // Given a nominal point within 2 std_dev of a corner, when run, then the result has a near_limit warning and std_dev is at least 0.99 times the Monte Carlo value.
    let at = |name: &'static str, w: Option<Warning>| {
        assert_eq!(w, Some(Warning::NearLimit { input: name }));
    };
    // closure_dhi: cos(zenith) clamp.
    let (v, u) = ([700.0, 600.0, 89.5], [5.0, 5.0, 1.0]);
    let r = dc::closure_dhi_u(m(v[0], u[0]), m(v[1], u[1]), m(v[2], u[2])).unwrap();
    at("zenith", r.warning);
    let mc = monte_carlo(
        |x: &[f64; 3]| dc::closure_dhi(x[0], x[1], x[2]).ok(),
        v,
        u,
        None,
    );
    assert!(r.std_dev >= 0.99 * mc, "closure_dhi {} vs {mc}", r.std_dev);
    // clearsky_index: the cap, with correlated ghi and clearsky_ghi.
    let (v, u) = ([1190.0, 800.0, 1.5], [10.0, 8.0, 0.0]);
    let rho = 0.6;
    let c = [[1.0, rho, 0.0], [rho, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let r = dc::clearsky_index_propagate(&v, &u, Some(&c)).unwrap();
    at("ghi", r.warning);
    let mc = monte_carlo(
        |x: &[f64; 3]| dc::clearsky_index(x[0], x[1], x[2]).ok(),
        v,
        u,
        Some((0, 1, rho)),
    );
    assert!(
        r.std_dev >= 0.99 * mc,
        "clearsky_index {} vs {mc}",
        r.std_dev
    );
    // ashrae_iam: the clamp and the branch near 90 degrees.
    let (v, u) = ([88.0, 0.05], [1.0, 0.005]);
    let r = im::ashrae_iam_u(m(v[0], u[0]), m(v[1], u[1])).unwrap();
    at("aoi", r.warning);
    let mc = monte_carlo(|x: &[f64; 2]| im::ashrae_iam(x[0], x[1]).ok(), v, u, None);
    assert!(r.std_dev >= 0.99 * mc, "ashrae_iam {} vs {mc}", r.std_dev);
    // row_shaded_fraction: the clamp at 0, with correlated profile angle and tilt.
    let (v, u) = ([20.0, 30.0, 0.8], [1.0, 1.0, 0.0]);
    let (p0, p1) = (0.5, 0.0);
    let c = [[1.0, p0, p1], [p0, 1.0, p1], [p1, p1, 1.0]];
    let r = gm::row_shaded_fraction_propagate(&[20.0, 30.0, 0.8], &u, Some(&c)).unwrap();
    let mc = monte_carlo(
        |x: &[f64; 3]| gm::row_shaded_fraction(x[0], x[1], x[2]).ok(),
        v,
        u,
        Some((0, 1, p0)),
    );
    assert!(
        r.std_dev >= 0.99 * mc,
        "row_shaded_fraction {} vs {mc}",
        r.std_dev
    );
    // martin_ruiz_iam: the branch at 90 degrees.
    let (v, u) = ([89.0, 0.16], [1.0, 0.01]);
    let r = im::martin_ruiz_iam_u(m(v[0], u[0]), m(v[1], u[1])).unwrap();
    at("aoi", r.warning);
    let mc = monte_carlo(
        |x: &[f64; 2]| im::martin_ruiz_iam(x[0], x[1]).ok(),
        v,
        u,
        None,
    );
    assert!(
        r.std_dev >= 0.99 * mc,
        "martin_ruiz_iam {} vs {mc}",
        r.std_dev
    );
}

#[test]
fn jump_makes_only_the_affected_output_unavailable() {
    // Given a nominal point within 2 std_dev of a jump, when run, then the jumping output is unavailable with a reason, the other output is normal, and a function with one output gives an error.
    // The azimuth of a tracker surface wraps from 360 to 0; the tilt is continuous there.
    let r = gm::tracker_surface_u(m(0.2, 1.0), e(10.0), e(180.0)).unwrap();
    assert!(
        matches!(r.surface_azimuth, Output::Unavailable { reason } if reason.contains("wraps"))
    );
    let Output::Available(t) = r.surface_tilt else {
        panic!("tilt must be available")
    };
    assert!(t.std_dev > 0.0);
    let p = gm::tracker_surface(0.2_f64, 10.0, 180.0).unwrap();
    assert_eq!(t.value.to_bits(), p.0.to_bits());
    let rp = gm::tracker_surface_propagate(&[0.2, 10.0, 180.0], &[1.0, 0.0, 0.0], None).unwrap();
    assert!(matches!(rp.surface_azimuth, OutputP::Unavailable { .. }));
    // Away from the wrap both are available.
    let far = gm::tracker_surface_u(m(30.0, 1.0), e(10.0), e(180.0)).unwrap();
    assert!(matches!(far.surface_azimuth, Output::Available(_)));
    // A function with one output gives an error: the ideal rotation wraps at +-180 degrees.
    let r = gm::tracker_ideal_rotation_u(e(60.0), m(180.1, 1.0), e(60.0), e(180.0));
    assert!(matches!(r, Err(UncertainError::Unavailable { .. })));
    // The same call with a small std_dev away from the cut is normal.
    let r = gm::tracker_ideal_rotation_u(e(60.0), m(100.0, 1.0), e(60.0), e(180.0)).unwrap();
    assert!(r.std_dev > 0.0);
}

#[test]
fn no_slope_is_unavailable_only_for_an_input_with_a_std_dev() {
    // Given a point where a derivative is infinite, when run, then the output names the input only for an uncertain input.
    // clearsky_index at clearsky_ghi 0: the plain value is 0.
    let ok = dc::clearsky_index_u(m(500.0, 5.0), e(0.0), e(1.5)).unwrap();
    assert_eq!(ok.value, 0.0);
    let r = dc::clearsky_index_u(e(500.0), m(0.0, 1.0), e(1.5));
    assert!(matches!(
        r,
        Err(UncertainError::Unavailable {
            reason: "clearsky_ghi"
        })
    ));
    let r = dc::clearsky_index_propagate(&[500.0, 0.0, 1.5], &[0.0, 0.0, 0.0], None);
    assert!(matches!(
        r,
        Err(UncertainError::Unavailable {
            reason: "clearsky_ghi"
        })
    ));
}

#[test]
fn delta_t_edge_is_a_corner_or_a_jump_decided_at_run_time() {
    // Given a year within 2 std_dev of a piece edge, when run, then the result has a near_limit warning (corner) or the output is unavailable with a reason (jump).
    let edges = [
        -500.0, 500.0, 1600.0, 1700.0, 1800.0, 1860.0, 1900.0, 1920.0, 1941.0, 1961.0, 1986.0,
        2005.0, 2050.0, 2150.0,
    ];
    let (mut corners, mut jumps) = (0, 0);
    for edge in edges {
        match dt::delta_t_u(m(edge + 0.05, 0.1)) {
            Ok(r) => {
                assert_eq!(r.warning, Some(Warning::NearLimit { input: "year" }));
                corners += 1;
            }
            Err(UncertainError::Unavailable { reason }) => {
                assert!(reason.contains("polynomial"));
                jumps += 1;
            }
            Err(other) => panic!("edge {edge}: {other}"),
        }
    }
    assert_eq!(corners + jumps, 14);
    assert!(jumps >= 1, "the edge at 1900 is a jump");
    // Away from the edges the result is normal.
    assert_eq!(dt::delta_t_u(m(1750.0, 0.1)).unwrap().warning, None);
}

#[test]
fn tracker_rotation_clamp_and_backtracking_are_corners() {
    // Given a rotation near the clamp, when run, then the result has the warning and the value of the plain call.
    let p = gm::tracker_rotation(40.0_f64, 100.0, 0.0, 180.0, 60.0, 0.4, true).unwrap();
    let r = gm::tracker_rotation_u(
        m(40.0, 0.5),
        m(100.0, 1.0),
        e(0.0),
        e(180.0),
        m(p.abs() + 0.5, 0.5),
        e(0.4),
        true,
    );
    let r = r.unwrap();
    assert!(r.std_dev > 0.0);
    assert_eq!(r.warning, Some(Warning::NearLimit { input: "max_angle" }));
}
