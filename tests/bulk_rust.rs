//! Tests of the bulk call (`ricemath_solar::bulk`): bits of the plain call, bad rows, constant
//! inputs, call errors, four threads, and the two gate checks of `tools/check_bulk_table.py`.

use ricemath_solar::Float;
use ricemath_solar::bulk::{
    BulkError, FUNCTIONS, STATUS_INVALID_INPUT, STATUS_OK, call_batch, call_batch_f32,
    function_by_name,
};
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

macro_rules! plain {
    ($t:ty, $name:expr, $x:expr) => {{
        let x: &[$t] = $x;
        match $name {
            "sandia_module_temperature" => {
                ricemath_solar::cell_temperature::sandia_module_temperature::<$t>(
                    x[0], x[1], x[2], x[3], x[4],
                )
            }
            "sandia_cell_temperature" => {
                ricemath_solar::cell_temperature::sandia_cell_temperature::<$t>(
                    x[0], x[1], x[2], x[3], x[4], x[5],
                )
            }
            "faiman_temperature" => ricemath_solar::cell_temperature::faiman_temperature::<$t>(
                x[0], x[1], x[2], x[3], x[4],
            ),
            "pvsyst_temperature" => ricemath_solar::cell_temperature::pvsyst_temperature::<$t>(
                x[0], x[1], x[2], x[3], x[4], x[5], x[6],
            ),
            "ross_temperature" => {
                ricemath_solar::cell_temperature::ross_temperature::<$t>(x[0], x[1], x[2])
            }
            "noct_simple_temperature" => {
                ricemath_solar::cell_temperature::noct_simple_temperature::<$t>(
                    x[0], x[1], x[2], x[3], x[4],
                )
            }
            "generic_linear_temperature" => {
                ricemath_solar::cell_temperature::generic_linear_temperature::<$t>(
                    x[0], x[1], x[2], x[3], x[4], x[5], x[6],
                )
            }
            "haurwitz_ghi" => ricemath_solar::clearsky::haurwitz_ghi::<$t>(x[0]),
            "clearness_index" => {
                ricemath_solar::decomposition::clearness_index::<$t>(x[0], x[1], x[2])
            }
            "erbs_diffuse_fraction" => {
                ricemath_solar::decomposition::erbs_diffuse_fraction::<$t>(x[0])
            }
            "boland_diffuse_fraction" => {
                ricemath_solar::decomposition::boland_diffuse_fraction::<$t>(x[0], x[1], x[2])
            }
            "orgill_hollands_diffuse_fraction" => {
                ricemath_solar::decomposition::orgill_hollands_diffuse_fraction::<$t>(x[0])
            }
            "closure_dni" => ricemath_solar::decomposition::closure_dni::<$t>(x[0], x[1], x[2]),
            "closure_ghi" => ricemath_solar::decomposition::closure_ghi::<$t>(x[0], x[1], x[2]),
            "closure_dhi" => ricemath_solar::decomposition::closure_dhi::<$t>(x[0], x[1], x[2]),
            "clearsky_index" => {
                ricemath_solar::decomposition::clearsky_index::<$t>(x[0], x[1], x[2])
            }
            "airmass_kasten1966" => ricemath_solar::decomposition::airmass_kasten1966::<$t>(x[0]),
            "disc_kn" => ricemath_solar::decomposition::disc_kn::<$t>(x[0], x[1]),
            "disc" => ricemath_solar::decomposition::disc::<$t>(x[0], x[1], x[2], x[3]),
            "delta_t" => ricemath_solar::delta_t::delta_t::<$t>(x[0]),
            "cos_angle_of_incidence" => {
                ricemath_solar::geometry::cos_angle_of_incidence::<$t>(x[0], x[1], x[2], x[3])
            }
            "relative_air_mass" => ricemath_solar::geometry::relative_air_mass::<$t>(x[0]),
            "absolute_air_mass" => ricemath_solar::geometry::absolute_air_mass::<$t>(x[0], x[1]),
            "extraterrestrial_irradiance" => {
                ricemath_solar::geometry::extraterrestrial_irradiance::<$t>(x[0], x[1])
            }
            "tracker_ideal_rotation" => {
                ricemath_solar::geometry::tracker_ideal_rotation::<$t>(x[0], x[1], x[2], x[3])
            }
            "profile_angle" => ricemath_solar::geometry::profile_angle::<$t>(x[0], x[1], x[2]),
            "masking_angle" => ricemath_solar::geometry::masking_angle::<$t>(x[0], x[1], x[2]),
            "row_shaded_fraction" => {
                ricemath_solar::geometry::row_shaded_fraction::<$t>(x[0], x[1], x[2])
            }
            "masked_sky_view_factor" => {
                ricemath_solar::geometry::masked_sky_view_factor::<$t>(x[0], x[1])
            }
            "ashrae_iam" => ricemath_solar::iam::ashrae_iam::<$t>(x[0], x[1]),
            "martin_ruiz_iam" => ricemath_solar::iam::martin_ruiz_iam::<$t>(x[0], x[1]),
            "physical_iam" => ricemath_solar::iam::physical_iam::<$t>(x[0], x[1], x[2], x[3]),
            "schlick_iam" => ricemath_solar::iam::schlick_iam::<$t>(x[0]),
            "hour_angle" => ricemath_solar::position::hour_angle::<$t>(x[0], x[1], x[2]),
            "sunset_hour_angle" => ricemath_solar::position::sunset_hour_angle::<$t>(x[0], x[1]),
            "daily_extraterrestrial_horizontal" => {
                ricemath_solar::position::daily_extraterrestrial_horizontal::<$t>(x[0], x[1], x[2])
            }
            "current_at_voltage" => ricemath_solar::single_diode::current_at_voltage::<$t>(
                x[0], x[1], x[2], x[3], x[4], x[5],
            ),
            "voltage_at_current" => ricemath_solar::single_diode::voltage_at_current::<$t>(
                x[0], x[1], x[2], x[3], x[4], x[5],
            ),
            "open_circuit_voltage" => ricemath_solar::single_diode::open_circuit_voltage::<$t>(
                x[0], x[1], x[2], x[3], x[4],
            ),
            "short_circuit_current" => ricemath_solar::single_diode::short_circuit_current::<$t>(
                x[0], x[1], x[2], x[3], x[4],
            ),
            "isotropic_sky_diffuse" => {
                ricemath_solar::transposition::isotropic_sky_diffuse::<$t>(x[0], x[1])
            }
            "ground_diffuse" => {
                ricemath_solar::transposition::ground_diffuse::<$t>(x[0], x[1], x[2])
            }
            "beam_component" => {
                ricemath_solar::transposition::beam_component::<$t>(x[0], x[1], x[2], x[3], x[4])
            }
            "hay_davies_sky_diffuse" => {
                ricemath_solar::transposition::hay_davies_sky_diffuse::<$t>(
                    x[0], x[1], x[2], x[3], x[4], x[5], x[6],
                )
            }
            "reindl_sky_diffuse" => ricemath_solar::transposition::reindl_sky_diffuse::<$t>(
                x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7],
            ),
            "klucher_sky_diffuse" => ricemath_solar::transposition::klucher_sky_diffuse::<$t>(
                x[0], x[1], x[2], x[3], x[4], x[5],
            ),
            "king_sky_diffuse" => {
                ricemath_solar::transposition::king_sky_diffuse::<$t>(x[0], x[1], x[2], x[3])
            }
            "perez_sky_diffuse" => ricemath_solar::transposition::perez_sky_diffuse::<$t>(
                x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7],
            ),
            other => panic!("function {other} is not in the test"),
        }
    }};
}

