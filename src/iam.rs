//! Incidence angle modifiers (IAM): the ASHRAE model, the Martin and Ruiz model and the
//! physical (Fresnel and absorption) model, the Schlick and SAPM polynomial models and a
//! linear table model (row `IAM-MORE`; `tests/iam_more.rs`, `spec/iam_more.yaml`).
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

use crate::error::{check_finite, check_positive, check_range, value};
use crate::{Error, Float};

/// Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model
/// to adjust direct light for this loss.
///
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
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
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
///
/// Obtain the entry angle from [`crate::geometry::cos_angle_of_incidence`] using
/// [`crate::Float::acos`] and [`crate::Float::degrees`]. Compare with
/// [`crate::iam::martin_ruiz_iam`] or [`crate::iam::physical_iam`] for other loss assumptions.
///
/// Optional reading: [incidence-angle
/// cosine](https://en.wikipedia.org/wiki/Angle_of_incidence_(optics)). These articles explain the
/// ideas; they are not scientific citations for this implementation.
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

/// Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and
/// Ruiz model to adjust direct light for this loss.
///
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
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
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
///
/// Use this factor with the direct contribution from [`crate::transposition::beam_component`].
/// [`crate::iam::ashrae_iam`] is a simpler empirical alternative, while
/// [`crate::iam::physical_iam`] uses material properties.
///
/// Optional reading: [exponential minus one](https://en.wikipedia.org/wiki/Exponential_function).
/// These articles explain the ideas; they are not scientific citations for this implementation.
pub fn martin_ruiz_iam<T: Float>(aoi: T, a_r: T) -> Result<T, Error> {
    check_range("aoi", aoi, T::ZERO, T::from_f64(180.0))?;
    check_positive("a_r", a_r)?;
    if aoi >= T::from_f64(90.0) {
        return value(T::ZERO);
    }
    let ct = (aoi * T::DEG_TO_RAD).cos();
    value((-(ct / a_r)).exp_m1() / (-(T::ONE / a_r)).exp_m1())
}

/// Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical
/// glass model to adjust direct light for this loss.
///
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
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::physical_iam;
/// assert_eq!(physical_iam(0.0_f64, 1.526, 4.0, 0.002)?, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/iam.md#physical_iam` (derived in this repository).
///
/// # See also
///
/// [`ashrae_iam`] uses a single empirical coefficient;
/// [`martin_ruiz_iam`] uses an exponential angular fit.
///
/// Apply the factor to the beam from [`crate::transposition::beam_component`]. Use
/// [`crate::iam::martin_ruiz_iam`] when fitted angle-loss data are available instead of material
/// properties.
///
/// Optional reading: [Fresnel equations](https://en.wikipedia.org/wiki/Fresnel_equations);
/// [Beer–Lambert law](https://en.wikipedia.org/wiki/Beer%E2%80%93Lambert_law). These articles
/// explain the ideas; they are not scientific citations for this implementation.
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

/// Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model
/// to adjust direct light for this loss.
///
/// Schlick incidence angle modifier, `1 - (1 - cos(t))^5`.
///
/// `aoi` is the angle of incidence in degrees, finite and in `[0, 180]`. Angles at least
/// 90 degrees return 0. `1 - cos(t)` is computed as `2 sin²(t / 2)` to avoid cancellation.
///
/// # Usage
///
/// Use it for a quick modifier with no fit parameters. Common mistake: `aoi` is in
/// degrees, not radians.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an `aoi` outside `[0, 180]` or not finite,
/// or [`Error::NoValue`] if the result is not finite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// let modifier = ricemath_solar::iam::schlick_iam(0.0_f64)?;
/// assert_eq!(modifier, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// - [`sapm_iam`]: polynomial modifier with fit coefficients.
/// - [`table_iam`]: interpolation of a caller table.
///
/// Use this with [`crate::transposition::beam_component`] for a simple angle-loss estimate. Choose
/// [`crate::iam::physical_iam`] when the glass properties should affect the result.
///
/// Optional reading: [Schlick
/// approximation](https://en.wikipedia.org/wiki/Schlick%27s_approximation). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn schlick_iam<T: Float>(aoi: T) -> Result<T, Error> {
    check_range("aoi", aoi, T::ZERO, T::from_f64(180.0))?;
    if aoi >= T::from_f64(90.0) {
        return value(T::ZERO);
    }
    let s = ((aoi * T::DEG_TO_RAD) / T::TWO).sin();
    let r = T::TWO * (s * s);
    let r2 = r * r;
    value(T::ONE - r2 * r2 * r)
}

/// Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia
/// polynomial model to adjust direct light for this loss.
///
/// Polynomial incidence angle modifier of the Sandia model (SAPM):
/// `max(b0 + b1 aoi + ... + b5 aoi^5, 0)` with `aoi` in degrees.
///
/// `aoi` is finite and in `[0, 180]`; every coefficient in `b` is finite. Angles at least
/// 90 degrees return 0. The sum is evaluated by Horner's rule.
///
/// # Usage
///
/// Use it when you have the six SAPM coefficients `b0` to `b5` of a module. Common
/// mistake: `aoi` is in degrees, not radians.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs, checked in argument order (`aoi`,
/// then `b`), or [`Error::NoValue`] if the result is not finite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// let b = [1.0_f64, -0.002, 0.0003, -0.00001, 0.0000002, -0.000000001];
/// let modifier = ricemath_solar::iam::sapm_iam(0.0_f64, &b)?;
/// assert_eq!(modifier, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// - [`schlick_iam`]: modifier with no parameters.
/// - [`table_iam`]: interpolation of a caller table.
///
/// Use this when your panel has fitted angle-loss coefficients. [`crate::iam::table_iam`] accepts
/// measured angle-factor pairs instead, and either factor can adjust
/// [`crate::transposition::beam_component`].
///
/// Optional reading: [polynomial coefficients](https://en.wikipedia.org/wiki/Polynomial). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn sapm_iam<T: Float>(aoi: T, b: &[T; 6]) -> Result<T, Error> {
    check_range("aoi", aoi, T::ZERO, T::from_f64(180.0))?;
    for &c in b {
        check_finite("b", c)?;
    }
    if aoi >= T::from_f64(90.0) {
        return value(T::ZERO);
    }
    let [b0, b1, b2, b3, b4, b5] = *b;
    let v = b5;
    let v = v * aoi + b4;
    let v = v * aoi + b3;
    let v = v * aoi + b2;
    let v = v * aoi + b1;
    let v = v * aoi + b0;
    // No NaN here: the inputs are finite and the polynomial has only products and sums, so max sees no NaN.
    value(v.max(T::ZERO))
}

/// Finds an angle loss factor from your own measurements. Use it when you have a table for the
/// panel instead of model coefficients.
///
/// Linear incidence angle modifier from a caller table of `(angle, value)` knots.
///
/// `angles` (degrees) must be finite, in `[0, 90]` and strictly rising; `values` must be
/// finite and at least 0, with the same length, at least 2. The result is the linear
/// interpolation between the knots, and the end value outside the table (below
/// `angles[0]` or above the last knot). Knots return their values exactly.
///
/// # Usage
///
/// Use it when you have measured modifier values at a set of angles. Common mistake:
/// the knots must rise strictly; a repeated angle is an error.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs, checked in argument order (`aoi`,
/// then the length of `angles` and `values`, then `angles`, then `values`), or
/// [`Error::NoValue`] if the result is not finite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// let angles = [0.0_f64, 30.0, 60.0, 90.0];
/// let values = [1.0_f64, 0.9, 0.6, 0.0];
/// let modifier = ricemath_solar::iam::table_iam(45.0_f64, &angles, &values)?;
/// assert!((modifier - 0.75).abs() < 1e-12);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/iam.md#table_iam`.
///
/// # See also
///
/// - [`schlick_iam`]: modifier with no parameters.
/// - [`sapm_iam`]: polynomial modifier with fit coefficients.
///
/// Use [`crate::iam::sapm_iam`] for fitted polynomial coefficients or [`crate::iam::physical_iam`]
/// for glass properties. The table factor can adjust the beam returned by
/// [`crate::transposition::beam_component`].
///
/// Optional reading: [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).
/// These articles explain the ideas; they are not scientific citations for this implementation.
pub fn table_iam<T: Float>(aoi: T, angles: &[T], values: &[T]) -> Result<T, Error> {
    check_range("aoi", aoi, T::ZERO, T::from_f64(180.0))?;
    if angles.len() < 2 {
        return Err(Error::InvalidInput {
            name: "angles",
            reason: "needs at least 2 knots",
        });
    }
    if values.len() != angles.len() {
        return Err(Error::InvalidInput {
            name: "values",
            reason: "must have the same length as angles",
        });
    }
    for &a in angles {
        check_range("angles", a, T::ZERO, T::from_f64(90.0))?;
    }
    for pair in angles.windows(2) {
        if let [lo, hi] = *pair {
            if hi <= lo {
                return Err(Error::InvalidInput {
                    name: "angles",
                    reason: "must be strictly rising",
                });
            }
        }
    }
    for &v in values {
        check_range("values", v, T::ZERO, T::MAX)?;
    }
    let (Some(&first), Some(&last)) = (values.first(), values.last()) else {
        return Err(Error::InvalidInput {
            name: "values",
            reason: "needs at least 2 values",
        });
    };
    let (Some(&a_first), Some(&a_last)) = (angles.first(), angles.last()) else {
        return Err(Error::InvalidInput {
            name: "angles",
            reason: "needs at least 2 knots",
        });
    };
    if aoi <= a_first {
        return value(first);
    }
    if aoi >= a_last {
        return value(last);
    }
    for (a_pair, v_pair) in angles.windows(2).zip(values.windows(2)) {
        if let ([a0, a1], [v0, v1]) = (a_pair, v_pair) {
            if aoi < *a1 {
                let t = (aoi - *a0) / (*a1 - *a0);
                return value(*v0 + (*v1 - *v0) * t);
            }
        }
    }
    value(last)
}

mod uncertain_forms;
pub use uncertain_forms::{
    ashrae_iam_propagate, ashrae_iam_u, martin_ruiz_iam_propagate, martin_ruiz_iam_u,
    physical_iam_propagate, physical_iam_u, schlick_iam_propagate, schlick_iam_u,
};
