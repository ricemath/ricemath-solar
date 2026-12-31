//! Transposition to a tilted plane: isotropic and Hay-Davies sky diffuse, ground-reflected
//! and beam irradiance. Angles are in degrees; irradiances are in W/m².
//!
//! Row `TRANSPOSITION-HAY-DAVIES`; spec: `spec/transposition.yaml`.
//! Half-angle forms preserve accuracy near horizontal and downward-facing planes.

use crate::error::{Error, check_positive, check_range, value};
use crate::float::Float;
use crate::geometry::cos_angle_of_incidence;

/// Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally
/// bright in every direction.
///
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
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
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
/// # References
///
/// Method: `docs/methods/transposition.md#isotropic_sky_diffuse` (derived in this repository).
///
/// # See also
///
/// - [`hay_davies_sky_diffuse`]: sky diffuse with a circumsolar part.
/// - [`ground_diffuse`]: the ground-reflected part on the same plane.
/// - [`beam_component`]: the direct part on the same plane.
///
/// Add [`crate::transposition::beam_component`] and [`crate::transposition::ground_diffuse`] for
/// total panel sunlight. [`crate::transposition::hay_davies_sky_diffuse`] is an alternative when
/// the sky is not uniformly bright.
///
/// Optional reading: [isotropic](https://en.wikipedia.org/wiki/Isotropy). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn isotropic_sky_diffuse<T: Float>(surface_tilt: T, dhi: T) -> Result<T, Error> {
    check_range("surface_tilt", surface_tilt, T::ZERO, T::from_f64(180.0))?;
    check_range("dhi", dhi, T::ZERO, T::MAX)?;
    let c = (surface_tilt.radians() / T::TWO).cos();
    value(dhi * (c * c))
}

/// Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light
/// on the panel.
///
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
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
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
/// # References
///
/// Method: `docs/methods/transposition.md#ground_diffuse` (derived in this repository).
///
/// # See also
///
/// - [`isotropic_sky_diffuse`]: the evenly spread sky part.
/// - [`hay_davies_sky_diffuse`]: the sky part with a circumsolar term.
/// - [`beam_component`]: the direct part on the same plane.
///
/// Add this to [`crate::transposition::beam_component`] and a sky term such as
/// [`crate::transposition::isotropic_sky_diffuse`]. Use total horizontal sunlight from measurements
/// or [`crate::clearsky::ineichen_perez`].
///
/// Optional reading: [albedo](https://en.wikipedia.org/wiki/Albedo). These articles explain the
/// ideas; they are not scientific citations for this implementation.
pub fn ground_diffuse<T: Float>(surface_tilt: T, ghi: T, albedo: T) -> Result<T, Error> {
    check_range("surface_tilt", surface_tilt, T::ZERO, T::from_f64(180.0))?;
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("albedo", albedo, T::ZERO, T::ONE)?;
    let s = (surface_tilt.radians() / T::TWO).sin();
    value(ghi * albedo * (s * s))
}

/// Finds direct sunlight power on a panel with a given slope and direction. Use it to account for
/// light that strikes at an angle.
///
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
/// [`cos_angle_of_incidence`].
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
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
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
/// # References
///
/// Method: `docs/methods/transposition.md#beam_component` (derived in this repository).
///
/// # See also
///
/// - [`cos_angle_of_incidence`]: the geometric factor without `dni`.
/// - [`hay_davies_sky_diffuse`]: the sky diffuse part on the same plane.
/// - [`ground_diffuse`]: the ground-reflected part.
///
/// The alignment comes from [`crate::geometry::cos_angle_of_incidence`]. Combine this beam with
/// [`crate::transposition::ground_diffuse`] and [`crate::transposition::isotropic_sky_diffuse`] for
/// the total on the panel.
///
/// Optional reading: [cosine of the incidence
/// angle](https://en.wikipedia.org/wiki/Angle_of_incidence_(optics)). These articles explain the
/// ideas; they are not scientific citations for this implementation.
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

/// Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as
/// the Hay and Davies alternative to a uniformly bright sky.
///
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
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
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
///
/// Provide components from [`crate::decomposition::erbs`] or [`crate::clearsky::ineichen_perez`].
/// Add [`crate::transposition::beam_component`] and [`crate::transposition::ground_diffuse`] to the
/// result.
///
/// Optional reading: [anisotropic](https://en.wikipedia.org/wiki/Anisotropy). These articles
/// explain the ideas; they are not scientific citations for this implementation.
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

/// Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon.
/// Use it as the Reindl alternative to a uniformly bright sky.
///
/// Reindl sky diffuse in W/m², including circumsolar and horizon brightening.
/// Uses the Reindl equation with a 0.01745 denominator floor and zero horizon
/// factor at GHI=0. Negative results are clamped to zero.
/// Tilt and zenith: `[0,180]` degrees; azimuths: `[-360,360]`; irradiances: finite nonnegative W/m² (`dni_extra` positive).
/// # Usage
/// Use with known DNI, GHI and DHI; anisotropy is not clamped.
/// # Errors
/// Returns [`Error::InvalidInput`] in argument order, or [`Error::NoValue`] for nonfinite arithmetic.
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// let y = ricemath_solar::transposition::reindl_sky_diffuse(30.0_f64, 180.0, 40.0, 180.0, 0.0, 120.0, 120.0, 1361.0).unwrap();
/// assert!(y > 0.0);
/// ```
/// # See also
/// [`hay_davies_sky_diffuse`], [`isotropic_sky_diffuse`].
///
/// Use [`crate::transposition::hay_davies_sky_diffuse`] for a related model without the added
/// horizon term. Add the separate beam from [`crate::transposition::beam_component`] and ground
/// reflection from [`crate::transposition::ground_diffuse`].
///
/// Optional reading: [nonuniform sky](https://en.wikipedia.org/wiki/Anisotropy). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn reindl_sky_diffuse<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    dni: T,
    ghi: T,
    dhi: T,
    dni_extra: T,
) -> Result<T, Error> {
    let ca = cos_angle_of_incidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)?;
    check_range("dni", dni, T::ZERO, T::MAX)?;
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("dhi", dhi, T::ZERO, T::MAX)?;
    check_positive("dni_extra", dni_extra)?;
    let ai = value(dni / dni_extra)?;
    let cz = solar_zenith.radians().cos();
    let rb = ca.max(T::ZERO) / cz.max(T::from_f64(0.01745));
    let f = if ghi == T::ZERO {
        T::ZERO
    } else {
        value((dni * cz / ghi).sqrt())?
    };
    let s = (surface_tilt.radians() / T::TWO).sin();
    let sky = isotropic_sky_diffuse(surface_tilt, T::ONE)?;
    Ok(value(dhi * (ai * rb + (T::ONE - ai) * sky * (T::ONE + f * (s * s * s))))?.max(T::ZERO))
}

/// Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the
/// Klucher alternative to a uniformly bright sky.
///
/// Klucher sky diffuse in W/m², clamped to zero.
/// `dhi*cos²(b/2)*(1+F*sin³(b/2))*(1+F*cos²(aoi)*sin³(z))`, with `F=1-(dhi/ghi)²` (zero at GHI=0).
/// Ranges match [`reindl_sky_diffuse`]; GHI and DHI are nonnegative. F is not clamped.
/// # Usage
/// Use with GHI and DHI. Horizontal tilt retains the final factor unless F=0.
/// # Errors
/// Returns [`Error::InvalidInput`] in argument order, or [`Error::NoValue`] for nonfinite arithmetic.
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// let y = ricemath_solar::transposition::klucher_sky_diffuse(0.0_f64, 180.0, 40.0, 180.0, 120.0, 120.0).unwrap();
/// assert_eq!(y, 120.0);
/// ```
/// # See also
/// [`reindl_sky_diffuse`], [`isotropic_sky_diffuse`].
///
/// This is an alternative to [`crate::transposition::isotropic_sky_diffuse`] when GHI and DHI are
/// known. Add [`crate::transposition::beam_component`] and [`crate::transposition::ground_diffuse`]
/// separately.
///
/// Optional reading: [nonuniform sky](https://en.wikipedia.org/wiki/Anisotropy). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn klucher_sky_diffuse<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    ghi: T,
    dhi: T,
) -> Result<T, Error> {
    let ca = cos_angle_of_incidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)?;
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("dhi", dhi, T::ZERO, T::MAX)?;
    let ratio = if ghi == T::ZERO { T::ONE } else { dhi / ghi };
    let f = value(T::ONE - ratio * ratio)?;
    let s = (surface_tilt.radians() / T::TWO).sin();
    let sz = solar_zenith.radians().sin();
    let sky = isotropic_sky_diffuse(surface_tilt, T::ONE)?;
    Ok(
        value(dhi * sky * (T::ONE + f * (s * s * s)) * (T::ONE + f * (ca * ca) * (sz * sz * sz)))?
            .max(T::ZERO),
    )
}

/// Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as
/// the King alternative to a uniformly bright sky.
///
/// King sky diffuse in W/m²: `dhi*cos²(b/2)+ghi*(0.012*z_deg-0.04)*sin²(b/2)`.
/// Negative results are clamped to zero. Tilt and zenith: finite `[0,180]` degrees; GHI and DHI:
/// finite nonnegative W/m².
/// # Usage
/// Use for an empirical horizon correction without azimuth or DNI inputs.
/// # Errors
/// Returns [`Error::InvalidInput`] in argument order, or [`Error::NoValue`] for nonfinite arithmetic.
/// # f32 rule
///
/// Published `f64` coefficient set (owner decision D45): computes in `f64` and rounds the
/// result once to the caller's type.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::transposition::king_sky_diffuse(0.0_f64, 40.0, 900.0,
/// 120.0).unwrap(), 120.0);
/// ```
/// # See also
/// [`isotropic_sky_diffuse`], [`klucher_sky_diffuse`].
///
/// Compare this with [`crate::transposition::isotropic_sky_diffuse`] or the direction-dependent
/// [`crate::transposition::hay_davies_sky_diffuse`]. Add [`crate::transposition::beam_component`]
/// and [`crate::transposition::ground_diffuse`] for total panel light.
///
/// Optional reading: [sky irradiance](https://en.wikipedia.org/wiki/Diffuse_sky_radiation). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn king_sky_diffuse<T: Float>(
    surface_tilt: T,
    solar_zenith: T,
    ghi: T,
    dhi: T,
) -> Result<T, Error> {
    // D45: the published coefficients are evaluated in f64, then the result is
    // rounded once to the caller's type.
    value(T::from_f64(king_sky_diffuse_in_f64::<f64>(
        surface_tilt.to_f64(),
        solar_zenith.to_f64(),
        ghi.to_f64(),
        dhi.to_f64(),
    )?))
}

/// The method of [`king_sky_diffuse`], in the type it is called with.
fn king_sky_diffuse_in_f64<T: Float>(
    surface_tilt: T,
    solar_zenith: T,
    ghi: T,
    dhi: T,
) -> Result<T, Error> {
    check_range("surface_tilt", surface_tilt, T::ZERO, T::from_f64(180.0))?;
    check_range("solar_zenith", solar_zenith, T::ZERO, T::from_f64(180.0))?;
    check_range("ghi", ghi, T::ZERO, T::MAX)?;
    check_range("dhi", dhi, T::ZERO, T::MAX)?;
    let s = (surface_tilt.radians() / T::TWO).sin();
    Ok(value(
        isotropic_sky_diffuse(surface_tilt, dhi)?
            + ghi * (T::from_f64(0.012) * solar_zenith - T::from_f64(0.04)) * (s * s),
    )?
    .max(T::ZERO))
}

