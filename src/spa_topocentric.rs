//! The topocentric part of the solar position algorithm (SPA) of Reda and Andreas (2004):
//! parallax, refraction, zenith and azimuth for a site.
//!
//! Row `SPA-TOPOCENTRIC`; replay and property tests are in `tests/spa_topocentric.rs`.
//!
//! Function to write (keep the signature exactly; `f64` only, design point C2 of `PLAN.md`):
//!
//! ```text
//! pub fn spa_topocentric(geocentric: &Geocentric, site: &Site) -> Result<Topocentric, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, function `spa_topocentric`, one row per field of
//! [`crate::Topocentric`] (the column `variant` names the field). The arguments `a1` .. `a10`
//! are `right_ascension`, `declination`, `radius_vector`, `apparent_sidereal_time` of the
//! [`crate::Geocentric`] (the test sets the other fields to 0 with `Geocentric::default()`)
//! and the six fields of [`crate::Site`] in their order.
//!
//! The function reads only these four fields of `geocentric`. Inputs, checked in this order
//! (names as the fields): `right_ascension` finite; `declination` in `[-90, 90]`;
//! `radius_vector` finite and greater than 0; `apparent_sidereal_time` finite; `latitude` in
//! `[-90, 90]`; `longitude` in `[-180, 180]`; `elevation` at least `-6_500_000` and finite;
//! `pressure` greater than 0 and at most 5000; `temperature` in `[-273, 6000]`;
//! `atmospheric_refraction` in `[-5, 5]` (`crate::error::check_finite`, `check_range`,
//! `check_positive`).
//!
//! Method (all `f64` through the `Float` trait; keep the operation order: the fixture
//! tolerances were measured for it, `tools/oracle/formulas.py` function `spa_topocentric`):
//!
//! ```text
//! limit(x) = x - 360 * floor(x / 360)
//! (alpha, delta, R, nu) = the four geocentric fields; (phi_deg, sigma, E, P, T, refr) = site
//! H   = limit(nu + sigma - alpha)
//! xi  = radians(8.794 / (3600 * R));  phi = radians(phi_deg)
//! u   = atan(0.99664719 * tan(phi));  he = E / 6378140
//! x   = cos(u) + he * cos(phi);  y = 0.99664719 * sin(u) + he * sin(phi)
//! h = radians(H), d = radians(delta);  sx = x * sin(xi);  den = cos(d) - sx * cos(h)
//! dalpha = atan2(-sx * sin(h), den)                                       (radians)
//! d_t = atan2((sin(d) - y * sin(xi)) * cos(dalpha), den)                  (radians)
//! da = degrees(dalpha);  H_t = H - da;  h_t = radians(H_t)
//! e0  = degrees(asin(sin(phi) * sin(d_t) + cos(phi) * cos(d_t) * cos(h_t)))
//! de  = 0 when e0 < -(0.26667 + refr), else
//!       (P / 1010) * (283 / (273 + T)) * (1.02 / (60 * tan(radians(e0 + 10.3 / (e0 + 5.11)))))
//! e   = e0 + de
//! az  = limit(degrees(atan2(sin(h_t), cos(h_t) * sin(phi) - tan(d_t) * cos(phi))) + 180)
//! ```
//!
//! The result fields: `hour_angle` `H_t`, `right_ascension` alpha + da, `declination`
//! `degrees(d_t)`, `elevation_uncorrected` e0, `elevation` e, `zenith` 90 - e, `azimuth` az
//! (eastward from north). Each field must be finite (else `Error::NoValue`).

use crate::error::{check_finite, check_positive, check_range, value};
use crate::{Error, Float, Geocentric, Site, Topocentric};

