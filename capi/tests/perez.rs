//! The Perez exports of the C library replay `tests/data/perez_sky_diffuse.tsv` (read in place) and
//! `perez_sky_diffuse_f32.tsv` with the tolerance of `tests/perez_sky_diffuse.rs`.
//! The functions take no callback, so no callback error can cross the C call.
#[cfg(test)]
mod tests {
    use ricemath_solar_capi::{
        self as c, RmSolarErrorDetail as Detail, RmSolarPerezParts as Parts,
    };

    const DATA_F64: &str = include_str!("../../tests/data/perez_sky_diffuse.tsv");
    const DATA_F32: &str = include_str!("../../tests/data/perez_sky_diffuse_f32.tsv");

    fn detail() -> Detail {
        Detail {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }

    fn rows(data: &str) -> impl Iterator<Item = [&str; 15]> {
        data.lines()
            .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
            .map(|line| {
                line.split('\t')
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("15 reference columns")
            })
    }

    fn call64(a: &[f64; 8], part: &str) -> (i32, f64) {
        let mut d = detail();
        let mut y = [0.0_f64; 1];
        let mut p = Parts::<f64>::default();
        let code = if part == "-" {
            // SAFETY: all pointers refer to live, aligned locals that do not overlap.
            unsafe {
                c::rm_solar_perez_sky_diffuse(
                    a[0],
                    a[1],
                    a[2],
                    a[3],
                    a[4],
                    a[5],
                    a[6],
                    a[7],
                    y.as_mut_ptr(),
                    &raw mut d,
                )
            }
        } else {
            // SAFETY: all pointers refer to live, aligned locals that do not overlap.
            unsafe {
                c::rm_solar_perez_components(
                    a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], &raw mut p, &raw mut d,
                )
            }
        };
        let v = match part {
            "0" => p.isotropic,
            "1" => p.circumsolar,
            "2" => p.horizon,
            _ => y[0],
        };
        (code, v)
    }

