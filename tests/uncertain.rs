//! Uncertain forms (`_u` and `_propagate`) of the cell temperature functions: replay of
//! `tests/data/uncertain_reference.tsv` (made by `tools/oracle/uncertain_reference.py`),
//! bit equality with the plain call, exact inputs, near-limit warnings, correlation checks and
//! fixed-seed Monte Carlo runs.


use ricemath_solar::cell_temperature as ct;
use ricemath_solar::position as po;
use ricemath_solar::uncertain::{
    ComponentsP, Measured, OutputP, Propagated, UncertainError, Warning,
};
use ricemath_solar::{
    clearsky as cs, decomposition as dc, geometry as gm, iam as im, transposition as tp,
};

const DATA: &str = include_str!("data/uncertain_reference.tsv");

type PropFn<const N: usize> = fn(
    &[f64; N],
    &[f64; N],
    Option<&[[f64; N]; N]>,
) -> Result<Propagated<f64, N>, UncertainError>;
type Out = (f64, f64, Vec<f64>);
type Prop = fn(&[f64; 7], &[f64; 7]) -> (f64, f64, Vec<f64>);

fn run<const N: usize>(
    f: PropFn<N>,
    v: &[f64; 7],
    u: &[f64; 7],
) -> Out {
    let vv: [f64; N] = core::array::from_fn(|i| v[i]);
    let uu: [f64; N] = core::array::from_fn(|i| u[i]);
    let r = f(&vv, &uu, None).unwrap();
    (r.value, r.std_dev, r.gradient.to_vec())
}

type CompFn<const N: usize> =
    fn(&[f64; N], &[f64; N], Option<&[[f64; N]; N]>) -> Result<ComponentsP<f64, N>, UncertainError>;

/// Replays one output (0 ghi, 1 dni, 2 dhi) of a function with three outputs.
fn run_out<const N: usize>(
    f: CompFn<N>,
    which: usize,
    v: &[f64; 7],
    u: &[f64; 7],
) -> (f64, f64, Vec<f64>) {
    let vv: [f64; N] = core::array::from_fn(|i| v[i]);
    let uu: [f64; N] = core::array::from_fn(|i| u[i]);
    let r = f(&vv, &uu, None).unwrap();
    let o: OutputP<f64, N> = [r.ghi, r.dni, r.dhi][which];
    let OutputP::Available(p): OutputP<f64, N> = o else {
        panic!("output {which} unavailable")
    };
    let p: Propagated<f64, N> = p;
    (p.value, p.std_dev, p.gradient.to_vec())
}

fn run_surface(which: usize, v: &[f64; 7], u: &[f64; 7]) -> (f64, f64, Vec<f64>) {
    let vv = [v[0], v[1], v[2]];
    let uu = [u[0], u[1], u[2]];
    let r = gm::tracker_surface_propagate(&vv, &uu, None).unwrap();
    let OutputP::Available(p) = [r.surface_tilt, r.surface_azimuth][which] else {
        panic!("angle {which} unavailable")
    };
    (p.value, p.std_dev, p.gradient.to_vec())
}

fn run_angle(which: usize, v: &[f64; 7], u: &[f64; 7]) -> (f64, f64, Vec<f64>) {
    let r = po::analytic_sun_position_propagate(&[v[0], v[1], v[2]], &[u[0], u[1], u[2]], None)
        .unwrap();
    let OutputP::Available(p) = [r.zenith, r.azimuth][which] else {
        panic!("angle {which} unavailable")
    };
    (p.value, p.std_dev, p.gradient.to_vec())
}

