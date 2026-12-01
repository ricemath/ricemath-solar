//! Module and cell temperature of photovoltaic modules: the Sandia, Faiman and `PVsyst`
//! models.
//!
//! Status: planned. Row `CELL-TEMPERATURE` writes this module and its test file
//! `tests/cell_temperature.rs`, and sets `status: implemented` in
//! `spec/cell_temperature.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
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
