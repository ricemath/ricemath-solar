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

fn interpolate(previous: f64, current: f64, next: f64, n: f64) -> f64 {
    let a = signed_angle(current - previous);
    let b = signed_angle(next - current);
    current + n * (a + b + n * (b - a)) / 2.0
}

/// Computes sunrise, solar transit and sunset using the SPA three-day interpolation.
///
/// `jd_0h_ut` is a UT Julian day ending in `.5`; `delta_t` is TT minus UT in
/// seconds. Site checks match [`solar_position`]. The neighbouring midnight TT
/// samples must lie within the geocentric SPA range. The nominal horizon is fixed
/// at -0.8333 degrees; site pressure, temperature and refraction do not shift it.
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
        let alpha = interpolate(
            previous.right_ascension,
            current.right_ascension,
            next.right_ascension,
            n,
        );
        let d = interpolate(
            previous.declination,
            current.declination,
            next.declination,
            n,
        )
        .radians();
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
