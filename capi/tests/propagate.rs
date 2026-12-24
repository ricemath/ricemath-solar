//! The `_propagate` exports of the optional C header: reference replay, linked and exact inputs,
//! limits, seams, atomic errors and threads. Each test states its Given, When and Then.
#![expect(
    clippy::float_cmp,
    clippy::too_many_arguments,
    reason = "test code: bit comparisons and a flat C call table"
)]
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_solar_capi::{self as c, RmSolarErrorDetail as Detail};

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
        let b: Vec<u8> = d
            .field
            .iter()
            .take_while(|x| **x != 0)
            .map(|x| x.to_ne_bytes()[0])
            .collect();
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
        let gp = if want_grad {
            og.as_mut_ptr()
        } else {
            ptr::null_mut()
        };
        // SAFETY: every buffer is sized for the export's inputs and outputs; detail is its own struct.
        let code = unsafe {
            invoke(
                name,
                v.as_ptr(),
                u.as_ptr(),
                cp,
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                gp,
                &raw mut d,
            )
        };
        Res {
            code,
            value: ov,
            std_dev: os,
            note: on,
            grad: og,
            field: field(&d),
        }
    }

    fn untouched(r: &Res) -> bool {
        r.value
            .iter()
            .chain(&r.std_dev)
            .chain(&r.grad)
            .all(|x| x.to_bits() == SENTINEL.to_bits())
            && r.note.iter().all(|x| *x == 7)
    }

    fn cells(line: &str, from: usize) -> Vec<f64> {
        line.split('\t')
            .skip(from)
            .take(7)
            .filter(|c| *c != "-")
            .map(|c| c.parse().unwrap())
            .collect()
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
        SHAPES.iter().find(|s| s.0 == base).map(|s| (s.0, index))
    }

    #[test]
    fn replay_propagation_reference_rows() {
        // Given every C function and the reference rows, when the rows are replayed, then each export is
        // declared, and std_dev and the full gradient agree with the reference to 1e-9.
        for name in SHAPES.iter().map(|s| s.0) {
            assert!(
                HEADER.contains(&format!("rm_solar_{name}_propagate(")),
                "{name}"
            );
        }
        let mut rows = 0;
        for line in DATA.lines().skip(1) {
            let row = line.split('\t').next().unwrap();
            let Some((name, out)) = row_target(row) else {
                continue;
            };
            let (v, u, d) = (cells(line, 2), cells(line, 9), cells(line, 16));
            let sd: f64 = line.rsplit('\t').next().unwrap().parse().unwrap();
            let r = call(name, &v, &u, None, true);
            assert_eq!(r.code, 0, "{row}");
            let n = v.len();
            let floor = 1e-12 * d.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
            for (i, want) in d.iter().enumerate() {
                let got = r.grad[out * n + i];
                assert!(
                    close(got, *want, 1e-9) || (got - want).abs() <= floor,
                    "{row} d{i}: {got} vs {want}"
                );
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
        let code = unsafe {
            c::rm_solar_faiman_temperature(v[0], v[1], v[2], v[3], v[4], &raw mut plain, &raw mut d)
        };
        assert_eq!(code, 0);
        let r = call("faiman_temperature", &v, &u, None, false);
        assert_eq!(r.value[0].to_bits(), plain.to_bits());
    }

    #[test]
    fn propagate_linked_and_exact_inputs() {
        // Given independent, linked, partly exact and exact inputs, when propagation runs, then the
        // variance is the full double sum, NULL is the identity, and exact inputs keep their slopes.
        let (v, u) = ([800.0, 25.0, 2.0, 25.0, 6.84], [5.0, 1.0, 0.5, 0.0, 0.2]);
        let ident: Vec<f64> = (0..25)
            .map(|k| f64::from(u8::from(k / 5 == k % 5)))
            .collect();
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
        assert!(
            close(l.std_dev[0] * l.std_dev[0], var, 1e-12),
            "{} {var}",
            l.std_dev[0]
        );
        assert!(l.grad[3] != 0.0, "the exact input keeps its derivative");
        let zero = call("faiman_temperature", &v, &[0.0; 5], None, false);
        assert_eq!((zero.code, zero.std_dev[0]), (0, 0.0));
        assert!(
            zero.grad.iter().all(|x| x.to_bits() == SENTINEL.to_bits()),
            "NULL out_grad writes no gradient"
        );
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
        let r = call(
            "orgill_hollands_diffuse_fraction",
            &[0.35],
            &[0.03],
            None,
            true,
        );
        assert_eq!(r.code, 0);
        assert_eq!(r.note[0] & 255, 1);
        let g = r.grad[0].abs();
        assert!(
            r.std_dev[0] >= 0.99 * 0.03 * 0.249_f64.min(g),
            "{} {g}",
            r.std_dev[0]
        );
        let exact = call(
            "orgill_hollands_diffuse_fraction",
            &[0.75],
            &[0.001],
            None,
            true,
        );
        assert_eq!((exact.code, exact.note[0] & 255), (0, 1));
    }

    #[test]
    fn handle_partial_and_complete_jumps() {
        // Given a seam step above the limit, when propagation runs, then a partial result keeps its
        // available outputs and a single or total result fails with the jump reason, writing nothing.
        let r = call("erbs", &[500.0, 87.0, 1361.0], &[1.0, 0.5, 0.0], None, true);
        assert_eq!(r.code, 0);
        assert_ne!(r.note[0] & 255, 2);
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
            let r = call(
                "faiman_temperature",
                &[800.0, 25.0, 2.0, 25.0, 6.84],
                &[bad, 0.0, 0.0, 0.0, 0.0],
                None,
                true,
            );
            assert_eq!(c::rm_solar_error_kind(r.code), 1);
            assert_eq!(r.field, "std_dev");
            assert!(untouched(&r));
        }
        let nominal = call(
            "faiman_temperature",
            &[-5.0, 25.0, 2.0, 25.0, 6.84],
            &[1.0; 5],
            None,
            true,
        );
        let mut plain = SENTINEL;
        let mut d = detail();
        // SAFETY: the out and detail pointers are valid, aligned and disjoint.
        let code = unsafe {
            c::rm_solar_faiman_temperature(-5.0, 25.0, 2.0, 25.0, 6.84, &raw mut plain, &raw mut d)
        };
        assert_eq!(nominal.code, code);
        assert_eq!(nominal.field, field(&d));
        assert!(untouched(&nominal));
        let asym: Vec<f64> = (0..25)
            .map(|k| {
                if k == 1 {
                    0.5
                } else {
                    f64::from(u8::from(k / 5 == k % 5))
                }
            })
            .collect();
        let bad_corr = call(
            "faiman_temperature",
            &[800.0, 25.0, 2.0, 25.0, 6.84],
            &[1.0; 5],
            Some(&asym),
            true,
        );
        assert_eq!(
            (
                c::rm_solar_error_kind(bad_corr.code),
                bad_corr.field.as_str()
            ),
            (1, "corr")
        );
        assert!(untouched(&bad_corr));
    }

    #[test]
    fn reject_null_required_pointers_atomically() {
        // Given a null required pointer, when propagation runs, then it fails with kind 3 and the
        // supplied output buffers stay unchanged.
        let (v, u) = ([0.5_f64], [0.01_f64]);
        let (mut ov, mut os, mut on) = ([SENTINEL], [SENTINEL], [7_i32]);
        let mut d = detail();
        let name = "erbs_diffuse_fraction";
        let (pv, pu) = (v.as_ptr(), u.as_ptr());
        let (qv, qs, qn) = (ov.as_mut_ptr(), os.as_mut_ptr(), on.as_mut_ptr());
        let dp = &raw mut d;
        let nulls = [
            // SAFETY: only a null check is exercised; the other pointers are valid.
            unsafe {
                invoke(
                    name,
                    ptr::null(),
                    pu,
                    ptr::null(),
                    qv,
                    qs,
                    qn,
                    ptr::null_mut(),
                    dp,
                )
            },
            // SAFETY: as above.
            unsafe {
                invoke(
                    name,
                    pv,
                    ptr::null(),
                    ptr::null(),
                    qv,
                    qs,
                    qn,
                    ptr::null_mut(),
                    dp,
                )
            },
            // SAFETY: as above.
            unsafe {
                invoke(
                    name,
                    pv,
                    pu,
                    ptr::null(),
                    ptr::null_mut(),
                    qs,
                    qn,
                    ptr::null_mut(),
                    dp,
                )
            },
            // SAFETY: as above.
            unsafe {
                invoke(
                    name,
                    pv,
                    pu,
                    ptr::null(),
                    qv,
                    ptr::null_mut(),
                    qn,
                    ptr::null_mut(),
                    dp,
                )
            },
            // SAFETY: as above.
            unsafe {
                invoke(
                    name,
                    pv,
                    pu,
                    ptr::null(),
                    qv,
                    qs,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    dp,
                )
            },
        ];
        assert!(nulls.iter().all(|k| c::rm_solar_error_kind(*k) == 3));
        assert_eq!((ov[0], os[0], on[0]), (SENTINEL, SENTINEL, 7));
    }

    #[test]
    fn propagate_safely_on_four_threads() {
        // Given four threads replaying valid, warning and error cases, when they run together, then
        // each sees the serial values, notes and error fields.
        let cases: Vec<(&str, Vec<f64>, Vec<f64>)> = vec![
            (
                "faiman_temperature",
                vec![800.0, 25.0, 2.0, 25.0, 6.84],
                vec![5.0, 1.0, 0.5, 0.0, 0.2],
            ),
            ("ashrae_iam", vec![1.0, 0.05], vec![1.0, 0.0]),
            ("erbs", vec![500.0, 87.0, 1361.0], vec![1.0, 0.5, 0.0]),
            (
                "faiman_temperature",
                vec![-5.0, 25.0, 2.0, 25.0, 6.84],
                vec![1.0; 5],
            ),
        ];
        let key = |r: &Res| {
            (
                r.code,
                r.value.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                r.note.clone(),
                r.field.clone(),
            )
        };
        let serial: Vec<_> = cases
            .iter()
            .map(|(n, v, u)| key(&call(n, v, u, None, true)))
            .collect();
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
        let n = HEADER
            .lines()
            .filter(|l| {
                l.contains(
                    "_propagate(const double *value, const double *std_dev, const double *corr, ",
                )
            })
            .count();
        assert_eq!(n, SHAPES.len());
        assert!(HEADER.contains("int32_t backtrack, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_solar_error_detail *detail);"));
    }

    /// Export name, input count and output count.
    const SHAPES: &[(&str, usize, usize)] = &[
        ("cos_angle_of_incidence", 4, 1),
        ("relative_air_mass", 1, 1),
        ("absolute_air_mass", 2, 1),
        ("extraterrestrial_irradiance", 2, 1),
        ("haurwitz_ghi", 1, 1),
        ("ineichen_perez", 5, 3),
        ("clearness_index", 3, 1),
        ("erbs_diffuse_fraction", 1, 1),
        ("erbs", 3, 3),
        ("isotropic_sky_diffuse", 2, 1),
        ("ground_diffuse", 3, 1),
        ("beam_component", 5, 1),
        ("hay_davies_sky_diffuse", 7, 1),
        ("ashrae_iam", 2, 1),
        ("martin_ruiz_iam", 2, 1),
        ("physical_iam", 4, 1),
        ("sandia_module_temperature", 5, 1),
        ("sandia_cell_temperature", 6, 1),
        ("faiman_temperature", 5, 1),
        ("pvsyst_temperature", 7, 1),
        ("delta_t", 1, 1),
        ("ross_temperature", 3, 1),
        ("noct_simple_temperature", 5, 1),
        ("generic_linear_temperature", 7, 1),
        ("boland_diffuse_fraction", 3, 1),
        ("boland", 5, 3),
        ("orgill_hollands_diffuse_fraction", 1, 1),
        ("orgill_hollands", 3, 3),
        ("closure_dni", 3, 1),
        ("closure_ghi", 3, 1),
        ("closure_dhi", 3, 1),
        ("clearsky_index", 3, 1),
        ("tracker_ideal_rotation", 4, 1),
        ("profile_angle", 3, 1),
        ("masking_angle", 3, 1),
        ("row_shaded_fraction", 3, 1),
        ("masked_sky_view_factor", 2, 1),
        ("schlick_iam", 1, 1),
        ("hour_angle", 3, 1),
        ("sunset_hour_angle", 2, 1),
        ("daily_extraterrestrial_horizontal", 3, 1),
        ("reindl_sky_diffuse", 8, 1),
        ("klucher_sky_diffuse", 6, 1),
        ("king_sky_diffuse", 4, 1),
        ("unix_to_julian_day", 1, 1),
        ("spa_geocentric", 2, 11),
        ("solar_position", 8, 7),
        ("sun_rise_transit_set", 8, 3),
        ("analytic_sun_position", 3, 2),
        ("tracker_rotation", 6, 1),
        ("tracker_surface", 3, 2),
    ];

    fn shape(name: &str) -> (usize, usize) {
        SHAPES
            .iter()
            .find(|s| s.0 == name)
            .map(|s| (s.1, s.2))
            .expect("a known export")
    }

    /// # Safety
    /// The pointers must satisfy the export named by `name`.
    #[rustfmt::skip]
    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "one flat dispatch table; every arm has the same contract"
    )]
    unsafe fn invoke(name: &str, v: *const f64, u: *const f64, corr: *const f64, ov: *mut f64, os: *mut f64, on: *mut i32, og: *mut f64, d: *mut Detail) -> i32 {
        // SAFETY: the caller upholds the contract of the named export.
        unsafe {
            match name {
                "cos_angle_of_incidence" => c::rm_solar_cos_angle_of_incidence_propagate(v, u, corr, ov, os, on, og, d),
                "relative_air_mass" => c::rm_solar_relative_air_mass_propagate(v, u, corr, ov, os, on, og, d),
                "absolute_air_mass" => c::rm_solar_absolute_air_mass_propagate(v, u, corr, ov, os, on, og, d),
                "extraterrestrial_irradiance" => c::rm_solar_extraterrestrial_irradiance_propagate(v, u, corr, ov, os, on, og, d),
                "haurwitz_ghi" => c::rm_solar_haurwitz_ghi_propagate(v, u, corr, ov, os, on, og, d),
                "ineichen_perez" => c::rm_solar_ineichen_perez_propagate(v, u, corr, ov, os, on, og, d),
                "clearness_index" => c::rm_solar_clearness_index_propagate(v, u, corr, ov, os, on, og, d),
                "erbs_diffuse_fraction" => c::rm_solar_erbs_diffuse_fraction_propagate(v, u, corr, ov, os, on, og, d),
                "erbs" => c::rm_solar_erbs_propagate(v, u, corr, ov, os, on, og, d),
                "isotropic_sky_diffuse" => c::rm_solar_isotropic_sky_diffuse_propagate(v, u, corr, ov, os, on, og, d),
                "ground_diffuse" => c::rm_solar_ground_diffuse_propagate(v, u, corr, ov, os, on, og, d),
                "beam_component" => c::rm_solar_beam_component_propagate(v, u, corr, ov, os, on, og, d),
                "hay_davies_sky_diffuse" => c::rm_solar_hay_davies_sky_diffuse_propagate(v, u, corr, ov, os, on, og, d),
                "ashrae_iam" => c::rm_solar_ashrae_iam_propagate(v, u, corr, ov, os, on, og, d),
                "martin_ruiz_iam" => c::rm_solar_martin_ruiz_iam_propagate(v, u, corr, ov, os, on, og, d),
                "physical_iam" => c::rm_solar_physical_iam_propagate(v, u, corr, ov, os, on, og, d),
                "sandia_module_temperature" => c::rm_solar_sandia_module_temperature_propagate(v, u, corr, ov, os, on, og, d),
                "sandia_cell_temperature" => c::rm_solar_sandia_cell_temperature_propagate(v, u, corr, ov, os, on, og, d),
                "faiman_temperature" => c::rm_solar_faiman_temperature_propagate(v, u, corr, ov, os, on, og, d),
                "pvsyst_temperature" => c::rm_solar_pvsyst_temperature_propagate(v, u, corr, ov, os, on, og, d),
                "delta_t" => c::rm_solar_delta_t_propagate(v, u, corr, ov, os, on, og, d),
                "ross_temperature" => c::rm_solar_ross_temperature_propagate(v, u, corr, ov, os, on, og, d),
                "noct_simple_temperature" => c::rm_solar_noct_simple_temperature_propagate(v, u, corr, ov, os, on, og, d),
                "generic_linear_temperature" => c::rm_solar_generic_linear_temperature_propagate(v, u, corr, ov, os, on, og, d),
                "boland_diffuse_fraction" => c::rm_solar_boland_diffuse_fraction_propagate(v, u, corr, ov, os, on, og, d),
                "boland" => c::rm_solar_boland_propagate(v, u, corr, ov, os, on, og, d),
                "orgill_hollands_diffuse_fraction" => c::rm_solar_orgill_hollands_diffuse_fraction_propagate(v, u, corr, ov, os, on, og, d),
                "orgill_hollands" => c::rm_solar_orgill_hollands_propagate(v, u, corr, ov, os, on, og, d),
                "closure_dni" => c::rm_solar_closure_dni_propagate(v, u, corr, ov, os, on, og, d),
                "closure_ghi" => c::rm_solar_closure_ghi_propagate(v, u, corr, ov, os, on, og, d),
                "closure_dhi" => c::rm_solar_closure_dhi_propagate(v, u, corr, ov, os, on, og, d),
                "clearsky_index" => c::rm_solar_clearsky_index_propagate(v, u, corr, ov, os, on, og, d),
                "tracker_ideal_rotation" => c::rm_solar_tracker_ideal_rotation_propagate(v, u, corr, ov, os, on, og, d),
                "profile_angle" => c::rm_solar_profile_angle_propagate(v, u, corr, ov, os, on, og, d),
                "masking_angle" => c::rm_solar_masking_angle_propagate(v, u, corr, ov, os, on, og, d),
                "row_shaded_fraction" => c::rm_solar_row_shaded_fraction_propagate(v, u, corr, ov, os, on, og, d),
                "masked_sky_view_factor" => c::rm_solar_masked_sky_view_factor_propagate(v, u, corr, ov, os, on, og, d),
                "schlick_iam" => c::rm_solar_schlick_iam_propagate(v, u, corr, ov, os, on, og, d),
                "hour_angle" => c::rm_solar_hour_angle_propagate(v, u, corr, ov, os, on, og, d),
                "sunset_hour_angle" => c::rm_solar_sunset_hour_angle_propagate(v, u, corr, ov, os, on, og, d),
                "daily_extraterrestrial_horizontal" => c::rm_solar_daily_extraterrestrial_horizontal_propagate(v, u, corr, ov, os, on, og, d),
                "reindl_sky_diffuse" => c::rm_solar_reindl_sky_diffuse_propagate(v, u, corr, ov, os, on, og, d),
                "klucher_sky_diffuse" => c::rm_solar_klucher_sky_diffuse_propagate(v, u, corr, ov, os, on, og, d),
                "king_sky_diffuse" => c::rm_solar_king_sky_diffuse_propagate(v, u, corr, ov, os, on, og, d),
                "unix_to_julian_day" => c::rm_solar_unix_to_julian_day_propagate(v, u, corr, ov, os, on, og, d),
                "spa_geocentric" => c::rm_solar_spa_geocentric_propagate(v, u, corr, ov, os, on, og, d),
                "solar_position" => c::rm_solar_solar_position_propagate(v, u, corr, ov, os, on, og, d),
                "sun_rise_transit_set" => c::rm_solar_sun_rise_transit_set_propagate(v, u, corr, ov, os, on, og, d),
                "analytic_sun_position" => c::rm_solar_analytic_sun_position_propagate(v, u, corr, ov, os, on, og, d),
                "tracker_rotation" => c::rm_solar_tracker_rotation_propagate(v, u, corr, 1, ov, os, on, og, d),
                "tracker_surface" => c::rm_solar_tracker_surface_propagate(v, u, corr, ov, os, on, og, d),
                _ => panic!("unknown export {name}"),
            }
        }
    }
}
