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
use crate::uncertain::{
    Correlation, Measured, Propagated, Spec, Uncertain, UncertainError, assemble,
};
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

// ---- Uncertain forms (see `crate::uncertain`) ----

const SANDIA_MODULE_TEMPERATURE_SPEC: Spec<5> = Spec {
    names: ["poa_global", "temp_air", "wind_speed", "a", "b"],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(0.0), None),
        (None, None),
        (None, None),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn sandia_module_temperature_gradient<T: Float>(values: &[T; 5]) -> [f64; 5] {
    let v: [f64; 5] = core::array::from_fn(|i| values[i].to_f64());
    let e = (v[3] + v[4] * v[2]).exp();
    [e, 1.0, v[0] * e * v[4], v[0] * e, v[0] * e * v[2]]
}

/// Calculates `sandia_module_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`sandia_module_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{sandia_module_temperature, sandia_module_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = sandia_module_temperature(800.0, 25.0, 2.0, -3.56, -0.075)?;
/// let r = sandia_module_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(2.0, 0.0)?, Measured::new(-3.56, 0.0)?, Measured::new(-0.075, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`sandia_module_temperature`] is the plain call; [`sandia_module_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn sandia_module_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    wind_speed: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value,
        temp_air.value,
        wind_speed.value,
        a.value,
        b.value,
    ];
    let std_devs = [
        poa_global.std_dev,
        temp_air.std_dev,
        wind_speed.std_dev,
        a.std_dev,
        b.std_dev,
    ];
    let v = &values;
    assemble(
        &SANDIA_MODULE_TEMPERATURE_SPEC,
        sandia_module_temperature(v[0], v[1], v[2], v[3], v[4]),
        &values,
        &std_devs,
        None,
        sandia_module_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `sandia_module_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`sandia_module_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::sandia_module_temperature_propagate;
/// let r = sandia_module_temperature_propagate(&[800.0, 25.0, 2.0, -3.56, -0.075], &[0.5, 0.5, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`sandia_module_temperature`] is the plain call; [`sandia_module_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn sandia_module_temperature_propagate<T: Float>(
    values: &[T; 5],
    std_devs: &[T; 5],
    correlation: Correlation<'_, T, 5>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = values;
    assemble(
        &SANDIA_MODULE_TEMPERATURE_SPEC,
        sandia_module_temperature(v[0], v[1], v[2], v[3], v[4]),
        values,
        std_devs,
        correlation,
        sandia_module_temperature_gradient(values),
        true,
    )
}

const SANDIA_CELL_TEMPERATURE_SPEC: Spec<6> = Spec {
    names: ["poa_global", "temp_air", "wind_speed", "a", "b", "delta_t"],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(0.0), None),
        (None, None),
        (None, None),
        (None, None),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn sandia_cell_temperature_gradient<T: Float>(values: &[T; 6]) -> [f64; 6] {
    let v: [f64; 6] = core::array::from_fn(|i| values[i].to_f64());
    let e = (v[3] + v[4] * v[2]).exp();
    [
        e + v[5] / 1000.0,
        1.0,
        v[0] * e * v[4],
        v[0] * e,
        v[0] * e * v[2],
        v[0] / 1000.0,
    ]
}

/// Calculates `sandia_cell_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`sandia_cell_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{sandia_cell_temperature, sandia_cell_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = sandia_cell_temperature(800.0, 25.0, 2.0, -3.56, -0.075, 3.0)?;
/// let r = sandia_cell_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(2.0, 0.0)?, Measured::new(-3.56, 0.0)?, Measured::new(-0.075, 0.0)?, Measured::new(3.0, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`sandia_cell_temperature`] is the plain call; [`sandia_cell_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn sandia_cell_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    wind_speed: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
    delta_t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value,
        temp_air.value,
        wind_speed.value,
        a.value,
        b.value,
        delta_t.value,
    ];
    let std_devs = [
        poa_global.std_dev,
        temp_air.std_dev,
        wind_speed.std_dev,
        a.std_dev,
        b.std_dev,
        delta_t.std_dev,
    ];
    let v = &values;
    assemble(
        &SANDIA_CELL_TEMPERATURE_SPEC,
        sandia_cell_temperature(v[0], v[1], v[2], v[3], v[4], v[5]),
        &values,
        &std_devs,
        None,
        sandia_cell_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `sandia_cell_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`sandia_cell_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::sandia_cell_temperature_propagate;
/// let r = sandia_cell_temperature_propagate(&[800.0, 25.0, 2.0, -3.56, -0.075, 3.0], &[0.5, 0.5, 0.0, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`sandia_cell_temperature`] is the plain call; [`sandia_cell_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn sandia_cell_temperature_propagate<T: Float>(
    values: &[T; 6],
    std_devs: &[T; 6],
    correlation: Correlation<'_, T, 6>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let v = values;
    assemble(
        &SANDIA_CELL_TEMPERATURE_SPEC,
        sandia_cell_temperature(v[0], v[1], v[2], v[3], v[4], v[5]),
        values,
        std_devs,
        correlation,
        sandia_cell_temperature_gradient(values),
        true,
    )
}

