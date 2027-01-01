// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Monte Carlo tests with a fixed seed.
use ricemath_solar::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
/// Compare 4000 samples with the first-order result, within five percent.
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for ((got, sum), square) in got.iter().zip(sum).zip(square) {
        let spread = libm::sqrt((square - sum * sum / n) / (n - 1.0));
        assert!(
            (got.1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: {} and {spread}",
            got.1
        );
    }
    for (got, centre) in got.iter().zip(centre) {
        assert_eq!(got.0.to_bits(), centre.to_bits(), "{name}: value");
    }
}
fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn julian_day_has_the_unit_day_derivative() {
    let day = Measured::new(12.5_f64, 0.02).unwrap();
    let r = ricemath_solar::uncertain_rest::julian_day_u(2026, 6, day).unwrap();
    assert_eq!(
        r.value.to_bits(),
        ricemath_solar::julian_day(2026, 6, day.value())
            .unwrap()
            .to_bits()
    );
    assert_eq!(r.std_dev, day.std_dev());
}

#[test]
fn sapm_iam_u_agrees_with_monte_carlo() {
    let x = [
        30.0,
        1.0,
        -0.001,
        -0.00001,
        0.000_000_1,
        -0.000_000_001,
        0.000_000_000_01,
    ];
    let u = x.map(|v: f64| 0.002 * v.abs());
    let [a, b0, b1, b2, b3, b4, b5] = core::array::from_fn(|i| m(x[i], u[i]));
    let r = ricemath_solar::uncertain_rest::sapm_iam_u(a, &[b0, b1, b2, b3, b4, b5]).unwrap();
    check(
        "sapm",
        x,
        u,
        |[a, b0, b1, b2, b3, b4, b5]| {
            [ricemath_solar::iam::sapm_iam(*a, &[*b0, *b1, *b2, *b3, *b4, *b5]).unwrap()]
        },
        [(r.value, r.std_dev)],
    );
}

