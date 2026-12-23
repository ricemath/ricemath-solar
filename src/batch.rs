//! Batch functions: slices in, slices out.
//!
//! Each `<name>_batch` function gives, for each lane, the bits or the error of the scalar
//! function `<name>` on that lane. The functions work in chunks of at most 64 lanes on the
//! stack and allocate nothing. A wrong slice length gives a [`BatchError`] and writes nothing.

mod kernel;

use core::fmt;

use crate::cell_temperature::{faiman_temperature, pvsyst_temperature, ross_temperature};
use crate::error::Error;
use crate::float::Float;

#[cfg(all(feature = "simd", feature = "std"))]
pub use crate::simd::force_scalar_kernel;
pub use kernel::batch_kernel;

#[derive(Clone, Copy)]
pub(crate) enum Thermal<T> {
    Faiman(T, T),
    Pvsyst([T; 4]),
    Ross(T),
}

/// Why a batch function did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice has the wrong length.
    LengthMismatch {
        /// The name of the argument.
        name: &'static str,
        /// The length of the first input slice.
        expected: usize,
        /// The length of the slice in `name`.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LengthMismatch {
            name,
            expected,
            found,
        } = self;
        write!(f, "length of {name} is {found}, expected {expected}")
    }
}

impl core::error::Error for BatchError {}

fn same_len(first: usize, name: &'static str, found: usize) -> Result<(), BatchError> {
    if first == found {
        return Ok(());
    }
    Err(BatchError::LengthMismatch {
        name,
        expected: first,
        found,
    })
}

/// Estimates how hot panels get for several sunlight and weather records. Use it to apply the
/// Faiman heating and wind-cooling model to equal-length input slices.
///
/// Batch of [`faiman_temperature`]: one result for each lane of the three input slices.
///
/// # Usage
///
/// Use it to compute many cell temperatures in one call, from slices of equal length.
///
/// # Errors
///
/// Returns [`BatchError::LengthMismatch`] if `temp_air`, `wind_speed` or `out` has not the
/// length of `poa_global`; nothing is written then. A lane that the scalar function rejects
/// holds its [`Error`] in `out`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::batch::faiman_temperature_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// faiman_temperature_batch(&[1000.0], &[25.0], &[0.0], (25.0, 6.84), &mut out)?;
/// assert_eq!(out[0], Ok(65.0));
/// # Ok::<(), ricemath_solar::batch::BatchError>(())
/// ```
///
/// # See also
///
/// [`faiman_temperature`] is the scalar function.
///
/// Use [`crate::cell_temperature::faiman_temperature`] for one record and the coefficient meanings.
/// [`crate::batch::pvsyst_temperature_batch`] offers another batch temperature model.
///
/// Optional reading: [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
/// These articles explain the ideas; they are not scientific citations for this implementation.
pub fn faiman_temperature_batch<T: Float>(
    poa_global: &[T],
    temp_air: &[T],
    wind_speed: &[T],
    (u0, u1): (T, T),
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    let n = poa_global.len();
    same_len(n, "temp_air", temp_air.len())?;
    same_len(n, "wind_speed", wind_speed.len())?;
    same_len(n, "out", out.len())?;
    kernel::map3(
        poa_global,
        temp_air,
        wind_speed,
        out,
        Thermal::Faiman(u0, u1),
        |p, t, w| faiman_temperature(p, t, w, u0, u1),
    );
    Ok(())
}

/// Estimates cell temperatures for several sunlight and weather records. Use it to apply the `PVsyst`
/// heat balance with shared coefficients to equal-length input slices.
///
/// Batch of [`pvsyst_temperature`]: one result for each lane of the three input slices.
/// `params` is `[u_c, u_v, module_efficiency, alpha_absorption]`.
///
/// # Usage
///
/// Use it to compute many cell temperatures in one call, from slices of equal length.
///
/// # Errors
///
/// Returns [`BatchError::LengthMismatch`] if `temp_air`, `wind_speed` or `out` has not the
/// length of `poa_global`; nothing is written then. A lane that the scalar function rejects
/// holds its [`Error`] in `out`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::batch::pvsyst_temperature_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// pvsyst_temperature_batch(&[0.0], &[25.0], &[2.0], [29.0, 0.0, 0.1, 0.9], &mut out)?;
/// assert_eq!(out[0], Ok(25.0));
/// # Ok::<(), ricemath_solar::batch::BatchError>(())
/// ```
///
/// # See also
///
/// [`pvsyst_temperature`] is the scalar function.
///
/// Use [`crate::cell_temperature::pvsyst_temperature`] for one record and the coefficient meanings.
/// [`crate::batch::faiman_temperature_batch`] offers another batch temperature model.
///
/// Optional reading: [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
/// These articles explain the ideas; they are not scientific citations for this implementation.
pub fn pvsyst_temperature_batch<T: Float>(
    poa_global: &[T],
    temp_air: &[T],
    wind_speed: &[T],
    params: [T; 4],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    let n = poa_global.len();
    same_len(n, "temp_air", temp_air.len())?;
    same_len(n, "wind_speed", wind_speed.len())?;
    same_len(n, "out", out.len())?;
    let [u_c, u_v, efficiency, alpha] = params;
    kernel::map3(
        poa_global,
        temp_air,
        wind_speed,
        out,
        Thermal::Pvsyst(params),
        |p, t, w| pvsyst_temperature(p, t, w, u_c, u_v, efficiency, alpha),
    );
    Ok(())
}

/// Estimates cell temperatures for several sunlight records. Use it to apply the Ross panel
/// temperature rating to equal-length input slices.
///
/// Batch of [`ross_temperature`]: one result for each lane of the two input slices.
///
/// # Usage
///
/// Use it to compute many cell temperatures in one call, from slices of equal length.
///
/// # Errors
///
/// Returns [`BatchError::LengthMismatch`] if `temp_air` or `out` has not the length of
/// `poa_global`; nothing is written then. A lane that the scalar function rejects holds its
/// [`Error`] in `out`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::batch::ross_temperature_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// ross_temperature_batch(&[800.0], &[25.0], 45.0, &mut out)?;
/// assert_eq!(out[0], Ok(50.0));
/// # Ok::<(), ricemath_solar::batch::BatchError>(())
/// ```
///
/// # See also
///
/// [`ross_temperature`] is the scalar function.
///
/// Use [`crate::cell_temperature::ross_temperature`] for one record and the coefficient meanings.
/// [`crate::batch::faiman_temperature_batch`] offers another batch temperature model.
///
/// Optional reading: [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
/// These articles explain the ideas; they are not scientific citations for this implementation.
pub fn ross_temperature_batch<T: Float>(
    poa_global: &[T],
    temp_air: &[T],
    noct: T,
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    let n = poa_global.len();
    same_len(n, "temp_air", temp_air.len())?;
    same_len(n, "out", out.len())?;
    kernel::map3(
        poa_global,
        temp_air,
        poa_global,
        out,
        Thermal::Ross(noct),
        |p, t, _| ross_temperature(p, t, noct),
    );
    Ok(())
}
