//! C number forms preserve exact inputs and reject invalid ratios atomically.
use ricemath_solar_capi::*;

#[test]
fn exact_integer_and_invalid_denominator() {
    let mut out = RmRatio { num: 7, den: 11 };
    // SAFETY: the output is aligned writable storage; details are optional.
    unsafe {
        assert_eq!(rm_solar_absolute_air_mass_i64(9_007_199_254_740_993, 101_325, &mut out, core::ptr::null_mut()), 0);
        assert_eq!((out.num, out.den), (9_007_199_254_740_993, 1));
        let before = out;
        assert_eq!(rm_solar_error_kind(rm_solar_absolute_air_mass_ratio(RmRatio { num: 1, den: 0 }, RmRatio { num: 101_325, den: 1 }, &mut out, core::ptr::null_mut())), RM_SOLAR_INVALID_INPUT);
        assert_eq!(out, before);
    }
}