/// Finds where the Sun appears in the sky at your site. Use it after you calculate the position
/// from the centre of Earth.
///
/// Computes the topocentric solar position using SPA parallax and atmospheric refraction.
///
/// Parallax uses `atan2(-x sin(xi) sin(H), cos(delta) - x sin(xi) cos(H))`.
/// Refraction adds `(P / 1010) * (283 / (273 + T)) *
/// (1.02 / (60 tan(radians(e0 + 10.3 / (e0 + 5.11)))))` above the horizon cutoff
/// `-(0.26667 + atmospheric_refraction)`. Zenith is `90 - elevation`;
/// azimuth is eastward from north in `[0, 360)`. All result angles are degrees.
///
/// Only four geocentric fields are read: finite right ascension and apparent sidereal
/// time, declination in `[-90, 90]` degrees, and positive finite radius vector in AU.
/// Site latitude is in `[-90, 90]`, longitude in `[-180, 180]` degrees, elevation is
/// finite and at least `-6_500_000` metres, pressure is in `(0, 5000]` mbar, temperature
/// in `[-273, 6000]` Celsius, and atmospheric refraction in `[-5, 5]` degrees.
///
/// # Usage
///
/// Use it to place one [`Geocentric`] instant at many sites; for one site from a Julian day,
/// call [`solar_position`](crate::solar_position) instead.
/// Angles are degrees (longitude east positive), `radius_vector` AU, `elevation` metres,
/// `temperature` Celsius, with the ranges above. `f64` only.
/// Common mistakes: `pressure` is in millibar, not pascal (101325 is rejected), and a
/// default [`Site`] is rejected because its `pressure` is 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid field: the four geocentric fields
/// `right_ascension`, `declination`, `radius_vector`, `apparent_sidereal_time`, then the
/// [`Site`] fields in declaration order, for a value that is not finite or outside its range.
/// [`Error::NoValue`] if a result field is not finite.
///
/// # f32 rule
///
/// `f64` only: it takes and gives no `f32` (design point C2 and adjustment 4 of `PLAN.md`).
///
/// # Examples
///
/// ```
/// use ricemath_solar::{Site, julian_day, spa_geocentric, spa_topocentric};
/// # fn main() -> Result<(), ricemath_solar::Error> {
/// let site = Site {
///     latitude: 39.742_476,
///     longitude: -105.1786,
///     elevation: 1830.14,
///     pressure: 820.0,
///     temperature: 11.0,
///     atmospheric_refraction: 0.5667,
/// };
/// // 2003-10-17 19:30:30 UT, delta_t = 67 s.
/// let jd = julian_day(2003, 10, 17.0 + 70_230.0 / 86_400.0)?;
/// let t = spa_topocentric(&spa_geocentric(jd, 67.0)?, &site)?;
/// assert!((t.zenith - 50.111_62).abs() <= 1e-5);
/// assert!((t.azimuth - 194.340_24).abs() <= 1e-5);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - [`spa_geocentric`](crate::spa_geocentric::spa_geocentric): the first half; makes the input.
/// - [`solar_position`](crate::solar_position): both halves in one call.
/// - [`cos_angle_of_incidence`](crate::cos_angle_of_incidence): uses the zenith and azimuth on a tilted plane.
///
/// Supply the output of [`crate::spa_geocentric::spa_geocentric`] here, or use
/// [`crate::position::solar_position`] for both calls together. Feed the returned Sun angles to
/// [`crate::geometry::cos_angle_of_incidence`].
///
/// Optional reading: [parallax](https://en.wikipedia.org/wiki/Parallax). These articles explain the
/// ideas; they are not scientific citations for this implementation.
pub fn spa_topocentric(geocentric: &Geocentric, site: &Site) -> Result<Topocentric, Error> {
    check_finite("right_ascension", geocentric.right_ascension)?;
    check_range("declination", geocentric.declination, -90.0, 90.0)?;
    check_positive("radius_vector", geocentric.radius_vector)?;
    check_finite("apparent_sidereal_time", geocentric.apparent_sidereal_time)?;
    check_range("latitude", site.latitude, -90.0, 90.0)?;
    check_range("longitude", site.longitude, -180.0, 180.0)?;
    check_range("elevation", site.elevation, -6_500_000.0, f64::MAX)?;
    check_positive("pressure", site.pressure)?;
    check_range("pressure", site.pressure, 0.0, 5000.0)?;
    check_range("temperature", site.temperature, -273.0, 6000.0)?;
    check_range(
        "atmospheric_refraction",
        site.atmospheric_refraction,
        -5.0,
        5.0,
    )?;

    let hour_angle =
        limit(geocentric.apparent_sidereal_time + site.longitude - geocentric.right_ascension);
    let xi = (8.794 / (3600.0 * geocentric.radius_vector)).radians();
    let phi = site.latitude.radians();
    let u = Float::atan(0.996_647_19 * Float::tan(phi));
    let he = site.elevation / 6_378_140.0;
    let x = Float::cos(u) + he * Float::cos(phi);
    let y = 0.996_647_19 * Float::sin(u) + he * Float::sin(phi);
    let h = hour_angle.radians();
    let d = geocentric.declination.radians();
    let sx = x * Float::sin(xi);
    let den = Float::cos(d) - sx * Float::cos(h);
    let dalpha = Float::atan2(-sx * Float::sin(h), den);
    let d_t = Float::atan2(
        (Float::sin(d) - y * Float::sin(xi)) * Float::cos(dalpha),
        den,
    );
    let da = dalpha.degrees();
    let topocentric_hour_angle = hour_angle - da;
    let h_t = topocentric_hour_angle.radians();
    let e0 = Float::asin(
        Float::sin(phi) * Float::sin(d_t) + Float::cos(phi) * Float::cos(d_t) * Float::cos(h_t),
    )
    .degrees();
    let de = if e0 < -(0.266_67 + site.atmospheric_refraction) {
        0.0
    } else {
        (site.pressure / 1010.0)
            * (283.0 / (273.0 + site.temperature))
            * (1.02 / (60.0 * Float::tan((e0 + 10.3 / (e0 + 5.11)).radians())))
    };
    let elevation = e0 + de;
    let azimuth = limit(
        Float::atan2(
            Float::sin(h_t),
            Float::cos(h_t) * Float::sin(phi) - Float::tan(d_t) * Float::cos(phi),
        )
        .degrees()
            + 180.0,
    );
    Ok(Topocentric {
        hour_angle: value(topocentric_hour_angle)?,
        right_ascension: value(geocentric.right_ascension + da)?,
        declination: value(d_t.degrees())?,
        elevation_uncorrected: value(e0)?,
        elevation: value(elevation)?,
        zenith: value(90.0 - elevation)?,
        azimuth: value(azimuth)?,
    })
}

fn limit(angle: f64) -> f64 {
    angle - 360.0 * Float::floor(angle / 360.0)
}

mod uncertain_forms;
pub(crate) use uncertain_forms::topocentric_dual;
pub use uncertain_forms::{spa_topocentric_propagate, spa_topocentric_u};