/// Plain call of a table function by name (f64).
fn plain64(name: &str, x: &[f64]) -> Result<f64, ricemath_solar::Error> {
    plain!(f64, name, x)
}

/// Plain call of a table function by name (f32).
fn plain32(name: &str, x: &[f32]) -> Result<f32, ricemath_solar::Error> {
    plain!(f32, name, x)
}

const GRID: [f64; 10] = [0.0, 0.3, 1.0, 20.0, 45.0, 60.0, 90.0, 500.0, 1000.0, -5.0];

/// A column of `rows` values for input `k`, from a fixed pattern of numbers.
fn column(k: usize, rows: usize) -> Vec<f64> {
    (0..rows)
        .map(|r| GRID[(r * 3 + k * 7 + r / 10) % GRID.len()])
        .collect()
}

fn columns(n_in: usize, rows: usize) -> Vec<Vec<f64>> {
    (0..n_in).map(|k| column(k, rows)).collect()
}

fn refs<T>(c: &[Vec<T>]) -> Vec<&[T]> {
    c.iter().map(Vec::as_slice).collect()
}

/// Given one bad row, that row has NaN and a code that is not 0, the others have the plain bits.
#[test]
fn one_bad_row_does_not_stop_the_call() {
    let f = function_by_name("ross_temperature").unwrap();
    let ghi = [800.0, -1.0, 400.0];
    let mut out = [0.0; 3];
    let mut st = [9; 3];
    call_batch(f.id, &[&ghi, &[20.0], &[45.0]], &mut [&mut out], &mut st).unwrap();
    assert_eq!(st, [STATUS_OK, STATUS_INVALID_INPUT, STATUS_OK]);
    assert!(out[1].is_nan());
    for r in [0, 2] {
        let v = plain64("ross_temperature", &[ghi[r], 20.0, 45.0]).unwrap();
        assert_eq!(out[r].to_bits(), v.to_bits());
    }
}

