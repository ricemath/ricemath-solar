//! Decomposition of global horizontal irradiance: the clearness index and the Erbs model.
//!
//! The specification is in `spec/decomposition.yaml`.
//! Tests: `tests/decomposition.rs`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn clearness_index<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<T, Error>
//! pub fn erbs_diffuse_fraction<T: Float>(clearness_index: T) -> Result<T, Error>
//! pub fn erbs<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<Components<T>, Error>
//! pub fn airmass_kasten1966<T: Float>(zenith: T) -> Result<T, Error>
//! pub fn disc_kn<T: Float>(kt: T, airmass: T) -> Result<T, Error>
//! pub fn disc<T: Float>(ghi: T, zenith: T, i0_normal: T, airmass_absolute: T) -> Result<T, Error>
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

/// Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the
/// share of scattered light.
///
/// The dimensionless clearness index, clamped to at most 1.
///
/// # Usage
///
/// Use to normalize GHI before estimating a diffuse fraction; use
/// [`crate::erbs`] to obtain the irradiance components in one call.
/// `ghi >= 0` and `dni_extra > 0` are finite irradiances in W/m²;
/// `zenith` is finite in `[0, 180]` degrees. `dni_extra` is normal,
/// not horizontal, extraterrestrial irradiance. The cosine is floored at 0.065
/// and the dimensionless result capped at 1, even near or below the horizon.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, negative `ghi`,
/// `zenith` outside `[0, 180]`, or nonpositive `dni_extra`, checked in that order.
/// Returns [`Error::NoValue`] if the computed index is nonfinite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::clearness_index;
/// assert_eq!(clearness_index(500.0_f64, 0.0, 1000.0).unwrap(), 0.5);
/// ```
///
/// # References
///
/// Method: `docs/methods/decomposition.md#clearness_index`.
///
/// # See also
///
/// [`erbs_diffuse_fraction`] maps the index to a diffuse fraction;
/// [`erbs`] returns irradiance components;
/// [`crate::extraterrestrial_irradiance`] supplies `dni_extra`.
///
/// Use [`crate::geometry::extraterrestrial_irradiance`] for the outside-air reference. Pass the
/// index to [`crate::decomposition::erbs_diffuse_fraction`] or
/// [`crate::decomposition::boland_diffuse_fraction`].
///
/// Optional reading: [solar irradiance](https://en.wikipedia.org/wiki/Solar_irradiance). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn clearness_index<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<T, Error> {
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("zenith", zenith, T::ZERO, T::from_f64(180.0))?;
    check_positive("dni_extra", dni_extra)?;
    let cz = zenith.radians().cos().max(T::from_f64(0.065));
    value((ghi / (dni_extra * cz)).min(T::ONE))
}

/// Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use
/// it with an existing clearness index and the Erbs model.
///
/// The dimensionless Erbs diffuse fraction for a clearness index in `[0, 1]`.
///
/// # Usage
///
/// Use when the clearness index is already available; use [`erbs`] to start
/// with GHI and obtain DNI and DHI directly.
/// `clearness_index` is finite and dimensionless in `[0, 1]`; output is also
/// dimensionless. Supply a fraction, not a percentage. The piecewise fit uses
/// the lower branch at 0.22 and the middle branch at 0.8; do not assume smoothness.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `clearness_index` or a value
/// outside `[0, 1]`. Returns [`Error::NoValue`] if the computed fraction is nonfinite.
///
/// # f32 rule
///
/// Computes in the caller's type, `f32` or `f64`. It evaluates a published coefficient set, but
/// its breakpoints are compared in the caller's type, so it does not yet compute in `f64` and
/// round once (owner decision D45); this is an open follow-up of finding F3.
///
/// # Examples
///
/// ```
/// use ricemath_solar::erbs_diffuse_fraction;
/// assert_eq!(erbs_diffuse_fraction(0.0_f32).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// [`clearness_index`] normalizes GHI;
/// [`erbs`] applies this fraction to produce irradiance components.
///
/// Call [`crate::decomposition::clearness_index`] first if you only have total sunlight.
/// [`crate::decomposition::erbs`] combines these steps and returns all light components.
///
/// Optional reading: [polynomials](https://en.wikipedia.org/wiki/Polynomial). These articles
/// explain the ideas; they are not scientific citations for this implementation.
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

