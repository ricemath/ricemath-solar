//! Uncertain forms of part 3: transposition and `unix_to_julian_day`. Bit equality with the plain
//! call, exact inputs, near-limit warnings, corners checked against a fixed-seed Monte Carlo run,
//! jumps, no-slope points and correlation. The reference replay is in `tests/uncertain.rs`.


use ricemath_solar::time::{unix_to_julian_day, unix_to_julian_day_u};
use ricemath_solar::transposition as tp;
use ricemath_solar::uncertain::{Measured, UncertainError, Warning};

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

/// The `std_dev` of the plain function over 40000 fixed-seed draws; the inputs `i` and `j` have
/// the correlation `rho`.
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

fn identity<const N: usize>() -> [[f64; N]; N] {
    let mut c = [[0.0; N]; N];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    c
}

#[test]
fn value_bits_equal_the_plain_result_and_exact_inputs_give_zero() {
    // Given a test point, when the _u function runs, then the value bits equal the plain bits and exact inputs give std_dev 0.
    let p = tp::isotropic_sky_diffuse(40.0_f64, 120.0).unwrap();
    let r = tp::isotropic_sky_diffuse_u(m(40.0, 1.0), m(120.0, 5.0)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(
        tp::isotropic_sky_diffuse_u(e(40.0), e(120.0))
            .unwrap()
            .std_dev,
        0.0
    );
    let p = tp::ground_diffuse(40.0_f64, 600.0, 0.25).unwrap();
    let r = tp::ground_diffuse_u(m(40.0, 1.0), m(600.0, 5.0), m(0.25, 0.02)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    let p = tp::beam_component(30.0_f64, 180.0, 40.0, 150.0, 800.0).unwrap();
    let r = tp::beam_component_u(
        m(30.0, 0.5),
        e(180.0),
        e(40.0),
        m(150.0, 1.0),
        m(800.0, 20.0),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(
        tp::beam_component_u(e(30.0), e(180.0), e(40.0), e(150.0), e(800.0))
            .unwrap()
            .std_dev,
        0.0
    );
    let p = tp::hay_davies_sky_diffuse(30.0_f64, 180.0, 40.0, 150.0, 800.0, 100.0, 1361.0).unwrap();
    let r = tp::hay_davies_sky_diffuse_u(
        m(30.0, 0.5),
        e(180.0),
        m(40.0, 0.5),
        e(150.0),
        m(800.0, 20.0),
        m(100.0, 5.0),
        e(1361.0),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    let p =
        tp::reindl_sky_diffuse(30.0_f64, 180.0, 40.0, 150.0, 800.0, 900.0, 100.0, 1361.0).unwrap();
    let r = tp::reindl_sky_diffuse_u(
        m(30.0, 0.5),
        e(180.0),
        m(40.0, 0.5),
        e(150.0),
        m(800.0, 20.0),
        m(900.0, 20.0),
        m(100.0, 5.0),
        e(1361.0),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    let p = tp::klucher_sky_diffuse(30.0_f64, 180.0, 40.0, 150.0, 600.0, 100.0).unwrap();
    let r = tp::klucher_sky_diffuse_u(
        m(30.0, 0.5),
        e(180.0),
        m(40.0, 0.5),
        e(150.0),
        m(600.0, 20.0),
        m(100.0, 5.0),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    let p = tp::king_sky_diffuse(30.0_f32, 40.0, 600.0, 100.0).unwrap();
    let r = tp::king_sky_diffuse_u(
        Measured::new(30.0_f32, 0.5).unwrap(),
        Measured::new(40.0_f32, 0.5).unwrap(),
        Measured::new(600.0_f32, 20.0).unwrap(),
        Measured::new(100.0_f32, 5.0).unwrap(),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    let p = unix_to_julian_day(1.7e9).unwrap();
    let r = unix_to_julian_day_u(m(1.7e9, 1.0)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert!((r.std_dev - 1.0 / 86400.0).abs() < 1e-15);
    assert_eq!(unix_to_julian_day_u(e(1.7e9)).unwrap().std_dev, 0.0);
}

#[test]
fn plain_errors_stay_errors_and_a_bad_std_dev_is_refused() {
    // Given a nominal value outside its range, when run, then the plain error is returned.
    let r = tp::isotropic_sky_diffuse_u(m(181.0, 1.0), m(100.0, 1.0));
    assert!(matches!(r, Err(UncertainError::Plain(_))));
    let r = tp::ground_diffuse_u(m(40.0, 1.0), m(100.0, 1.0), m(1.5, 0.0));
    assert!(matches!(r, Err(UncertainError::Plain(_))));
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    let r = tp::isotropic_sky_diffuse_propagate(&[40.0, 100.0], &[1.0, 1.0], Some(&bad));
    assert!(matches!(r, Err(UncertainError::InvalidCorrelation)));
}

#[test]
fn near_limit_names_the_input() {
    // Given a nominal value within 2 std_dev of a limit, when run, then the full result has a near_limit warning naming the input.
    let r = tp::isotropic_sky_diffuse_u(m(179.0, 1.0), m(100.0, 1.0)).unwrap();
    assert_eq!(
        r.warning,
        Some(Warning::NearLimit {
            input: "surface_tilt"
        })
    );
    let r = tp::isotropic_sky_diffuse_u(m(40.0, 1.0), m(1.0, 1.0)).unwrap();
    assert_eq!(r.warning, Some(Warning::NearLimit { input: "dhi" }));
    let r = tp::ground_diffuse_u(m(40.0, 1.0), m(600.0, 1.0), m(0.99, 0.01)).unwrap();
    assert_eq!(r.warning, Some(Warning::NearLimit { input: "albedo" }));
    let r = tp::beam_component_u(m(30.0, 0.5), e(180.0), e(40.0), e(150.0), m(5.0, 5.0)).unwrap();
    assert_eq!(r.warning, Some(Warning::NearLimit { input: "dni" }));
}

#[test]
fn clamp_corner_is_not_below_the_monte_carlo_std_dev() {
    // Given a nominal point near the clamp of cos(aoi) at 0, when run, then it has near_limit and std_dev >= 0.99 times the Monte Carlo value.
    // The sun is nearly behind the plane: tilt 90, azimuth 180, sun at azimuth 270.2, zenith 80.
    let v = [90.0, 180.0, 80.0, 270.2, 800.0];
    let u = [1.0, 1.0, 1.0, 1.0, 10.0];
    let r = tp::beam_component_u(
        m(v[0], u[0]),
        m(v[1], u[1]),
        m(v[2], u[2]),
        m(v[3], u[3]),
        m(v[4], u[4]),
    )
    .unwrap();
    assert!(matches!(r.warning, Some(Warning::NearLimit { .. })));
    let f = |x: &[f64; 5]| tp::beam_component(x[0], x[1], x[2], x[3], x[4]).ok();
    let mc = monte_carlo(f, v, u, None);
    assert!(r.std_dev >= 0.99 * mc, "{} {}", r.std_dev, mc);
    // With linked inputs (tilt and zenith).
    let mut c = identity::<5>();
    c[0][2] = 0.8;
    c[2][0] = 0.8;
    let p = tp::beam_component_propagate(&v, &u, Some(&c)).unwrap();
    let mc = monte_carlo(f, v, u, Some((0, 2, 0.8)));
    assert!(p.std_dev >= 0.99 * mc, "{} {}", p.std_dev, mc);
}

#[test]
fn king_corner_matches_monte_carlo() {
    // Given a nominal point near the clamp of the result at 0, when run, then std_dev >= 0.99 times the Monte Carlo value.
    let v = [30.0, 40.0, 5.0, 0.1];
    let u = [0.5, 0.5, 5.0, 0.1];
    let r =
        tp::king_sky_diffuse_u(m(v[0], u[0]), m(v[1], u[1]), m(v[2], u[2]), m(v[3], u[3])).unwrap();
    assert!(matches!(r.warning, Some(Warning::NearLimit { .. })));
    let f = |x: &[f64; 4]| tp::king_sky_diffuse(x[0], x[1], x[2], x[3]).ok();
    let mc = monte_carlo(f, v, u, None);
    assert!(r.std_dev >= 0.99 * mc, "{} {}", r.std_dev, mc);
    // Far from the corner there is no warning.
    let r =
        tp::king_sky_diffuse_u(m(30.0, 0.5), m(40.0, 0.5), m(600.0, 20.0), m(100.0, 5.0)).unwrap();
    assert!(r.warning.is_none());
}

#[test]
fn smooth_functions_match_monte_carlo_with_linked_inputs() {
    // Given linked inputs, when run, then std_dev agrees with a fixed-seed Monte Carlo run within 5 percent.
    let v = [30.0, 180.0, 40.0, 150.0, 800.0, 100.0, 1361.0];
    let u = [0.5, 1.0, 0.5, 1.0, 20.0, 5.0, 2.0];
    let mut c = identity::<7>();
    c[4][5] = 0.6;
    c[5][4] = 0.6;
    let p = tp::hay_davies_sky_diffuse_propagate(&v, &u, Some(&c)).unwrap();
    let f =
        |x: &[f64; 7]| tp::hay_davies_sky_diffuse(x[0], x[1], x[2], x[3], x[4], x[5], x[6]).ok();
    let mc = monte_carlo(f, v, u, Some((4, 5, 0.6)));
    assert!((p.std_dev - mc).abs() < 0.05 * mc, "{} {}", p.std_dev, mc);
    let v = [30.0, 180.0, 40.0, 150.0, 800.0, 900.0, 100.0, 1361.0];
    let u = [0.5, 1.0, 0.5, 1.0, 20.0, 20.0, 5.0, 2.0];
    let p = tp::reindl_sky_diffuse_propagate(&v, &u, None).unwrap();
    let f =
        |x: &[f64; 8]| tp::reindl_sky_diffuse(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]).ok();
    let mc = monte_carlo(f, v, u, None);
    assert!((p.std_dev - mc).abs() < 0.05 * mc, "{} {}", p.std_dev, mc);
    assert!(p.gradient.iter().all(|g| g.is_finite()));
    let v = [30.0, 180.0, 40.0, 150.0, 600.0, 100.0];
    let u = [0.5, 1.0, 0.5, 1.0, 20.0, 5.0];
    let p = tp::klucher_sky_diffuse_propagate(&v, &u, None).unwrap();
    let f = |x: &[f64; 6]| tp::klucher_sky_diffuse(x[0], x[1], x[2], x[3], x[4], x[5]).ok();
    let mc = monte_carlo(f, v, u, None);
    assert!((p.std_dev - mc).abs() < 0.05 * mc, "{} {}", p.std_dev, mc);
}

#[test]
fn ghi_zero_is_a_jump_and_no_slope_is_unavailable() {
    // Given ghi at 0 with a std_dev, when run, then the output is unavailable with a reason (one output: an error); exact inputs give std_dev 0.
    let r = tp::klucher_sky_diffuse_u(
        m(30.0, 0.5),
        e(180.0),
        e(40.0),
        e(150.0),
        m(0.5, 0.5),
        m(0.2, 0.1),
    );
    assert!(
        matches!(r, Err(UncertainError::Unavailable { .. })),
        "{r:?}"
    );
    let r =
        tp::klucher_sky_diffuse_u(e(30.0), e(180.0), e(40.0), e(150.0), e(0.0), e(0.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    // dni 0 in Reindl: the square root has no finite slope in dni.
    let r = tp::reindl_sky_diffuse_u(
        e(30.0),
        e(180.0),
        e(40.0),
        e(150.0),
        m(0.0, 5.0),
        e(900.0),
        e(100.0),
        e(1361.0),
    );
    assert!(
        matches!(r, Err(UncertainError::Unavailable { .. })),
        "{r:?}"
    );
    let p = tp::reindl_sky_diffuse_propagate(
        &[30.0, 180.0, 40.0, 150.0, 0.0, 900.0, 100.0, 1361.0],
        &[0.0; 8],
        None,
    );
    assert!(
        matches!(p, Err(UncertainError::Unavailable { .. })),
        "{p:?}"
    );
}
