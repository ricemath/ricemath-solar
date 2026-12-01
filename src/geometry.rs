//! Sun-surface geometry, air mass and extraterrestrial irradiance.
//!
//! Row: seed. Spec: `spec/geometry.yaml`. Fixture rows: `tests/fixtures/values.tsv` and the
//! `_f32` twin, functions `cos_angle_of_incidence`, `relative_air_mass`, `absolute_air_mass`
//! and `extraterrestrial_irradiance`.
//!
//! Angles are in degrees. A surface azimuth and a solar azimuth use the same convention (the
//! solar position algorithm of this crate gives the azimuth eastward from north). Each method
//! is written in its function doc; keep the operation order: the fixture tolerances were
//! measured for it (`tools/oracle/formulas.py`).

use crate::error::{Error, check_half_open, check_positive, check_range, value};
use crate::float::Float;

/// The cosine of the angle of incidence of the beam on a tilted plane.
///
/// `surface_tilt` in `[0, 180]` (0: horizontal, facing up), `surface_azimuth` and
/// `solar_azimuth` in `[-360, 360]`, `solar_zenith` in `[0, 180]`. Method:
///
/// ```text
/// b = radians(surface_tilt), z = radians(solar_zenith), d = radians(solar_azimuth - surface_azimuth)
/// v = cos(b) cos(z) + sin(b) sin(z) cos(d), then clamped to [-1, 1]
/// ```
///
/// A negative value means that the sun is behind the plane.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_solar::geometry::cos_angle_of_incidence;
/// // A horizontal plane: the cosine of the zenith angle.
/// let c = cos_angle_of_incidence(0.0_f64, 180.0, 60.0, 90.0).unwrap();
/// assert!((c - 0.5).abs() < 1e-15);
/// ```
pub fn cos_angle_of_incidence<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
) -> Result<T, Error> {
    let (d180, d360) = (T::from_f64(180.0), T::from_f64(360.0));
    check_range("surface_tilt", surface_tilt, T::ZERO, d180)?;
    check_range("surface_azimuth", surface_azimuth, -d360, d360)?;
    check_range("solar_zenith", solar_zenith, T::ZERO, d180)?;
    check_range("solar_azimuth", solar_azimuth, -d360, d360)?;
    let b = surface_tilt.radians();
    let z = solar_zenith.radians();
    let d = (solar_azimuth - surface_azimuth).radians();
    let v = b.cos() * z.cos() + b.sin() * z.sin() * d.cos();
    Ok(v.min(T::ONE).max(-T::ONE))
}

/// The relative optical air mass of Kasten and Young (1989).
///
/// `zenith` (degrees, the apparent zenith angle) in `[0, 180]`. Method:
///
/// ```text
/// 1 / (cos(radians(zenith)) + 0.50572 * (96.07995 - zenith)^(-1.6364))
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] `"zenith"` outside `[0, 180]`; [`Error::NoValue`] for a zenith
/// angle above 90 degrees (the sun below the horizon).
///
/// # Example
///
/// ```
/// use ricemath_solar::geometry::relative_air_mass;
/// let am = relative_air_mass(60.0_f64).unwrap();
/// assert!((am - 1.993_7).abs() < 1e-3);
/// ```
pub fn relative_air_mass<T: Float>(zenith: T) -> Result<T, Error> {
    check_range("zenith", zenith, T::ZERO, T::from_f64(180.0))?;
    if zenith > T::from_f64(90.0) {
        return Err(Error::NoValue {
            reason: "the zenith angle is above 90 degrees",
        });
    }
    let tail = (T::from_f64(96.079_95) - zenith).powf(T::from_f64(-1.6364));
    value(T::ONE / (zenith.radians().cos() + T::from_f64(0.505_72) * tail))
}

/// The absolute (pressure-corrected) air mass: `relative_air_mass * (pressure / 101325)`.
///
/// `relative_air_mass` finite and greater than 0; `pressure` in pascal, finite and greater
/// than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"relative_air_mass"` or `"pressure"`.
///
/// # Example
///
/// ```
/// use ricemath_solar::geometry::absolute_air_mass;
/// assert_eq!(absolute_air_mass(2.0_f64, 101_325.0).unwrap(), 2.0);
/// ```
pub fn absolute_air_mass<T: Float>(relative_air_mass: T, pressure: T) -> Result<T, Error> {
    check_positive("relative_air_mass", relative_air_mass)?;
    check_positive("pressure", pressure)?;
    value(relative_air_mass * (pressure / T::from_f64(101_325.0)))
}

/// The extraterrestrial normal irradiance of a day of the year (Spencer's Fourier series of
/// the Earth-Sun distance factor), in the unit of `solar_constant`.
///
/// `day_of_year` in `[1, 367)` (1.0 is January 1, 0 h; a fraction is allowed);
/// `solar_constant` finite and greater than 0 (for example 1361 W/m^2). Method:
///
/// ```text
/// g = (day_of_year - 1) * (2 pi / 365), g2 = 2 g
/// f = 1.00011 + 0.034221 cos(g) + 0.00128 sin(g) + 0.000719 cos(g2) + 0.000077 sin(g2)
/// result = solar_constant * f
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] `"day_of_year"` or `"solar_constant"`.
///
/// # Example
///
/// ```
/// use ricemath_solar::geometry::extraterrestrial_irradiance;
/// let e = extraterrestrial_irradiance(1.0_f64, 1361.0).unwrap();
/// assert!((e - 1361.0 * 1.035_050).abs() < 1e-9);
/// ```
pub fn extraterrestrial_irradiance<T: Float>(
    day_of_year: T,
    solar_constant: T,
) -> Result<T, Error> {
    check_half_open("day_of_year", day_of_year, T::ONE, T::from_f64(367.0))?;
    check_positive("solar_constant", solar_constant)?;
    let g = (day_of_year - T::ONE) * (T::TWO * T::PI / T::from_f64(365.0));
    let g2 = T::TWO * g;
    let f = T::from_f64(1.000_11)
        + T::from_f64(0.034_221) * g.cos()
        + T::from_f64(0.001_28) * g.sin()
        + T::from_f64(0.000_719) * g2.cos()
        + T::from_f64(0.000_077) * g2.sin();
    value(solar_constant * f)
}

#[cfg(test)]
mod tests {
    use super::{
        absolute_air_mass, cos_angle_of_incidence, extraterrestrial_irradiance, relative_air_mass,
    };
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn limits_and_errors() {
        assert_eq!(cos_angle_of_incidence(0.0_f64, 0.0, 0.0, 0.0), Ok(1.0));
        assert_eq!(cos_angle_of_incidence(180.0_f32, 0.0, 0.0, 0.0), Ok(-1.0));
        assert!(matches!(
            cos_angle_of_incidence(181.0_f64, 0.0, 0.0, 0.0),
            Err(Error::InvalidInput {
                name: "surface_tilt",
                ..
            })
        ));
        assert!(matches!(
            relative_air_mass(90.5_f64),
            Err(Error::NoValue { .. })
        ));
        let am = relative_air_mass(0.0_f32).unwrap();
        assert!(Float::abs(am - 1.0) < 1e-3);
        assert!(absolute_air_mass(1.0_f64, 0.0).is_err());
        assert!(extraterrestrial_irradiance(367.0_f64, 1361.0).is_err());
    }
}
