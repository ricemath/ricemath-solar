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
fn disc_kn_u_agrees_with_monte_carlo() {
    let r = ricemath_solar::uncertain_rest::disc_kn_u(m(0.55, 0.001), m(1.5, 0.003)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_solar::decomposition::disc_kn(*a0, *a1).unwrap()];
    check(
        "disc_kn",
        [0.55, 1.5],
        [0.001, 0.003],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn disc_u_agrees_with_monte_carlo() {
    let r = ricemath_solar::uncertain_rest::disc_u(
        m(600.0, 1.2),
        m(40.0, 0.08),
        m(1361.0, 2.7),
        m(1.3, 0.0026),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        [ricemath_solar::decomposition::disc(*a0, *a1, *a2, *a3).unwrap()]
    };
    check(
        "disc",
        [600.0, 40.0, 1361.0, 1.3],
        [1.2, 0.08, 2.7, 0.0026],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn current_at_voltage_u_agrees_with_monte_carlo() {
    let r = ricemath_solar::uncertain_rest::current_at_voltage_u(
        m(20.0, 0.04),
        m(6.0, 0.012),
        m(1e-10, 2e-13),
        m(1.8, 0.0036),
        m(0.3, 0.0006),
        m(300.0, 0.6),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4, a5]: &[f64; 6]| {
        [ricemath_solar::single_diode::current_at_voltage(*a0, *a1, *a2, *a3, *a4, *a5).unwrap()]
    };
    check(
        "current_at_voltage",
        [20.0, 6.0, 1e-10, 1.8, 0.3, 300.0],
        [0.04, 0.012, 2e-13, 0.0036, 0.0006, 0.6],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn voltage_at_current_u_agrees_with_monte_carlo() {
    let r = ricemath_solar::uncertain_rest::voltage_at_current_u(
        m(4.0, 0.008),
        m(6.0, 0.012),
        m(1e-10, 2e-13),
        m(1.8, 0.0036),
        m(0.3, 0.0006),
        m(300.0, 0.6),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4, a5]: &[f64; 6]| {
        [ricemath_solar::single_diode::voltage_at_current(*a0, *a1, *a2, *a3, *a4, *a5).unwrap()]
    };
    check(
        "voltage_at_current",
        [4.0, 6.0, 1e-10, 1.8, 0.3, 300.0],
        [0.008, 0.012, 2e-13, 0.0036, 0.0006, 0.6],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn open_circuit_voltage_u_agrees_with_monte_carlo() {
    let r = ricemath_solar::uncertain_rest::open_circuit_voltage_u(
        m(6.0, 0.012),
        m(1e-10, 2e-13),
        m(1.8, 0.0036),
        m(0.3, 0.0006),
        m(300.0, 0.6),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4]: &[f64; 5]| {
        [ricemath_solar::single_diode::open_circuit_voltage(*a0, *a1, *a2, *a3, *a4).unwrap()]
    };
    check(
        "open_circuit_voltage",
        [6.0, 1e-10, 1.8, 0.3, 300.0],
        [0.012, 2e-13, 0.0036, 0.0006, 0.6],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn short_circuit_current_u_agrees_with_monte_carlo() {
    let r = ricemath_solar::uncertain_rest::short_circuit_current_u(
        m(6.0, 0.012),
        m(1e-10, 2e-13),
        m(1.8, 0.0036),
        m(0.3, 0.0006),
        m(300.0, 0.6),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4]: &[f64; 5]| {
        [ricemath_solar::single_diode::short_circuit_current(*a0, *a1, *a2, *a3, *a4).unwrap()]
    };
    check(
        "short_circuit_current",
        [6.0, 1e-10, 1.8, 0.3, 300.0],
        [0.012, 2e-13, 0.0036, 0.0006, 0.6],
        f,
        [(r.value, r.std_dev)],
    );
}
