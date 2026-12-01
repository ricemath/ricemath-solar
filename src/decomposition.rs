//! Decomposition of global horizontal irradiance: the clearness index and the Erbs model.
//!
//! Row `DECOMPOSITION-ERBS`. Spec: `spec/decomposition.yaml`.
//! Tests: `tests/decomposition.rs`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn clearness_index<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<T, Error>
//! pub fn erbs_diffuse_fraction<T: Float>(clearness_index: T) -> Result<T, Error>
//! pub fn erbs<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<Components<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; `erbs` has one row per
//! field `dni` and `dhi` of [`crate::Components`] (the field `ghi` is the input).
//!
//! Inputs, checked in this order: `ghi` in `[0, T::MAX]`; `zenith` (degrees) in `[0, 180]`;
//! `dni_extra` finite and greater than 0; `clearness_index` in `[0, 1]`.
//!
//! Method (keep the operation order: the fixture tolerances were measured for it,
//! `tools/oracle/formulas.py`; a decimal constant `c` is `T::from_f64(c)`):
//!
//! ```text
//! clearness_index: cz = max(cos(radians(zenith)), 0.065);  min(ghi / (dni_extra * cz), 1)
//! erbs_diffuse_fraction(kt):
//!   kt <= 0.22: 1 - 0.09 * kt
//!   kt <= 0.8:  Horner 0.9511 + kt * (-0.1604 + kt * (4.388 + kt * (-16.638 + kt * 12.336)))
//!               (computed as t = 0; t = t * kt + c for c = 12.336, -16.638, 4.388, -0.1604, 0.9511)
//!   else:       0.165
//! erbs: kt = clearness_index(..), df = erbs_diffuse_fraction(kt)
//!   zenith >= 87: dni = 0, dhi = ghi
//!   else:         dni = ghi * (1 - df) / cos(radians(zenith)), dhi = ghi * df
//!   ghi field = the input ghi
//! ```
//!
//! The breakpoints 0.22 and 0.8 are compared in the type (`T::from_f64(0.22)`); the fixture
//! has no row at a breakpoint. Each value goes through `crate::error::value`.

use crate::error::{Error, check_finite, check_positive, check_range, value};
use crate::{Components, Float};

/// The dimensionless clearness index, clamped to at most 1.
///
/// Computes `min(ghi / (dni_extra * max(cos(radians(zenith)), 0.065)), 1)`.
/// `ghi` is finite and nonnegative, `zenith` is finite in `[0, 180]` degrees,
/// and `dni_extra` is finite and positive. Both irradiances are in W/m².
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument outside its domain.
/// [`Error::NoValue`] means the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::clearness_index;
/// assert_eq!(clearness_index(500.0_f64, 0.0, 1000.0).unwrap(), 0.5);
/// ```
pub fn clearness_index<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<T, Error> {
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("zenith", zenith, T::ZERO, T::from_f64(180.0))?;
    check_positive("dni_extra", dni_extra)?;
    let cz = zenith.radians().cos().max(T::from_f64(0.065));
    value((ghi / (dni_extra * cz)).min(T::ONE))
}

/// The dimensionless Erbs diffuse fraction for a clearness index in `[0, 1]`.
///
/// For `kt = clearness_index`, computes `1 - 0.09 * kt` at `kt <= 0.22`,
/// `0.9511 - 0.1604 * kt + 4.388 * kt² - 16.638 * kt³ + 12.336 * kt⁴`
/// at `0.22 < kt <= 0.8`, and `0.165` above 0.8. The quartic uses Horner's method.
/// The input must be finite; neither the input nor the output has units.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"clearness_index"` for a nonfinite input or one
/// outside `[0, 1]`. [`Error::NoValue`] means the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::erbs_diffuse_fraction;
/// assert_eq!(erbs_diffuse_fraction(0.0_f32).unwrap(), 1.0);
/// ```
pub fn erbs_diffuse_fraction<T: Float>(clearness_index: T) -> Result<T, Error> {
    check_range("clearness_index", clearness_index, T::ZERO, T::ONE)?;
    let kt = clearness_index;
    let df = if kt <= T::from_f64(0.22) {
        T::ONE - T::from_f64(0.09) * kt
    } else if kt <= T::from_f64(0.8) {
        let mut t = T::ZERO;
        for c in [12.336, -16.638, 4.388, -0.1604, 0.9511] {
            t = t * kt + T::from_f64(c);
        }
        t
    } else {
        T::from_f64(0.165)
    };
    value(df)
}

