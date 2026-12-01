//! The shared input and result types (design point C5 of `PLAN.md`).
//!
//! The solar position types hold `f64` values only (design point C2: a Julian day in `f32`
//! has a resolution of a quarter of a day). The irradiance components are generic.

/// An observer site of the solar position algorithm.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Site {
    /// Geographic latitude in degrees, north positive, in `[-90, 90]`.
    pub latitude: f64,
    /// Geographic longitude in degrees, east positive, in `[-180, 180]`.
    pub longitude: f64,
    /// Elevation above sea level in metres, at least `-6_500_000`.
    pub elevation: f64,
    /// Mean local air pressure in millibar (hPa), greater than 0 and at most 5000.
    pub pressure: f64,
    /// Mean local air temperature in degrees Celsius, in `[-273, 6000]`.
    pub temperature: f64,
    /// The atmospheric refraction at sunrise and sunset in degrees (0.5667 is the usual value),
    /// in `[-5, 5]`.
    pub atmospheric_refraction: f64,
}

/// The geocentric quantities of the solar position algorithm for one instant.
///
/// Angles in degrees. The topocentric part ([`Topocentric`]) reads only
/// `right_ascension`, `declination`, `radius_vector` and `apparent_sidereal_time`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Geocentric {
    /// Heliocentric longitude of the Earth, in `[0, 360]`.
    pub heliocentric_longitude: f64,
    /// Heliocentric latitude of the Earth.
    pub heliocentric_latitude: f64,
    /// Earth-Sun distance in astronomical units.
    pub radius_vector: f64,
    /// Nutation in longitude.
    pub nutation_longitude: f64,
    /// Nutation in obliquity.
    pub nutation_obliquity: f64,
    /// True obliquity of the ecliptic.
    pub true_obliquity: f64,
    /// Apparent geocentric longitude of the Sun.
    pub apparent_longitude: f64,
    /// Apparent sidereal time at Greenwich.
    pub apparent_sidereal_time: f64,
    /// Geocentric right ascension of the Sun, in `[0, 360]`.
    pub right_ascension: f64,
    /// Geocentric declination of the Sun.
    pub declination: f64,
    /// The equation of time in minutes, in `[-20, 20]`.
    pub equation_of_time: f64,
}

/// The topocentric position of the Sun for one site and instant. Angles in degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Topocentric {
    /// Topocentric local hour angle.
    pub hour_angle: f64,
    /// Topocentric right ascension.
    pub right_ascension: f64,
    /// Topocentric declination.
    pub declination: f64,
    /// Topocentric elevation angle without the refraction correction.
    pub elevation_uncorrected: f64,
    /// Topocentric elevation angle with the refraction correction.
    pub elevation: f64,
    /// Topocentric zenith angle (`90 - elevation`).
    pub zenith: f64,
    /// Topocentric azimuth angle, eastward from north, in `[0, 360]`.
    pub azimuth: f64,
}

/// Global horizontal, direct normal and diffuse horizontal irradiance, in the unit of the
/// inputs (W/m^2 for the clear-sky models).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Components<T> {
    /// Global horizontal irradiance (GHI).
    pub ghi: T,
    /// Direct normal irradiance (DNI).
    pub dni: T,
    /// Diffuse horizontal irradiance (DHI).
    pub dhi: T,
}
