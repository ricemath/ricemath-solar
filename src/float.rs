//! The float trait of the crate: the operations that the models need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// `pi / 180`, rounded once in the type.
    const DEG_TO_RAD: Self;
    /// `180 / pi`, rounded once in the type.
    const RAD_TO_DEG: Self;
    /// A quiet `NaN`.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// Converts a number to your selected precision. Use it to create a value in generic code.
    ///
    /// The value nearest to `v`.
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::to_f64`] for the reverse conversion. Constants created this way can
    /// supply generic calculations such as [`crate::Float::powf`].
    ///
    /// Optional reading: [floating-point
    /// format](https://en.wikipedia.org/wiki/Floating-point_arithmetic). These articles explain the
    /// ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// Converts a number to double precision. Use it to pass a value to a calculation that requires
    /// f64.
    ///
    /// The value as `f64` (exact).
    ///
    /// # How it fits
    ///
    /// [`crate::Float::from_f64`] converts in the other direction. Widening before a calculation
    /// such as [`crate::Float::exp`] can give it more working precision.
    ///
    /// Optional reading: [floating-point
    /// format](https://en.wikipedia.org/wiki/Floating-point_arithmetic). These articles explain the
    /// ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn to_f64(self) -> f64;
    /// Removes the sign of a number. Use it to compare the size of an error.
    ///
    /// The absolute value (libm).
    ///
    /// # How it fits
    ///
    /// Use this to measure a difference before comparing it with a tolerance using
    /// [`crate::Float::max`]. Call [`crate::Float::is_finite`] if the difference must be an
    /// ordinary finite number.
    ///
    /// Optional reading: [absolute value](https://en.wikipedia.org/wiki/Absolute_value). These
    /// articles explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn abs(self) -> Self;
    /// Chooses the smaller of two numbers. Use it to apply an upper limit.
    ///
    /// The smaller of two values (`other` when `self` is `NaN`).
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::max`] to apply a lower bound. Validate numbers with
    /// [`crate::Float::is_finite`] first when NaN must be rejected rather than selected around.
    ///
    /// Optional reading: [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    /// These articles explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// Chooses the larger of two numbers. Use it to apply a lower limit.
    ///
    /// The larger of two values (`other` when `self` is `NaN`).
    ///
    /// # How it fits
    ///
    /// Combine this with [`crate::Float::min`] to limit a value at both ends. Use
    /// [`crate::Float::is_nan`] when the caller needs to handle undefined numbers explicitly.
    ///
    /// Optional reading: [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    /// These articles explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// Rounds down to a whole number. Use it to find the start of a counted interval.
    ///
    /// The largest integer value at most `self` (libm).
    ///
    /// # How it fits
    ///
    /// [`crate::time::julian_day`] uses whole-day counting, and time calculations also use floor to
    /// wrap cycles. Apply [`crate::Float::is_finite`] before using a floor result as a finite
    /// count.
    ///
    /// Optional reading: [floor
    /// function](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions). These articles explain
    /// the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn floor(self) -> Self;
    /// Finds a number whose square is the input. Use it to recover a length from its squared value.
    ///
    /// The square root (libm).
    ///
    /// # How it fits
    ///
    /// [`crate::Float::powf`] handles general powers. The square root also appears in
    /// [`crate::transposition::reindl_sky_diffuse`] when estimating the horizon brightness weight.
    ///
    /// Optional reading: [square root](https://en.wikipedia.org/wiki/Square_root). These articles
    /// explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn sqrt(self) -> Self;
    /// Raises a number to a chosen power. Use it for a power-based model.
    ///
    /// `self` raised to the power `e` (libm).
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::sqrt`] for a square root and [`crate::Float::exp`] for powers of the
    /// natural growth base. Check the result with [`crate::Float::is_finite`] if range errors
    /// matter.
    ///
    /// Optional reading: [exponentiation](https://en.wikipedia.org/wiki/Exponentiation). These
    /// articles explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// Finds the growth factor for a given amount of exponential growth. Use it for growth or decay
    /// models.
    ///
    /// `e` raised to the power `self` (libm).
    ///
    /// # How it fits
    ///
    /// [`crate::Float::ln`] reverses this operation for positive finite values. Use
    /// [`crate::Float::exp_m1`] when the quantity needed is the small change from one.
    ///
    /// Optional reading: [exponential
    /// function](https://en.wikipedia.org/wiki/Exponential_function). These articles explain the
    /// ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn exp(self) -> Self;
    /// Finds a small exponential change without losing the small difference. Use it when a growth
    /// factor is close to one.
    ///
    /// `exp(self) - 1`, exact also for small `self` (libm).
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::exp`] when you need the full multiplier. [`crate::iam::martin_ruiz_iam`]
    /// uses this stable difference for small angle-loss terms.
    ///
    /// Optional reading: [exponential
    /// function](https://en.wikipedia.org/wiki/Exponential_function). These articles explain the
    /// ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn exp_m1(self) -> Self;
    /// Finds the exponent that produces a positive number with natural exponential growth. Use it
    /// to reverse an exponential calculation.
    ///
    /// The natural logarithm (libm).
    ///
    /// # How it fits
    ///
    /// [`crate::Float::exp`] performs the inverse growth calculation. Use [`crate::Float::ln_1p`]
    /// when your multiplier is supplied as a small change from one.
    ///
    /// Optional reading: [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm).
    /// These articles explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn ln(self) -> Self;
    /// Finds the natural logarithm after adding one to a small change. Use it when that change is
    /// close to zero.
    ///
    /// `ln(1 + self)`, exact also for small `self` (libm).
    ///
    /// # How it fits
    ///
    /// This is the small-change companion to [`crate::Float::ln`]. [`crate::Float::exp_m1`]
    /// reverses it mathematically, subject to floating-point rounding.
    ///
    /// Optional reading: [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm).
    /// These articles explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn ln_1p(self) -> Self;
    /// Finds the sine of an angle. Use it to calculate direction or slope from an angle in radians.
    ///
    /// The sine of an angle in radians (libm).
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::radians`] for degree inputs. [`crate::Float::asin`] recovers a principal
    /// angle, while [`crate::Float::cos`] gives the other circle coordinate.
    ///
    /// Optional reading: [sine](https://en.wikipedia.org/wiki/Sine_and_cosine). These articles
    /// explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn sin(self) -> Self;
    /// Finds the cosine of an angle. Use it to calculate direction or slope from an angle in radians.
    ///
    /// The cosine of an angle in radians (libm).
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::radians`] before passing degree angles. [`crate::Float::acos`] reverses
    /// the principal-angle relation, as needed when converting
    /// [`crate::geometry::cos_angle_of_incidence`] into an entry angle.
    ///
    /// Optional reading: [cosine](https://en.wikipedia.org/wiki/Sine_and_cosine). These articles
    /// explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn cos(self) -> Self;
    /// Finds the tangent of an angle. Use it to calculate direction or slope from an angle in radians.
    ///
    /// The tangent of an angle in radians (libm).
    ///
    /// # How it fits
    ///
    /// [`crate::Float::atan`] recovers a principal angle from a slope. Use [`crate::Float::atan2`]
    /// with separate direction components to retain the direction’s quadrant.
    ///
    /// Optional reading: [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions). These
    /// articles explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn tan(self) -> Self;
    /// Finds an angle from its sine. Use it to turn a direction ratio into an angle.
    ///
    /// The arc sine in radians (libm).
    ///
    /// # How it fits
    ///
    /// [`crate::Float::sin`] gives the forward relation. Use [`crate::Float::degrees`] to express
    /// the returned angle in the units used by the solar model functions.
    ///
    /// Optional reading: [inverse
    /// sine](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions). These articles explain
    /// the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn asin(self) -> Self;
    /// Finds an angle from its cosine. Use it to turn a direction ratio into an angle.
    ///
    /// The arc cosine in radians (libm).
    ///
    /// # How it fits
    ///
    /// Convert [`crate::geometry::cos_angle_of_incidence`] with this operation and then
    /// [`crate::Float::degrees`] for the entry angle used by loss models. [`crate::Float::cos`] is
    /// the forward relation.
    ///
    /// Optional reading: [inverse
    /// cosine](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions). These articles
    /// explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn acos(self) -> Self;
    /// Finds an angle from its tangent. Use it to turn a direction ratio into an angle.
    ///
    /// The arc tangent in radians (libm).
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::tan`] for the forward slope calculation. Use [`crate::Float::atan2`]
    /// when you have both signed direction components and need the full quadrant.
    ///
    /// Optional reading: [inverse
    /// tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions). These articles
    /// explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn atan(self) -> Self;
    /// Finds a direction from two coordinates. Use it when the direction can lie in any quarter of
    /// a circle.
    ///
    /// The angle of the point `(x, self)` in radians, in `[-pi, pi]` (libm).
    ///
    /// # How it fits
    ///
    /// [`crate::Float::atan`] handles a slope without full quadrant information. Convert this
    /// result with [`crate::Float::degrees`] when using the library’s degree-based geometry.
    ///
    /// Optional reading: [two-argument inverse tangent](https://en.wikipedia.org/wiki/Atan2). These
    /// articles explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn atan2(self, x: Self) -> Self;
    /// Changes an angle from degrees to radians. Use it before the Float angle operations.
    ///
    /// Degrees to radians: `self * DEG_TO_RAD`.
    ///
    /// # How it fits
    ///
    /// Convert before calling [`crate::Float::sin`], [`crate::Float::cos`] or
    /// [`crate::Float::tan`]. [`crate::Float::degrees`] performs the opposite unit conversion.
    ///
    /// Optional reading: [radian](https://en.wikipedia.org/wiki/Radian). These articles explain the
    /// ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn radians(self) -> Self;
    /// Changes an angle from radians to degrees. Use it to read a calculated angle in degrees.
    ///
    /// Radians to degrees: `self * RAD_TO_DEG`.
    ///
    /// # How it fits
    ///
    /// Use this after [`crate::Float::acos`] or [`crate::Float::atan2`] when a model expects
    /// degrees. [`crate::Float::radians`] converts in the other direction.
    ///
    /// Optional reading: [degrees](https://en.wikipedia.org/wiki/Degree_(angle)). These articles
    /// explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn degrees(self) -> Self;
    /// Checks whether a value marks an undefined number. Use it to detect a failed raw number
    /// operation.
    ///
    /// True for `NaN`.
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::is_finite`] when both NaN and infinity must be rejected. This test can
    /// help interpret domain failures from [`crate::Float::sqrt`] or [`crate::Float::ln`].
    ///
    /// Optional reading: [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    /// These articles explain the ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn is_nan(self) -> bool;
    /// Checks whether a value is an ordinary bounded number. Use it before you accept a raw
    /// calculation result.
    ///
    /// True when the value is neither infinite nor `NaN`.
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::is_nan`] to distinguish undefined results from infinities. This broader
    /// check is useful after [`crate::Float::powf`] or [`crate::Float::exp`] when a calculation can
    /// overflow.
    ///
    /// Optional reading: [floating-point
    /// format](https://en.wikipedia.org/wiki/Floating-point_arithmetic). These articles explain the
    /// ideas; they are not scientific citations for this implementation.
    #[must_use]
    fn is_finite(self) -> bool;
}

/// `f64` to `f32`, rounded to nearest (the only narrowing conversion of the crate).
fn narrow(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = (bits >> 32) & 0x8000_0000;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let magnitude = if exponent == 0x7ff {
        if fraction == 0 {
            0x7f80_0000
        } else {
            // Retain the high payload bits and quiet a signaling NaN.
            0x7fc0_0000 | (fraction >> 29)
        }
    } else if exponent >= 1151 {
        0x7f80_0000
    } else if exponent < 873 {
        0
    } else {
        let significand = (1_u64 << 52) | fraction;
        if exponent >= 897 {
            // Rebase the normal exponent; a rounding carry can produce infinity.
            ((exponent - 897) << 23) + round_significand(significand, 29)
        } else {
            // Subnormal spacing is 2^-149; the smallest tie is 2^-150.
            round_significand(significand, 926 - exponent)
        }
    };
    let [a, b, c, d, ..] = (sign | magnitude).to_le_bytes();
    f32::from_bits(u32::from_le_bytes([a, b, c, d]))
}

/// Discard low significand bits, rounding to nearest with ties to even.
fn round_significand(significand: u64, shift: u64) -> u64 {
    let retained = significand >> shift;
    let discarded = significand & ((1_u64 << shift) - 1);
    let half = 1_u64 << (shift - 1);
    retained + u64::from(discarded > half || (discarded == half && retained & 1 != 0))
}

/// `f64` to `f64`.
fn same(v: f64) -> f64 {
    v
}

macro_rules! impl_float {
    ($t:ident, $from:path, $to:path, $m:ident { $($name:ident = $libm:ident),* $(,)? }) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$t::consts::PI;
            const DEG_TO_RAD: Self = core::$t::consts::PI / 180.0;
            const RAD_TO_DEG: Self = 180.0 / core::$t::consts::PI;
            const NAN: Self = $t::NAN;
            const EPSILON: Self = $t::EPSILON;
            const MAX: Self = $t::MAX;
            const MIN_POSITIVE: Self = $t::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = $t::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $m::pow(self, e)
            }
            #[inline]
            fn atan2(self, x: Self) -> Self {
                $m::atan2(self, x)
            }
            #[inline]
            fn radians(self) -> Self {
                self * Self::DEG_TO_RAD
            }
            #[inline]
            fn degrees(self) -> Self {
                self * Self::RAD_TO_DEG
            }
            #[inline]
            fn is_nan(self) -> bool {
                $t::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                $t::is_finite(self)
            }
            $(
                #[inline]
                fn $name(self) -> Self {
                    $m::$libm(self)
                }
            )*
        }
    };
}

mod f32_math {
    pub(super) use libm::{
        acosf as acos, asinf as asin, atan2f as atan2, atanf as atan, cosf as cos, expf as exp,
        expm1f as expm1, fabsf as fabs, floorf as floor, log1pf as log1p, logf as log, powf as pow,
        sinf as sin, sqrtf as sqrt, tanf as tan,
    };
}

mod f64_math {
    pub(super) use libm::{
        acos, asin, atan, atan2, cos, exp, expm1, fabs, floor, log, log1p, pow, sin, sqrt, tan,
    };
}

impl_float!(f32, narrow, f64::from, f32_math {
    abs = fabs, floor = floor, sqrt = sqrt, exp = exp, exp_m1 = expm1, ln = log, ln_1p = log1p,
    sin = sin, cos = cos, tan = tan, asin = asin, acos = acos, atan = atan,
});
impl_float!(f64, same, same, f64_math {
    abs = fabs, floor = floor, sqrt = sqrt, exp = exp, exp_m1 = expm1, ln = log, ln_1p = log1p,
    sin = sin, cos = cos, tan = tan, asin = asin, acos = acos, atan = atan,
});

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::sqrt(9.0_f32), 3.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::exp_m1(0.0_f64), 0.0);
        assert_eq!(Float::ln_1p(0.0_f64), 0.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
        assert_eq!(Float::floor(-2.5_f64), -3.0);
        assert_eq!(Float::powf(2.0_f32, 10.0), 1024.0);
        assert_eq!(Float::sin(0.0_f64), 0.0);
        assert_eq!(Float::cos(0.0_f32), 1.0);
        assert_eq!(Float::tan(0.0_f64), 0.0);
        assert_eq!(Float::asin(1.0_f64), core::f64::consts::FRAC_PI_2);
        assert_eq!(Float::acos(1.0_f32), 0.0);
        assert_eq!(Float::atan(0.0_f64), 0.0);
        assert_eq!(Float::atan2(1.0_f64, 0.0), core::f64::consts::FRAC_PI_2);
    }

    #[test]
    fn narrowing_rounds_boundaries_to_nearest_even() {
        // Given adjacent finite f32 values, their midpoint and its f64 neighbors
        // must round to the nearer endpoint, breaking a tie toward an even bit.
        for exponent in 0..255_u32 {
            for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe] {
                let bits = (exponent << 23) | fraction;
                let lower = f32::from_bits(bits);
                let upper = f32::from_bits(bits + 1);
                let midpoint = f64::midpoint(f64::from(lower), f64::from(upper));
                let even = if bits & 1 == 0 { lower } else { upper };
                for (input, expected) in [
                    (f64::from(lower), lower),
                    (f64::from(upper), upper),
                    (f64::from_bits(midpoint.to_bits() - 1), lower),
                    (midpoint, even),
                    (f64::from_bits(midpoint.to_bits() + 1), upper),
                ] {
                    for sign in [1.0_f64, -1.0] {
                        let actual = <f32 as Float>::from_f64(input * sign);
                        let expected_bits =
                            expected.to_bits() | if sign < 0.0 { 0x8000_0000 } else { 0 };
                        assert_eq!(actual.to_bits(), expected_bits);
                    }
                }
            }
        }
    }

    #[test]
    fn narrowing_keeps_the_high_nan_payload_bits_and_quiets() {
        // The f32 NaN keeps the 23 high fraction bits of the f64 NaN with the quiet bit set;
        // the 29 low fraction bits are dropped. Expected bits are exact bit arithmetic.
        for (input, expected) in [
            // The quiet NaN with no payload: the quiet bit is set in both operands.
            (0x7ff8_0000_0000_0000_u64, 0x7fc0_0000_u32),
            (0xfff8_0000_0000_0000, 0xffc0_0000),
            // Only the lowest fraction bits set: they are dropped, not moved up.
            (0x7ff0_0000_0000_0001, 0x7fc0_0000),
            (0x7ff8_0000_0000_0007, 0x7fc0_0000),
            (0x7ff0_0000_1fff_ffff, 0x7fc0_0000),
            // The lowest retained payload bit (fraction bit 29).
            (0x7ff0_0000_2000_0000, 0x7fc0_0001),
            // A full quiet payload.
            (0x7fff_ffff_ffff_ffff, 0x7fff_ffff),
            (0xffff_ffff_e000_0000, 0xffff_ffff),
            // A signaling payload gets the quiet bit.
            (0x7ff4_0000_0000_0000, 0x7fe0_0000),
        ] {
            let actual = <f32 as Float>::from_f64(f64::from_bits(input));
            assert!(actual.is_nan(), "{input:#018x}");
            assert_eq!(actual.to_bits(), expected, "{input:#018x}");
        }
    }

    #[test]
    fn narrowing_preserves_special_values_and_overflow() {
        let overflow_tie = f64::from(f32::MAX) + f64::from(f32::from_bits(230 << 23));
        for (input, expected) in [
            (0.0, 0.0_f32),
            (-0.0, -0.0_f32),
            (f64::MIN_POSITIVE, 0.0_f32),
            (-f64::MIN_POSITIVE, -0.0_f32),
            (f64::from_bits(1), 0.0_f32),
            (f64::from_bits(overflow_tie.to_bits() - 1), f32::MAX),
            (overflow_tie, f32::INFINITY),
            (-overflow_tie, f32::NEG_INFINITY),
            (f64::MAX, f32::INFINITY),
            (-f64::MAX, f32::NEG_INFINITY),
            (f64::INFINITY, f32::INFINITY),
            (f64::NEG_INFINITY, f32::NEG_INFINITY),
        ] {
            assert_eq!(
                <f32 as Float>::from_f64(input).to_bits(),
                expected.to_bits()
            );
        }
        for bits in [
            0x7ff0_0000_0000_0001,
            0x7ff8_1234_5678_9abc,
            0xffff_ffff_ffff_ffff,
        ] {
            assert!(<f32 as Float>::from_f64(f64::from_bits(bits)).is_nan());
        }
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            <f64 as Float>::PI.to_bits(),
            core::f64::consts::PI.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
        assert_eq!(Float::min(1.0_f64, 2.0), 1.0);
        assert_eq!(Float::max(1.0_f32, 2.0), 2.0);
        let r = Float::radians(180.0_f64) - core::f64::consts::PI;
        assert!(Float::abs(r) <= 4.0 * f64::EPSILON);
        let d = Float::degrees(core::f32::consts::PI) - 180.0;
        assert!(Float::abs(d) <= 256.0 * f32::EPSILON);
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(
            (<f64 as Float>::ONE - <f64 as Float>::ZERO).to_bits(),
            1.0_f64.to_bits()
        );
    }
}
