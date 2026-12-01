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
/// `solar_position(jd, delta_t, site)` is
/// `spa_topocentric(&spa_geocentric(jd, delta_t)?, site)`: heliocentric coordinates through
/// declination, then parallax, hour angle, elevation, refraction, zenith and azimuth.
/// Result angles are degrees (zenith from the vertical; azimuth eastward from north, in
/// `[0, 360)`). `jd` is the Julian day in UT. `delta_t` is `TT - UT` in seconds. Site
/// fields are latitude and longitude in degrees, elevation in metres, pressure in millibar,
/// temperature in degrees Celsius and atmospheric refraction in degrees.
///
/// The two parts check the inputs, geocentric first. `jd` is in `[990557.5, 3912880.5]` and
/// `delta_t` is in `[-8000, 8000]`. Site latitude is in `[-90, 90]`, longitude in
/// `[-180, 180]`, elevation is finite and at least `-6500000` metres, pressure is in
/// `(0, 5000]` millibar, temperature is in `[-273, 6000]` degrees Celsius, and atmospheric
/// refraction is in `[-5, 5]` degrees.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first failing check, so an out-of-range `jd` is
/// named `"jd"` even when the site is also invalid. Returns [`Error::NoValue`] when a result
/// field is not finite.
///
/// # Examples
///
/// The printed example of Reda and Andreas (2003-10-17 19:30:30 UT, `delta_t` = 67 s).
/// Zenith and azimuth are within `1e-5` degrees of 50.11162 and 194.34024.
///
/// ```
/// use ricemath_solar::time::julian_day;
/// use ricemath_solar::Site;
/// let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
/// let site = Site {
///     latitude: 39.742476,
///     longitude: -105.1786,
///     elevation: 1830.14,
///     pressure: 820.0,
///     temperature: 11.0,
///     atmospheric_refraction: 0.5667,
/// };
/// let t = ricemath_solar::position::solar_position(jd, 67.0, &site)?;
/// assert!((t.zenith - 50.11162).abs() < 1e-5);
/// assert!((t.azimuth - 194.34024).abs() < 1e-5);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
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
