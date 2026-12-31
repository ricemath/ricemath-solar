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

/// Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating
/// and wind cooling.
///
/// Sandia module temperature: `poa_global * exp(a + b * wind_speed) + temp_air`.
///
/// # Usage
///
/// Use with caller-supplied Sandia coefficients to estimate module temperature;
/// use [`crate::sandia_cell_temperature`] for the cell temperature instead.
/// `poa_global` is finite and nonnegative in W/m²; `temp_air` is finite in °C.
/// `wind_speed` is finite and nonnegative in m/s; empirical `a` and `b` are finite
/// (`a` is dimensionless, `b` multiplies wind speed to give a dimensionless exponent).
/// Supply plane-of-array irradiance, rather than horizontal irradiance.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, negative `poa_global` or
/// negative `wind_speed`, checked in argument order. Returns [`Error::NoValue`]
/// if the computed temperature is nonfinite (for example, exponential overflow).
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::sandia_module_temperature;
/// assert_eq!(sandia_module_temperature(0.0_f64, 25.0, 2.0, -3.56, -0.075)?, 25.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`crate::sandia_cell_temperature`] adds cell heating;
/// [`crate::faiman_temperature`] uses heat-loss coefficients instead.
///
/// Use panel sunlight formed from [`crate::transposition::beam_component`],
/// [`crate::transposition::isotropic_sky_diffuse`] and [`crate::transposition::ground_diffuse`].
/// [`crate::cell_temperature::sandia_cell_temperature`] adds the cell-to-module temperature
/// difference.
///
/// Optional reading: [exponential](https://en.wikipedia.org/wiki/Exponential_function). These
/// articles explain the ideas; they are not scientific citations for this implementation.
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

/// Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight
/// heating and wind cooling.
///
/// Sandia cell temperature: module temperature plus `poa_global / 1000 * delta_t`.
///
/// # Usage
///
/// Use with caller-supplied Sandia coefficients to estimate cell temperature;
/// use [`crate::sandia_module_temperature`] for the module surface instead.
/// `poa_global` (W/m²) and `wind_speed` (m/s) are finite and nonnegative;
/// `temp_air` (°C), `a`, `b` and `delta_t` are finite. `a` is dimensionless;
/// `b` multiplies wind speed to give a dimensionless exponent.
/// `delta_t` is the cell-minus-module difference in °C at 1000 W/m²,
/// not the time correction used by the solar position functions.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, negative `poa_global` or
/// negative `wind_speed`, checked in argument order. Returns [`Error::NoValue`]
/// if either the module or cell temperature is nonfinite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::sandia_cell_temperature;
/// assert_eq!(sandia_cell_temperature(0.0_f64, 25.0, 2.0, -3.56, -0.075, 3.0)?, 25.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`crate::sandia_module_temperature`] omits the cell correction;
/// [`crate::pvsyst_temperature`] uses absorption and efficiency inputs.
///
/// This calls [`crate::cell_temperature::sandia_module_temperature`] internally. Compare with
/// [`crate::cell_temperature::pvsyst_temperature`] when you have heat-loss and efficiency
/// parameters instead of Sandia coefficients.
///
/// Optional reading: [photovoltaic module](https://en.wikipedia.org/wiki/Solar_panel). These
/// articles explain the ideas; they are not scientific citations for this implementation.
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

/// Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and
/// wind cooling.
///
/// Faiman temperature: `temp_air + poa_global / (u0 + u1 * wind_speed)`.
///
/// # Usage
///
/// Use when heat-loss coefficients are available; use
/// [`crate::sandia_module_temperature`] for Sandia exponential coefficients.
/// All inputs are finite: `poa_global >= 0` in W/m², `temp_air` in °C,
/// `wind_speed >= 0` in m/s, `u0 > 0` in W/(m²·K), and `u1 >= 0` in
/// W/(m²·K) per m/s. Supply plane-of-array irradiance.
/// Zero wind is valid, but a zero still-air coefficient `u0` is not.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, negative `poa_global`,
/// `wind_speed` or `u1`, or nonpositive `u0`, checked in argument order.
/// Returns [`Error::NoValue`] if the computed temperature is nonfinite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::faiman_temperature;
/// assert_eq!(faiman_temperature(1000.0_f64, 25.0, 0.0, 25.0, 6.84)?, 65.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/cell_temperature.md#faiman_temperature` (derived in this repository).
/// - Faiman (2008), Assessing the outdoor operating temperature of photovoltaic modules; see-also; locator: missing; read: none.
///
/// # See also
///
/// [`crate::pvsyst_temperature`] accounts for absorption and module efficiency;
/// [`crate::sandia_module_temperature`] uses an exponential wind model.
///
/// Use panel light assembled from [`crate::transposition::beam_component`] and the sky and ground
/// terms. [`crate::cell_temperature::pvsyst_temperature`] also accounts for absorbed light and
/// electrical conversion, and [`crate::batch::faiman_temperature_batch`] handles several records.
///
/// Optional reading: [heat transfer](https://en.wikipedia.org/wiki/Heat_transfer). These articles
/// explain the ideas; they are not scientific citations for this implementation.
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

/// Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight
/// heating and wind cooling.
///
/// `PVsyst` temperature: `temp_air + poa_global * alpha_absorption *
/// (1 - module_efficiency) / (u_c + u_v * wind_speed)`.
///
/// # Usage
///
/// Use for a thermal balance with absorption and electrical efficiency;
/// use [`crate::faiman_temperature`] for a simpler heat-loss model.
/// All inputs are finite: `poa_global >= 0` in W/m², `temp_air` in °C,
/// `wind_speed >= 0` in m/s, `u_c > 0` in W/(m²·K), and `u_v >= 0` in
/// W/(m²·K) per m/s. Dimensionless `module_efficiency` is in `[0, 1)`
/// and `alpha_absorption` in `[0, 1]`. Supply fractions, not percentages;
/// efficiency equal to 1 is invalid.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, negative irradiance,
/// wind speed or `u_v`, nonpositive `u_c`, efficiency outside `[0, 1)`, or
/// absorption outside `[0, 1]`, checked in argument order. Returns
/// [`Error::NoValue`] if the computed temperature is nonfinite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::pvsyst_temperature;
/// assert_eq!(pvsyst_temperature(0.0_f64, 25.0, 2.0, 29.0, 0.0, 0.1, 0.9)?, 25.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/cell_temperature.md#pvsyst_temperature` (derived in this repository).
///
/// # See also
///
/// [`crate::faiman_temperature`] omits explicit absorption and efficiency;
/// [`crate::sandia_cell_temperature`] uses a Sandia cell correction.
///
/// [`crate::cell_temperature::faiman_temperature`] offers a simpler heat-loss model. Use
/// [`crate::batch::pvsyst_temperature_batch`] for several records with shared coefficients.
///
/// Optional reading: [heat transfer](https://en.wikipedia.org/wiki/Heat_transfer). These articles
/// explain the ideas; they are not scientific citations for this implementation.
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

/// Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight
/// heating with a panel temperature rating.
///
/// Ross cell temperature: `temp_air + (noct - 20) / 800 * poa_global`.
///
/// # Usage
///
/// Use nominal operating cell temperature and plane-of-array irradiance to estimate cell temperature.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite values, negative irradiance, or `noct <= 20`.
/// Returns [`Error::NoValue`] if the result is not finite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::ross_temperature;
/// assert_eq!(ross_temperature(800.0_f64, 25.0, 45.0)?, 50.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/cell_temperature.md#ross_temperature` (derived in this repository).
///
/// # See also
///
/// [`noct_simple_temperature`] includes optical and electrical efficiency corrections.
///
/// [`crate::cell_temperature::noct_simple_temperature`] adds an efficiency and absorption
/// correction. Use [`crate::batch::ross_temperature_batch`] for several records or
/// [`crate::cell_temperature::faiman_temperature`] when wind effects matter.
///
/// Optional reading: [irradiance](https://en.wikipedia.org/wiki/Irradiance). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn ross_temperature<T: Float>(poa_global: T, temp_air: T, noct: T) -> Result<T, Error> {
    check_range("poa_global", poa_global, T::ZERO, T::MAX)?;
    check_finite("temp_air", temp_air)?;
    check_positive("noct", noct - T::from_f64(20.0))?;
    value(temp_air + (noct - T::from_f64(20.0)) / T::from_f64(800.0) * poa_global)
}

/// Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight
/// heating with a panel temperature rating.
///
/// Simple NOCT cell temperature with efficiency and transmittance-absorptance correction.
///
/// # Usage
///
/// Use nominal operating cell temperature with module efficiency and optical transmittance.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for inputs outside their stated ranges. Returns
/// [`Error::NoValue`] if the result is not finite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::noct_simple_temperature;
/// assert_eq!(noct_simple_temperature(800.0_f64, 25.0, 45.0, 0.0, 1.0)?, 50.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/cell_temperature.md#noct_simple_temperature` (derived in this repository).
///
/// # See also
///
/// [`ross_temperature`] omits the optical and electrical corrections.
///
/// [`crate::cell_temperature::ross_temperature`] omits the efficiency correction. Use
/// [`crate::cell_temperature::pvsyst_temperature`] for a wind-dependent heat balance.
///
/// Optional reading: [heat balance](https://en.wikipedia.org/wiki/Heat_transfer). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn noct_simple_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    noct: T,
    module_efficiency: T,
    transmittance_absorptance: T,
) -> Result<T, Error> {
    check_range("poa_global", poa_global, T::ZERO, T::MAX)?;
    check_finite("temp_air", temp_air)?;
    check_positive("noct", noct - T::from_f64(20.0))?;
    check_half_open("module_efficiency", module_efficiency, T::ZERO, T::ONE)?;
    check_positive("transmittance_absorptance", transmittance_absorptance)?;
    check_range(
        "transmittance_absorptance",
        transmittance_absorptance,
        T::MIN_POSITIVE,
        T::ONE,
    )?;
    value(
        temp_air
            + poa_global / T::from_f64(800.0)
                * (noct - T::from_f64(20.0))
                * (T::ONE - module_efficiency / transmittance_absorptance),
    )
}

/// Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight
/// heating and wind cooling.
///
/// Generic linear cell temperature: `temp_air + poa_global * (absorptance - efficiency) / loss`.
///
/// # Usage
///
/// Use caller-supplied heat-loss coefficients, wind speed, absorptance, and efficiency.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for inputs outside their stated ranges. Returns
/// [`Error::NoValue`] if the result is not finite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::generic_linear_temperature;
/// assert_eq!(generic_linear_temperature(800.0_f64, 25.0, 0.0, 20.0, 0.0, 0.1, 0.6)?, 45.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/cell_temperature.md#generic_linear_temperature` (derived in this repository).
///
/// # See also
///
/// [`pvsyst_temperature`] uses a related heat-loss balance with optical absorption.
///
/// Compare with [`crate::cell_temperature::pvsyst_temperature`], which multiplies absorption by the
/// fraction not converted to electricity. [`crate::cell_temperature::faiman_temperature`] uses the
/// full panel irradiance as its heat input.
///
/// Optional reading: [heat balance](https://en.wikipedia.org/wiki/Heat_transfer). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn generic_linear_temperature<T: Float>(
    poa_global: T,
    temp_air: T,
    wind_speed: T,
    u_const: T,
    du_wind: T,
    module_efficiency: T,
    absorptance: T,
) -> Result<T, Error> {
    check_range("poa_global", poa_global, T::ZERO, T::MAX)?;
    check_finite("temp_air", temp_air)?;
    check_range("wind_speed", wind_speed, T::ZERO, T::MAX)?;
    check_positive("u_const", u_const)?;
    check_range("du_wind", du_wind, T::ZERO, T::MAX)?;
    check_half_open("module_efficiency", module_efficiency, T::ZERO, T::ONE)?;
    check_positive("absorptance", absorptance)?;
    check_range("absorptance", absorptance, T::MIN_POSITIVE, T::ONE)?;
    value(
        temp_air
            + poa_global * (absorptance - module_efficiency) / (u_const + du_wind * wind_speed),
    )
}

mod uncertain_forms;
pub use uncertain_forms::{
    faiman_temperature_propagate, faiman_temperature_u, generic_linear_temperature_propagate,
    generic_linear_temperature_u, noct_simple_temperature_propagate, noct_simple_temperature_u,
    pvsyst_temperature_propagate, pvsyst_temperature_u, ross_temperature_propagate,
    ross_temperature_u, sandia_cell_temperature_propagate, sandia_cell_temperature_u,
    sandia_module_temperature_propagate, sandia_module_temperature_u,
};

#[rustfmt::skip]
#[path = "generated/cell_temperature.rs"]
mod forms;
pub use forms::*;