/// Splits measured sunlight on level ground into direct and scattered parts. Use it when you have
/// total sunlight but need both parts with the Erbs model.
///
/// Decomposes global horizontal irradiance into direct normal and diffuse horizontal
/// irradiance using the Erbs fraction. All irradiances are in W/m².
///
/// # Usage
///
/// Use to decompose measured GHI into DNI and DHI; use [`crate::ineichen_perez`]
/// for modeled clear-sky components instead.
/// `ghi >= 0` and normal extraterrestrial `dni_extra > 0` are finite in W/m²;
/// `zenith` is finite in `[0, 180]` degrees. Output components are W/m².
/// Zenith at least 87 degrees forces DNI to zero and DHI to GHI;
/// this cutoff precedes the horizon, so do not expect beam irradiance there.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, negative `ghi`,
/// `zenith` outside `[0, 180]`, or nonpositive `dni_extra`, checked in that order.
/// Returns [`Error::NoValue`] for a nonfinite index, fraction or output component.
///
/// # f32 rule
///
/// Computes in the caller's type, `f32` or `f64`. It evaluates a published coefficient set, but
/// its breakpoints are compared in the caller's type, so it does not yet compute in `f64` and
/// round once (owner decision D45); this is an open follow-up of finding F3.
///
/// # Examples
///
/// ```
/// use ricemath_solar::erbs;
/// let c = erbs(500.0_f64, 89.0, 1361.0).unwrap();
/// assert_eq!((c.ghi, c.dni, c.dhi), (500.0, 0.0, 500.0));
/// ```
///
/// # See also
///
/// [`clearness_index`] performs only normalization;
/// [`erbs_diffuse_fraction`] returns only the diffuse fraction;
/// [`crate::ineichen_perez`] models clear-sky conditions.
///
/// This combines [`crate::decomposition::clearness_index`] and
/// [`crate::decomposition::erbs_diffuse_fraction`]. Pass its components to
/// [`crate::transposition::beam_component`] and a sky-light model such as
/// [`crate::transposition::isotropic_sky_diffuse`].
///
/// Optional reading: [direct normal irradiance](https://en.wikipedia.org/wiki/Solar_irradiance).
/// These articles explain the ideas; they are not scientific citations for this implementation.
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

/// Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use
/// it with an existing clearness index and the Boland model.
///
/// Boland logistic diffuse fraction `1 / (1 + exp(a * (kt - b)))` for `kt` in `[0, 1]`.
///
/// The finite fit parameters are inputs. As an example only, Boland, Ridley and Brown
/// (2008; source not read) give `a = 6.63`, `b = 5.38 / 6.63`.
///
/// # Usage
/// Use it when you have a clearness index and fit parameters `a` and `b` and need only the
/// diffuse fraction. Common mistake: `kt` outside `[0, 1]` is an error, not a clamp.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument: `clearness_index`,
/// `a`, then `b`. Returns [`Error::NoValue`] for a nonfinite result.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// use ricemath_solar::decomposition::boland_diffuse_fraction;
/// assert_eq!(boland_diffuse_fraction(0.5_f64, 6.63, 0.5).unwrap(), 0.5);
/// ```
///
/// # See also
/// - [`boland`]: the full decomposition that uses this fraction.
/// - [`erbs_diffuse_fraction`]: the Erbs fraction.
///
/// Use the output of [`crate::decomposition::clearness_index`] as the input.
/// [`crate::decomposition::boland`] also calculates the direct and scattered light amounts.
///
/// Optional reading: [logistic function](https://en.wikipedia.org/wiki/Logistic_function). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn boland_diffuse_fraction<T: Float>(clearness_index: T, a: T, b: T) -> Result<T, Error> {
    check_range("clearness_index", clearness_index, T::ZERO, T::ONE)?;
    check_finite("a", a)?;
    check_finite("b", b)?;
    value(T::ONE / (T::ONE + (a * (clearness_index - b)).exp()))
}

