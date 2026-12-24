//! The `_propagate` exports of the optional C header: reference replay, linked and exact inputs,
//! limits, seams, atomic errors and threads. Each test states its Given, When and Then.
#![expect(
    clippy::float_cmp,
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "test code: bit comparisons and a flat C call table"
)]
use ricemath_solar_capi::{self as c, RmSolarErrorDetail as Detail};
use std::ptr;

const DATA: &str = include_str!("../../tests/data/uncertain_reference.tsv");
const HEADER: &str = include_str!("../include/ricemath_solar_uncertain.h");

fn detail() -> Detail {
    Detail {
        code: 73,
        set: 73,
        expected: 73,
        found: 73,
        index: 73,
        expected_value: 73.0,
        found_value: 73.0,
        field: [73; 32],
        reason: [73; 128],
    }
}

fn field(d: &Detail) -> String {
    let b: Vec<u8> = d.field.iter().take_while(|x| **x != 0).map(|x| x.to_ne_bytes()[0]).collect();
    String::from_utf8(b).unwrap()
}

#[derive(Clone)]
struct Res {
    code: i32,
    value: Vec<f64>,
    std_dev: Vec<f64>,
    note: Vec<i32>,
    grad: Vec<f64>,
    field: String,
}

const SENTINEL: f64 = 1234.5;

/// Calls one export with sentinel-filled buffers and returns what it wrote.
fn call(name: &str, v: &[f64], u: &[f64], corr: Option<&[f64]>, want_grad: bool) -> Res {
    let (n, m) = shape(name);
    assert_eq!(v.len(), n);
    let mut ov = vec![SENTINEL; m];
    let mut os = vec![SENTINEL; m];
    let mut on = vec![7_i32; m];
    let mut og = vec![SENTINEL; m * n];
    let mut d = detail();
    let cp = corr.map_or(ptr::null(), <[f64]>::as_ptr);
    let gp = if want_grad { og.as_mut_ptr() } else { ptr::null_mut() };
    // SAFETY: every buffer is sized for the export's inputs and outputs; detail is its own struct.
    let code = unsafe {
        invoke(name, v.as_ptr(), u.as_ptr(), cp, ov.as_mut_ptr(), os.as_mut_ptr(), on.as_mut_ptr(), gp, &raw mut d)
    };
    Res { code, value: ov, std_dev: os, note: on, grad: og, field: field(&d) }
}

fn untouched(r: &Res) -> bool {
    r.value.iter().chain(&r.std_dev).chain(&r.grad).all(|x| *x == SENTINEL)
        && r.note.iter().all(|x| *x == 7)
}

fn cells(line: &str, from: usize) -> Vec<f64> {
    line.split('\t').skip(from).take(7).filter(|c| *c != "-").map(|c| c.parse().unwrap()).collect()
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-300) || a == b
}

/// The reference row name and output index of an export.
fn row_target(row: &str) -> Option<(&'static str, usize)> {
    let (base, out) = row.split_once('.').map_or((row, ""), |(b, o)| (b, o));
    let index = match out {
        "" | "ghi" | "zenith" | "tilt" => 0,
        "dni" | "azimuth" => 1,
        "dhi" => 2,
        _ => return None,
    };
    let index = if base == "tracker_surface" || base == "analytic_sun_position" {
        usize::from(out == "azimuth")
    } else {
        index
    };
    NAMES.iter().find(|n| **n == base).map(|n| (*n, index))
}

#[test]
fn replay_propagation_reference_rows() {
    // Given every C function and the reference rows, when the rows are replayed, then each export is
    // declared, and std_dev and the full gradient agree with the reference to 1e-9.
    for name in NAMES {
        assert!(HEADER.contains(&format!("rm_solar_{name}_propagate(")), "{name}");
    }
    let mut rows = 0;
    for line in DATA.lines().skip(1) {
        let row = line.split('\t').next().unwrap();
        let Some((name, out)) = row_target(row) else { continue };
        let (v, u, d) = (cells(line, 2), cells(line, 9), cells(line, 16));
        let sd: f64 = line.rsplit('\t').next().unwrap().parse().unwrap();
        let r = call(name, &v, &u, None, true);
        assert_eq!(r.code, 0, "{row}");
        let n = v.len();
        let floor = 1e-12 * d.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        for (i, want) in d.iter().enumerate() {
            let got = r.grad[out * n + i];
            assert!(close(got, *want, 1e-9) || (got - want).abs() <= floor, "{row} d{i}: {got} vs {want}");
        }
        assert!(close(r.std_dev[out], sd, 1e-9), "{row} std_dev");
        assert!(r.value[out].is_finite());
        rows += 1;
    }
    assert!(rows > 80, "{rows}");
}