const FAIMAN_TEMPERATURE_SPEC: Spec<5> = Spec {
    names: ["poa_global", "temp_air", "wind_speed", "u0", "u1"],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), None),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn faiman_temperature_gradient<T: Float>(values: &[T; 5]) -> [f64; 5] {
    let v: [f64; 5] = core::array::from_fn(|i| values[i].to_f64());
    let d = v[3] + v[4] * v[2];
    let d2 = d * d;
    [
        1.0 / d,
        1.0,
        -v[0] * v[4] / d2,
        -v[0] / d2,
        -v[0] * v[2] / d2,
    ]
}

/// Calculates `faiman_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`faiman_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{faiman_temperature, faiman_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = faiman_temperature(800.0, 25.0, 2.0, 25.0, 6.84)?;
/// let r = faiman_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(2.0, 0.0)?, Measured::new(25.0, 0.0)?, Measured::new(6.84, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`faiman_temperature`] is the plain call; [`faiman_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn faiman_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    wind_speed: Measured<T>,
    u0: Measured<T>,
    u1: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value,
        temp_air.value,
        wind_speed.value,
        u0.value,
        u1.value,
    ];
    let std_devs = [
        poa_global.std_dev,
        temp_air.std_dev,
        wind_speed.std_dev,
        u0.std_dev,
        u1.std_dev,
    ];
    let v = &values;
    assemble(
        &FAIMAN_TEMPERATURE_SPEC,
        faiman_temperature(v[0], v[1], v[2], v[3], v[4]),
        &values,
        &std_devs,
        None,
        faiman_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `faiman_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`faiman_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::faiman_temperature_propagate;
/// let r = faiman_temperature_propagate(&[800.0, 25.0, 2.0, 25.0, 6.84], &[0.5, 0.5, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`faiman_temperature`] is the plain call; [`faiman_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn faiman_temperature_propagate<T: Float>(
    values: &[T; 5],
    std_devs: &[T; 5],
    correlation: Correlation<'_, T, 5>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = values;
    assemble(
        &FAIMAN_TEMPERATURE_SPEC,
        faiman_temperature(v[0], v[1], v[2], v[3], v[4]),
        values,
        std_devs,
        correlation,
        faiman_temperature_gradient(values),
        true,
    )
}

const PVSYST_TEMPERATURE_SPEC: Spec<7> = Spec {
    names: [
        "poa_global",
        "temp_air",
        "wind_speed",
        "u_c",
        "u_v",
        "module_efficiency",
        "alpha_absorption",
    ],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), Some(1.0)),
        (Some(0.0), Some(1.0)),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn pvsyst_temperature_gradient<T: Float>(values: &[T; 7]) -> [f64; 7] {
    let v: [f64; 7] = core::array::from_fn(|i| values[i].to_f64());
    let d = v[3] + v[4] * v[2];
    let d2 = d * d;
    let n = v[0] * v[6] * (1.0 - v[5]);
    [
        v[6] * (1.0 - v[5]) / d,
        1.0,
        -n * v[4] / d2,
        -n / d2,
        -n * v[2] / d2,
        -v[0] * v[6] / d,
        v[0] * (1.0 - v[5]) / d,
    ]
}

