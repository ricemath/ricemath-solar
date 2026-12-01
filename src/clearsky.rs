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

/// Haurwitz global horizontal irradiance in W/m².
///
/// For apparent zenith `z` in degrees, returns `1098 cos(z) exp(-0.059 / cos(z))`
/// below 90 degrees and zero at 90 degrees and above. `zenith` must be finite
/// and in `[0, 180]`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid zenith and [`Error::NoValue`]
/// if the result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// let ghi = ricemath_solar::clearsky::haurwitz_ghi(0.0_f64)?;
/// assert!((1035.0..1036.0).contains(&ghi));
/// assert_eq!(ricemath_solar::clearsky::haurwitz_ghi(90.0_f64)?, 0.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn haurwitz_ghi<T: Float>(zenith: T) -> Result<T, Error> {
    check_range("zenith", zenith, T::ZERO, T::from_f64(180.0))?;
    if zenith >= T::from_f64(90.0) {
        return value(T::ZERO);
    }
    let cz = zenith.radians().cos();
    value(T::from_f64(1098.0) * cz * (-T::from_f64(0.059) / cz).exp())
}

/// Ineichen-Perez clear-sky GHI, DNI and DHI in W/m², without Perez enhancement.
///
/// Uses `GHI = cg1 dni_extra cos(z) exp(-cg2 air_mass (fh1 + fh2 (TL - 1)))`,
/// with altitude factors defined in the module method. DNI is the smaller of
/// the direct-beam estimate and `GHI (1 - q) / cos(z)`. DHI uses `GHI q` in
/// the latter branch, otherwise `GHI - DNI cos(z)`.
///
/// Inputs are checked in argument order: apparent `zenith` in `[0, 180]` degrees,
/// absolute `air_mass > 0`, dimensionless `linke_turbidity >= 1`, `altitude` in
/// `[-1000, 10000]` metres and extraterrestrial normal irradiance `dni_extra > 0`
/// in W/m². All inputs must be finite. All components are zero for zenith at
/// least 90 degrees, after input validation.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid input and
/// [`Error::NoValue`] if any output component is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// let c = ricemath_solar::clearsky::ineichen_perez(90.0_f64, 1.0, 3.0, 0.0, 1361.0)?;
/// assert_eq!((c.ghi, c.dni, c.dhi), (0.0, 0.0, 0.0));
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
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
