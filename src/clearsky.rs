//! Clear-sky irradiance: the Haurwitz model (global horizontal) and the Ineichen and Perez
//! model (global, direct normal and diffuse).
//!
//! Status: planned. Row `CLEAR-SKY` writes this module and its test file `tests/clearsky.rs`,
//! and sets `status: implemented` in `spec/clearsky.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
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
