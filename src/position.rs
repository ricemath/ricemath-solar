//! The solar position of a site at an instant: the two parts of the solar position algorithm
//! in one call.
//!
//! The specification is in `spec/position.yaml` and the tests are in `tests/position.rs`.
//! It depends on the geocentric and topocentric parts of the solar position algorithm.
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

use crate::{Error, Float, Site, Topocentric};

/// Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a
/// panel.
///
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
/// # f32 rule
///
/// `f64` only: it takes and gives no `f32` (design point C2 and adjustment 4 of `PLAN.md`).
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
///
/// This combines [`crate::spa_geocentric::spa_geocentric`] and
/// [`crate::spa_topocentric::spa_topocentric`]. Use its zenith and azimuth in
/// [`crate::transposition::beam_component`] or [`crate::geometry::tracker_rotation`].
///
/// Optional reading: [air refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction). These
/// articles explain the ideas; they are not scientific citations for this implementation.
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

fn signed_angle(a: f64) -> f64 {
    a - 360.0 * Float::floor((a + 180.0) / 360.0)
}

/// Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.
///
/// Computes sunrise, solar transit and sunset using the one-step SPA method.
///
/// # Usage
///
/// `jd_0h_ut` ends in `.5` (midnight UT); `delta_t` is TT minus UT, seconds.
/// Site checks match [`solar_position`]; neighbouring TT midnights must be in range.
/// The fixed -0.8333 degree horizon ignores pressure, temperature and refraction.
/// Reference geocentric rise/set residuals stay below 0.001 degrees except at
/// latitude 78.2: maximum 0.00187294127 degrees, bound 0.002 degrees, from the
/// one-step correction. No refinement, parallax, refraction or site elevation.
/// Estimates wrap to `[0, 1)` before correction; results can leave that interval.
/// Events spanning UT midnight need not have sunrise < transit < sunset.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs or neighbouring days out of
/// range; [`Error::NoValue`] for polar day/night, tangency or nonfinite results.
///
/// # f32 rule
///
/// `f64` only: it takes and gives no `f32` (design point C2 and adjustment 4 of `PLAN.md`).
///
/// # Examples
///
/// ```
/// use ricemath_solar::{Site, time::julian_day, position::sun_rise_transit_set};
/// let site = Site { latitude: 40.0, pressure: 1013.25, ..Site::default() };
/// let t = sun_rise_transit_set(julian_day(2024, 6, 21.0)?, 69.0, &site)?;
/// assert!(t.sunrise < t.transit && t.transit < t.sunset);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`solar_position`] computes the apparent position at one instant.
///
/// Build the midnight day count with [`crate::time::julian_day`] and the time correction with
/// [`crate::delta_t::delta_t`]. Use [`crate::position::solar_position`] for the Sun’s direction at
/// a particular instant.
///
/// Optional reading: [transit](https://en.wikipedia.org/wiki/Culmination). These articles explain
/// the ideas; they are not scientific citations for this implementation.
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
    let mut events = [m0, m0 - h0 / 360.0, m0 + h0 / 360.0].map(|m| m - Float::floor(m));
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

use crate::error::{check_range as input_range, value as finite_value};

/// Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction
/// calculation.
///
/// Solar hour angle in degrees, wrapped to `[-180, 180)`.
/// # Usage
/// Finite UT hours `[0,24]`, east longitude `[-180,180]`, equation of time `[-30,30]` minutes.
/// # Errors
/// Returns [`Error::InvalidInput`] for inputs outside these ranges.
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::position::hour_angle(12.0_f64, 0.0, 0.0), Ok(0.0));
/// ```
/// # References
///
/// Method: `docs/methods/position.md#hour_angle` (derived in this repository).
///
/// # See also
/// [`analytic_sun_position`] converts hour angle to horizon coordinates.
///
/// Use the equation of time from [`crate::spa_geocentric::spa_geocentric`] if available. Pass the
/// resulting angle to [`crate::position::analytic_sun_position`].
///
/// Optional reading: [hour angle](https://en.wikipedia.org/wiki/Hour_angle). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn hour_angle<T: Float>(hours_ut: T, longitude: T, equation_of_time: T) -> Result<T, Error> {
    let c = T::from_f64;
    input_range("hours_ut", hours_ut, T::ZERO, c(24.0))?;
    input_range("longitude", longitude, c(-180.0), c(180.0))?;
    input_range("equation_of_time", equation_of_time, c(-30.0), c(30.0))?;
    let a = c(15.0) * (hours_ut - c(12.0)) + longitude + equation_of_time / c(4.0);
    Ok(a - c(360.0) * ((a + c(180.0)) / c(360.0)).floor())
}

/// Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not
/// need air bending or observer-distance corrections.
///
/// Geometric (zenith, azimuth) in degrees, without refraction or parallax.
/// # Usage
/// Finite latitude in `[-90,90]`, declination in `[-24,24]`, hour angle in
/// `[-180,180]` degrees. Azimuth is eastward from north in `[0,360)`;
/// at the zenith/nadir its value follows the SPA atan2 convention.
/// # Errors
/// Returns [`Error::InvalidInput`] for inputs outside these ranges.
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// let (z, _) = ricemath_solar::position::analytic_sun_position(40.0_f64, 0.0, 0.0)?;
/// assert!((z - 40.0).abs() < 1e-12);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
/// # References
///
/// Method: `docs/methods/position.md#analytic_sun_position` (derived in this repository).
///
/// # See also
/// [`hour_angle`] supplies the hour angle; [`solar_position`] includes SPA corrections.
///
/// Obtain time of day as an angle from [`crate::position::hour_angle`]. Use
/// [`crate::position::solar_position`] when you need the site and air corrections.
///
/// Optional reading: [equatorial
/// coordinates](https://en.wikipedia.org/wiki/Equatorial_coordinate_system). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn analytic_sun_position<T: Float>(
    latitude: T,
    declination: T,
    hour_angle: T,
) -> Result<(T, T), Error> {
    let c = T::from_f64;
    input_range("latitude", latitude, c(-90.0), c(90.0))?;
    input_range("declination", declination, c(-24.0), c(24.0))?;
    let (p, d) = (latitude.radians(), declination.radians());
    input_range("hour_angle", hour_angle, c(-180.0), c(180.0))?;
    let h = hour_angle.radians();
    let cosine = p.sin() * d.sin() + p.cos() * d.cos() * h.cos();
    let z = cosine.max(-T::ONE).min(T::ONE).acos().degrees();
    let south = h.cos() * p.sin() - d.tan() * p.cos();
    let a = h.sin().atan2(south).degrees() + c(180.0);
    Ok((z, a - c(360.0) * (a / c(360.0)).floor()))
}

/// Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.
///
/// Sunset hour angle in degrees: 180 for polar day, 0 for polar night.
/// # Usage
/// Finite latitude `[-90,90]`, declination `[-24,24]` degrees; no refraction.
/// # Errors
/// Returns [`Error::InvalidInput`] for inputs outside these ranges.
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::position::sunset_hour_angle(0.0_f64, 0.0), Ok(90.0));
/// ```
/// # References
///
/// Method: `docs/methods/position.md#sunset_hour_angle` (derived in this repository).
///
/// # See also
/// [`daily_extraterrestrial_horizontal`] integrates between sunrise and sunset.
///
/// [`crate::position::daily_extraterrestrial_horizontal`] uses this daylight span internally. Use
/// [`crate::position::sun_rise_transit_set`] for event times with its fixed apparent horizon.
///
/// Optional reading: [hour angle](https://en.wikipedia.org/wiki/Hour_angle). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn sunset_hour_angle<T: Float>(latitude: T, declination: T) -> Result<T, Error> {
    let c = T::from_f64;
    input_range("latitude", latitude, c(-90.0), c(90.0))?;
    input_range("declination", declination, c(-24.0), c(24.0))?;
    let (p, d) = (latitude.radians(), declination.radians());
    let a = p.sin() * d.sin();
    let b = p.cos() * d.cos();
    Ok(if a >= b {
        c(180.0)
    } else if -a >= b {
        T::ZERO
    } else {
        (-a / b).acos().degrees()
    })
}

/// Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for
/// daily sunlight on level ground.
///
/// Daily extraterrestrial horizontal irradiation in Wh/m² per day.
/// # Usage
/// Finite latitude in `[-90,90]`, declination in `[-24,24]` degrees, and
/// nonnegative finite `dni_extra` in W/m², held constant over the day.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, [`Error::NoValue`] on overflow.
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// use ricemath_solar::position::daily_extraterrestrial_horizontal;
/// assert_eq!(daily_extraterrestrial_horizontal(80.0_f64, -24.0, 1361.0), Ok(0.0));
/// ```
/// # References
///
/// Method: `docs/methods/position.md#daily_extraterrestrial_horizontal` (derived in this repository).
///
/// # See also
/// [`sunset_hour_angle`] sets the integration limits.
///
/// Provide the outside-air light level from [`crate::geometry::extraterrestrial_irradiance`]. The
/// integration uses [`crate::position::sunset_hour_angle`] to set the daylight span.
///
/// Optional reading: [irradiation](https://en.wikipedia.org/wiki/Solar_irradiance). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn daily_extraterrestrial_horizontal<T: Float>(
    latitude: T,
    declination: T,
    dni_extra: T,
) -> Result<T, Error> {
    let c = T::from_f64;
    input_range("latitude", latitude, c(-90.0), c(90.0))?;
    input_range("declination", declination, c(-24.0), c(24.0))?;
    let (p, d) = (latitude.radians(), declination.radians());
    input_range("dni_extra", dni_extra, T::ZERO, T::MAX)?;
    let ws = sunset_hour_angle(latitude, declination)?.radians();
    let integral = (p.cos() * d.cos() * ws.sin() + ws * p.sin() * d.sin()).max(T::ZERO);
    finite_value(dni_extra * (c(24.0) / T::PI * integral))
}

mod uncertain_forms;
pub use uncertain_forms::{
    AnglesP, AnglesU, analytic_sun_position_propagate, analytic_sun_position_u,
    daily_extraterrestrial_horizontal_propagate, daily_extraterrestrial_horizontal_u,
    hour_angle_propagate, hour_angle_u, sunset_hour_angle_propagate, sunset_hour_angle_u,
};

mod uncertain_spa;
pub use uncertain_spa::{
    SiteU, SunTimesP, SunTimesU, TopocentricP, TopocentricU, solar_position_propagate,
    solar_position_u, sun_rise_transit_set_propagate, sun_rise_transit_set_u,
};

#[rustfmt::skip]
#[path = "generated/position.rs"]
mod forms;
pub use forms::*;
