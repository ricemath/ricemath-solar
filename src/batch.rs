//! Slice APIs with scalar lane results and length validation before writes.
//! Inputs use the units and ranges of the corresponding scalar functions.

mod kernel;

use crate::{Error, Float};
use core::fmt;

/// A slice length differs from the first input length.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BatchError {
    /// The mismatched argument, or `out` for the output slice.
    pub name: &'static str,
    /// The length of the first input slice.
    pub expected: usize,
    /// The length of the mismatched slice.
    pub actual: usize,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} length is {}, expected {}",
            self.name, self.actual, self.expected
        )
    }
}

impl core::error::Error for BatchError {}

fn lengths(expected: usize, inputs: &[(&'static str, usize)]) -> Result<(), BatchError> {
    for &(name, actual) in inputs {
        if actual != expected {
            return Err(BatchError {
                name,
                expected,
                actual,
            });
        }
    }
    Ok(())
}

/// Compute pressure-corrected air mass for each lane.
/// Each output has the same bits or error as [`crate::absolute_air_mass`].
///
/// # Usage
/// Pass equally sized input slices and a result slice. Units and ranges match
/// [`crate::absolute_air_mass`]. Empty slices are valid.
///
/// # f32 rule
/// Computes each lane in the caller's type, in the scalar operation order.
///
/// # See also
/// [`crate::absolute_air_mass`] evaluates one lane; [`batch_kernel`] names the backend.
///
/// # Errors
/// Returns [`BatchError`] for unequal lengths, without writes. Input errors
/// and nonfinite results are stored per lane as [`Error`].
///
/// # Examples
/// ```
/// use ricemath_solar::absolute_air_mass_batch;
/// let mut out = [Ok(0.0_f64)];
/// absolute_air_mass_batch(&[2.0], &[101_325.0], &mut out)?;
/// assert_eq!(out, [Ok(2.0)]);
/// # Ok::<(), ricemath_solar::BatchError>(())
/// ```
pub fn absolute_air_mass_batch<T: Float>(
    relative_air_mass: &[T],
    pressure: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    lengths(
        relative_air_mass.len(),
        &[("pressure", pressure.len()), ("out", out.len())],
    )?;
    kernel::run(
        out,
        relative_air_mass
            .iter()
            .zip(pressure)
            .map(|(&a, &p)| crate::absolute_air_mass(a, p)),
    );
    Ok(())
}

/// Compute the Erbs diffuse fraction for each lane.
/// Each output has the same bits or error as [`crate::erbs_diffuse_fraction`].
///
/// # Usage
/// Pass equally sized input slices and a result slice. Units and ranges match
/// [`crate::erbs_diffuse_fraction`]. Empty slices are valid.
///
/// # f32 rule
/// Computes each lane in the caller's type, in the scalar operation order.
///
/// # See also
/// [`crate::erbs_diffuse_fraction`] evaluates one lane; [`batch_kernel`] names the backend.
///
/// # Errors
/// Returns [`BatchError`] for unequal lengths, without writes. Invalid inputs
/// are stored per lane as [`Error`].
///
/// # Examples
/// ```
/// use ricemath_solar::erbs_diffuse_fraction_batch;
/// let mut out = [Ok(0.0_f32)];
/// erbs_diffuse_fraction_batch(&[0.0], &mut out)?;
/// assert_eq!(out, [Ok(1.0)]);
/// # Ok::<(), ricemath_solar::BatchError>(())
/// ```
pub fn erbs_diffuse_fraction_batch<T: Float>(
    clearness_index: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    lengths(clearness_index.len(), &[("out", out.len())])?;
    kernel::run(
        out,
        clearness_index
            .iter()
            .map(|&a| crate::erbs_diffuse_fraction(a)),
    );
    Ok(())
}

/// Compute Faiman temperature for each lane.
/// Each output has the same bits or error as [`crate::faiman_temperature`].
///
/// # Usage
/// Pass equally sized input slices and a result slice. Units and ranges match
/// [`crate::faiman_temperature`]. Empty slices are valid.
///
/// # f32 rule
/// Computes each lane in the caller's type, in the scalar operation order.
///
/// # See also
/// [`crate::faiman_temperature`] evaluates one lane; [`batch_kernel`] names the backend.
///
/// # Errors
/// Returns [`BatchError`] for unequal lengths, without writes. Input errors
/// and nonfinite results are stored per lane as [`Error`].
///
/// # Examples
/// ```
/// use ricemath_solar::faiman_temperature_batch;
/// let mut out = [Ok(0.0_f64)];
/// faiman_temperature_batch(&[1000.0], &[25.0], &[0.0], &[25.0], &[6.84], &mut out)?;
/// assert_eq!(out, [Ok(65.0)]);
/// # Ok::<(), ricemath_solar::BatchError>(())
/// ```
pub fn faiman_temperature_batch<T: Float>(
    poa_global: &[T],
    temp_air: &[T],
    wind_speed: &[T],
    u0: &[T],
    u1: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    lengths(
        poa_global.len(),
        &[
            ("temp_air", temp_air.len()),
            ("wind_speed", wind_speed.len()),
            ("u0", u0.len()),
            ("u1", u1.len()),
            ("out", out.len()),
        ],
    )?;
    let lanes = poa_global
        .iter()
        .zip(temp_air)
        .zip(wind_speed)
        .zip(u0)
        .zip(u1)
        .map(|((((&p, &t), &w), &u0), &u1)| crate::faiman_temperature(p, t, w, u0, u1));
    kernel::run(out, lanes);
    Ok(())
}

/// Return the active batch kernel name.
///
/// # Usage
/// Use to identify the backend. This version always returns `"scalar"`.
///
/// # See also
/// [`absolute_air_mass_batch`] evaluates slices with this backend.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::batch_kernel(), "scalar");
/// ```
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}
