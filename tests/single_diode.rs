//! Reference replay and route P checks of the single-diode module.
use ricemath_solar::single_diode::{
    current_at_voltage, desoto_parameters, max_power_point, open_circuit_voltage,
    short_circuit_current, voltage_at_current,
};
use ricemath_solar::{Error, Float};

const DATA_F64: &str = include_str!("data/single_diode.tsv");
const DATA_F32: &str = include_str!("data/single_diode_f32.tsv");

fn eval<T: Float>(name: &str, field: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "desoto_parameters" => {
            let p = desoto_parameters(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9])?;
            Ok(match field {
                "il" => p.il,
                "i0" => p.i0,
                "a" => p.a,
                "rs" => p.rs,
                _ => p.rsh,
            })
        }
        "current_at_voltage" => current_at_voltage(a[0], a[1], a[2], a[3], a[4], a[5]),
        "voltage_at_current" => voltage_at_current(a[0], a[1], a[2], a[3], a[4], a[5]),
        "open_circuit_voltage" => open_circuit_voltage(a[0], a[1], a[2], a[3], a[4]),
        "short_circuit_current" => short_circuit_current(a[0], a[1], a[2], a[3], a[4]),
        _ => max_power_point(a[0], a[1], a[2], a[3], a[4]).map(|m| match field {
            "v_mp" => m.v_mp,
            "i_mp" => m.i_mp,
            "p_mp" => m.p_mp,
            "i_sc" => m.i_sc,
            "v_oc" => m.v_oc,
            _ => m.fill_factor,
        }),
    }
}

fn arity(function: &str) -> usize {
    match function {
        "desoto_parameters" => 10,
        "current_at_voltage" | "voltage_at_current" => 6,
        _ => 5,
    }
}

fn replay<T: Float>(data: &str) -> usize {
    let mut rows = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let args: Vec<T> = c[1..=arity(c[0])]
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let result = eval(c[0], c[15], &args);
        if c[11] == "-" {
            let y = result.unwrap_or_else(|e| panic!("{line}: {e}")).to_f64();
            let o: f64 = c[12].parse().unwrap();
            let tol: f64 = c[13].parse().unwrap();
            assert!((y - o).abs() <= tol, "{line}: y={y}, o={o}, tol={tol}");
            if c[14] != "-" {
                let x: f64 = c[14].parse().unwrap();
                assert!(
                    (y - x).abs() <= tol + (x - o).abs(),
                    "{line}: route X y={y}"
                );
            }
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if c[11] == format!("InvalidInput:{name}")),
                "{line}: {result:?}"
            );
        }
        rows += 1;
    }
    rows
}

#[test]
fn replay_f64_reference() {
    assert!(replay::<f64>(DATA_F64) > 200);
}

#[test]
fn replay_f32_reference() {
    assert!(replay::<f32>(DATA_F32) > 200);
}

const C: [f64; 5] = [6.0, 1e-10, 1.8, 0.3, 300.0];

fn circuit_residual(v: f64, i: f64) -> f64 {
    let [il, i0, a, rs, rsh] = C;
    let w = v + i * rs;
    il - i0 * libm::expm1(w / a) - w / rsh - i
}

#[test]
fn results_satisfy_the_circuit_equation() {
    let [il, i0, a, rs, rsh] = C;
    let voc = open_circuit_voltage(il, i0, a, rs, rsh).unwrap();
    for k in 0..=20 {
        let v = voc * f64::from(k) / 20.0;
        let i = current_at_voltage(v, il, i0, a, rs, rsh).unwrap();
        assert!(circuit_residual(v, i).abs() < 1e-9, "v={v}");
        let back = voltage_at_current(i.max(0.0), il, i0, a, rs, rsh).unwrap();
        assert!((back - v).abs() < 1e-7, "v={v} back={back}");
    }
    let m = max_power_point(il, i0, a, rs, rsh).unwrap();
    assert!(circuit_residual(m.v_mp, m.i_mp).abs() < 1e-9);
    assert!(circuit_residual(0.0, m.i_sc).abs() < 1e-9);
    assert!(circuit_residual(m.v_oc, 0.0).abs() < 1e-9);
}

#[test]
fn no_scan_point_has_more_power() {
    for c in [C, [1.2, 3e-9, 2.1, 0.8, 90.0], [9.5, 2e-12, 2.5, 0.05, 1e3]] {
        let [il, i0, a, rs, rsh] = c;
        let m = max_power_point(il, i0, a, rs, rsh).unwrap();
        assert!((m.p_mp - m.i_mp * m.v_mp).abs() <= 1e-12 * m.p_mp);
        for k in 0..1000 {
            let v = m.v_oc * f64::from(k) / 999.0;
            let i = current_at_voltage(v, il, i0, a, rs, rsh).unwrap();
            assert!(i * v <= m.p_mp * (1.0 + 1e-12), "v={v}");
        }
        assert!(m.fill_factor > 0.0 && m.fill_factor < 1.0);
    }
}

#[test]
fn ideal_cell_open_circuit_voltage_is_closed_form() {
    let v = open_circuit_voltage(6.0_f64, 1e-10, 1.8, 0.0, f64::INFINITY).unwrap();
    let o = 1.8 * libm::log1p(6.0 / 1e-10);
    assert!((v - o).abs() <= 4.0 * f64::EPSILON * o);
    let i = short_circuit_current(6.0_f64, 1e-10, 1.8, 0.0, f64::INFINITY).unwrap();
    assert_eq!(i, 6.0);
}

#[test]
fn zero_irradiance_gives_zero_photocurrent_and_infinite_shunt() {
    let p = desoto_parameters(
        0.0_f64,
        25.0,
        0.003,
        1.8,
        6.0,
        1e-10,
        300.0,
        0.3,
        1.121,
        -0.000_267_7,
    )
    .unwrap();
    assert_eq!(p.il, 0.0);
    assert!(p.rsh.is_infinite() && p.rsh > 0.0);
    let m = max_power_point(p.il, p.i0, p.a, p.rs, p.rsh).unwrap();
    assert_eq!(
        (m.p_mp, m.v_oc, m.i_sc, m.fill_factor),
        (0.0, 0.0, 0.0, 0.0)
    );
}

#[test]
fn reference_conditions_keep_reference_values() {
    let p = desoto_parameters(
        1000.0_f64,
        25.0,
        0.003,
        1.8,
        6.0,
        1e-10,
        300.0,
        0.3,
        1.121,
        -0.000_267_7,
    )
    .unwrap();
    assert_eq!((p.il, p.a, p.rs), (6.0, 1.8, 0.3));
    assert!((p.i0 - 1e-10).abs() <= 1e-24 && (p.rsh - 300.0).abs() <= 1e-12);
}

#[test]
fn extreme_circuits_end_with_a_value_or_an_error() {
    for c in [
        [1e3, 1e-30, 0.05, 10.0, 1e-3],
        [1e-12, 1.0, 100.0, 0.0, 1e12],
        [1e300, 1e-300, 1.0, 0.0, 1.0],
    ] {
        let _ = max_power_point(c[0], c[1], c[2], c[3], c[4]);
        let _ = current_at_voltage(5.0, c[0], c[1], c[2], c[3], c[4]);
    }
}
