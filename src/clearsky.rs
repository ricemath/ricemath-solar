//! Clear-sky irradiance: the Haurwitz model (global horizontal) and the Ineichen and Perez
//! model (global, direct normal and diffuse).
//!
//! Row `CLEAR-SKY`: replay and property tests are in `tests/clearsky.rs`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn haurwitz_ghi<T: Float>(zenith: T) -> Result<T, Error>
//! pub fn ineichen_perez<T: Float>(zenith: T, air_mass: T, linke_turbidity: T, altitude: T, dni_extra: T) -> Result<Components<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; `ineichen_perez` has one
//! row per field `ghi`, `dni`, `dhi` of [`crate::Components`].
//!
//! Inputs, checked in this order (`crate::error::check_range`, `check_positive`): `zenith`
//! (degrees, the apparent zenith angle) in `[0, 180]`; `air_mass` (absolute air mass) finite
//! and greater than 0; `linke_turbidity` in `[1, T::MAX]`; `altitude` (metres) in
//! `[-1000, 10000]`; `dni_extra` (W/m^2) finite and greater than 0.
//!
//! Method (keep the operation order: the fixture tolerances were measured for it,
//! `tools/oracle/formulas.py`; a decimal constant `c` is `T::from_f64(c)`):
//!
//! ```text
//! haurwitz_ghi: zenith >= 90: 0;  else cz = cos(radians(zenith)), 1098 * cz * exp(-0.059 / cz)
//!
//! ineichen_perez: zenith >= 90: all three 0. Else
//!   cz = cos(radians(zenith))
//!   fh1 = exp(-altitude / 8000);  fh2 = exp(-altitude / 1250)
//!   cg1 = 5.09e-5 * altitude + 0.868;  cg2 = 3.92e-5 * altitude + 0.0387
//!   tl1 = linke_turbidity - 1
//!   ghi  = cg1 * dni_extra * cz * exp(-(cg2 * air_mass * (fh1 + fh2 * tl1)))
//!   b    = 0.664 + 0.163 / fh1
//!   dni1 = b * dni_extra * exp(-(0.09 * air_mass * tl1))
//!   q    = (0.1 - 0.2 * exp(-linke_turbidity)) / (0.1 + 0.882 / fh1)
//!   dni2 = ghi * (1 - q) / cz
//!   dni2 <= dni1: dni = dni2, dhi = ghi * q
//!   else:         dni = dni1, dhi = ghi - dni1 * cz
//! ```
//!
//! The form `dhi = ghi * q` is the stable form of `ghi - dni2 * cz` (no cancellation). The
//! Perez enhancement factor is not in release 0.1. Each value goes through
//! `crate::error::value`.

use crate::error::{check_positive, check_range, value};
use crate::{Components, Error, Float};

/// Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is
/// available.
///
/// Haurwitz global horizontal irradiance in W/m².
///
/// # Usage
///
/// Use for a clear-sky GHI estimate from apparent `zenith` alone; use
/// [`crate::ineichen_perez`] when DNI and DHI or turbidity effects are needed.
/// `zenith` is finite in `[0, 180]` degrees, measured from vertical, not
/// from the horizon. Output is W/m²; zenith at least 90 degrees returns zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `zenith` or values outside
/// `[0, 180]`. Returns [`Error::NoValue`] if the computed GHI is nonfinite.
///
/// # f32 rule
///
/// Published `f64` coefficient set (owner decision D45): computes in `f64` and rounds the
/// result once to the caller's type.
///
/// # Examples
///
/// ```
/// use ricemath_solar::haurwitz_ghi;
/// assert_eq!(haurwitz_ghi(90.0_f64)?, 0.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`crate::ineichen_perez`] includes turbidity and returns three components;
/// [`crate::solar_position`] supplies apparent zenith for a site.
///
/// Use zenith from [`crate::position::solar_position`]. Choose [`crate::clearsky::ineichen_perez`]
/// when you have air clarity and need all three light components.
///
/// Optional reading: [solar irradiance](https://en.wikipedia.org/wiki/Solar_irradiance). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn haurwitz_ghi<T: Float>(zenith: T) -> Result<T, Error> {
    // D45: the published coefficients are evaluated in f64, then the result is
    // rounded once to the caller's type.
    value(T::from_f64(haurwitz_ghi_in_f64::<f64>(zenith.to_f64())?))
}

