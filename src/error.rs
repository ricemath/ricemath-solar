//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: `NaN`, infinite, or outside its domain (for example a zenith
    /// angle above 180 degrees or a negative irradiance).
    InvalidInput {
        /// The name of the argument, as in the signature of the function (for example
        /// `"solar_zenith"`, `"ghi"` or `"latitude"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example the air
    /// mass of a sun below the horizon, or a result above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and in the closed interval `[lo, hi]`. Use `T::MAX` as `hi` for
/// a rule without an upper limit (for example `check_range("ghi", ghi, T::ZERO, T::MAX)` for
/// "finite and at least 0").
pub(crate) fn check_range<T: Float>(name: &'static str, v: T, lo: T, hi: T) -> Result<(), Error> {
    if v.is_finite() && v >= lo && v <= hi {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and in its stated interval"))
    }
}

/// Checks that `v` is finite and in the half-open interval `[lo, hi)`.
pub(crate) fn check_half_open<T: Float>(
    name: &'static str,
    v: T,
    lo: T,
    hi: T,
) -> Result<(), Error> {
    if v.is_finite() && v >= lo && v < hi {
        Ok(())
    } else {
        Err(invalid(
            name,
            "must be finite and in its stated half-open interval",
        ))
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (a result above the largest value
/// of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_half_open, check_positive, check_range, value};

    #[test]
    fn checks() {
        assert_eq!(check_finite("x", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("x", f32::NAN),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert_eq!(check_range("z", 0.0_f64, 0.0, 180.0), Ok(()));
        assert_eq!(check_range("z", 180.0_f32, 0.0, 180.0), Ok(()));
        for bad in [-1e-300, 180.000_001, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_range("z", bad, 0.0, 180.0),
                Err(Error::InvalidInput { name: "z", .. })
            ));
        }
        assert_eq!(check_range("g", 1e300_f64, 0.0, f64::MAX), Ok(()));
        assert!(check_range("g", f64::INFINITY, 0.0, f64::MAX).is_err());
        assert_eq!(check_half_open("d", 1.0_f64, 1.0, 367.0), Ok(()));
        assert!(check_half_open("d", 367.0_f64, 1.0, 367.0).is_err());
        assert_eq!(check_positive("p", 1e-30_f32), Ok(()));
        assert!(matches!(
            check_positive("p", 0.0_f64),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "ghi",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input ghi: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