/// The three parts of the Perez sky diffuse irradiance on a tilted plane, in W/m².
///
/// The parts are not clamped. Their sum is the Perez result before the clamp at zero that
/// [`perez_sky_diffuse`] applies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PerezComponents<T> {
    /// Isotropic part: `dhi (1 - F1) (1 + cos T) / 2`.
    pub isotropic: T,
    /// Circumsolar part: `dhi F1 a / b`.
    pub circumsolar: T,
    /// Horizon part: `dhi F2 sin T`.
    pub horizon: T,
}

/// Lower bounds of the sky clearness bins 2 to 8 (bin 1 starts at 1). Perez et al. 1990, as
/// given on the Sandia PV Performance Modeling Collaborative page "Perez Sky Diffuse Model".
const PEREZ_BINS: [f64; 7] = [1.065, 1.230, 1.500, 1.950, 2.800, 4.500, 6.200];

/// Rows `f11 f12 f13 f21 f22 f23` of bins 1 to 8, from the same page.
const PEREZ_COEF: [[f64; 6]; 8] = [
    [-0.008, 0.588, -0.062, -0.060, 0.072, -0.022],
    [0.130, 0.683, -0.151, -0.019, 0.066, -0.029],
    [0.330, 0.487, -0.221, 0.055, -0.064, -0.026],
    [0.568, 0.187, -0.295, 0.109, -0.152, -0.014],
    [0.873, -0.392, -0.362, 0.226, -0.462, 0.001],
    [1.132, -1.237, -0.412, 0.288, -0.823, 0.056],
    [1.060, -1.600, -0.359, 0.264, -1.127, 0.131],
    [0.678, -0.327, -0.250, 0.156, -1.377, 0.251],
];

/// The coefficient row of bin number `bin` (0 to 7); the last row for a larger number.
fn perez_row(bin: usize) -> [f64; 6] {
    PEREZ_COEF
        .get(bin)
        .or(PEREZ_COEF.last())
        .copied()
        .unwrap_or([0.0; 6])
}

/// Splits the Perez 1990 sky diffuse irradiance on a tilted plane into its three parts. Use it
/// to see which part drives the result.
///
/// Returns the isotropic, circumsolar and horizon parts in W/m². Angles are in degrees:
/// `surface_tilt` and `solar_zenith` in `[0, 180]`, azimuths in `[-360, 360]`. `dni`, `dhi`
/// and `airmass_absolute` are finite and at least 0; `dni_extra` is finite and above 0 (W/m²).
/// With `dhi = 0` every part is 0. The parts are not clamped: a negative sum is possible, and
/// [`perez_sky_diffuse`] then gives 0.
///
/// The sky clearness `e` picks one of eight bins (a value equal to a bound is in the higher
/// bin). The coefficients change at the bounds, so the result jumps there; this is a property of
/// the model, not an error of the code.
///
/// # Usage
///
/// Use it to see which part drives the Perez result, or to build your own sum. Common mistake:
/// giving the relative air mass instead of the absolute air mass.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first argument, in argument order, that is not finite or is
/// outside its range. [`Error::NoValue`] for a nonfinite result.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::transposition::{perez_components, perez_sky_diffuse};
/// let a = (30.0_f64, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3);
/// let p = perez_components(a.0, a.1, a.2, a.3, a.4, a.5, a.6, a.7).unwrap();
/// let y = perez_sky_diffuse(a.0, a.1, a.2, a.3, a.4, a.5, a.6, a.7).unwrap();
/// assert!((p.isotropic + p.circumsolar + p.horizon - y).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`perez_sky_diffuse`], [`hay_davies_sky_diffuse`], [`reindl_sky_diffuse`].
///
/// Optional reading: [anisotropy](https://en.wikipedia.org/wiki/Anisotropy). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn perez_components<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    dni: T,
    dhi: T,
    dni_extra: T,
    airmass_absolute: T,
) -> Result<PerezComponents<T>, Error> {
    let ca = cos_angle_of_incidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)?;
    check_range("dni", dni, T::ZERO, T::MAX)?;
    check_range("dhi", dhi, T::ZERO, T::MAX)?;
    check_positive("dni_extra", dni_extra)?;
    check_range("airmass_absolute", airmass_absolute, T::ZERO, T::MAX)?;
    if dhi == T::ZERO {
        return Ok(PerezComponents {
            isotropic: T::ZERO,
            circumsolar: T::ZERO,
            horizon: T::ZERO,
        });
    }
    let z = solar_zenith.radians();
    let kz3 = T::from_f64(1.041) * (z * z * z);
    let e = value(((dhi + dni) / dhi + kz3) / (T::ONE + kz3))?;
    let bin = PEREZ_BINS.iter().filter(|b| e >= T::from_f64(**b)).count();
    let c = perez_row(bin).map(T::from_f64);
    let d = value(dhi * airmass_absolute / dni_extra)?;
    let f1 = (c[0] + c[1] * d + z * c[2]).max(T::ZERO);
    let f2 = c[3] + c[4] * d + z * c[5];
    let a = ca.max(T::ZERO);
    let b = z.cos().max(T::from_f64(85.0).radians().cos());
    let t = surface_tilt.radians();
    let half = (t / T::TWO).cos();
    Ok(PerezComponents {
        isotropic: value(dhi * (T::ONE - f1) * (half * half))?,
        circumsolar: value(dhi * f1 * a / b)?,
        horizon: value(dhi * f2 * t.sin())?,
    })
}