#[test]
fn value_bits_equal_the_plain_result() {
    // Given plain and propagate calls, when they run on one point, then the nominal bits are equal.
    let (v, u) = ([800.0, 25.0, 2.0, 25.0, 6.84], [5.0, 1.0, 0.0, 0.0, 0.0]);
    let mut plain = 0.0_f64;
    let mut d = detail();
    // SAFETY: the out and detail pointers are valid, aligned and disjoint.
    let code = unsafe { c::rm_solar_faiman_temperature(v[0], v[1], v[2], v[3], v[4], &raw mut plain, &raw mut d) };
    assert_eq!(code, 0);
    let r = call("faiman_temperature", &v, &u, None, false);
    assert_eq!(r.value[0].to_bits(), plain.to_bits());
}

#[test]
fn propagate_linked_and_exact_inputs() {
    // Given independent, linked, partly exact and exact inputs, when propagation runs, then the
    // variance is the full double sum, NULL is the identity, and exact inputs keep their slopes.
    let (v, u) = ([800.0, 25.0, 2.0, 25.0, 6.84], [5.0, 1.0, 0.5, 0.0, 0.2]);
    let ident: Vec<f64> = (0..25).map(|k| f64::from(u8::from(k / 5 == k % 5))).collect();
    let a = call("faiman_temperature", &v, &u, None, true);
    let b = call("faiman_temperature", &v, &u, Some(&ident), true);
    assert_eq!((a.code, b.code), (0, 0));
    assert_eq!(a.std_dev[0].to_bits(), b.std_dev[0].to_bits());
    let mut r = ident.clone();
    r[1] = 0.6;
    r[5] = 0.6;
    r[2] = -0.3;
    r[10] = -0.3;
    let l = call("faiman_temperature", &v, &u, Some(&r), true);
    assert_eq!(l.code, 0);
    let g = &l.grad;
    let mut var = 0.0;
    for i in 0..5 {
        for j in 0..5 {
            var += g[i] * g[j] * u[i] * u[j] * r[i * 5 + j];
        }
    }
    assert!(close(l.std_dev[0] * l.std_dev[0], var, 1e-12), "{} {var}", l.std_dev[0]);
    assert!(l.grad[3] != 0.0, "the exact input keeps its derivative");
    let zero = call("faiman_temperature", &v, &[0.0; 5], None, false);
    assert_eq!((zero.code, zero.std_dev[0]), (0, 0.0));
    assert!(zero.grad.iter().all(|x| *x == SENTINEL), "NULL out_grad writes no gradient");
}

#[test]
fn warn_when_an_input_interval_leaves_its_range() {
    // Given a valid nominal whose 2 std_dev interval crosses a limit, when propagation runs, then
    // status is 0 and the near_limit note names that input.
    let r = call("ashrae_iam", &[1.0, 0.05], &[1.0, 0.0], None, true);
    assert_eq!(r.code, 0);
    assert_eq!(r.note[0], 1 + 256, "aoi is input 0");
    assert!(r.value[0].is_finite() && r.std_dev[0] > 0.0);
    let far = call("ashrae_iam", &[40.0, 0.05], &[1.0, 0.0], None, true);
    assert_eq!(far.note[0], 0);
}

#[test]
fn select_a_complete_corner_gradient() {
    // Given a seam within 2 std_dev whose step is small, when propagation runs, then status is 0
    // and the note is near_limit, with a std_dev not below the one at the same point far away.
    let r = call("orgill_hollands_diffuse_fraction", &[0.35], &[0.03], None, true);
    assert_eq!(r.code, 0);
    assert_eq!(r.note[0] & 255, 1);
    let g = r.grad[0].abs();
    assert!(r.std_dev[0] >= 0.99 * 0.03 * 0.249_f64.min(g), "{} {g}", r.std_dev[0]);
    let exact = call("orgill_hollands_diffuse_fraction", &[0.75], &[0.001], None, true);
    assert_eq!((exact.code, exact.note[0] & 255), (0, 1));
}

#[test]
fn handle_partial_and_complete_jumps() {
    // Given a seam step above the limit, when propagation runs, then a partial result keeps its
    // available outputs and a single or total result fails with the jump reason, writing nothing.
    let r = call("erbs", &[500.0, 87.0, 1361.0], &[1.0, 0.5, 0.0], None, true);
    assert_eq!(r.code, 0);
    assert_eq!(r.note[0] & 255 != 2, true);
    for k in [1, 2] {
        assert_eq!(r.note[k], 2);
        assert!(r.value[k].is_nan() && r.std_dev[k].is_nan());
    }
    assert!(r.value[0].is_finite());
    let one = call("erbs_diffuse_fraction", &[0.22], &[0.01], None, true);
    assert_eq!(c::rm_solar_error_kind(one.code), 2);
    assert!(untouched(&one));
}