/// Splits measured sunlight on level ground into direct and scattered parts. Use it when you have
/// total sunlight but need both parts with the Boland model.
///
/// Boland decomposition of GHI (W/m²), with the input domains of [`erbs`].
///
/// Uses [`clearness_index`] and [`boland_diffuse_fraction`]; `a` and `b` must be finite.
/// Components use the Erbs arithmetic and return all GHI as DHI at zenith >= 87 degrees.
///
/// # Usage
/// Use it to split GHI into DNI and DHI with caller-chosen Boland parameters.
/// Common mistake: `zenith` is in degrees, not radians.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, in signature order,
/// or [`Error::NoValue`] for a nonfinite component.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// use ricemath_solar::decomposition::boland;
/// assert_eq!(boland(500.0_f32, 89.0, 1361.0, 6.63, 0.8).unwrap().dhi, 500.0);
/// ```
///
/// # See also
/// - [`boland_diffuse_fraction`]: only the diffuse fraction.
/// - [`erbs`]: decomposition with fixed Erbs coefficients.
///
/// This wraps [`crate::decomposition::clearness_index`] and
/// [`crate::decomposition::boland_diffuse_fraction`]. Compare with [`crate::decomposition::erbs`]
/// when choosing an empirical split for your data.
///
/// Optional reading: [logistic function](https://en.wikipedia.org/wiki/Logistic_function). These
/// articles explain the ideas; they are not scientific citations for this implementation.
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

/// Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use
/// it with an existing clearness index and the Orgill and Hollands model.
///
/// Orgill and Hollands (1977; source not read) diffuse fraction for `kt` in `[0, 1]`.
///
/// Returns `1 - 0.249 kt` below 0.35, `1.557 - 1.84 kt` through 0.75,
/// and `0.177` above 0.75. Breakpoints are compared in the input type.
///
/// # Usage
/// Use it when you have a clearness index and need only the diffuse fraction.
/// Common mistake: `kt` outside `[0, 1]` is an error, not a clamp.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite or out-of-range `clearness_index`,
/// or [`Error::NoValue`] for a nonfinite result.
///
/// # f32 rule
///
/// Computes in the caller's type, `f32` or `f64`. It evaluates a published coefficient set, but
/// its breakpoints are compared in the caller's type, so it does not yet compute in `f64` and
/// round once (owner decision D45); this is an open follow-up of finding F3.
///
/// # Examples
/// ```
/// use ricemath_solar::decomposition::orgill_hollands_diffuse_fraction;
/// assert_eq!(orgill_hollands_diffuse_fraction(0.0_f64).unwrap(), 1.0);
/// ```
///
/// # See also
/// - [`orgill_hollands`]: the full decomposition that uses this fraction.
/// - [`erbs_diffuse_fraction`]: the Erbs fraction.
///
/// Calculate the input with [`crate::decomposition::clearness_index`]. Use
/// [`crate::decomposition::orgill_hollands`] when you also need the component amounts.
///
/// Optional reading: [piecewise function](https://en.wikipedia.org/wiki/Piecewise). These articles
/// explain the ideas; they are not scientific citations for this implementation.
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

/// Splits measured sunlight on level ground into direct and scattered parts. Use it when you have
/// total sunlight but need both parts with the Orgill and Hollands model.
///
/// Orgill–Hollands decomposition of GHI (W/m²), with the input domains of [`erbs`].
///
/// Uses [`clearness_index`] and [`orgill_hollands_diffuse_fraction`]. Components use
/// the Erbs arithmetic and return all GHI as DHI at zenith >= 87 degrees.
///
/// # Usage
/// Use it to split GHI into DNI and DHI with the Orgill–Hollands fraction.
/// Common mistake: `zenith` is in degrees, not radians.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, in signature order,
/// or [`Error::NoValue`] for a nonfinite component.
///
/// # f32 rule
///
/// Computes in the caller's type, `f32` or `f64`. It evaluates a published coefficient set, but
/// its breakpoints are compared in the caller's type, so it does not yet compute in `f64` and
/// round once (owner decision D45); this is an open follow-up of finding F3.
///
/// # Examples
/// ```
/// use ricemath_solar::decomposition::orgill_hollands;
/// assert_eq!(orgill_hollands(500.0_f64, 89.0, 1361.0).unwrap().dni, 0.0);
/// ```
///
/// # See also
/// - [`orgill_hollands_diffuse_fraction`]: only the diffuse fraction.
/// - [`erbs`]: decomposition with the Erbs fraction.
///
/// This combines [`crate::decomposition::clearness_index`] and
/// [`crate::decomposition::orgill_hollands_diffuse_fraction`]. [`crate::decomposition::erbs`] and
/// [`crate::decomposition::boland`] provide alternative empirical splits.
///
/// Optional reading: [irradiance](https://en.wikipedia.org/wiki/Irradiance). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn orgill_hollands<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<Components<T>, Error> {
    let kt = clearness_index(ghi, zenith, dni_extra)?;
    let df = orgill_hollands_diffuse_fraction(kt)?;
    components(ghi, zenith, df)
}

/// Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing
/// measurement.
///
/// Direct normal irradiance `(ghi - dhi) / cos(zenith)`, in W/m².
///
/// # Usage
/// Supply finite nonnegative irradiances and zenith in `[0, 180]` degrees.
/// This closure has no Erbs cutoff at 87 degrees.
/// DHI must not exceed GHI; equal inputs give zero DNI below 90 degrees.
/// # Errors
/// Checks arguments in order; invalid inputs or `dhi > ghi` give [`Error::InvalidInput`].
/// Zenith at least 90 degrees or a nonfinite result gives [`Error::NoValue`].
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::decomposition::closure_dni(500.0, 100.0, 0.0), Ok(400.0));
/// ```
/// # References
///
/// Method: `docs/methods/decomposition.md#closure_dni`.
///
/// # See also
/// [`closure_ghi`] reconstructs GHI.
///
/// Use this when both measured horizontal components are available, instead of estimating a
/// scattered share with [`crate::decomposition::erbs`]. [`crate::decomposition::closure_ghi`]
/// performs the forward balance.
///
/// Optional reading: [projection](https://en.wikipedia.org/wiki/Vector_projection). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn closure_dni<T: Float>(ghi: T, dhi: T, zenith: T) -> Result<T, Error> {
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("dhi", dhi, T::ZERO, ghi)?;
    check_range("zenith", zenith, T::ZERO, T::from_f64(180.0))?;
    if zenith >= T::from_f64(90.0) {
        return Err(Error::NoValue {
            reason: "DNI closure requires zenith below 90 degrees",
        });
    }
    value((ghi - dhi) / zenith.radians().cos())
}

/// Finds total sunlight on level ground from direct and scattered light. Use it to combine the two
/// measured parts.
///
/// Global horizontal irradiance `dhi + dni * max(cos(zenith), 0)`, in W/m².
///
/// # Usage
/// Supply finite nonnegative irradiances and zenith in `[0, 180]` degrees.
/// # Errors
/// Invalid arguments, checked in order, give [`Error::InvalidInput`];
/// a nonfinite result gives [`Error::NoValue`].
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::decomposition::closure_ghi(400.0, 100.0, 0.0), Ok(500.0));
/// ```
/// # References
///
/// Method: `docs/methods/decomposition.md#closure_ghi`.
///
/// # See also
/// [`closure_dni`] and [`closure_dhi`] solve for the other components.
///
/// Use [`crate::decomposition::closure_dni`] or [`crate::decomposition::closure_dhi`] to solve the
/// same balance for another component. The resulting GHI can supply
/// [`crate::transposition::ground_diffuse`].
///
/// Optional reading: [irradiance](https://en.wikipedia.org/wiki/Irradiance). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn closure_ghi<T: Float>(dni: T, dhi: T, zenith: T) -> Result<T, Error> {
    check_range("dni", dni, T::ZERO, T::MAX)?;
    check_range("dhi", dhi, T::ZERO, T::MAX)?;
    check_range("zenith", zenith, T::ZERO, T::from_f64(180.0))?;
    value(dhi + dni * zenith.radians().cos().max(T::ZERO))
}

/// Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing
/// measurement.
///
/// Diffuse horizontal irradiance `ghi - dni * max(cos(zenith), 0)`, in W/m².
///
/// # Usage
/// Supply finite nonnegative irradiances and zenith in `[0, 180]` degrees.
/// # Errors
/// Invalid arguments, checked in order, give [`Error::InvalidInput`];
/// a negative or nonfinite result gives [`Error::NoValue`].
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::decomposition::closure_dhi(500.0, 400.0, 0.0), Ok(100.0));
/// ```
/// # References
///
/// Method: `docs/methods/decomposition.md#closure_dhi`.
///
/// # See also
/// [`closure_ghi`] reconstructs GHI.
///
/// This reverses the addition in [`crate::decomposition::closure_ghi`]. Supply its result to
/// [`crate::transposition::isotropic_sky_diffuse`] or
/// [`crate::transposition::hay_davies_sky_diffuse`].
///
/// Optional reading: [irradiance](https://en.wikipedia.org/wiki/Irradiance). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn closure_dhi<T: Float>(ghi: T, dni: T, zenith: T) -> Result<T, Error> {
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("dni", dni, T::ZERO, T::MAX)?;
    check_range("zenith", zenith, T::ZERO, T::from_f64(180.0))?;
    let dhi = ghi - dni * zenith.radians().cos().max(T::ZERO);
    if dhi < T::ZERO {
        return Err(Error::NoValue {
            reason: "closure gives negative diffuse irradiance",
        });
    }
    value(dhi)
}

/// Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce
/// sunlight.
///
/// Dimensionless `min(ghi / clearsky_ghi, max_index)`, or zero for zero clear-sky GHI.
///
/// # Usage
/// Supply finite nonnegative irradiances in W/m² and a finite positive cap.
/// The cap is checked even when clear-sky GHI is zero.
/// # Errors
/// Invalid arguments, checked in order, give [`Error::InvalidInput`];
/// a nonfinite result gives [`Error::NoValue`].
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::decomposition::clearsky_index(500.0, 1000.0, 2.0), Ok(0.5));
/// ```
/// # References
///
/// Method: `docs/methods/decomposition.md#clearsky_index`.
///
/// # See also
/// [`clearness_index`] instead normalizes by extraterrestrial irradiance.
///
/// Obtain the clear-sky reference from [`crate::clearsky::haurwitz_ghi`] or
/// [`crate::clearsky::ineichen_perez`]. Use [`crate::decomposition::clearness_index`] instead for
/// comparison with sunlight outside the atmosphere.
///
/// Optional reading: [dimensionless ratio](https://en.wikipedia.org/wiki/Dimensionless_quantity).
/// These articles explain the ideas; they are not scientific citations for this implementation.
pub fn clearsky_index<T: Float>(ghi: T, clearsky_ghi: T, max_index: T) -> Result<T, Error> {
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("clearsky_ghi", clearsky_ghi, T::ZERO, T::MAX)?;
    check_positive("max_index", max_index)?;
    value(if clearsky_ghi == T::ZERO {
        T::ZERO
    } else {
        (ghi / clearsky_ghi).min(max_index)
    })
}

mod uncertain_forms;
pub use uncertain_forms::{
    airmass_kasten1966_propagate, airmass_kasten1966_u, boland_diffuse_fraction_propagate,
    boland_diffuse_fraction_u, boland_propagate, boland_u, clearness_index_propagate,
    clearness_index_u, clearsky_index_propagate, clearsky_index_u, closure_dhi_propagate,
    closure_dhi_u, closure_dni_propagate, closure_dni_u, closure_ghi_propagate, closure_ghi_u,
    erbs_diffuse_fraction_propagate, erbs_diffuse_fraction_u, erbs_propagate, erbs_u,
    orgill_hollands_diffuse_fraction_propagate, orgill_hollands_diffuse_fraction_u,
    orgill_hollands_propagate, orgill_hollands_u,
};

/// Constants and fits of the DISC model: Maxwell, SERI/TR-215-3087 (1987), equations (3-3) and
/// (3-8) to (3-17). The first constant of `Knc` is 0.866: the scanned report prints 0.886, struck
/// out by hand and written as 0.866.
mod disc_fit {
    /// Horner evaluation, highest power first.
    pub(super) fn horner(c: &[f64], x: f64) -> f64 {
        c.iter().fold(0.0, |t, k| t * x + k)
    }