/// Estimates scattered sky light on a sloped panel with the Perez 1990 model. Use it when you
/// want the model that most solar energy programs use as the standard.
///
/// Perez sky diffuse irradiance in W/m²: the sum of the three parts of [`perez_components`],
/// clamped at 0 (a negative sum gives 0). `dhi = 0` gives 0. Units and ranges are those of
/// [`perez_components`]; `airmass_absolute` is the absolute (pressure-corrected) air mass.
/// With `surface_tilt = 0` and a zenith below 85 degrees the result is `dhi` within rounding.
/// The model jumps at the bounds of the clearness bins.
///
/// # Usage
///
/// Use it with DNI and DHI from a decomposition or a clear-sky model, and the absolute air mass.
/// Add [`beam_component`] and [`ground_diffuse`] for the total on the panel.
///
/// # Errors
///
/// As [`perez_components`].
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::transposition::perez_sky_diffuse;
/// let y = perez_sky_diffuse(0.0_f64, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3).unwrap();
/// assert!((y - 100.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`perez_components`], [`reindl_sky_diffuse`], [`isotropic_sky_diffuse`].
///
/// Optional reading: [anisotropy](https://en.wikipedia.org/wiki/Anisotropy). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn perez_sky_diffuse<T: Float>(
    surface_tilt: T,
    surface_azimuth: T,
    solar_zenith: T,
    solar_azimuth: T,
    dni: T,
    dhi: T,
    dni_extra: T,
    airmass_absolute: T,
) -> Result<T, Error> {
    let p = perez_components(
        surface_tilt,
        surface_azimuth,
        solar_zenith,
        solar_azimuth,
        dni,
        dhi,
        dni_extra,
        airmass_absolute,
    )?;
    Ok(value(p.isotropic + p.circumsolar + p.horizon)?.max(T::ZERO))
}

mod uncertain_forms;
pub use uncertain_forms::{
    PerezComponentsP, PerezComponentsU, beam_component_propagate, beam_component_u,
    ground_diffuse_propagate, ground_diffuse_u, hay_davies_sky_diffuse_propagate,
    hay_davies_sky_diffuse_u, isotropic_sky_diffuse_propagate, isotropic_sky_diffuse_u,
    king_sky_diffuse_propagate, king_sky_diffuse_u, klucher_sky_diffuse_propagate,
    klucher_sky_diffuse_u, perez_components_propagate, perez_components_u,
    perez_sky_diffuse_propagate, perez_sky_diffuse_u, reindl_sky_diffuse_propagate,
    reindl_sky_diffuse_u,
};

#[rustfmt::skip]
#[path = "generated/transposition.rs"]
mod forms;
pub use forms::*;
