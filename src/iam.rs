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
/// # Usage
///
/// Use with an empirical ASHRAE coefficient; use [`physical_iam`] when optical
/// material properties are known instead.
/// `aoi` is finite in `[0, 180]` degrees; dimensionless `b0` is finite and
/// nonnegative. The dimensionless modifier is zero at angles at least 90 degrees.
/// Supply incidence angle, not zenith, unless the surface is horizontal;
/// do not pass the incidence cosine or an angle in radians.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `aoi` outside `[0, 180]`,
/// or negative `b0`, checked in argument order. Returns [`Error::NoValue`]
/// if the computed modifier is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_solar::ashrae_iam;
/// assert_eq!(ashrae_iam(0.0_f64, 0.05)?, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`martin_ruiz_iam`] uses an exponential angular fit;
/// [`physical_iam`] uses refraction and absorption;
/// [`crate::cos_angle_of_incidence`] supplies the incidence cosine, not the angle.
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
/// # Usage
///
/// Use with a fitted Martin-Ruiz coefficient; use [`ashrae_iam`] for an ASHRAE fit.
/// `aoi` is finite in `[0, 180]` degrees and dimensionless `a_r` is finite and
/// strictly positive. The dimensionless modifier is zero at angles at least
/// 90 degrees. Zero `a_r` is invalid; supply incidence angle, not its cosine.
/// The exponential differences use `exp_m1` to avoid cancellation.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `aoi` outside `[0, 180]`,
/// or nonpositive `a_r`, checked in argument order. Returns [`Error::NoValue`]
/// if the computed modifier is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_solar::martin_ruiz_iam;
/// assert_eq!(martin_ruiz_iam(0.0_f64, 0.16)?, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`ashrae_iam`] uses a different empirical fit;
/// [`physical_iam`] takes optical material properties.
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
/// # Usage
///
/// Use for Fresnel reflection and absorption with known material properties;
/// use [`ashrae_iam`] or [`martin_ruiz_iam`] for empirical coefficients instead.
/// All inputs are finite: `aoi` in `[0, 180]` degrees, dimensionless refractive
/// index `n >= 1`, `extinction >= 0` in 1/m and `thickness >= 0` in metres.
/// The dimensionless modifier is 1 at normal incidence and zero at angles at
/// least 90 degrees. Convert thickness to metres; supply incidence angle,
/// not its cosine. Extreme valid parameters can still give nonfinite arithmetic.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `aoi` outside `[0, 180]`,
/// `n < 1`, negative `extinction` or negative `thickness`, checked in argument order.
/// Returns [`Error::NoValue`] if the computed modifier is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_solar::physical_iam;
/// assert_eq!(physical_iam(0.0_f64, 1.526, 4.0, 0.002)?, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`ashrae_iam`] uses a single empirical coefficient;
/// [`martin_ruiz_iam`] uses an exponential angular fit.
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
