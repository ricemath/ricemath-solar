//! The solar position of a site at an instant: the two parts of the solar position algorithm
//! in one call.
//!
//! Status: implemented. Row `SOLAR-POSITION` wrote this module and its test file
//! `tests/position.rs`, and set `status: implemented` in `spec/position.yaml`. That row
//! depends on the rows `SPA-GEOCENTRIC` and `SPA-TOPOCENTRIC`.
//!
//! Function to write (keep the signature exactly; `f64` only, design point C2 of `PLAN.md`):
//!
//! ```text
//! pub fn solar_position(jd: f64, delta_t: f64, site: &Site) -> Result<Topocentric, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, function `solar_position`, one row per field of
//! [`crate::Topocentric`]. The arguments `a1` .. `a8` are `jd`, `delta_t` and the six fields of
//! [`crate::Site`] in their order.
//!
//! Method: `crate::spa_topocentric::spa_topocentric(&crate::spa_geocentric::spa_geocentric(jd,
//! delta_t)?, site)`. The inputs are checked by the two parts (first `jd` and `delta_t`, then
//! the site). Route X of the fixture rows is the Python package fluids (its functions of the
//! same algorithm, called for values; its source was not read).

use crate::{Error, Site, Topocentric};

/// Topocentric solar position of one site at one instant.
///
/// # Usage
///
/// Use for one site's apparent solar position; use [`crate::spa_geocentric()`]
/// then [`crate::spa_topocentric()`] to reuse one instant across sites. Uses `f64` only:
/// `f32` Julian days lose time resolution. All inputs are finite: UT `jd` in
/// `[990557.5, 3912880.5]`, TT minus UT `delta_t` in `[-8000, 8000]` seconds;
/// site latitude in `[-90, 90]`, longitude in `[-180, 180]` degrees, elevation
/// at least `-6500000` metres, pressure in `(0, 5000]` millibar, temperature in
/// `[-273, 6000]` °C, refraction in `[-5, 5]` degrees. Do not supply pressure in Pa.
/// Results are degrees: zenith from vertical, azimuth eastward from north in `[0, 360)`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs or violations of the
/// Usage ranges, checking `jd`, `delta_t`, then site latitude, longitude,
/// elevation, pressure, temperature and atmospheric refraction.
/// Returns [`Error::NoValue`] if a computed geocentric or topocentric field is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_solar::{julian_day, solar_position, Site};
/// let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
/// let site = Site {
///     latitude: 39.742476,
///     longitude: -105.1786,
///     elevation: 1830.14,
///     pressure: 820.0,
///     temperature: 11.0,
///     atmospheric_refraction: 0.5667,
/// };
/// let sun = solar_position(jd, 67.0, &site)?;
/// assert!((sun.zenith - 50.11162).abs() < 1e-5);
/// assert!((sun.azimuth - 194.34024).abs() < 1e-5);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`crate::spa_geocentric()`] computes site-independent quantities;
/// [`crate::spa_topocentric()`] applies a site to those quantities;
/// [`crate::julian_day`] converts a calendar date to Julian day.
pub fn solar_position(jd: f64, delta_t: f64, site: &Site) -> Result<Topocentric, Error> {
    let topocentric = crate::spa_topocentric::spa_topocentric(
        &crate::spa_geocentric::spa_geocentric(jd, delta_t)?,
        site,
    )?;
    Ok(Topocentric {
        hour_angle: crate::error::value(topocentric.hour_angle)?,
        right_ascension: crate::error::value(topocentric.right_ascension)?,
        declination: crate::error::value(topocentric.declination)?,
        elevation_uncorrected: crate::error::value(topocentric.elevation_uncorrected)?,
        elevation: crate::error::value(topocentric.elevation)?,
        zenith: crate::error::value(topocentric.zenith)?,
        azimuth: crate::error::value(topocentric.azimuth)?,
    })
}