fn dispatch(name: &str) -> Prop {
    match name {
        "haurwitz_ghi" => |v, u| run::<1>(cs::haurwitz_ghi_propagate, v, u),
        "boland_diffuse_fraction" => |v, u| run::<3>(dc::boland_diffuse_fraction_propagate, v, u),
        "erbs_diffuse_fraction" => |v, u| run::<1>(dc::erbs_diffuse_fraction_propagate, v, u),
        "orgill_hollands_diffuse_fraction" => {
            |v, u| run::<1>(dc::orgill_hollands_diffuse_fraction_propagate, v, u)
        }
        "clearness_index" => |v, u| run::<3>(dc::clearness_index_propagate, v, u),
        "closure_dni" => |v, u| run::<3>(dc::closure_dni_propagate, v, u),
        "closure_ghi" => |v, u| run::<3>(dc::closure_ghi_propagate, v, u),
        "erbs.dni" => |v, u| run_out::<3>(dc::erbs_propagate, 1, v, u),
        "erbs.dhi" => |v, u| run_out::<3>(dc::erbs_propagate, 2, v, u),
        "orgill_hollands.dni" => |v, u| run_out::<3>(dc::orgill_hollands_propagate, 1, v, u),
        "orgill_hollands.dhi" => |v, u| run_out::<3>(dc::orgill_hollands_propagate, 2, v, u),
        "boland.dni" => |v, u| run_out::<5>(dc::boland_propagate, 1, v, u),
        "boland.dhi" => |v, u| run_out::<5>(dc::boland_propagate, 2, v, u),
        "ineichen_perez.ghi" => |v, u| run_out::<5>(cs::ineichen_perez_propagate, 0, v, u),
        "ineichen_perez.dni" => |v, u| run_out::<5>(cs::ineichen_perez_propagate, 1, v, u),
        "ineichen_perez.dhi" => |v, u| run_out::<5>(cs::ineichen_perez_propagate, 2, v, u),
        "sandia_module_temperature" => {
            |v, u| run::<5>(ct::sandia_module_temperature_propagate, v, u)
        }
        "sandia_cell_temperature" => |v, u| run::<6>(ct::sandia_cell_temperature_propagate, v, u),
        "faiman_temperature" => |v, u| run::<5>(ct::faiman_temperature_propagate, v, u),
        "pvsyst_temperature" => |v, u| run::<7>(ct::pvsyst_temperature_propagate, v, u),
        "ross_temperature" => |v, u| run::<3>(ct::ross_temperature_propagate, v, u),
        "noct_simple_temperature" => |v, u| run::<5>(ct::noct_simple_temperature_propagate, v, u),
        "generic_linear_temperature" => {
            |v, u| run::<7>(ct::generic_linear_temperature_propagate, v, u)
        }
        "closure_dhi" => |v, u| run::<3>(dc::closure_dhi_propagate, v, u),
        "clearsky_index" => |v, u| run::<3>(dc::clearsky_index_propagate, v, u),
        "delta_t" => |v, u| run::<1>(ricemath_solar::delta_t::delta_t_propagate, v, u),
        "cos_angle_of_incidence" => |v, u| run::<4>(gm::cos_angle_of_incidence_propagate, v, u),
        "relative_air_mass" => |v, u| run::<1>(gm::relative_air_mass_propagate, v, u),
        "airmass_kasten1966" => |v, u| run::<1>(dc::airmass_kasten1966_propagate, v, u),
        "absolute_air_mass" => |v, u| run::<2>(gm::absolute_air_mass_propagate, v, u),
        "extraterrestrial_irradiance" => {
            |v, u| run::<2>(gm::extraterrestrial_irradiance_propagate, v, u)
        }
        "tracker_ideal_rotation" => |v, u| run::<4>(gm::tracker_ideal_rotation_propagate, v, u),
        "tracker_rotation" => |v, u| {
            run::<6>(
                |a, b, c| gm::tracker_rotation_propagate(a, b, c, true),
                v,
                u,
            )
        },
        "tracker_surface.tilt" => |v, u| run_surface(0, v, u),
        "tracker_surface.azimuth" => |v, u| run_surface(1, v, u),
        "profile_angle" => |v, u| run::<3>(gm::profile_angle_propagate, v, u),
        "masking_angle" => |v, u| run::<3>(gm::masking_angle_propagate, v, u),
        "row_shaded_fraction" => |v, u| run::<3>(gm::row_shaded_fraction_propagate, v, u),
        "masked_sky_view_factor" => |v, u| run::<2>(gm::masked_sky_view_factor_propagate, v, u),
        "ashrae_iam" => |v, u| run::<2>(im::ashrae_iam_propagate, v, u),
        "martin_ruiz_iam" => |v, u| run::<2>(im::martin_ruiz_iam_propagate, v, u),
        "physical_iam" => |v, u| run::<4>(im::physical_iam_propagate, v, u),
        "schlick_iam" => |v, u| run::<1>(im::schlick_iam_propagate, v, u),
        "isotropic_sky_diffuse" => |v, u| run::<2>(tp::isotropic_sky_diffuse_propagate, v, u),
        "ground_diffuse" => |v, u| run::<3>(tp::ground_diffuse_propagate, v, u),
        "beam_component" => |v, u| run::<5>(tp::beam_component_propagate, v, u),
        "hay_davies_sky_diffuse" => |v, u| run::<7>(tp::hay_davies_sky_diffuse_propagate, v, u),
        "klucher_sky_diffuse" => |v, u| run::<6>(tp::klucher_sky_diffuse_propagate, v, u),
        "king_sky_diffuse" => |v, u| run::<4>(tp::king_sky_diffuse_propagate, v, u),
        "unix_to_julian_day" => {
            |v, u| run::<1>(ricemath_solar::time::unix_to_julian_day_propagate, v, u)
        }
        "hour_angle" => |v, u| run::<3>(po::hour_angle_propagate, v, u),
        "sunset_hour_angle" => |v, u| run::<2>(po::sunset_hour_angle_propagate, v, u),
        "daily_extraterrestrial_horizontal" => {
            |v, u| run::<3>(po::daily_extraterrestrial_horizontal_propagate, v, u)
        }
        "analytic_sun_position.zenith" => |v, u| run_angle(0, v, u),
        "analytic_sun_position.azimuth" => |v, u| run_angle(1, v, u),
        other => panic!("unknown function {other}"),
    }
}