/// Calculates `pvsyst_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`pvsyst_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{pvsyst_temperature, pvsyst_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = pvsyst_temperature(800.0, 25.0, 2.0, 29.0, 0.0, 0.1, 0.9)?;
/// let r = pvsyst_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(2.0, 0.0)?, Measured::new(29.0, 0.0)?, Measured::new(0.0, 0.0)?, Measured::new(0.1, 0.0)?, Measured::new(0.9, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`pvsyst_temperature`] is the plain call; [`pvsyst_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn pvsyst_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    wind_speed: Measured<T>,
    u_c: Measured<T>,
    u_v: Measured<T>,
    module_efficiency: Measured<T>,
    alpha_absorption: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value,
        temp_air.value,
        wind_speed.value,
        u_c.value,
        u_v.value,
        module_efficiency.value,
        alpha_absorption.value,
    ];
    let std_devs = [
        poa_global.std_dev,
        temp_air.std_dev,
        wind_speed.std_dev,
        u_c.std_dev,
        u_v.std_dev,
        module_efficiency.std_dev,
        alpha_absorption.std_dev,
    ];
    let v = &values;
    assemble(
        &PVSYST_TEMPERATURE_SPEC,
        pvsyst_temperature(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
        &values,
        &std_devs,
        None,
        pvsyst_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `pvsyst_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`pvsyst_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::pvsyst_temperature_propagate;
/// let r = pvsyst_temperature_propagate(&[800.0, 25.0, 2.0, 29.0, 0.0, 0.1, 0.9], &[0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`pvsyst_temperature`] is the plain call; [`pvsyst_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn pvsyst_temperature_propagate<T: Float>(
    values: &[T; 7],
    std_devs: &[T; 7],
    correlation: Correlation<'_, T, 7>,
) -> Result<Propagated<T, 7>, UncertainError> {
    let v = values;
    assemble(
        &PVSYST_TEMPERATURE_SPEC,
        pvsyst_temperature(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
        values,
        std_devs,
        correlation,
        pvsyst_temperature_gradient(values),
        true,
    )
}

const ROSS_TEMPERATURE_SPEC: Spec<3> = Spec {
    names: ["poa_global", "temp_air", "noct"],
    ranges: [(Some(0.0), None), (None, None), (Some(20.0), None)],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn ross_temperature_gradient<T: Float>(values: &[T; 3]) -> [f64; 3] {
    let v: [f64; 3] = core::array::from_fn(|i| values[i].to_f64());
    [(v[2] - 20.0) / 800.0, 1.0, v[0] / 800.0]
}

/// Calculates `ross_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`ross_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{ross_temperature, ross_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = ross_temperature(800.0, 25.0, 45.0)?;
/// let r = ross_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(45.0, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`ross_temperature`] is the plain call; [`ross_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn ross_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    noct: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [poa_global.value, temp_air.value, noct.value];
    let std_devs = [poa_global.std_dev, temp_air.std_dev, noct.std_dev];
    let v = &values;
    assemble(
        &ROSS_TEMPERATURE_SPEC,
        ross_temperature(v[0], v[1], v[2]),
        &values,
        &std_devs,
        None,
        ross_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `ross_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`ross_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::ross_temperature_propagate;
/// let r = ross_temperature_propagate(&[800.0, 25.0, 45.0], &[0.5, 0.5, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`ross_temperature`] is the plain call; [`ross_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn ross_temperature_propagate<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let v = values;
    assemble(
        &ROSS_TEMPERATURE_SPEC,
        ross_temperature(v[0], v[1], v[2]),
        values,
        std_devs,
        correlation,
        ross_temperature_gradient(values),
        true,
    )
}

const NOCT_SIMPLE_TEMPERATURE_SPEC: Spec<5> = Spec {
    names: [
        "poa_global",
        "temp_air",
        "noct",
        "module_efficiency",
        "transmittance_absorptance",
    ],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(20.0), None),
        (Some(0.0), Some(1.0)),
        (Some(0.0), Some(1.0)),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn noct_simple_temperature_gradient<T: Float>(values: &[T; 5]) -> [f64; 5] {
    let v: [f64; 5] = core::array::from_fn(|i| values[i].to_f64());
    let f = 1.0 - v[3] / v[4];
    [
        (v[2] - 20.0) / 800.0 * f,
        1.0,
        v[0] / 800.0 * f,
        -v[0] / 800.0 * (v[2] - 20.0) / v[4],
        v[0] / 800.0 * (v[2] - 20.0) * v[3] / (v[4] * v[4]),
    ]
}

/// Calculates `noct_simple_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`noct_simple_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{noct_simple_temperature, noct_simple_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = noct_simple_temperature(800.0, 25.0, 45.0, 0.1, 0.9)?;
/// let r = noct_simple_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(45.0, 0.0)?, Measured::new(0.1, 0.0)?, Measured::new(0.9, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`noct_simple_temperature`] is the plain call; [`noct_simple_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn noct_simple_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    noct: Measured<T>,
    module_efficiency: Measured<T>,
    transmittance_absorptance: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value,
        temp_air.value,
        noct.value,
        module_efficiency.value,
        transmittance_absorptance.value,
    ];
    let std_devs = [
        poa_global.std_dev,
        temp_air.std_dev,
        noct.std_dev,
        module_efficiency.std_dev,
        transmittance_absorptance.std_dev,
    ];
    let v = &values;
    assemble(
        &NOCT_SIMPLE_TEMPERATURE_SPEC,
        noct_simple_temperature(v[0], v[1], v[2], v[3], v[4]),
        &values,
        &std_devs,
        None,
        noct_simple_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `noct_simple_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`noct_simple_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::noct_simple_temperature_propagate;
/// let r = noct_simple_temperature_propagate(&[800.0, 25.0, 45.0, 0.1, 0.9], &[0.5, 0.5, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`noct_simple_temperature`] is the plain call; [`noct_simple_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn noct_simple_temperature_propagate<T: Float>(
    values: &[T; 5],
    std_devs: &[T; 5],
    correlation: Correlation<'_, T, 5>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = values;
    assemble(
        &NOCT_SIMPLE_TEMPERATURE_SPEC,
        noct_simple_temperature(v[0], v[1], v[2], v[3], v[4]),
        values,
        std_devs,
        correlation,
        noct_simple_temperature_gradient(values),
        true,
    )
}

const GENERIC_LINEAR_TEMPERATURE_SPEC: Spec<7> = Spec {
    names: [
        "poa_global",
        "temp_air",
        "wind_speed",
        "u_const",
        "du_wind",
        "module_efficiency",
        "absorptance",
    ],
    ranges: [
        (Some(0.0), None),
        (None, None),
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), Some(1.0)),
        (Some(0.0), Some(1.0)),
    ],
};

