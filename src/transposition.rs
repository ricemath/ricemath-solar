//! Transposition to a tilted plane: isotropic and Hay-Davies sky diffuse, ground-reflected and
//! beam irradiance.
//!
//! Status: planned. Row `TRANSPOSITION-HAY-DAVIES` writes this module and its test file
//! `tests/transposition.rs`, and sets `status: implemented` in `spec/transposition.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn isotropic_sky_diffuse<T: Float>(surface_tilt: T, dhi: T) -> Result<T, Error>
//! pub fn ground_diffuse<T: Float>(surface_tilt: T, ghi: T, albedo: T) -> Result<T, Error>
//! pub fn beam_component<T: Float>(surface_tilt: T, surface_azimuth: T, solar_zenith: T, solar_azimuth: T, dni: T) -> Result<T, Error>
//! pub fn hay_davies_sky_diffuse<T: Float>(surface_tilt: T, surface_azimuth: T, solar_zenith: T, solar_azimuth: T, dni: T, dhi: T, dni_extra: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, checked in the order of the arguments: `surface_tilt` and `solar_zenith` in
//! `[0, 180]`; `surface_azimuth` and `solar_azimuth` in `[-360, 360]`; `dhi`, `ghi`, `dni` in
//! `[0, T::MAX]`; `albedo` in `[0, 1]`; `dni_extra` finite and greater than 0. The angle
//! checks of `beam_component` and `hay_davies_sky_diffuse` are the checks of
//! `crate::geometry::cos_angle_of_incidence` (call it first, then check the other inputs).
//!
//! Method (keep the operation order: the fixture tolerances were measured for it,
//! `tools/oracle/formulas.py`; a decimal constant `c` is `T::from_f64(c)`):
//!
//! ```text
//! isotropic_sky_diffuse: c = cos(radians(surface_tilt) / 2);  dhi * (c * c)
//! ground_diffuse:        s = sin(radians(surface_tilt) / 2);  ghi * albedo * (s * s)
//! beam_component:        dni * max(cos_aoi, 0)
//! hay_davies_sky_diffuse:
//!   ai = dni / dni_extra
//!   cz = max(cos(radians(solar_zenith)), 0.01745)
//!   rb = max(cos_aoi, 0) / cz
//!   c  = cos(radians(surface_tilt) / 2)
//!   dhi * (ai * rb + (1 - ai) * (c * c))
//! cos_aoi = crate::geometry::cos_angle_of_incidence(surface_tilt, surface_azimuth,
//!                                                   solar_zenith, solar_azimuth)
//! ```
//!
//! The half-angle forms `cos^2(b / 2)` and `sin^2(b / 2)` are the stable forms of
//! `(1 + cos b) / 2` and `(1 - cos b) / 2`: the textbook forms cancel at a tilt near 180 and
//! near 0 degrees, and the fixture rows reject them. Each value goes through
//! `crate::error::value`.