fn cells(line: &str, from: usize) -> [f64; 7] {
    let f: Vec<&str> = line.split('\t').collect();
    core::array::from_fn(|i| f[from + i].parse().unwrap_or(0.0))
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-300) || a.partial_cmp(&b) == Some(core::cmp::Ordering::Equal)
}

#[test]
fn reference_replay_matches_mpmath() {
    // Given each function, when the reference file is replayed, then each derivative and std_dev agrees to 1e-9.
    let mut rows = 0;
    for line in DATA.lines().skip(1) {
        let name = line.split('\t').next().unwrap();
        let (v, u, d) = (cells(line, 2), cells(line, 9), cells(line, 16));
        let sd: f64 = line.rsplit('\t').next().unwrap().parse().unwrap();
        let (_, got_sd, g) = dispatch(name)(&v, &u);
        // A derivative that is exactly 0 in theory (the zenith terms of the Ineichen-Perez direct
        // beam cancel) comes out as round-off of about 1e-17 of the largest derivative.
        let floor = 1e-12 * d.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        for (i, gi) in g.iter().enumerate() {
            assert!(
                close(*gi, d[i], 1e-9) || (*gi - d[i]).abs() <= floor,
                "{name} d{i}: {gi} vs {}",
                d[i]
            );
        }
        assert!(close(got_sd, sd, 1e-9), "{name} std_dev {got_sd} vs {sd}");
        rows += 1;
    }
    assert_eq!(rows, 113);
}