#[test]
fn reject_invalid_propagation_inputs_atomically() {
    // Given bad deviations, bad nominals and null pointers, when propagation runs, then the error
    // fits the cause and no supplied output buffer changes.
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let r = call("faiman_temperature", &[800.0, 25.0, 2.0, 25.0, 6.84], &[bad, 0.0, 0.0, 0.0, 0.0], None, true);
        assert_eq!(c::rm_solar_error_kind(r.code), 1);
        assert_eq!(r.field, "std_dev");
        assert!(untouched(&r));
    }
    let nominal = call("faiman_temperature", &[-5.0, 25.0, 2.0, 25.0, 6.84], &[1.0; 5], None, true);
    let mut plain = SENTINEL;
    let mut d = detail();
    // SAFETY: the out and detail pointers are valid, aligned and disjoint.
    let code = unsafe { c::rm_solar_faiman_temperature(-5.0, 25.0, 2.0, 25.0, 6.84, &raw mut plain, &raw mut d) };
    assert_eq!(nominal.code, code);
    assert_eq!(nominal.field, field(&d));
    assert!(untouched(&nominal));
    let asym: Vec<f64> = (0..25).map(|k| if k == 1 { 0.5 } else { f64::from(u8::from(k / 5 == k % 5)) }).collect();
    let bad_corr = call("faiman_temperature", &[800.0, 25.0, 2.0, 25.0, 6.84], &[1.0; 5], Some(&asym), true);
    assert_eq!((c::rm_solar_error_kind(bad_corr.code), bad_corr.field.as_str()), (1, "corr"));
    assert!(untouched(&bad_corr));
    // Null required pointers.
    let (v, u) = ([0.5_f64], [0.01_f64]);
    let (mut ov, mut os, mut on) = ([SENTINEL], [SENTINEL], [7_i32]);
    let mut d = detail();
    // SAFETY: only null checks are exercised; the other pointers are valid.
    unsafe {
        let a = c::rm_solar_erbs_diffuse_fraction_propagate(ptr::null(), u.as_ptr(), ptr::null(), ov.as_mut_ptr(), os.as_mut_ptr(), on.as_mut_ptr(), ptr::null_mut(), &raw mut d);
        let b = c::rm_solar_erbs_diffuse_fraction_propagate(v.as_ptr(), u.as_ptr(), ptr::null(), ptr::null_mut(), os.as_mut_ptr(), on.as_mut_ptr(), ptr::null_mut(), ptr::null_mut());
        let e = c::rm_solar_erbs_diffuse_fraction_propagate(v.as_ptr(), u.as_ptr(), ptr::null(), ov.as_mut_ptr(), os.as_mut_ptr(), ptr::null_mut(), ptr::null_mut(), &raw mut d);
        assert_eq!([c::rm_solar_error_kind(a), c::rm_solar_error_kind(b), c::rm_solar_error_kind(e)], [3, 3, 3]);
    }
    assert_eq!((ov[0], os[0], on[0]), (SENTINEL, SENTINEL, 7));
}

#[test]
fn propagate_safely_on_four_threads() {
    // Given four threads replaying valid, warning and error cases, when they run together, then
    // each sees the serial values, notes and error fields.
    let cases: Vec<(&str, Vec<f64>, Vec<f64>)> = vec![
        ("faiman_temperature", vec![800.0, 25.0, 2.0, 25.0, 6.84], vec![5.0, 1.0, 0.5, 0.0, 0.2]),
        ("ashrae_iam", vec![1.0, 0.05], vec![1.0, 0.0]),
        ("erbs", vec![500.0, 87.0, 1361.0], vec![1.0, 0.5, 0.0]),
        ("faiman_temperature", vec![-5.0, 25.0, 2.0, 25.0, 6.84], vec![1.0; 5]),
    ];
    let key = |r: &Res| (r.code, r.value.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), r.note.clone(), r.field.clone());
    let serial: Vec<_> = cases.iter().map(|(n, v, u)| key(&call(n, v, u, None, true))).collect();
    std::thread::scope(|s| {
        for t in 0..4 {
            let (cases, serial) = (&cases, &serial);
            s.spawn(move || {
                for _ in 0..200 {
                    let (n, v, u) = &cases[t];
                    assert_eq!(key(&call(n, v, u, None, true)), serial[t]);
                }
            });
        }
    });
}

#[test]
fn verify_propagation_integration() {
    // Given the generated header, when its propagate declarations are counted, then one exists for
    // each export of the table and each has the documented argument order.
    let n = HEADER.lines().filter(|l| l.contains("_propagate(const double *value, const double *std_dev, const double *corr, ")).count();
    assert_eq!(n, NAMES.len());
    assert!(HEADER.contains("int32_t backtrack, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_solar_error_detail *detail);"));
}