    fn call32(a: &[f32; 8], part: &str) -> (i32, f64) {
        let mut d = detail();
        let mut y = [0.0_f32; 1];
        let mut p = Parts::<f32>::default();
        let code = if part == "-" {
            // SAFETY: all pointers refer to live, aligned locals that do not overlap.
            unsafe {
                c::rm_solar_perez_sky_diffuse_f32(
                    a[0],
                    a[1],
                    a[2],
                    a[3],
                    a[4],
                    a[5],
                    a[6],
                    a[7],
                    y.as_mut_ptr(),
                    &raw mut d,
                )
            }
        } else {
            // SAFETY: all pointers refer to live, aligned locals that do not overlap.
            unsafe {
                c::rm_solar_perez_components_f32(
                    a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], &raw mut p, &raw mut d,
                )
            }
        };
        let v = match part {
            "0" => p.isotropic,
            "1" => p.circumsolar,
            "2" => p.horizon,
            _ => y[0],
        };
        (code, f64::from(v))
    }

    fn replay(data: &str, eps: f64, single: bool) -> (usize, usize) {
        let (mut ok_rows, mut err_rows) = (0, 0);
        for r in rows(data) {
            let a: [f64; 8] = r
                .get(1..=8)
                .expect("eight inputs")
                .iter()
                .map(|s| s.parse().expect("numeric input"))
                .collect::<Vec<_>>()
                .try_into()
                .expect("eight inputs");
            let (code, y) = if single {
                let b = a.map(<f32 as ricemath_solar::Float>::from_f64);
                call32(&b, r[9])
            } else {
                call64(&a, r[9])
            };
            if r[10] == "-" {
                let [o, scale, k]: [f64; 3] =
                    [r[11], r[12], r[13]].map(|value| value.parse().expect("numeric reference"));
                assert_eq!(code, 0, "{r:?}");
                assert!((y - o).abs() <= k * eps * scale, "{r:?}: y {y}");
                ok_rows += 1;
            } else {
                assert_ne!(code, 0, "{r:?}");
                assert_eq!(code & 255, if r[10] == "NoValue" { 2 } else { 1 }, "{r:?}");
                err_rows += 1;
            }
        }
        (ok_rows, err_rows)
    }

    #[test]
    fn replay_reference_rows_f64() {
        let (ok, err) = replay(DATA_F64, f64::EPSILON, false);
        assert!(ok > 100 && err > 0);
    }

    #[test]
    fn replay_reference_rows_f32() {
        let (ok, err) = replay(DATA_F32, f64::from(f32::EPSILON) / 2.0, true);
        assert!(ok > 100 && err > 0);
    }

    #[test]
    fn invalid_tilt_reports_position_zero() {
        let mut d = detail();
        let mut y = 7.0_f64;
        // SAFETY: pointers refer to live, aligned locals that do not overlap.
        let code = unsafe {
            c::rm_solar_perez_sky_diffuse(
                -1.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.5, &raw mut y, &raw mut d,
            )
        };
        assert_eq!(code, 1 + 256);
        assert!((y - 7.0).abs() < f64::EPSILON, "output untouched on error");
    }

    fn compare_parts(
        u: ricemath_solar_capi::measured::PerezOut<f64>,
        p: Parts<f64>,
        ov: [f64; 3],
        os: [f64; 3],
        r: &[&str; 15],
    ) {
            let parts = [u.isotropic, u.circumsolar, u.horizon];
            let plain_parts = [p.isotropic, p.circumsolar, p.horizon];
            for (i, o) in parts.iter().enumerate() {
                if o.note == 2 {
                    // Unavailable at a seam: no value (NaN) and note 2.
                    assert!(o.value.is_nan() && o.std_dev.is_nan(), "{r:?} part {i}");
                    continue;
                }
                assert_eq!(
                    o.value.to_bits(),
                    plain_parts[i].to_bits(),
                    "{r:?} part {i}"
                );
                if ov[i].is_nan() {
                    // The strict propagate form has no value at a seam; the _u form still has one.
                    continue;
                }
                assert_eq!(ov[i].to_bits(), plain_parts[i].to_bits(), "{r:?} part {i}");
                let tol = 1e-9 * os[i].abs().max(1.0);
                assert!((o.std_dev - os[i]).abs() <= tol, "{r:?} part {i} std_dev");
            }
    }

    #[test]
    fn replay_perez_components_u_and_propagate_rows() {
        // Given the perez_components rows without an error, when each runs through _u and
        // _propagate, then the value bits equal the plain call and the two std_dev values agree.
        use ricemath_solar_capi::measured::{Meas, PerezOut};
        let mut count = 0;
        for r in
            rows(DATA_F64).filter(|r| r[0] == "perez_components" && r[9] == "0" && r[10] == "-")
        {
            let a: [f64; 8] = r
                .get(1..=8)
                .expect("eight inputs")
                .iter()
                .map(|s| s.parse().expect("numeric input"))
                .collect::<Vec<_>>()
                .try_into()
                .expect("eight inputs");
            let s: Vec<f64> = a.iter().map(|v| v.abs() * 1e-6 + 1e-6).collect();
            let m: Vec<Meas<f64>> = a
                .iter()
                .zip(&s)
                .map(|(value, std_dev)| Meas {
                    value: *value,
                    std_dev: *std_dev,
                })
                .collect();
            let mut d = detail();
            let mut p = Parts::<f64>::default();
            let mut u = core::mem::MaybeUninit::<PerezOut<f64>>::uninit();
            let (mut ov, mut os, mut on) = ([0.0_f64; 3], [0.0_f64; 3], [0_i32; 3]);
            // SAFETY: all pointers refer to live, aligned locals that do not overlap.
            let plain = unsafe {
                c::rm_solar_perez_components(
                    a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], &raw mut p, &raw mut d,
                )
            };
            // SAFETY: all pointers refer to live, aligned locals that do not overlap.
            let code = unsafe {
                c::measured::exports::rm_solar_perez_components_u(
                    m[0],
                    m[1],
                    m[2],
                    m[3],
                    m[4],
                    m[5],
                    m[6],
                    m[7],
                    u.as_mut_ptr(),
                    &raw mut d,
                )
            };
            // SAFETY: all pointers refer to live, aligned locals that do not overlap.
            let pcode = unsafe {
                c::propagate::exports::rm_solar_perez_components_propagate(
                    a.as_ptr(),
                    s.as_ptr(),
                    core::ptr::null(),
                    ov.as_mut_ptr(),
                    os.as_mut_ptr(),
                    on.as_mut_ptr(),
                    core::ptr::null_mut(),
                    &raw mut d,
                )
            };
            assert_eq!(plain, 0, "{r:?}");
            assert_eq!(code, pcode, "{r:?}: _u and _propagate agree on the status");
            if code != 0 {
                // Every output is unavailable at a seam: status no_value (2) and nothing written.
                assert_eq!(code & 255, 2, "{r:?}");
                continue;
            }
            // SAFETY: the call succeeded, so every field of `u` was written.
            let u = unsafe { u.assume_init() };
            compare_parts(u, p, ov, os, &r);
            count += 1;
        }
        assert!(count > 10, "{count}");
    }
}