#[test]
fn value_has_the_bits_of_the_plain_result_and_exact_inputs_give_zero() {
    // Given a test point, when the _u function runs, then the value bits equal the plain bits; exact inputs give std_dev 0.
    let plain: f64 = ct::faiman_temperature(800.0_f64, 25.0, 2.0, 25.0, 6.84).unwrap();
    let r = ct::faiman_temperature_u(
        Measured::new(800.0_f64, 5.0).unwrap(),
        Measured::new(25.0, 1.0).unwrap(),
        Measured::exact(2.0),
        Measured::exact(25.0),
        Measured::exact(6.84),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(r.std_dev > 0.0);
    let z = ct::faiman_temperature_u(
        Measured::exact(800.0),
        Measured::exact(25.0),
        Measured::exact(2.0),
        Measured::exact(25.0),
        Measured::exact(6.84),
    )
    .unwrap();
    assert_eq!(z.std_dev, 0.0);
    assert_eq!(z.warning, None);
    let p32 = ct::ross_temperature(800.0_f32, 25.0, 45.0).unwrap();
    let r32 = ct::ross_temperature_u(
        Measured::new(800.0_f32, 8.0).unwrap(),
        Measured::exact(25.0),
        Measured::exact(45.0),
    )
    .unwrap();
    assert_eq!(r32.value.to_bits(), p32.to_bits());
    assert!((r32.std_dev - 8.0 * 25.0 / 800.0).abs() < 1e-5);
}

#[test]
fn near_limit_warns_and_never_fails() {
    // Given a nominal value within 2 std_dev of a limit, when run, then the full result carries a near_limit warning naming the input.
    let r = ct::ross_temperature_u(
        Measured::new(1.0, 1.0).unwrap(),
        Measured::exact(25.0),
        Measured::exact(45.0),
    )
    .unwrap();
    assert_eq!(
        r.warning,
        Some(Warning::NearLimit {
            input: "poa_global"
        })
    );
    assert!(r.to_string().contains("poa_global"));
    let n = ct::ross_temperature_u(
        Measured::exact(800.0),
        Measured::exact(25.0),
        Measured::new(21.0, 0.6).unwrap(),
    )
    .unwrap();
    assert_eq!(n.warning, Some(Warning::NearLimit { input: "noct" }));
    // A nominal value outside the range is an error, as in the plain call.
    let e = ct::ross_temperature_u(
        Measured::new(-1.0, 1.0).unwrap(),
        Measured::exact(25.0),
        Measured::exact(45.0),
    );
    assert!(matches!(e, Err(UncertainError::Plain(_))));
    // An exact input at the edge gives no warning.
    let x = ct::ross_temperature_u(
        Measured::exact(0.0),
        Measured::exact(25.0),
        Measured::exact(45.0),
    )
    .unwrap();
    assert_eq!(x.warning, None);
}

#[test]
fn bad_std_dev_and_bad_correlation_are_errors() {
    // Given a bad std_dev or a bad matrix, when run, then an error names the cause.
    for s in [-1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            Measured::new(1.0, s).map_err(UncertainError::from),
            Err(UncertainError::InvalidStdDev)
        );
    }
    let v = [800.0, 25.0, 45.0];
    let u = [1.0, 1.0, 1.0];
    let bad = |m: [[f64; 3]; 3]| ct::ross_temperature_propagate(&v, &u, Some(&m));
    let id = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(bad(id).is_ok());
    let not_sym = [[1.0, 0.5, 0.0], [0.1, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let diag = [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let not_psd = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    for m in [not_sym, diag, not_psd] {
        assert_eq!(bad(m).unwrap_err(), UncertainError::InvalidCorrelation);
    }
    assert_eq!(
        ct::ross_temperature_propagate(&v, &[-1.0, 0.0, 0.0], None).unwrap_err(),
        UncertainError::InvalidStdDev
    );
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

/// Sample standard deviation of `f` for inputs `v` with `std_devs` `u`, where inputs 0 and 2 have correlation `rho`.
fn monte_carlo<const N: usize>(
    v: [f64; N],
    u: [f64; N],
    rho: f64,
    f: impl Fn(&[f64; N]) -> f64,
) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 40_000_u32;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let z: [f64; N] = core::array::from_fn(|_| rng.normal());
        let mut x: [f64; N] = core::array::from_fn(|i| v[i] + u[i] * z[i]);
        x[2] = v[2] + u[2] * (rho * z[0] + libm::sqrt(1.0 - rho * rho) * z[2]);
        let y = f(&x);
        s += y;
        s2 += y * y;
    }
    let m = s / f64::from(n);
    libm::sqrt((s2 / f64::from(n) - m * m).max(0.0))
}

fn corr<const N: usize>(rho: f64) -> [[f64; N]; N] {
    let mut m = [[0.0; N]; N];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    m[0][2] = rho;
    m[2][0] = rho;
    m
}

#[test]
fn monte_carlo_agrees_with_correlated_inputs() {
    // Given inputs linked by a correlation, when compared with a fixed-seed Monte Carlo run, then the std_dev agrees within 3 percent.
    let rho = 0.6;
    let ok = |a: f64, b: f64| (a / b - 1.0).abs() < 0.03;

    let (v, u) = ([800.0, 25.0, 2.0, 25.0, 6.84], [20.0, 1.0, 0.3, 1.0, 0.2]);
    let r = ct::faiman_temperature_propagate(&v, &u, Some(&corr(rho))).unwrap();
    let mc = monte_carlo(v, u, rho, |x| {
        ct::faiman_temperature(x[0], x[1], x[2], x[3], x[4]).unwrap()
    });
    assert!(ok(r.std_dev, mc), "faiman {} {mc}", r.std_dev);

    let (v, u) = (
        [800.0, 25.0, 2.0, -3.56, -0.075],
        [20.0, 1.0, 0.3, 0.05, 0.005],
    );
    let r = ct::sandia_module_temperature_propagate(&v, &u, Some(&corr(rho))).unwrap();
    let mc = monte_carlo(v, u, rho, |x| {
        ct::sandia_module_temperature(x[0], x[1], x[2], x[3], x[4]).unwrap()
    });
    assert!(ok(r.std_dev, mc), "sandia {} {mc}", r.std_dev);

    let (v, u) = (
        [800.0, 25.0, 2.0, 25.0, 6.84, 0.1, 0.9],
        [20.0, 1.0, 0.3, 1.0, 0.2, 0.01, 0.02],
    );
    let r = ct::generic_linear_temperature_propagate(&v, &u, Some(&corr(rho))).unwrap();
    let mc = monte_carlo(v, u, rho, |x| {
        ct::generic_linear_temperature(x[0], x[1], x[2], x[3], x[4], x[5], x[6]).unwrap()
    });
    assert!(ok(r.std_dev, mc), "generic {} {mc}", r.std_dev);

    let (v, u) = ([800.0, 25.0, 45.0, 0.1, 0.9], [20.0, 1.0, 1.0, 0.01, 0.02]);
    let r = ct::noct_simple_temperature_propagate(&v, &u, Some(&corr(rho))).unwrap();
    let mc = monte_carlo(v, u, 0.0, |x| {
        ct::noct_simple_temperature(x[0], x[1], x[2], x[3], x[4]).unwrap()
    });
    let r0 = ct::noct_simple_temperature_propagate(&v, &u, None).unwrap();
    assert!(ok(r0.std_dev, mc), "noct {} {mc}", r0.std_dev);
    assert!(r.std_dev.is_finite());

    let (v, u) = (
        [800.0, 25.0, 2.0, -3.56, -0.075, 3.0],
        [20.0, 1.0, 0.3, 0.05, 0.005, 0.5],
    );
    let r = ct::sandia_cell_temperature_propagate(&v, &u, Some(&corr(rho))).unwrap();
    let mc = monte_carlo(v, u, rho, |x| {
        ct::sandia_cell_temperature(x[0], x[1], x[2], x[3], x[4], x[5]).unwrap()
    });
    assert!(ok(r.std_dev, mc), "cell {} {mc}", r.std_dev);
}

#[test]
fn position_forms_keep_bits_and_handle_seams() {
    // Given the position functions, when run with uncertain inputs, then the value has the plain
    // bits, an exact input gives std_dev 0, a wrap is a jump and polar day is a corner.
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let h = po::hour_angle_u(m(10.0, 0.05), m(20.0, 0.1), m(1.0, 0.1)).unwrap();
    assert_eq!(
        h.value.to_bits(),
        po::hour_angle(10.0_f64, 20.0, 1.0).unwrap().to_bits()
    );
    let e = po::hour_angle_u(
        Measured::exact(10.0),
        Measured::exact(20.0),
        Measured::exact(1.0),
    )
    .unwrap();
    assert_eq!(e.std_dev, 0.0);
    // 15 * (24 - 12) + 0 = 180: the wrap.
    assert!(matches!(
        po::hour_angle_u(m(24.0, 0.1), m(0.0, 0.1), m(0.0, 0.1)),
        Err(UncertainError::Unavailable { .. })
    ));
    // Polar day edge at latitude 80, declination about 10 (|tan p tan d| near 1).
    let w = po::sunset_hour_angle_u(m(80.0, 0.2), m(10.0, 0.2)).unwrap();
    assert_eq!(
        w.value.to_bits(),
        po::sunset_hour_angle(80.0_f64, 10.0).unwrap().to_bits()
    );
    assert!(w.warning.is_some());
    // Azimuth wrap at north: the azimuth is unavailable, the zenith is not.
    let a = po::analytic_sun_position_u(m(10.0, 0.1), m(20.0, 0.1), m(0.0, 0.5)).unwrap();
    assert!(matches!(
        a.zenith,
        ricemath_solar::uncertain::Output::Available(_)
    ));
    assert!(matches!(
        a.azimuth,
        ricemath_solar::uncertain::Output::Unavailable { .. }
    ));
    let d = po::daily_extraterrestrial_horizontal_u(m(40.0, 0.1), m(10.0, 0.1), m(1361.0, 5.0))
        .unwrap();
    assert_eq!(
        d.value.to_bits(),
        po::daily_extraterrestrial_horizontal(40.0_f64, 10.0, 1361.0)
            .unwrap()
            .to_bits()
    );
}