/// Given every table function, f64 and f32 rows have the bits of the plain call.
#[test]
fn every_table_function_has_the_bits_of_the_plain_call() {
    for rows in [0_usize, 1, 37] {
        for f in FUNCTIONS {
            let cols = columns(f.inputs.len(), rows);
            let mut out = vec![0.0; rows];
            let mut st = vec![-1; rows];
            call_batch(f.id, &refs(&cols), &mut [&mut out], &mut st).unwrap();
            let cols32: Vec<Vec<f32>> = cols
                .iter()
                .map(|c| c.iter().map(|&v| <f32 as Float>::from_f64(v)).collect())
                .collect();
            let mut out32 = vec![0.0_f32; rows];
            let mut st32 = vec![-1; rows];
            call_batch_f32(f.id, &refs(&cols32), &mut [&mut out32], &mut st32).unwrap();
            for r in 0..rows {
                let x: Vec<f64> = cols.iter().map(|c| c[r]).collect();
                match plain64(f.name, &x) {
                    Ok(v) => {
                        assert_eq!(
                            (out[r].to_bits(), st[r]),
                            (v.to_bits(), STATUS_OK),
                            "{}",
                            f.name
                        );
                    }
                    Err(_) => assert!(out[r].is_nan() && st[r] != 0, "{}", f.name),
                }
                let x32: Vec<f32> = cols32.iter().map(|c| c[r]).collect();
                match plain32(f.name, &x32) {
                    Ok(v) => {
                        assert_eq!(
                            (out32[r].to_bits(), st32[r]),
                            (v.to_bits(), STATUS_OK),
                            "{}",
                            f.name
                        );
                    }
                    Err(_) => assert!(out32[r].is_nan() && st32[r] != 0, "{}", f.name),
                }
            }
        }
    }
}

/// Given every row is bad, every result is NaN and every code is not 0.
#[test]
fn all_rows_bad() {
    let f = function_by_name("haurwitz_ghi").unwrap();
    let mut out = [0.0; 4];
    let mut st = [0; 4];
    call_batch(
        f.id,
        &[&[f64::NAN, 200.0, -1.0, f64::INFINITY]],
        &mut [&mut out],
        &mut st,
    )
    .unwrap();
    assert!(out.iter().all(|v| v.is_nan()));
    assert!(st.iter().all(|&s| s != 0));
}

/// Given an input of length 1 and full columns, the result equals a call with the value repeated.
#[test]
fn a_constant_input_is_used_for_every_row() {
    for f in FUNCTIONS {
        let rows = 25;
        let full = columns(f.inputs.len(), rows);
        let mut short = full.clone();
        let mut repeated = full.clone();
        for (k, col) in short.iter_mut().enumerate() {
            if k % 2 == 1 {
                col.truncate(1);
                repeated[k] = vec![col[0]; rows];
            }
        }
        let (mut a, mut b) = (vec![0.0; rows], vec![0.0; rows]);
        let (mut sa, mut sb) = (vec![0; rows], vec![0; rows]);
        call_batch(f.id, &refs(&short), &mut [&mut a], &mut sa).unwrap();
        call_batch(f.id, &refs(&repeated), &mut [&mut b], &mut sb).unwrap();
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!((bits(&a), sa), (bits(&b), sb), "{}", f.name);
    }
}