    /// Clear-sky transmittance `Knc` for air mass `am`.
    pub(super) fn knc(am: f64) -> f64 {
        horner(&[0.000_014, -0.000_653, 0.0121, -0.122, 0.866], am)
    }

    /// The correction `dKn` for clearness index `kt` and air mass `am`.
    pub(super) fn delta_kn(kt: f64, am: f64) -> f64 {
        let (a, b, c) = if kt <= 0.60 {
            (
                horner(&[-2.222, 2.286, -1.56, 0.512], kt),
                horner(&[0.962, 0.370], kt),
                horner(&[-2.048, 0.932, -0.280], kt),
            )
        } else {
            (
                horner(&[11.56, -27.49, 21.77, -5.743], kt),
                horner(&[31.90, 66.05, -118.5, 41.40], kt),
                horner(&[73.81, -222.0, 184.2, -47.01], kt),
            )
        };
        a + b * libm::exp(c * am)
    }

    /// `Kn = max(Knc - dKn, 0)` with the air mass capped at 12.
    pub(super) fn kn(kt: f64, am: f64) -> f64 {
        let am = am.min(12.0);
        (knc(am) - delta_kn(kt, am)).max(0.0)
    }
}

/// Estimates the relative air mass with the Kasten 1966 formula used by the DISC report. Use it
/// to get the air mass that you pass, after the pressure correction, to the DISC functions.
///
/// The dimensionless relative air mass `1 / (cos z + 0.15 (93.885 - z)^-1.253)`, `z` in degrees.
///
/// # Usage
///
/// `zenith` is the apparent zenith angle in degrees, finite and in `[0, 90)`. The result is at
/// least 1. Pass it through [`crate::absolute_air_mass`] before [`disc`]. It differs from
/// [`crate::relative_air_mass`] (Kasten and Young 1989).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite `zenith` or one outside `[0, 90)`.
/// Returns [`Error::NoValue`] if the result is nonfinite.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once to the caller's type (owner decision D45).
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::airmass_kasten1966;
/// let am = airmass_kasten1966(0.0_f64).unwrap();
/// assert!((am - 1.0).abs() < 0.01);
/// ```
///
/// # References
///
/// Method: `docs/methods/decomposition.md#airmass_kasten1966`.
/// - Maxwell (1987), A quasi-physical model for converting hourly global horizontal to direct normal insolation; formula; locator: eqs (3-3), (3-8) to (3-17); read: via via disc-request-text.
///
/// # See also
///
/// [`disc`] and [`disc_kn`] use this air mass.
///
/// Optional reading: [air mass](https://en.wikipedia.org/wiki/Air_mass_(solar_energy)). These articles
/// explain the ideas; they are not scientific citations for this implementation.
///
/// Source: Maxwell (1987), SERI/TR-215-3087.
pub fn airmass_kasten1966<T: Float>(zenith: T) -> Result<T, Error> {
    check_range("zenith", zenith, T::ZERO, T::from_f64(90.0))?;
    if zenith >= T::from_f64(90.0) {
        return Err(Error::InvalidInput {
            name: "zenith",
            reason: "must be below 90 degrees",
        });
    }
    let z = zenith.to_f64();
    let am = 1.0 / (libm::cos(Float::radians(z)) + 0.15 * libm::pow(93.885 - z, -1.253));
    value(T::from_f64(am))
}