/// The method of [`haurwitz_ghi`], in the type it is called with.
fn haurwitz_ghi_in_f64<T: Float>(zenith: T) -> Result<T, Error> {
    check_range("zenith", zenith, T::ZERO, T::from_f64(180.0))?;
    if zenith >= T::from_f64(90.0) {
        return value(T::ZERO);
    }
    let cz = zenith.radians().cos();
    value(T::from_f64(1098.0) * cz * (-T::from_f64(0.059) / cz).exp())
}

/// Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height
/// and air clarity.
///
/// Ineichen-Perez clear-sky GHI, DNI and DHI in W/m², without Perez enhancement.
///
/// # Usage
///
/// Use for clear-sky GHI, DNI and DHI in W/m² without Perez enhancement;
/// use [`crate::haurwitz_ghi`] when only zenith and GHI are needed.
/// All inputs are finite: apparent `zenith` in `[0, 180]` degrees,
/// absolute `air_mass > 0`, dimensionless `linke_turbidity >= 1`,
/// `altitude` in `[-1000, 10000]` metres, and normal `dni_extra > 0` in W/m².
/// Use pressure-corrected absolute air mass, not relative air mass.
/// Zenith at least 90 degrees gives zero components, but all inputs must still be valid.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs or violations of the
/// Usage ranges, checked in argument order: `zenith`, `air_mass`,
/// `linke_turbidity`, `altitude`, then `dni_extra`. Returns [`Error::NoValue`]
/// if any computed component is nonfinite.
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
/// use ricemath_solar::ineichen_perez;
/// let c = ineichen_perez(90.0_f64, 1.0, 3.0, 0.0, 1361.0)?;
/// assert_eq!((c.ghi, c.dni, c.dhi), (0.0, 0.0, 0.0));
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`crate::haurwitz_ghi`] needs only zenith;
/// [`crate::absolute_air_mass`] corrects relative air mass for pressure;
/// [`crate::extraterrestrial_irradiance`] supplies normal extraterrestrial irradiance;
/// [`crate::erbs`] decomposes measured GHI instead.
///
/// Provide outside-air sunlight from [`crate::geometry::extraterrestrial_irradiance`] and
/// pressure-adjusted air mass from [`crate::geometry::absolute_air_mass`]. Use the components in
/// [`crate::transposition::hay_davies_sky_diffuse`] and [`crate::transposition::beam_component`].
///
/// Optional reading: [clear-sky irradiance](https://en.wikipedia.org/wiki/Solar_irradiance). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn ineichen_perez<T: Float>(
    zenith: T,
    air_mass: T,
    linke_turbidity: T,
    altitude: T,
    dni_extra: T,
) -> Result<Components<T>, Error> {
    check_range("zenith", zenith, T::ZERO, T::from_f64(180.0))?;
    check_positive("air_mass", air_mass)?;
    check_range("linke_turbidity", linke_turbidity, T::ONE, T::MAX)?;
    check_range(
        "altitude",
        altitude,
        T::from_f64(-1000.0),
        T::from_f64(10000.0),
    )?;
    check_positive("dni_extra", dni_extra)?;
    if zenith >= T::from_f64(90.0) {
        return Ok(Components {
            ghi: value(T::ZERO)?,
            dni: value(T::ZERO)?,
            dhi: value(T::ZERO)?,
        });
    }
    let cz = zenith.radians().cos();
    let fh1 = (-altitude / T::from_f64(8000.0)).exp();
    let fh2 = (-altitude / T::from_f64(1250.0)).exp();
    let cg1 = T::from_f64(5.09e-5) * altitude + T::from_f64(0.868);
    let cg2 = T::from_f64(3.92e-5) * altitude + T::from_f64(0.0387);
    let tl1 = linke_turbidity - T::ONE;
    let ghi = cg1 * dni_extra * cz * (-(cg2 * air_mass * (fh1 + fh2 * tl1))).exp();
    let b = T::from_f64(0.664) + T::from_f64(0.163) / fh1;
    let dni1 = b * dni_extra * (-(T::from_f64(0.09) * air_mass * tl1)).exp();
    let q = (T::from_f64(0.1) - T::from_f64(0.2) * (-linke_turbidity).exp())
        / (T::from_f64(0.1) + T::from_f64(0.882) / fh1);
    let dni2 = ghi * (T::ONE - q) / cz;
    let (dni, dhi) = if dni2 <= dni1 {
        (dni2, ghi * q)
    } else {
        (dni1, ghi - dni1 * cz)
    };
    Ok(Components {
        ghi: value(ghi)?,
        dni: value(dni)?,
        dhi: value(dhi)?,
    })
}

