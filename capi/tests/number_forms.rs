//! C number forms preserve exact inputs and reject invalid ratios atomically.
use ricemath_solar_capi::*;

#[test]
fn exact_integer_and_invalid_denominator() {
    let mut out = RmRatio { num: 7, den: 11 };
    // SAFETY: the output is aligned writable storage; details are optional.
    let code = unsafe {
        rm_solar_absolute_air_mass_i64(
            9_007_199_254_740_993,
            101_325,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!((out.num, out.den), (9_007_199_254_740_993, 1));
    let before = out;
    // SAFETY: the output is aligned writable storage; details are optional.
    let code = unsafe {
        rm_solar_absolute_air_mass_ratio(
            RmRatio { num: 1, den: 0 },
            RmRatio {
                num: 101_325,
                den: 1,
            },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_solar_error_kind(code), RM_SOLAR_INVALID_INPUT);
    assert_eq!(out, before);
}

#[test]
fn exact_result_must_fit_and_errors_leave_output_untouched() {
    let mut out = RmRatio { num: 7, den: 11 };
    let mut detail = core::mem::MaybeUninit::<RmSolarErrorDetail>::uninit();
    // SAFETY: output and detail are aligned writable storage and do not overlap.
    let code = unsafe {
        rm_solar_absolute_air_mass_i64(i64::MAX, 101_324, &raw mut out, detail.as_mut_ptr())
    };
    assert_eq!(rm_solar_error_kind(code), RM_SOLAR_NO_VALUE);
    assert_eq!(out, RmRatio { num: 7, den: 11 });
    // SAFETY: every return path initializes the complete detail record.
    assert_eq!(unsafe { detail.assume_init() }.code, code);
    // SAFETY: output is aligned writable storage; detail is optional.
    let code = unsafe {
        rm_solar_absolute_air_mass_ratio(
            RmRatio { num: -2, den: -1 },
            RmRatio {
                num: 101_325,
                den: 1,
            },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out, RmRatio { num: 2, den: 1 });
    // SAFETY: null pointers are permitted and checked before any dereference.
    let code = unsafe {
        rm_solar_absolute_air_mass_i64(1, 1, core::ptr::null_mut(), core::ptr::null_mut())
    };
    assert_eq!(rm_solar_error_kind(code), RM_SOLAR_NULL_POINTER);
}

#[test]
fn f32_rejects_overflow() {
    let mut out = 7.0;
    // SAFETY: output points to a writable float and detail is optional.
    let code = unsafe {
        rm_solar_faiman_temperature_f32(
            f32::MAX,
            25.0,
            0.0,
            0.001,
            0.0,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_ne!(code, 0);
    assert_eq!(out, 7.0);
}

#[test]
fn index_forms_are_exported_or_explained() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_solar.h")).unwrap();
    let omissions = std::fs::read_to_string(root.join("docs/c-number-form-omissions.md")).unwrap();
    let examples =
        std::fs::read_to_string(root.join("capi/tests/number_form_examples.rs")).unwrap();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        if cells[2] == "-" {
            continue;
        }
        for (suffix, column) in [("f32", 3), ("ratio", 5), ("i64", 6)] {
            if cells[column] == "-" {
                continue;
            }
            let name = format!("{}_{}", cells[1], suffix);
            if header.contains(&format!("rm_solar_{name}(")) {
                assert!(
                    examples.contains(&format!("fn {name}_example()")),
                    "{name} has no example call"
                );
            } else {
                assert!(
                    omissions.contains(&format!("`{name}`:")),
                    "{name} has no export or reason"
                );
            }
        }
    }
}
