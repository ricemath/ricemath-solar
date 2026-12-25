//! The bulk exports of the C library: bits of the Rust call, bad rows, the id from the name,
//! an input of length 1, zero rows and call errors. The values come from the Rust table.
#[cfg(test)]
mod tests {
    use ricemath_solar::Float;
    use ricemath_solar::bulk::{FUNCTIONS, call_batch, call_batch_f32, function_by_name};
    use ricemath_solar_capi as c;

    const GRID: [f64; 10] = [0.0, 0.3, 1.0, 20.0, 45.0, 60.0, 90.0, 500.0, 1000.0, -5.0];

    fn column(k: usize, rows: usize) -> Vec<f64> {
        (0..rows)
            .map(|r| GRID[(r * 3 + k * 7 + r / 10) % GRID.len()])
            .collect()
    }

    fn id_of(name: &str) -> (i32, u32) {
        let text = std::ffi::CString::new(name).unwrap();
        let mut id = 0;
        // SAFETY: the name is NUL-terminated and `id` is writable; the detail pointer is null.
        let code = unsafe {
            c::rm_solar_bulk_function_id(text.as_ptr(), &raw mut id, core::ptr::null_mut())
        };
        (code, id)
    }

    /// Given each table name and one unknown name, the C function gives the Rust id or kind 1.
    #[test]
    fn c_finds_the_id_from_the_name() {
        for f in FUNCTIONS {
            assert_eq!(id_of(f.name), (0, f.id), "{}", f.name);
        }
        assert_eq!(id_of("no_such_function"), (1, 0));
        let mut id = 5_u32;
        // SAFETY: a null name is allowed and gives kind 3; `id` is writable.
        let code = unsafe {
            c::rm_solar_bulk_function_id(core::ptr::null(), &raw mut id, core::ptr::null_mut())
        };
        assert_eq!((code, id), (3, 5));
    }

    /// Given every table function and rows with a bad row, f64 and f32 give the bits of Rust.
    #[test]
    fn every_function_has_the_bits_of_the_rust_call() {
        for rows in [0_usize, 1, 37] {
            for f in FUNCTIONS {
                let cols: Vec<Vec<f64>> = (0..f.inputs.len()).map(|k| column(k, rows)).collect();
                let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
                let (mut want, mut want_status) = (vec![0.0; rows], vec![-1; rows]);
                call_batch(f.id, &refs, &mut [&mut want], &mut want_status).unwrap();
                let (mut got, mut got_status) = (vec![0.0; rows], vec![-1; rows]);
                let ptrs: Vec<*const f64> = cols.iter().map(Vec::as_ptr).collect();
                let outs = [got.as_mut_ptr()];
                // SAFETY: each pointer is valid for `rows` values; the arrays do not overlap.
                let code = unsafe {
                    c::rm_solar_bulk_call(
                        f.id,
                        rows as u64,
                        ptrs.as_ptr(),
                        core::ptr::null(),
                        outs.as_ptr(),
                        got_status.as_mut_ptr(),
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(code, 0, "{}", f.name);
                let a: Vec<u64> = got.iter().map(|v| v.to_bits()).collect();
                let b: Vec<u64> = want.iter().map(|v| v.to_bits()).collect();
                assert_eq!((a, got_status), (b, want_status), "{}", f.name);

                let cols32: Vec<Vec<f32>> = cols
                    .iter()
                    .map(|c| c.iter().map(|&v| <f32 as Float>::from_f64(v)).collect())
                    .collect();
                let refs32: Vec<&[f32]> = cols32.iter().map(Vec::as_slice).collect();
                let (mut want32, mut want_status32) = (vec![0.0_f32; rows], vec![-1; rows]);
                call_batch_f32(f.id, &refs32, &mut [&mut want32], &mut want_status32).unwrap();
                let (mut got32, mut got_status32) = (vec![0.0_f32; rows], vec![-1; rows]);
                let ptrs32: Vec<*const f32> = cols32.iter().map(Vec::as_ptr).collect();
                let outs32 = [got32.as_mut_ptr()];
                // SAFETY: each pointer is valid for `rows` values; the arrays do not overlap.
                let code = unsafe {
                    c::rm_solar_bulk_call_f32(
                        f.id,
                        rows as u64,
                        ptrs32.as_ptr(),
                        core::ptr::null(),
                        outs32.as_ptr(),
                        got_status32.as_mut_ptr(),
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(code, 0, "{}", f.name);
                let a: Vec<u32> = got32.iter().map(|v| v.to_bits()).collect();
                let b: Vec<u32> = want32.iter().map(|v| v.to_bits()).collect();
                assert_eq!((a, got_status32), (b, want_status32), "{}", f.name);
            }
        }
    }

    /// Given one bad row and inputs of length 1, that row is NaN with the Rust code and the call
    /// errors write nothing.
    #[test]
    fn a_bad_row_and_a_constant_input() {
        let id = function_by_name("ross_temperature").unwrap().id;
        let ghi = [800.0, -1.0, 400.0];
        let (ambient, noct) = ([20.0], [45.0]);
        let ptrs = [ghi.as_ptr(), ambient.as_ptr(), noct.as_ptr()];
        let lengths = [3_u64, 1, 1];
        let mut out = [7.0; 3];
        let outs = [out.as_mut_ptr()];
        let mut status = [9; 3];
        let call = |lengths: *const u64, rows: u64, status: *mut i32| {
            // SAFETY: the arrays have the lengths that `lengths` and `rows` give.
            unsafe {
                c::rm_solar_bulk_call(
                    id,
                    rows,
                    ptrs.as_ptr(),
                    lengths,
                    outs.as_ptr(),
                    status,
                    core::ptr::null_mut(),
                )
            }
        };
        assert_eq!(call(lengths.as_ptr(), 3, status.as_mut_ptr()), 0);
        assert_eq!(status, [0, 1, 0]);
        assert!(out[1].is_nan());
        assert_eq!(out[0], 45.0);
        // A length that is not the number of rows or 1, and an unknown function: nothing is written.
        let bad = [2_u64, 1, 1];
        let mut again = [9; 3];
        assert_eq!(call(bad.as_ptr(), 3, again.as_mut_ptr()), 1);
        assert_eq!(again, [9; 3]);
        // SAFETY: the unknown function is found before an array is read.
        let code = unsafe {
            c::rm_solar_bulk_call(
                9999,
                3,
                ptrs.as_ptr(),
                lengths.as_ptr(),
                outs.as_ptr(),
                again.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!((code, again), (1, [9; 3]));
        // Zero rows read and write nothing, even with null arrays.
        // SAFETY: with zero rows no pointer is read.
        let code = unsafe {
            c::rm_solar_bulk_call(
                id,
                0,
                core::ptr::null(),
                core::ptr::null(),
                core::ptr::null(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        // A null array with rows is kind 3.
        // SAFETY: the null pointer is found before it is read.
        let code = unsafe {
            c::rm_solar_bulk_call(
                id,
                3,
                core::ptr::null(),
                core::ptr::null(),
                outs.as_ptr(),
                again.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 3);
    }
}
