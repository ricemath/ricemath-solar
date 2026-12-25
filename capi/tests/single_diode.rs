//! Replay the single-diode reference files through the C boundary with the tolerance of the Rust test.
use core::ptr;
use ricemath_solar_capi as c;

const DATA_F64: &str = include_str!("../../tests/data/single_diode.tsv");
const DATA_F32: &str = include_str!("../../tests/data/single_diode_f32.tsv");

fn arity(function: &str) -> usize {
    match function {
        "desoto_parameters" => 10,
        "current_at_voltage" | "voltage_at_current" => 6,
        _ => 5,
    }
}

macro_rules! replay {
    ($name:ident, $t:ty, $data:expr, $de:path, $cv:path, $vc:path, $oc:path, $sc:path, $mp:path) => {
        // Given the reference rows, when each is called through C, then value and status agree.
        #[test]
        fn $name() {
            let (mut rows, mut errors) = (0, 0);
            for line in $data
                .lines()
                .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
            {
                let col: Vec<&str> = line.split('\t').collect();
                let a: Vec<$t> = col[1..=arity(col[0])]
                    .iter()
                    .map(|s| <$t as ricemath_solar::Float>::from_f64(s.parse::<f64>().unwrap()))
                    .collect();
                let mut one: $t = -1234.5;
                let mut dso = c::RmSolarDesoto::<$t>::default();
                let mut mpp = c::RmSolarMaxPower::<$t>::default();
                // SAFETY: the error detail is plain data; all-zero bytes are valid.
                let mut det = unsafe { core::mem::zeroed::<c::RmSolarErrorDetail>() };
                let d = &raw mut det;
                // SAFETY: every pointer is to a live local.
                let code = unsafe {
                    match col[0] {
                        "desoto_parameters" => $de(
                            a[0],
                            a[1],
                            a[2],
                            a[3],
                            a[4],
                            a[5],
                            a[6],
                            a[7],
                            a[8],
                            a[9],
                            &raw mut dso,
                            d,
                        ),
                        "current_at_voltage" => {
                            $cv(a[0], a[1], a[2], a[3], a[4], a[5], &raw mut one, d)
                        }
                        "voltage_at_current" => {
                            $vc(a[0], a[1], a[2], a[3], a[4], a[5], &raw mut one, d)
                        }
                        "open_circuit_voltage" => {
                            $oc(a[0], a[1], a[2], a[3], a[4], &raw mut one, d)
                        }
                        "short_circuit_current" => {
                            $sc(a[0], a[1], a[2], a[3], a[4], &raw mut one, d)
                        }
                        _ => $mp(a[0], a[1], a[2], a[3], a[4], &raw mut mpp, d),
                    }
                };
                rows += 1;
                if col[11] != "-" {
                    errors += 1;
                    assert_eq!(code & 255, 1, "{line}");
                    assert_eq!(one, -1234.5, "output untouched on error");
                    continue;
                }
                assert_eq!(code, 0, "{line}");
                let got = match (col[0], col[15]) {
                    ("desoto_parameters", "il") => dso.il,
                    ("desoto_parameters", "i0") => dso.i0,
                    ("desoto_parameters", "a") => dso.a,
                    ("desoto_parameters", "rs") => dso.rs,
                    ("desoto_parameters", _) => dso.rsh,
                    (_, "v_mp") => mpp.v_mp,
                    (_, "i_mp") => mpp.i_mp,
                    (_, "p_mp") => mpp.p_mp,
                    (_, "i_sc") => mpp.i_sc,
                    (_, "v_oc") => mpp.v_oc,
                    (_, "fill_factor") => mpp.fill_factor,
                    _ => one,
                };
                let o: f64 = col[12].parse().unwrap();
                let tol: f64 = col[13].parse().unwrap();
                let got = f64::from(got);
                if o.is_infinite() {
                    assert_eq!(got, o, "{line}");
                } else {
                    assert!((got - o).abs() <= tol, "{line}: {got} vs {o}");
                }
            }
            assert!(rows > 100 && errors > 0);
        }
    };
}
replay!(
    c_replay_f64,
    f64,
    DATA_F64,
    c::rm_solar_desoto_parameters,
    c::rm_solar_current_at_voltage,
    c::rm_solar_voltage_at_current,
    c::rm_solar_open_circuit_voltage,
    c::rm_solar_short_circuit_current,
    c::rm_solar_max_power_point
);
replay!(
    c_replay_f32,
    f32,
    DATA_F32,
    c::rm_solar_desoto_parameters_f32,
    c::rm_solar_current_at_voltage_f32,
    c::rm_solar_voltage_at_current_f32,
    c::rm_solar_open_circuit_voltage_f32,
    c::rm_solar_short_circuit_current_f32,
    c::rm_solar_max_power_point_f32
);

// Given a null out pointer and a bad input, when called, then the status names the argument.
#[test]
fn c_invalid_input_and_null_pointer() {
    let mut out = 0.0_f64;
    // SAFETY: out is a live local; detail is null.
    let bad = unsafe {
        c::rm_solar_current_at_voltage(
            f64::NAN,
            5.0,
            1e-10,
            1.5,
            0.3,
            300.0,
            &raw mut out,
            ptr::null_mut(),
        )
    };
    // SAFETY: the null out pointer is the case under test; detail is null.
    let null = unsafe {
        c::rm_solar_short_circuit_current(
            5.0,
            1e-10,
            1.5,
            0.3,
            300.0,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!(bad, 1 + 256);
    assert_eq!(null, 3 + 256 * 6);
}
