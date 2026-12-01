//! Transposition to a tilted plane: isotropic and Hay-Davies sky diffuse, ground-reflected
//! and beam irradiance. Angles are in degrees; irradiances are in W/m².
//!
//! Row `TRANSPOSITION-HAY-DAVIES`; spec: `spec/transposition.yaml`.
//! Half-angle forms preserve accuracy near horizontal and downward-facing planes.

use crate::error::{Error, check_positive, check_range, value};
use crate::float::Float;
use crate::geometry::cos_angle_of_incidence;

/// Isotropic sky diffuse irradiance: `dhi * cos²(radians(surface_tilt) / 2)`.
///
/// Returns W/m². All inputs must be finite: `surface_tilt` in `[0, 180]` degrees,
/// `dhi` in `[0, T::MAX]` W/m².
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] indicates a nonfinite result.
///
/// # Examples
///
/// ```
/// let sky = ricemath_solar::transposition::isotropic_sky_diffuse(0.0_f64, 120.0)?;
/// assert_eq!(sky, 120.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn isotropic_sky_diffuse<T: Float>(surface_tilt: T, dhi: T) -> Result<T, Error> {
    check_range("surface_tilt", surface_tilt, T::ZERO, T::from_f64(180.0))?;
    check_range("dhi", dhi, T::ZERO, T::MAX)?;
    let c = (surface_tilt.radians() / T::TWO).cos();
    value(dhi * (c * c))
}

/// Ground-reflected irradiance: `ghi * albedo * sin²(radians(surface_tilt) / 2)`.
///
/// Returns W/m². All inputs must be finite: `surface_tilt` in `[0, 180]` degrees,
/// `ghi` in `[0, T::MAX]` W/m² and dimensionless `albedo` in `[0, 1]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] indicates a nonfinite result.
///
/// # Examples
///
/// ```
/// let ground = ricemath_solar::transposition::ground_diffuse(90.0_f64, 800.0, 0.25)?;
/// assert!((ground - 100.0).abs() < 1e-12);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn ground_diffuse<T: Float>(surface_tilt: T, ghi: T, albedo: T) -> Result<T, Error> {
    check_range("surface_tilt", surface_tilt, T::ZERO, T::from_f64(180.0))?;
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("albedo", albedo, T::ZERO, T::ONE)?;
    let s = (surface_tilt.radians() / T::TWO).sin();
    value(ghi * albedo * (s * s))
}

/// Beam irradiance on a plane: `dni * max(cos(angle_of_incidence), 0)`.
///
/// Returns W/m². All inputs must be finite. Tilt and zenith are in `[0, 180]`
/// degrees; both azimuths are in `[-360, 360]` degrees, eastward from north.
/// `dni` is in `[0, T::MAX]` W/m². A sun behind the plane contributes zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] indicates a nonfinite result.
///
/// # Examples
///
/// ```
/// let beam = ricemath_solar::transposition::beam_component(0.0_f64, 0.0, 0.0, 0.0, 800.0)?;
/// assert_eq!(beam, 800.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn beam_component<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    dni: T,
) -> Result<T, Error> {
    let cos_aoi =
        cos_angle_of_incidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)?;
    check_range("dni", dni, T::ZERO, T::MAX)?;
    value(dni * cos_aoi.max(T::ZERO))
}

/// Hay-Davies sky diffuse: `dhi * (Ai * Rb + (1 - Ai) * cos²(b / 2))`.
///
/// `Ai = dni / dni_extra`, `Rb = max(cos(angle_of_incidence), 0) /
/// max(cos(z), 0.01745)`, and `b` and `z` are tilt and zenith in radians.
/// Returns W/m². All inputs must be finite. Tilt and zenith are in `[0, 180]`
/// degrees; both azimuths are in `[-360, 360]` degrees, eastward from north.
/// `dni` and `dhi` are in `[0, T::MAX]` W/m²; `dni_extra` is positive W/m².
/// The anisotropy index `Ai` is used without clamping.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] indicates a nonfinite result.
///
/// # Examples
///
/// ```
/// let sky = ricemath_solar::transposition::hay_davies_sky_diffuse(
///     0.0_f64, 0.0, 0.0, 0.0, 0.0, 120.0, 1361.0,
/// )?;
/// assert_eq!(sky, 120.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
pub fn hay_davies_sky_diffuse<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    dni: T,
    dhi: T,
    dni_extra: T,
) -> Result<T, Error> {
    let cos_aoi =
        cos_angle_of_incidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)?;
    check_range("dni", dni, T::ZERO, T::MAX)?;
    check_range("dhi", dhi, T::ZERO, T::MAX)?;
    check_positive("dni_extra", dni_extra)?;
    let ai = dni / dni_extra;
    let cz = solar_zenith.radians().cos().max(T::from_f64(0.01745));
    let rb = cos_aoi.max(T::ZERO) / cz;
    let c = (surface_tilt.radians() / T::TWO).cos();
    value(dhi * (ai * rb + (T::ONE - ai) * (c * c)))
}
