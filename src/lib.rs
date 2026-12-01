//! Solar position and solar irradiance models for `f32` and `f64`.
//!
//! The solar position algorithm (SPA) of Reda and Andreas in two parts (geocentric and
//! topocentric) and as one call; the Julian day of a date or a Unix time; the angle of
//! incidence on a tilted plane, the air mass and the extraterrestrial irradiance; the
//! clear-sky models of Haurwitz and of Ineichen and Perez; the clearness index and the Erbs
//! decomposition of global irradiance; the isotropic and Hay-Davies sky diffuse, the
//! ground-reflected and the beam irradiance on a tilted plane; the incidence angle modifiers
//! of ASHRAE, of Martin and Ruiz and of the Fresnel physics; and the cell temperature models
//! of Sandia, Faiman and `PVsyst`. Every function returns a value or an [`Error`].
//!
//! Angles are in degrees. Irradiance has the unit of the inputs (W/m^2 for the clear-sky
//! models). The solar position functions take and give `f64` only (design point C2 of
//! `PLAN.md`); the other functions are generic over the sealed trait [`Float`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`time`] and [`geometry`] are written. Each other function module holds
//! the description of the functions that a row writes.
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
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod types;

pub mod cell_temperature;
pub mod clearsky;
pub mod decomposition;
pub mod geometry;
pub mod iam;
pub mod position;
pub mod spa_geocentric;
pub mod spa_topocentric;
pub mod time;
pub mod transposition;

pub use error::Error;
pub use float::Float;
pub use types::{Components, Geocentric, Site, Topocentric};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use geometry::{
    absolute_air_mass, cos_angle_of_incidence, extraterrestrial_irradiance, relative_air_mass,
};
pub use time::{julian_day, unix_to_julian_day};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION, env!("CARGO_PKG_VERSION"));
    }
}