/// Gives the DISC direct beam transmittance `Kn` from the clearness index and the air mass. Use it
/// when you need the transmittance and not the irradiance itself.
///
/// The dimensionless `Kn = Knc - dKn`, never below 0 (a negative result is set to 0).
///
/// # Usage
///
/// `kt` is the clearness index `GHI / (I0n cos Z)`, finite and in `[0, 1]`. `airmass` is the
/// absolute air mass, finite and greater than 0. The fit holds for air mass 1 to 12: a larger
/// value is set to 12. The coefficients change branch at `kt = 0.60` (`kt <= 0.60` uses the low
/// set). The step of `Kn` across 0.60 is shown in `docs/expansion/disc-direct-normal.md`.
/// `Knc` starts with 0.866; the scanned report prints 0.886 struck out and 0.866 by hand.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `kt`, `kt` outside `[0, 1]`, or nonfinite or
/// nonpositive `airmass`, checked in that order. Returns [`Error::NoValue`] if the result is
/// nonfinite.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once to the caller's type (owner decision D45).
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::disc_kn;
/// let kn = disc_kn(0.5_f64, 1.5).unwrap();
/// assert!(kn > 0.0 && kn < 1.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/decomposition.md#disc_kn`.
/// - Maxwell (1987), A quasi-physical model for converting hourly global horizontal to direct normal insolation; formula; locator: eqs (3-3), (3-8) to (3-17); read: via via disc-request-text.
///
/// # See also
///
/// [`disc`] applies `Kn` to `I0n`; [`clearness_index`] gives a clamped index.
///
/// Optional reading: [direct insolation](https://en.wikipedia.org/wiki/Solar_irradiance). These articles
/// explain the ideas; they are not scientific citations for this implementation.
///
/// Source: Maxwell (1987), SERI/TR-215-3087, eqs (3-3), (3-8) to (3-17).
/// Maxwell eqs above are the source.
pub fn disc_kn<T: Float>(kt: T, airmass: T) -> Result<T, Error> {
    check_range("kt", kt, T::ZERO, T::ONE)?;
    check_positive("airmass", airmass)?;
    value(T::from_f64(disc_fit::kn(kt.to_f64(), airmass.to_f64())))
}

/// Estimates direct normal irradiance from global horizontal irradiance with the DISC model. Use it
/// to split hourly GHI when you want a second model besides Erbs.
///
/// The direct normal irradiance in W/m², `I0n * Kn`, never below 0.
///
/// # Usage
///
/// `ghi` is finite and at least 0 (W/m²). `zenith` is in `[0, 90)` degrees. `i0_normal` is the
/// extraterrestrial normal irradiance (W/m²), finite and greater than 0. `airmass_absolute` is
/// finite and greater than 0; a value above 12 is set to 12. The clearness index
/// `GHI / (I0n cos Z)` above 1 is set to 1. `ghi = 0` gives 0 (a choice of this crate: the report
/// gives no rule). The result is not capped by `ghi / cos Z`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, negative `ghi`, `zenith` outside
/// `[0, 90)`, nonpositive `i0_normal` or nonpositive `airmass_absolute`, checked in argument
/// order. Returns [`Error::NoValue`] if the result is nonfinite.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once to the caller's type (owner decision D45).
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::disc;
/// let dni = disc(600.0_f64, 40.0, 1361.0, 1.3).unwrap();
/// assert!(dni > 0.0 && dni < 1361.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/decomposition.md#disc`.
/// - Maxwell (1987), A quasi-physical model for converting hourly global horizontal to direct normal insolation; formula; locator: eqs (3-3), (3-8) to (3-17); read: via via disc-request-text.
///
/// # See also
///
/// [`disc_kn`] gives the transmittance; [`airmass_kasten1966`] gives the air mass;
/// [`erbs`] is the other decomposition model.
///
/// Optional reading: [direct insolation](https://en.wikipedia.org/wiki/Solar_irradiance). These articles
/// explain the ideas; they are not scientific citations for this implementation.
///
/// Source: Maxwell (1987), SERI/TR-215-3087.
pub fn disc<T: Float>(ghi: T, zenith: T, i0_normal: T, airmass_absolute: T) -> Result<T, Error> {
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("zenith", zenith, T::ZERO, T::from_f64(90.0))?;
    if zenith >= T::from_f64(90.0) {
        return Err(Error::InvalidInput {
            name: "zenith",
            reason: "must be below 90 degrees",
        });
    }
    check_positive("i0_normal", i0_normal)?;
    check_positive("airmass_absolute", airmass_absolute)?;
    let (g, i0) = (ghi.to_f64(), i0_normal.to_f64());
    if g == 0.0 {
        return value(T::ZERO);
    }
    let kt = (g / (i0 * libm::cos(Float::radians(zenith.to_f64())))).min(1.0);
    value(T::from_f64(
        i0 * disc_fit::kn(kt, airmass_absolute.to_f64()),
    ))
}

#[rustfmt::skip]
#[path = "generated/decomposition.rs"]
mod forms;
pub use forms::*;
