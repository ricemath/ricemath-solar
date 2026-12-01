//! Decomposition of global horizontal irradiance: the clearness index and the Erbs model.
//!
//! Status: planned. Row `DECOMPOSITION-ERBS` writes this module and its test file
//! `tests/decomposition.rs`, and sets `status: implemented` in `spec/decomposition.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn clearness_index<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<T, Error>
//! pub fn erbs_diffuse_fraction<T: Float>(clearness_index: T) -> Result<T, Error>
//! pub fn erbs<T: Float>(ghi: T, zenith: T, dni_extra: T) -> Result<Components<T>, Error>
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