#[test]
fn desoto_parameters_u_agrees_with_monte_carlo() {
    let x = [
        800.0,
        35.0,
        0.003,
        1.8,
        6.0,
        1e-10,
        300.0,
        0.3,
        1.121,
        -0.000_267_7,
    ];
    let u = x.map(|v: f64| 0.002 * v.abs());
    let [s, t, alpha, a, il, i0, rsh, rs, eg, deg] = core::array::from_fn(|i| m(x[i], u[i]));
    let r = ricemath_solar::uncertain_rest::desoto_parameters_u([
        s, t, alpha, a, il, i0, rsh, rs, eg, deg,
    ])
    .unwrap();
    check(
        "desoto",
        x,
        u,
        |[s, t, alpha, a, il, i0, rsh, rs, eg, deg]| {
            let r = ricemath_solar::single_diode::desoto_parameters(
                *s, *t, *alpha, *a, *il, *i0, *rsh, *rs, *eg, *deg,
            )
            .unwrap();
            [r.il, r.i0, r.a, r.rs, r.rsh]
        },
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn max_power_point_u_agrees_with_monte_carlo() {
    let x = [6.0, 1e-10, 1.8, 0.3, 300.0];
    let u = x.map(|v: f64| 0.002 * v.abs());
    let [il, i0, a, rs, rsh] = core::array::from_fn(|i| m(x[i], u[i]));
    let r = ricemath_solar::uncertain_rest::max_power_point_u(il, i0, a, rs, rsh).unwrap();
    check(
        "mpp",
        x,
        u,
        |[il, i0, a, rs, rsh]| {
            let r = ricemath_solar::single_diode::max_power_point(*il, *i0, *a, *rs, *rsh).unwrap();
            [r.v_mp, r.i_mp, r.p_mp, r.i_sc, r.v_oc, r.fill_factor]
        },
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn panel_energy_day_u_has_the_analytic_area_derivative() {
    use ricemath_solar::{
        Site,
        whole_task::{ClearSky, Panel, panel_energy_day},
    };
    let exact = |v| m(v, 0.0);
    let site = [48.0, 11.0, 500.0, 954.6, 12.0, 0.5667].map(exact);
    let mut panel = [30.0, 180.0, 10.0, 0.2].map(exact);
    panel[2] = m(10.0, 0.02);
    let sky = [3.0, 0.2, 1361.0, 69.0].map(exact);
    let r = ricemath_solar::uncertain_rest::panel_energy_day_u(
        2026,
        6,
        21,
        exact(1.0),
        &site,
        &panel,
        &sky,
        24,
    )
    .unwrap();
    let p = panel_energy_day(
        2026,
        6,
        21,
        1.0,
        &Site {
            latitude: 48.0,
            longitude: 11.0,
            elevation: 500.0,
            pressure: 954.6,
            temperature: 12.0,
            atmospheric_refraction: 0.5667,
        },
        &Panel {
            tilt: 30.0,
            azimuth: 180.0,
            area_m2: 10.0,
            efficiency: 0.2,
        },
        &ClearSky {
            linke_turbidity: 3.0,
            albedo: 0.2,
            solar_constant: 1361.0,
            delta_t: 69.0,
        },
        24,
    )
    .unwrap();
    let values = [
        p.beam,
        p.sky_diffuse,
        p.ground_reflected,
        p.plane_energy,
        p.horizontal_energy,
        p.peak_irradiance,
        p.output_kwh,
    ];
    for (got, value) in r.iter().zip(values) {
        assert_eq!(got.value.to_bits(), value.to_bits());
    }
    let expected = p.output_kwh / 10.0 * 0.02;
    assert!((r[6].std_dev - expected).abs() <= 1e-6 * expected);
    assert!(r[..6].iter().all(|r| r.std_dev == 0.0));
}

#[test]
fn exact_inputs_seams_limits_and_f32() {
    use ricemath_solar::uncertain::{UncertainError, Warning};
    use ricemath_solar::uncertain_rest::{
        current_at_voltage_u, disc_kn_u, julian_day_u, sapm_iam_u,
    };
    assert!(julian_day_u(1582, 10, m(15.0, 0.01)).is_err());
    assert!(julian_day_u(1582, 10, m(15.0, 0.0)).is_ok());
    assert_eq!(
        julian_day_u(2026, 6, m(1.0, 0.01)).unwrap().warning,
        Some(Warning::NearLimit { input: "day" })
    );
    let b = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(|v| m(v, 0.0));
    assert!(sapm_iam_u(m(90.0, 0.01), &b).is_err());
    assert!(sapm_iam_u(m(90.0, 0.0), &b).is_ok());
    assert!(matches!(
        disc_kn_u(m(-0.1, 0.0), m(1.5, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    let r = disc_kn_u(m(0.55, 0.0), m(1.5, 0.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let m32 = |v, s| Measured::new(v, s).unwrap();
    let r = current_at_voltage_u(
        m32(20.0_f32, 0.04),
        m32(6.0, 0.012),
        m32(1e-10, 2e-13),
        m32(1.8, 0.0036),
        m32(0.3, 0.0006),
        m32(300.0, 0.6),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        ricemath_solar::single_diode::current_at_voltage(20.0_f32, 6.0, 1e-10, 1.8, 0.3, 300.0)
            .unwrap()
            .to_bits()
    );
    assert!(r.std_dev > 0.0);
}

fn plain_panel_values(
    date: (i32, u32, u32, u32),
    x: &[f64; 15],
) -> Result<[f64; 7], ricemath_solar::Error> {
    let (year, month, day, steps) = date;
    let [
        utc_offset_hours,
        latitude,
        longitude,
        elevation,
        pressure,
        temperature,
        atmospheric_refraction,
        tilt,
        azimuth,
        area_m2,
        efficiency,
        linke_turbidity,
        albedo,
        solar_constant,
        delta_t,
    ] = x;
    {
        ricemath_solar::whole_task::panel_energy_day(
            year,
            month,
            day,
            *utc_offset_hours,
            &ricemath_solar::Site {
                latitude: *latitude,
                longitude: *longitude,
                elevation: *elevation,
                pressure: *pressure,
                temperature: *temperature,
                atmospheric_refraction: *atmospheric_refraction,
            },
            &ricemath_solar::whole_task::Panel {
                tilt: *tilt,
                azimuth: *azimuth,
                area_m2: *area_m2,
                efficiency: *efficiency,
            },
            &ricemath_solar::whole_task::ClearSky {
                linke_turbidity: *linke_turbidity,
                albedo: *albedo,
                solar_constant: *solar_constant,
                delta_t: *delta_t,
            },
            steps,
        )
        .map(|r| {
            [
                r.beam,
                r.sky_diffuse,
                r.ground_reflected,
                r.plane_energy,
                r.horizontal_energy,
                r.peak_irradiance,
                r.output_kwh,
            ]
        })
    }
}

#[test]
fn panel_energy_day_u_agrees_with_monte_carlo_for_all_fields() {
    let x = [
        1.0, 48.0, 11.0, 500.0, 954.6, 12.0, 0.5667, 30.0, 180.0, 10.0, 0.2, 3.0, 0.2, 1361.0, 69.0,
    ];
    let u = x.map(|v: f64| 0.001 * v.abs());
    let [
        offset,
        latitude,
        longitude,
        elevation,
        pressure,
        temperature,
        refraction,
        tilt,
        azimuth,
        area,
        efficiency,
        turbidity,
        albedo,
        solar_constant,
        delta_t,
    ] = core::array::from_fn(|i| m(x[i], u[i]));
    let site = [
        latitude,
        longitude,
        elevation,
        pressure,
        temperature,
        refraction,
    ];
    let panel = [tilt, azimuth, area, efficiency];
    let sky = [turbidity, albedo, solar_constant, delta_t];
    let r = ricemath_solar::uncertain_rest::panel_energy_day_u(
        2026, 6, 21, offset, &site, &panel, &sky, 24,
    )
    .unwrap();
    check(
        "panel all fields",
        x,
        u,
        |x| plain_panel_values((2026, 6, 21, 24), x).unwrap(),
        r.map(|r| (r.value, r.std_dev)),
    );
}