mod uncertain_forms;
pub use uncertain_forms::{ineichen_perez_propagate, ineichen_perez_u};

use crate::uncertain::{
    Correlation, Measured, Propagated, Spec, Uncertain, UncertainError, Warning, assemble,
};

const HAURWITZ_GHI_SPEC: Spec<1> = Spec {
    names: ["zenith"],
    ranges: [(Some(0.0), Some(180.0))],
};

/// The partial derivative of [`haurwitz_ghi`] with respect to `zenith` (0 at and above 90 degrees).
fn haurwitz_ghi_gradient<T: Float>(values: &[T; 1]) -> [f64; 1] {
    let z = values[0].to_f64();
    if z >= 90.0 {
        return [0.0];
    }
    let rad = z.to_radians();
    let cz = rad.cos();
    let e = (-0.059 / cz).exp();
    [1098.0 * e * (1.0 + 0.059 / cz) * (-rad.sin()) * core::f64::consts::PI / 180.0]
}

/// Calculates `haurwitz_ghi` for a number with an uncertainty. Use it to get the result and its
/// standard deviation when the zenith is a measured value.
///
/// # Usage
///
/// The value has the same bits as the plain call. At 90 degrees the formula changes to 0; the
/// step there is 0 and both slopes are 0, so this seam is a corner: a nominal zenith within 2
/// standard deviations of 90, 0 or 180 gives the full result with a near-limit warning.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`haurwitz_ghi`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::clearsky::{haurwitz_ghi, haurwitz_ghi_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = haurwitz_ghi(30.0)?;
/// let r = haurwitz_ghi_u(Measured::new(30.0, 0.5)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`haurwitz_ghi`] is the plain call; [`haurwitz_ghi_propagate`] is the other uncertain form.
pub fn haurwitz_ghi_u<T: Float>(zenith: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let r = haurwitz_ghi_propagate(&[zenith.value], &[zenith.std_dev], None)?;
    Ok(r.into_uncertain())
}

/// Calculates `haurwitz_ghi` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`haurwitz_ghi`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::clearsky::haurwitz_ghi_propagate;
/// let r = haurwitz_ghi_propagate(&[30.0], &[0.5], None)?;
/// assert!(r.gradient[0] < 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`haurwitz_ghi`] is the plain call; [`haurwitz_ghi_u`] is the other uncertain form.
pub fn haurwitz_ghi_propagate<T: Float>(
    values: &[T; 1],
    std_devs: &[T; 1],
    correlation: Correlation<'_, T, 1>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let mut r = assemble(
        &HAURWITZ_GHI_SPEC,
        haurwitz_ghi(values[0]),
        values,
        std_devs,
        correlation,
        haurwitz_ghi_gradient(values),
        true,
    )?;
    // The seam at 90 degrees is a corner (step 0, both slopes 0): near-limit warning within 2 sd.
    let (z, sd) = (values[0].to_f64(), std_devs[0].to_f64());
    if r.warning.is_none() && sd > 0.0 && (z - 90.0).abs() <= 2.0 * sd {
        r.warning = Some(Warning::NearLimit { input: "zenith" });
    }
    Ok(r)
}