#[expect(
    clippy::indexing_slicing,
    reason = "fixed-size array, constant indices"
)]
fn generic_linear_temperature_gradient<T: Float>(values: &[T; 7]) -> [f64; 7] {
    let v: [f64; 7] = core::array::from_fn(|i| values[i].to_f64());
    let d = v[3] + v[4] * v[2];
    let d2 = d * d;
    let q = v[0] * (v[6] - v[5]);
    [
        (v[6] - v[5]) / d,
        1.0,
        -q * v[4] / d2,
        -q / d2,
        -q * v[2] / d2,
        -v[0] / d,
        v[0] / d,
    ]
}

/// Calculates `generic_linear_temperature` for numbers with an uncertainty. Use it to get the result and its standard
/// deviation when each input is a measured value; pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal input within 2 standard deviations
/// of the edge of its range gives the full result with a near-limit warning. This function has
/// no seam and no jump: one closed form holds on the whole domain.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`generic_linear_temperature`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::{generic_linear_temperature, generic_linear_temperature_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = generic_linear_temperature(800.0, 25.0, 2.0, 25.0, 6.84, 0.1, 0.9)?;
/// let r = generic_linear_temperature_u(Measured::new(800.0, 0.5)?, Measured::new(25.0, 0.5)?, Measured::new(2.0, 0.0)?, Measured::new(25.0, 0.0)?, Measured::new(6.84, 0.0)?, Measured::new(0.1, 0.0)?, Measured::new(0.9, 0.0)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`generic_linear_temperature`] is the plain call; [`generic_linear_temperature_propagate`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn generic_linear_temperature_u<T: Float>(
    poa_global: Measured<T>,
    temp_air: Measured<T>,
    wind_speed: Measured<T>,
    u_const: Measured<T>,
    du_wind: Measured<T>,
    module_efficiency: Measured<T>,
    absorptance: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        poa_global.value,
        temp_air.value,
        wind_speed.value,
        u_const.value,
        du_wind.value,
        module_efficiency.value,
        absorptance.value,
    ];
    let std_devs = [
        poa_global.std_dev,
        temp_air.std_dev,
        wind_speed.std_dev,
        u_const.std_dev,
        du_wind.std_dev,
        module_efficiency.std_dev,
        absorptance.std_dev,
    ];
    let v = &values;
    assemble(
        &GENERIC_LINEAR_TEMPERATURE_SPEC,
        generic_linear_temperature(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
        &values,
        &std_devs,
        None,
        generic_linear_temperature_gradient(&values),
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `generic_linear_temperature` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient. Use it when inputs are linked or when you need the
/// partial derivatives; the gradient holds the derivative of every input, also of an exact input.
///
/// # Usage
///
/// Pass the values and the standard deviations in the order of the plain function. The matrix is
/// `None` for independent inputs.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`generic_linear_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::cell_temperature::generic_linear_temperature_propagate;
/// let r = generic_linear_temperature_propagate(&[800.0, 25.0, 2.0, 25.0, 6.84, 0.1, 0.9], &[0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0], None)?;
/// assert_eq!(r.gradient[1], 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`generic_linear_temperature`] is the plain call; [`generic_linear_temperature_u`] is the other uncertain form.
///
/// Optional reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// This article explains the idea; it is not a scientific citation for this implementation.
pub fn generic_linear_temperature_propagate<T: Float>(
    values: &[T; 7],
    std_devs: &[T; 7],
    correlation: Correlation<'_, T, 7>,
) -> Result<Propagated<T, 7>, UncertainError> {
    let v = values;
    assemble(
        &GENERIC_LINEAR_TEMPERATURE_SPEC,
        generic_linear_temperature(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
        values,
        std_devs,
        correlation,
        generic_linear_temperature_gradient(values),
        true,
    )
}