/// Decomposes global horizontal irradiance into direct normal and diffuse horizontal
/// irradiance using the Erbs fraction. All irradiances are in W/m².
///
/// `ghi` is finite and nonnegative, `zenith` is finite in `[0, 180]` degrees,
/// and `dni_extra` is finite and positive. With the fraction `df` from
/// [`clearness_index`] and [`erbs_diffuse_fraction`], computes
/// `dni = ghi * (1 - df) / cos(radians(zenith))` and `dhi = ghi * df`.
/// At `zenith >= 87`, returns `dni = 0` and `dhi = ghi`. The `ghi` field is the input.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument outside its domain.
/// [`Error::NoValue`] means a resulting component is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::erbs;
/// let c = erbs(500.0_f64, 89.0, 1361.0).unwrap();
/// assert_eq!((c.ghi, c.dni, c.dhi), (500.0, 0.0, 500.0));
/// ```
pub fn erbs<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<Components<T>, Error> {
    let kt = clearness_index(ghi, zenith, dni_extra)?;
    let df = erbs_diffuse_fraction(kt)?;
    components(ghi, zenith, df)
}

fn components<T: Float>(ghi: T, zenith: T, df: T) -> Result<Components<T>, Error> {
    let (dni, dhi) = if zenith >= T::from_f64(87.0) {
        (T::ZERO, ghi)
    } else {
        (ghi * (T::ONE - df) / zenith.radians().cos(), ghi * df)
    };
    Ok(Components {
        ghi: value(ghi)?,
        dni: value(dni)?,
        dhi: value(dhi)?,
    })
}

/// Boland logistic diffuse fraction `1 / (1 + exp(a * (kt - b)))` for `kt` in `[0, 1]`.
///
/// The finite fit parameters are inputs. As an example only, Boland, Ridley and Brown
/// (2008; source not read) give `a = 6.63`, `b = 5.38 / 6.63`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument: `clearness_index`,
/// `a`, then `b`. Returns [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_solar::decomposition::boland_diffuse_fraction;
/// assert_eq!(boland_diffuse_fraction(0.5_f64, 6.63, 0.5).unwrap(), 0.5);
/// ```
pub fn boland_diffuse_fraction<T: Float>(clearness_index: T, a: T, b: T) -> Result<T, Error> {
    check_range("clearness_index", clearness_index, T::ZERO, T::ONE)?;
    check_finite("a", a)?;
    check_finite("b", b)?;
    value(T::ONE / (T::ONE + (a * (clearness_index - b)).exp()))
}

/// Boland decomposition of GHI (W/m²), with the input domains of [`erbs`].
///
/// Uses [`clearness_index`] and [`boland_diffuse_fraction`]; `a` and `b` must be finite.
/// Components use the Erbs arithmetic and return all GHI as DHI at zenith >= 87 degrees.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, in signature order,
/// or [`Error::NoValue`] for a nonfinite component.
///
/// # Examples
/// ```
/// use ricemath_solar::decomposition::boland;
/// assert_eq!(boland(500.0_f32, 89.0, 1361.0, 6.63, 0.8).unwrap().dhi, 500.0);
/// ```
pub fn boland<T: Float>(
    ghi: T,
    zenith: T,
    dni_extra: T,
    a: T,
    b: T,
) -> Result<Components<T>, Error> {
    let kt = clearness_index(ghi, zenith, dni_extra)?;
    let df = boland_diffuse_fraction(kt, a, b)?;
    components(ghi, zenith, df)
}

/// Orgill and Hollands (1977; source not read) diffuse fraction for `kt` in `[0, 1]`.
///
/// Returns `1 - 0.249 kt` below 0.35, `1.557 - 1.84 kt` through 0.75,
/// and `0.177` above 0.75. Breakpoints are compared in the input type.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite or out-of-range `clearness_index`,
/// or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_solar::decomposition::orgill_hollands_diffuse_fraction;
/// assert_eq!(orgill_hollands_diffuse_fraction(0.0_f64).unwrap(), 1.0);
/// ```
pub fn orgill_hollands_diffuse_fraction<T: Float>(clearness_index: T) -> Result<T, Error> {
    check_range("clearness_index", clearness_index, T::ZERO, T::ONE)?;
    let df = if clearness_index < T::from_f64(0.35) {
        T::ONE - T::from_f64(0.249) * clearness_index
    } else if clearness_index <= T::from_f64(0.75) {
        T::from_f64(1.557) - T::from_f64(1.84) * clearness_index
    } else {
        T::from_f64(0.177)
    };
    value(df)
}

/// Orgill–Hollands decomposition of GHI (W/m²), with the input domains of [`erbs`].
///
/// Uses [`clearness_index`] and [`orgill_hollands_diffuse_fraction`]. Components use
/// the Erbs arithmetic and return all GHI as DHI at zenith >= 87 degrees.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, in signature order,
/// or [`Error::NoValue`] for a nonfinite component.
///
/// # Examples
/// ```
/// use ricemath_solar::decomposition::orgill_hollands;
/// assert_eq!(orgill_hollands(500.0_f64, 89.0, 1361.0).unwrap().dni, 0.0);
/// ```
pub fn orgill_hollands<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<Components<T>, Error> {
    let kt = clearness_index(ghi, zenith, dni_extra)?;
    let df = orgill_hollands_diffuse_fraction(kt)?;
    components(ghi, zenith, df)
}
