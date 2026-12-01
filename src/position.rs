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

/// Solar events as UT day fractions relative to the supplied midnight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SunTimes {
    /// Solar transit (meridian crossing).
    pub transit: f64,
    /// Sunrise at a geocentric centre altitude of -0.8333 degrees.
    pub sunrise: f64,
    /// Sunset at a geocentric centre altitude of -0.8333 degrees.
    pub sunset: f64,
}

fn wrap_day(m: f64) -> f64 {
    m - crate::Float::floor(m)
}

fn signed_angle(a: f64) -> f64 {
    a - 360.0 * crate::Float::floor((a + 180.0) / 360.0)
}

/// Computes sunrise, solar transit and sunset using the one-step SPA method.
///
/// # Usage
///
/// `jd_0h_ut` is a UT Julian day ending in `.5`; `delta_t` is TT minus UT in
/// seconds. Site checks match [`solar_position`]. The neighbouring midnight TT
/// samples must lie within the geocentric SPA range. The nominal horizon is fixed
/// at -0.8333 degrees; site pressure, temperature and refraction do not shift it.
/// Geocentric elevation residuals at rise/set are below 0.001 degrees in the
/// reference grid except at latitude 78.2, where the largest is 0.00187294127
/// degrees (bound 0.002 degrees). This is the published one-step correction error;
/// times are not refined. These checks exclude parallax, refraction and elevation.
/// Initial event estimates are reduced to `[0, 1)` before the SPA correction.
/// Corrected fractions can fall just outside that interval, and events at a site
/// whose local day spans UT midnight need not have sunrise < transit < sunset.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs (including a non-midnight
/// Julian day or a neighbouring day outside the SPA range), and [`Error::NoValue`]
/// for polar day/night, a tangential crossing or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_solar::{Site, time::julian_day, position::sun_rise_transit_set};
/// let site = Site { latitude: 40.0, longitude: 0.0, pressure: 1013.25,
///     temperature: 15.0, atmospheric_refraction: 0.5667, ..Site::default() };
/// let t = sun_rise_transit_set(julian_day(2024, 6, 21.0)?, 69.0, &site)?;
/// assert!(t.sunrise < t.transit && t.transit < t.sunset);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`solar_position`] computes the apparent position at one instant.
pub fn sun_rise_transit_set(jd_0h_ut: f64, delta_t: f64, site: &Site) -> Result<SunTimes, Error> {
    use crate::Float;
    use crate::spa_geocentric::spa_geocentric;

    crate::error::check_range("jd_0h_ut", jd_0h_ut, 990_557.5, 3_912_880.5)?;
    if (jd_0h_ut - Float::floor(jd_0h_ut)).to_bits() != 0.5_f64.to_bits() {
        return Err(Error::InvalidInput {
            name: "jd_0h_ut",
            reason: "must be midnight UT (Julian day ending in .5)",
        });
    }
    let midnight = spa_geocentric(jd_0h_ut, delta_t)?;
    crate::spa_topocentric::spa_topocentric(&midnight, site)?;
    let previous = spa_geocentric(jd_0h_ut - 1.0, 0.0)?;
    let current = spa_geocentric(jd_0h_ut, 0.0)?;
    let next = spa_geocentric(jd_0h_ut + 1.0, 0.0)?;
    let phi = site.latitude.radians();
    let delta = current.declination.radians();
    let horizon = -0.8333_f64;
    let argument = (Float::sin(horizon.radians()) - Float::sin(phi) * Float::sin(delta))
        / (Float::cos(phi) * Float::cos(delta));
    if Float::abs(argument) >= 1.0 {
        return Err(Error::NoValue {
            reason: "no sunrise and sunset crossing on this day",
        });
    }
    let h0 = Float::acos(argument).degrees();
    let m0 = (current.right_ascension - site.longitude - midnight.apparent_sidereal_time) / 360.0;
    let mut events = [
        wrap_day(m0),
        wrap_day(m0 - h0 / 360.0),
        wrap_day(m0 + h0 / 360.0),
    ];
    for (index, m) in events.iter_mut().enumerate() {
        let nu = midnight.apparent_sidereal_time + 360.985_647 * *m;
        let n = *m + delta_t / 86_400.0;
        let interpolate = |field: fn(&crate::Geocentric) -> f64| {
            let a = signed_angle(field(&current) - field(&previous));
            let b = signed_angle(field(&next) - field(&current));
            field(&current) + n * (a + b + n * (b - a)) / 2.0
        };
        let alpha = interpolate(|g| g.right_ascension);
        let d = interpolate(|g| g.declination).radians();
        let h = signed_angle(nu + site.longitude - alpha);
        *m += if index == 0 {
            -h / 360.0
        } else {
            let altitude = Float::asin(
                Float::sin(phi) * Float::sin(d)
                    + Float::cos(phi) * Float::cos(d) * Float::cos(h.radians()),
            )
            .degrees();
            (altitude - horizon)
                / (360.0 * Float::cos(d) * Float::cos(phi) * Float::sin(h.radians()))
        };
    }
    let [transit, sunrise, sunset] = events;
    Ok(SunTimes {
        transit: crate::error::value(transit)?,
        sunrise: crate::error::value(sunrise)?,
        sunset: crate::error::value(sunset)?,
    })
}
