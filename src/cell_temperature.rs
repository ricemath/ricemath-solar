//! Module and cell temperature of photovoltaic modules: the Sandia, Faiman and `PVsyst`
//! models.
//!
//! Implemented for `f32` and `f64`; replay and property tests are in
//! `tests/cell_temperature.rs`, with the specification in `spec/cell_temperature.yaml`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn sandia_module_temperature<T: Float>(poa_global: T, temp_air: T, wind_speed: T, a: T, b: T) -> Result<T, Error>
//! pub fn sandia_cell_temperature<T: Float>(poa_global: T, temp_air: T, wind_speed: T, a: T, b: T, delta_t: T) -> Result<T, Error>
//! pub fn faiman_temperature<T: Float>(poa_global: T, temp_air: T, wind_speed: T, u0: T, u1: T) -> Result<T, Error>
//! pub fn pvsyst_temperature<T: Float>(poa_global: T, temp_air: T, wind_speed: T, u_c: T, u_v: T, module_efficiency: T, alpha_absorption: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Units: irradiance in W/m^2, temperatures in degrees Celsius, wind speed in m/s; the model
//! parameters come from the caller (this crate holds no parameter table). Inputs, checked in
//! the order of the arguments: `poa_global` in `[0, T::MAX]`; `temp_air`, `a`, `b`,
//! `delta_t` finite; `wind_speed` in `[0, T::MAX]`; `u0`, `u_c` finite and greater than 0;
//! `u1`, `u_v` in `[0, T::MAX]`; `module_efficiency` in `[0, 1)`; `alpha_absorption` in
//! `[0, 1]`.
//!
//! Method (keep the operation order: the fixture tolerances were measured for it,
//! `tools/oracle/formulas.py`):
//!
//! ```text
//! sandia_module_temperature: poa_global * exp(a + b * wind_speed) + temp_air
//! sandia_cell_temperature:   sandia_module_temperature(..) + poa_global / 1000 * delta_t
//! faiman_temperature:        temp_air + poa_global / (u0 + u1 * wind_speed)
//! pvsyst_temperature:        temp_air + poa_global * alpha_absorption * (1 - module_efficiency)
//!                                       / (u_c + u_v * wind_speed)
//! ```
//!
//! (`a * b * c / d` is `((a * b) * c) / d`.) Each value goes through `crate::error::value`.

use crate::error::{check_finite, check_half_open, check_positive, check_range, value};
use crate::{Error, Float};

/// Sandia module temperature: `poa_global * exp(a + b * wind_speed) + temp_air`.
///
/// Irradiance is in W/m², air and module temperatures in °C, and wind speed in m/s.
/// Irradiance and wind speed must be finite and nonnegative; `temp_air`, `a` and
/// `b` must be finite. The caller supplies the empirical coefficients.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, in argument
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
/// ```
/// use ricemath_solar::cell_temperature::sandia_module_temperature;
/// assert_eq!(sandia_module_temperature(0.0_f64, 25.0, 2.0, -3.56, -0.075)?, 25.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn sandia_module_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    wind_speed: T,
    a: T,
    b: T,
) -> Result<T, Error> {
    check_range("poa_global", poa_global, T::ZERO, T::MAX)?;
    check_finite("temp_air", temp_air)?;
    check_range("wind_speed", wind_speed, T::ZERO, T::MAX)?;
    check_finite("a", a)?;
    check_finite("b", b)?;
    value(poa_global * (a + b * wind_speed).exp() + temp_air)
}

/// Sandia cell temperature: module temperature plus `poa_global / 1000 * delta_t`.
///
/// Irradiance is in W/m², temperatures and the reference cell-module difference
/// `delta_t` in °C, and wind speed in m/s. Irradiance and wind speed must be finite
/// and nonnegative; `temp_air`, `a`, `b` and `delta_t` must be finite.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, in argument
/// order, or [`Error::NoValue`] if the module or cell temperature is not finite.
///
/// # Examples
/// ```
/// use ricemath_solar::cell_temperature::sandia_cell_temperature;
/// assert_eq!(sandia_cell_temperature(0.0_f64, 25.0, 2.0, -3.56, -0.075, 3.0)?, 25.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn sandia_cell_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    wind_speed: T,
    a: T,
    b: T,
    delta_t: T,
) -> Result<T, Error> {
    check_range("poa_global", poa_global, T::ZERO, T::MAX)?;
    check_finite("temp_air", temp_air)?;
    check_range("wind_speed", wind_speed, T::ZERO, T::MAX)?;
    check_finite("a", a)?;
    check_finite("b", b)?;
    check_finite("delta_t", delta_t)?;
    let module = sandia_module_temperature(poa_global, temp_air, wind_speed, a, b)?;
    value(module + poa_global / T::from_f64(1000.0) * delta_t)
}

/// Faiman temperature: `temp_air + poa_global / (u0 + u1 * wind_speed)`.
///
/// Irradiance is in W/m², temperatures in °C, wind speed in m/s, `u0` in
/// W/(m²·K), and `u1` in W/(m²·K) per m/s. All inputs must be finite;
/// irradiance, wind speed and `u1` must be nonnegative, and `u0` positive.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, in argument
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
/// ```
/// use ricemath_solar::cell_temperature::faiman_temperature;
/// assert_eq!(faiman_temperature(1000.0_f64, 25.0, 0.0, 25.0, 6.84)?, 65.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn faiman_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    wind_speed: T,
    u0: T,
    u1: T,
) -> Result<T, Error> {
    check_range("poa_global", poa_global, T::ZERO, T::MAX)?;
    check_finite("temp_air", temp_air)?;
    check_range("wind_speed", wind_speed, T::ZERO, T::MAX)?;
    check_positive("u0", u0)?;
    check_range("u1", u1, T::ZERO, T::MAX)?;
    value(temp_air + poa_global / (u0 + u1 * wind_speed))
}

/// `PVsyst` temperature: `temp_air + poa_global * alpha_absorption *
/// (1 - module_efficiency) / (u_c + u_v * wind_speed)`.
///
/// Irradiance is in W/m², temperatures in °C, wind speed in m/s, `u_c` in
/// W/(m²·K), and `u_v` in W/(m²·K) per m/s. All inputs must be finite;
/// irradiance, wind speed and `u_v` must be nonnegative, and `u_c` positive.
/// The dimensionless efficiency must be in `[0, 1)` and absorption in `[0, 1]`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, in argument
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
/// ```
/// use ricemath_solar::cell_temperature::pvsyst_temperature;
/// assert_eq!(pvsyst_temperature(0.0_f64, 25.0, 2.0, 29.0, 0.0, 0.1, 0.9)?, 25.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn pvsyst_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    wind_speed: T,
    u_c: T,
    u_v: T,
    module_efficiency: T,
    alpha_absorption: T,
) -> Result<T, Error> {
    check_range("poa_global", poa_global, T::ZERO, T::MAX)?;
    check_finite("temp_air", temp_air)?;
    check_range("wind_speed", wind_speed, T::ZERO, T::MAX)?;
    check_positive("u_c", u_c)?;
    check_range("u_v", u_v, T::ZERO, T::MAX)?;
    check_half_open("module_efficiency", module_efficiency, T::ZERO, T::ONE)?;
    check_range("alpha_absorption", alpha_absorption, T::ZERO, T::ONE)?;
    value(
        temp_air
            + poa_global * alpha_absorption * (T::ONE - module_efficiency)
                / (u_c + u_v * wind_speed),
    )
}
