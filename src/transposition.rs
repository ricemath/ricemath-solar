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
/// # Usage
///
/// Use it for sky diffuse spread evenly over the sky; use [`hay_davies_sky_diffuse`] when the
/// brightening around the sun matters and DNI and sun angles are known.
/// `surface_tilt` is in `[0, 180]` degrees; `dhi` (diffuse horizontal) is at least 0 W/m². Generic over `f32` and `f64`.
/// Common mistakes: giving the tilt in radians, or passing global instead of diffuse irradiance.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"surface_tilt"` or `"dhi"`, the first that is not finite or is
/// outside its range. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_solar::isotropic_sky_diffuse;
/// # fn main() -> Result<(), ricemath_solar::Error> {
/// // A vertical plane sees half of the sky.
/// let sky = isotropic_sky_diffuse(90.0_f64, 120.0)?;
/// assert!((sky - 60.0).abs() < 1e-12);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - [`hay_davies_sky_diffuse`]: sky diffuse with a circumsolar part.
/// - [`ground_diffuse`]: the ground-reflected part on the same plane.
/// - [`beam_component`]: the direct part on the same plane.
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
/// # Usage
///
/// Use it for light reflected by the ground onto a tilted plane; the sky part is
/// [`isotropic_sky_diffuse`] or [`hay_davies_sky_diffuse`].
/// `surface_tilt` is in `[0, 180]` degrees, `ghi` (global horizontal) at least 0 W/m²,
/// `albedo` in `[0, 1]`. Generic over `f32` and `f64`.
/// Common mistakes: albedo in percent (25 instead of 0.25), or `dhi` passed as `ghi`.
/// A horizontal plane facing up (tilt 0) gets 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"surface_tilt"`, `"ghi"` or `"albedo"`, the first that is not
/// finite or is outside its range. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_solar::ground_diffuse;
/// # fn main() -> Result<(), ricemath_solar::Error> {
/// let ground = ground_diffuse(90.0_f64, 800.0, 0.25)?;
/// assert!((ground - 100.0).abs() < 1e-12);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - [`isotropic_sky_diffuse`]: the evenly spread sky part.
/// - [`hay_davies_sky_diffuse`]: the sky part with a circumsolar term.
/// - [`beam_component`]: the direct part on the same plane.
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
/// # Usage
///
/// Use it for the direct irradiance on a plane; add a sky part ([`hay_davies_sky_diffuse`])
/// and [`ground_diffuse`] for the total. For the angle alone use
/// [`cos_angle_of_incidence`](crate::cos_angle_of_incidence).
/// Tilt and zenith are in `[0, 180]` degrees, azimuths in `[-360, 360]` degrees, `dni` at
/// least 0 W/m². Generic over `f32` and `f64`.
/// Common mistakes: passing a horizontal irradiance as `dni`, or azimuths measured from
/// south (here 180 is south).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"surface_tilt"`, `"surface_azimuth"`, `"solar_zenith"`,
/// `"solar_azimuth"` or `"dni"`, the first (in this order) that is not finite or is outside
/// its range. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_solar::beam_component;
/// # fn main() -> Result<(), ricemath_solar::Error> {
/// // A south-facing plane tilted 30 degrees, the sun in the south at zenith 30 degrees.
/// let beam = beam_component(30.0_f64, 180.0, 30.0, 180.0, 800.0)?;
/// assert!((beam - 800.0).abs() < 1e-12);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - [`cos_angle_of_incidence`](crate::cos_angle_of_incidence): the geometric factor without `dni`.
/// - [`hay_davies_sky_diffuse`]: the sky diffuse part on the same plane.
/// - [`ground_diffuse`]: the ground-reflected part.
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
/// # Usage
///
/// Use it for sky diffuse with a circumsolar part; without DNI or sun angles use
/// [`isotropic_sky_diffuse`]. It gives neither the beam nor the ground part.
/// Tilt and zenith are in `[0, 180]` degrees, azimuths in `[-360, 360]` degrees, `dni` and
/// `dhi` at least 0 W/m², `dni_extra` greater than 0 W/m². Generic over `f32` and `f64`.
/// Common mistakes: swapping `dni` and `dhi`, or passing a `dni_extra` of 0. `Ai` is not
/// clamped, so check that `dni` does not exceed `dni_extra` in measured data.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"surface_tilt"`, `"surface_azimuth"`, `"solar_zenith"`,
/// `"solar_azimuth"`, `"dni"`, `"dhi"` or `"dni_extra"`, the first (in this order) that is not
/// finite or is outside its range. [`Error::NoValue`] for a nonfinite result (for example a
/// `dni_extra` so small that `Ai` overflows).
///
/// # Examples
///
/// ```
/// use ricemath_solar::{hay_davies_sky_diffuse, isotropic_sky_diffuse};
/// # fn main() -> Result<(), ricemath_solar::Error> {
/// // With no beam (dni = 0) the model is isotropic.
/// let sky = hay_davies_sky_diffuse(30.0_f64, 180.0, 40.0, 180.0, 0.0, 120.0, 1361.0)?;
/// let isotropic = isotropic_sky_diffuse(30.0_f64, 120.0)?;
/// assert!((sky - isotropic).abs() < 1e-12);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - [`isotropic_sky_diffuse`]: the simpler model, without the circumsolar part.
/// - [`extraterrestrial_irradiance`](crate::extraterrestrial_irradiance): gives `dni_extra`.
/// - [`beam_component`]: the direct part on the same plane.
/// - [`ground_diffuse`]: the ground-reflected part.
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
