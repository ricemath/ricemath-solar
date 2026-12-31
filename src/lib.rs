//! Solar position and solar irradiance models for `f32` and `f64`.
//!
//! The solar position algorithm (SPA) of Reda and Andreas in two parts (geocentric and
//! topocentric) and as one call; the Julian day of a date or a Unix time; the angle of
//! incidence on a tilted plane, the air mass and the extraterrestrial irradiance; the
//! clear-sky models of Haurwitz and of Ineichen and Perez; the clearness index and the Erbs
//! decomposition of global irradiance; the isotropic and Hay-Davies sky diffuse, the
//! ground-reflected and the beam irradiance on a tilted plane; the incidence angle modifiers
//! of ASHRAE, of Martin and Ruiz and of the Fresnel physics; and the cell temperature models
//! of Sandia, Faiman and `PVsyst`, with more models of each kind reached by module path. Every
//! function returns a value or an [`Error`].
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Angles are in degrees. Irradiance has the unit of the inputs (W/m^2 for the clear-sky
//! models). The solar position functions take and give `f64` only (design point C2 of
//! `PLAN.md`); the other functions are generic over the sealed trait [`Float`].
//!
//! The crate has 54 public functions, each in a public module. The 25 functions of the
//! example below are also re-exported at the crate root. The other 29 are reached by their
//! module path only, for example `ricemath_solar::position::sun_rise_transit_set`; the README
//! lists them by module.
//!
//! Each function doc has an `f32 rule` section (owner decision D45): a function that evaluates
//! a published `f64` coefficient set computes in `f64` and rounds the result once to the
//! caller's type; a general algorithm computes in the caller's type; the solar position, the
//! Julian day and the sunrise functions are `f64` only.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_solar::{cos_angle_of_incidence, julian_day, relative_air_mass};
//! assert_eq!(julian_day(2000, 1, 1.5).unwrap(), 2_451_545.0);
//! let am = relative_air_mass(48.2_f64).unwrap();
//! assert!((am - 1.5).abs() < 2e-3);
//! let c = cos_angle_of_incidence(0.0_f64, 180.0, 60.0, 90.0).unwrap();
//! assert!((c - 0.5).abs() < 1e-15);
//! ```
//!
//! The solar position of a site, with the 25 root functions and the structs imported from the root:
//!
//! ```
//! use ricemath_solar::{
//!     Components, Geocentric, Site, Topocentric, absolute_air_mass, ashrae_iam, beam_component,
//!     clearness_index, cos_angle_of_incidence, erbs, erbs_diffuse_fraction,
//!     extraterrestrial_irradiance, faiman_temperature, ground_diffuse, haurwitz_ghi,
//!     hay_davies_sky_diffuse, ineichen_perez, isotropic_sky_diffuse, julian_day,
//!     martin_ruiz_iam, physical_iam, pvsyst_temperature, relative_air_mass,
//!     sandia_cell_temperature, sandia_module_temperature, solar_position, spa_geocentric,
//!     spa_topocentric, unix_to_julian_day,
//! };
//! let site = Site {
//!     latitude: 39.742_476,
//!     longitude: -105.1786,
//!     elevation: 1830.14,
//!     pressure: 820.0,
//!     temperature: 11.0,
//!     atmospheric_refraction: 0.5667,
//! };
//! let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0).unwrap();
//! let sun = solar_position(jd, 67.0, &site).unwrap();
//! assert!((sun.zenith - 50.111_62).abs() <= 1e-5);
//! assert!((sun.azimuth - 194.340_24).abs() <= 1e-5);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

mod error;
mod float;
mod number;
mod types;

pub mod batch;
pub mod bulk;
pub mod cell_temperature;
pub mod clearsky;
pub mod decomposition;
pub mod delta_t;
pub mod geometry;
pub mod iam;
pub mod position;
pub mod single_diode;
pub mod spa_geocentric;
pub mod spa_topocentric;
pub mod time;
pub mod transposition;
pub mod uncertain;
pub mod whole_task;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use types::{Components, Geocentric, Site, Topocentric};

// Root-level re-exports of the functions (design point C5).
pub use cell_temperature::{
    faiman_temperature, pvsyst_temperature, sandia_cell_temperature, sandia_module_temperature,
};
pub use cell_temperature::{faiman_temperature_ratio, pvsyst_temperature_ratio, sandia_cell_temperature_ratio, sandia_module_temperature_ratio};
pub use clearsky::{haurwitz_ghi, ineichen_perez};
pub use clearsky::{haurwitz_ghi_ratio, ineichen_perez_ratio};
pub use decomposition::{clearness_index, erbs, erbs_diffuse_fraction};
pub use decomposition::{clearness_index_ratio, erbs_ratio, erbs_diffuse_fraction_ratio};
pub use geometry::{
    absolute_air_mass, cos_angle_of_incidence, extraterrestrial_irradiance, relative_air_mass,
};
pub use geometry::{absolute_air_mass_ratio, cos_angle_of_incidence_ratio, extraterrestrial_irradiance_ratio, relative_air_mass_ratio};
pub use iam::{ashrae_iam, martin_ruiz_iam, physical_iam};
pub use iam::{ashrae_iam_ratio, martin_ruiz_iam_ratio, physical_iam_ratio};
pub use position::solar_position;
pub use position::{solar_position_f32, solar_position_ratio};
pub use spa_geocentric::spa_geocentric;
pub use spa_geocentric::{spa_geocentric_f32, spa_geocentric_ratio};
pub use spa_topocentric::spa_topocentric;
pub use time::{julian_day, unix_to_julian_day};
pub use time::{julian_day_f32, julian_day_ratio, unix_to_julian_day_f32, unix_to_julian_day_ratio};
pub use transposition::{
    beam_component, ground_diffuse, hay_davies_sky_diffuse, isotropic_sky_diffuse,
};
pub use transposition::{beam_component_ratio, ground_diffuse_ratio, hay_davies_sky_diffuse_ratio, isotropic_sky_diffuse_ratio};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION, env!("CARGO_PKG_VERSION"));
    }
}
