//! Incidence angle modifiers (IAM): the ASHRAE model, the Martin and Ruiz model and the
//! physical (Fresnel and absorption) model.
//!
//! Row `INCIDENCE-ANGLE-MODIFIERS`; validated by `tests/iam.rs` and specified in
//! `spec/iam.yaml`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn ashrae_iam<T: Float>(aoi: T, b0: T) -> Result<T, Error>
//! pub fn martin_ruiz_iam<T: Float>(aoi: T, a_r: T) -> Result<T, Error>
//! pub fn physical_iam<T: Float>(aoi: T, n: T, extinction: T, thickness: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, checked in the order of the arguments: `aoi` (the angle of incidence, degrees) in
//! `[0, 180]`; `b0` in `[0, T::MAX]`; `a_r` finite and greater than 0; `n` (refractive index)
//! in `[1, T::MAX]`; `extinction` (1/m) and `thickness` (m) in `[0, T::MAX]`.
//!
//! Method (keep the operation order: the fixture tolerances were measured for it,
//! `tools/oracle/formulas.py`):
//!
//! ```text
//! every model: aoi >= 90: 0
//! ashrae_iam:      t = radians(aoi), s = sin(t / 2);  max(1 - b0 * (2 * (s * s)) / cos(t), 0)
//! martin_ruiz_iam: ct = cos(radians(aoi));  exp_m1(-(ct / a_r)) / exp_m1(-(1 / a_r))
//! physical_iam:    aoi == 0: 1; else
//!   t = radians(aoi), tr = asin(sin(t) / n)
//!   sm = sin(tr - t), sp = sin(tr + t), tm = tan(tr - t), tp = tan(tr + t)
//!   rs = (sm * sm) / (sp * sp);  rp = (tm * tm) / (tp * tp)
//!   sh = sin(tr / 2)
//!   absorb = exp(-(extinction * thickness) * (2 * (sh * sh)) / cos(tr))
//!   n1 = n + 1
//!   absorb * (1 - (rs + rp) / 2) * ((n1 * n1) / (4 * n))
//! ```
//!
//! The form `2 sin^2(t / 2) / cos t` is the stable form of `1 / cos t - 1`; in
//! `physical_iam` the absorption ratio `exp(-K L / cos tr) / exp(-K L)` and the normal
//! transmission `1 - ((n - 1) / (n + 1))^2 = 4 n / (n + 1)^2` are written in their stable
//! forms. Each value goes through `crate::error::value`.

use crate::error::{check_positive, check_range, value};
use crate::{Error, Float};

/// ASHRAE incidence angle modifier, `max(1 - b0 (1 / cos(t) - 1), 0)`.
///
/// `aoi` is the angle of incidence in degrees, finite and in `[0, 180]`;
/// `b0` is dimensionless, finite and nonnegative. Angles at least 90 degrees return 0.
/// The cosine difference uses `2 sin²(t / 2) / cos(t)` to avoid cancellation.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs, checked in argument order,
/// or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// let modifier = ricemath_solar::iam::ashrae_iam(0.0_f64, 0.05)?;
/// assert_eq!(modifier, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn ashrae_iam<T: Float>(aoi: T, b0: T) -> Result<T, Error> {
    check_range("aoi", aoi, T::ZERO, T::from_f64(180.0))?;
    check_range("b0", b0, T::ZERO, T::MAX)?;
    if aoi >= T::from_f64(90.0) {
        return value(T::ZERO);
    }
    let t = aoi * T::DEG_TO_RAD;
    let s = (t / T::TWO).sin();
    value((T::ONE - b0 * (T::TWO * (s * s)) / t.cos()).max(T::ZERO))
}

/// Martin and Ruiz incidence angle modifier,
/// `(1 - exp(-cos(t) / a_r)) / (1 - exp(-1 / a_r))`.
///
/// `aoi` is the angle of incidence in degrees, finite and in `[0, 180]`;
/// `a_r` is dimensionless, finite and strictly positive. Angles at least 90 degrees
/// return 0. The exponential differences use `exp_m1` to avoid cancellation.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs, checked in argument order,
/// or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// let modifier = ricemath_solar::iam::martin_ruiz_iam(0.0_f64, 0.16)?;
/// assert_eq!(modifier, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn martin_ruiz_iam<T: Float>(aoi: T, a_r: T) -> Result<T, Error> {
    check_range("aoi", aoi, T::ZERO, T::from_f64(180.0))?;
    check_positive("a_r", a_r)?;
    if aoi >= T::from_f64(90.0) {
        return value(T::ZERO);
    }
    let ct = (aoi * T::DEG_TO_RAD).cos();
    value((-(ct / a_r)).exp_m1() / (-(T::ONE / a_r)).exp_m1())
}

/// Physical incidence angle modifier from Fresnel reflection and absorption.
///
/// For `t = radians(aoi)` and `tr = asin(sin(t) / n)`, the modifier is
/// `exp(-extinction * thickness * (1 / cos(tr) - 1))` times
/// `(1 - (rs + rp) / 2) * (n + 1)² / (4 n)`, with
/// `rs = sin²(tr - t) / sin²(tr + t)` and
/// `rp = tan²(tr - t) / tan²(tr + t)`. The absorption uses a stable half-angle form.
///
/// `aoi` is finite and in `[0, 180]` degrees; the dimensionless refractive index
/// `n` is finite and at least 1. `extinction` (1/m) and `thickness` (m) are finite
/// and nonnegative. Normal incidence returns 1; angles at least 90 degrees return 0.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs, checked in argument order,
/// or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// let modifier = ricemath_solar::iam::physical_iam(0.0_f64, 1.526, 4.0, 0.002)?;
/// assert_eq!(modifier, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn physical_iam<T: Float>(aoi: T, n: T, extinction: T, thickness: T) -> Result<T, Error> {
    check_range("aoi", aoi, T::ZERO, T::from_f64(180.0))?;
    check_range("n", n, T::ONE, T::MAX)?;
    check_range("extinction", extinction, T::ZERO, T::MAX)?;
    check_range("thickness", thickness, T::ZERO, T::MAX)?;
    if aoi >= T::from_f64(90.0) {
        return value(T::ZERO);
    }
    if aoi == T::ZERO {
        return value(T::ONE);
    }
    let t = aoi * T::DEG_TO_RAD;
    let tr = (t.sin() / n).asin();
    let sm = (tr - t).sin();
    let sp = (tr + t).sin();
    let tm = (tr - t).tan();
    let tp = (tr + t).tan();
    let rs = (sm * sm) / (sp * sp);
    let rp = (tm * tm) / (tp * tp);
    let sh = (tr / T::TWO).sin();
    let absorb = (-(extinction * thickness) * (T::TWO * (sh * sh)) / tr.cos()).exp();
    let n1 = n + T::ONE;
    value(absorb * (T::ONE - (rs + rp) / T::TWO) * ((n1 * n1) / (T::from_f64(4.0) * n)))
}