/// Given an unknown function or bad lengths, the call fails and nothing is written.
#[test]
fn a_call_error_is_found_before_a_value_is_written() {
    let f = function_by_name("ross_temperature").unwrap();
    let mut out = [7.0; 3];
    let mut st = [7; 3];
    let ok = [1.0; 3];
    assert_eq!(
        call_batch(0, &[&ok, &ok, &ok], &mut [&mut out], &mut st),
        Err(BulkError::UnknownFunction(0))
    );
    assert_eq!(
        call_batch(u32::MAX, &[&ok, &ok, &ok], &mut [&mut out], &mut st),
        Err(BulkError::UnknownFunction(u32::MAX))
    );
    let two = [1.0; 2];
    assert!(matches!(
        call_batch(f.id, &[&ok, &two, &ok], &mut [&mut out], &mut st),
        Err(BulkError::LengthMismatch { .. })
    ));
    assert!(matches!(
        call_batch(f.id, &[&ok, &ok], &mut [&mut out], &mut st),
        Err(BulkError::InputCount { .. })
    ));
    assert!(matches!(
        call_batch(f.id, &[&ok, &ok, &ok], &mut [&mut out[..2]], &mut st),
        Err(BulkError::LengthMismatch { .. })
    ));
    assert!(matches!(
        call_batch(f.id, &[&ok, &ok, &ok], &mut [], &mut st),
        Err(BulkError::OutputCount { .. })
    ));
    assert_eq!((out, st), ([7.0; 3], [7; 3]));
}

/// Given the rows cut into four parts on four threads, values and codes equal one call.
#[test]
fn four_threads_give_the_result_of_one_call() {
    let rows = 1003;
    for f in FUNCTIONS {
        let mut cols = columns(f.inputs.len(), rows);
        if let Some(c) = cols.last_mut() {
            c.truncate(1);
        }
        let (mut whole, mut st) = (vec![0.0; rows], vec![0; rows]);
        call_batch(f.id, &refs(&cols), &mut [&mut whole], &mut st).unwrap();
        let (mut parts, mut pst) = (vec![0.0; rows], vec![0; rows]);
        let size = rows.div_ceil(4);
        std::thread::scope(|s| {
            for (i, (o, p)) in parts.chunks_mut(size).zip(pst.chunks_mut(size)).enumerate() {
                let cols = &cols;
                s.spawn(move || {
                    let lo = i * size;
                    let part: Vec<&[f64]> = cols
                        .iter()
                        .map(|c| {
                            if c.len() == 1 {
                                c.as_slice()
                            } else {
                                &c[lo..lo + o.len()]
                            }
                        })
                        .collect();
                    call_batch(f.id, &part, &mut [o], p).unwrap();
                });
            }
        });
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!((bits(&parts), pst), (bits(&whole), st), "{}", f.name);
    }
}

#[cfg(unix)]
fn python(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .arg("-I")
        .args(args)
        .output()
        .expect("python3 runs")
}

/// Given a function that fits the table and is not in it, the check fails and names it.
#[test]
#[cfg(unix)]
fn the_check_names_a_function_that_is_not_in_the_table() {
    if !tool_present("python3", "--version") {
        return;
    }
    let st = python(&["tools/check_bulk_table.py", "--self-test"]);
    assert!(
        st.status.success(),
        "{}",
        String::from_utf8_lossy(&st.stderr)
    );
    let ok = python(&["tools/check_bulk_table.py"]);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}

/// Given a table function with no citation and no line in the list, the check fails; the
/// present repository passes (the self-test covers the failing text).
#[test]
#[cfg(unix)]
fn the_check_names_a_function_with_no_citation() {
    if !tool_present("python3", "--version") {
        return;
    }
    let list = std::fs::read_to_string("docs/missing-citations.txt").unwrap();
    assert!(
        list.lines()
            .any(|l| l.split('\t').next() == Some("perez_sky_diffuse"))
    );
    let ok = python(&["tools/check_bulk_table.py"]);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}
