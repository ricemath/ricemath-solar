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

/// Tells you how directly sunlight strikes a surface. Use it to compare panel directions.
///
/// The cosine of the angle of incidence of the beam on a tilted plane.
///
/// # Usage
///
/// Use for beam projection onto a tilted plane; use [`crate::beam_component`]
/// when DNI is available and projected irradiance is needed directly.
/// All inputs are finite degrees: `surface_tilt` and `solar_zenith` in `[0, 180]`,
/// `surface_azimuth` and `solar_azimuth` in `[-360, 360]`. Tilt zero faces up;
/// use the same azimuth convention for both angles (eastward from north for SPA).
/// The dimensionless cosine is clamped to `[-1, 1]`; a negative value means
/// sun behind the plane, not negative irradiance. Do not pass radians.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite angle or one outside its
/// Usage range, checked in argument order.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::cos_angle_of_incidence;
/// assert_eq!(cos_angle_of_incidence(0.0_f64, 180.0, 0.0, 90.0)?, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/geometry.md#cos_angle_of_incidence` (derived in this repository).
///
/// # See also
///
/// [`crate::beam_component`] projects DNI and clips back-side illumination;
/// [`crate::solar_position`] supplies solar zenith and azimuth.
///
/// Use Sun angles from [`crate::position::solar_position`] and panel angles from
/// [`crate::geometry::tracker_surface`] if the panel moves.
/// [`crate::transposition::beam_component`] uses this alignment to project direct light.
///
/// Optional reading: [dot product](https://en.wikipedia.org/wiki/Dot_product). These articles
/// explain the ideas; they are not scientific citations for this implementation.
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

/// Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens
/// sunlight.
///
/// The relative optical air mass of Kasten and Young (1989).
///
/// # Usage
///
/// Use for dimensionless optical air mass from apparent zenith; use
/// [`absolute_air_mass`] afterward when pressure correction is required.
/// `zenith` is finite in `[0, 180]` degrees, measured from vertical.
/// Exactly 90 degrees has a value; above 90 degrees has no value.
/// Do not supply elevation above the horizon or angles in radians.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `zenith` or values outside
/// `[0, 180]`. Returns [`Error::NoValue`] for zenith above 90 degrees or a
/// nonfinite computed air mass.
///
/// # f32 rule
///
/// Published `f64` coefficient set (owner decision D45): computes in `f64` and rounds the
/// result once to the caller's type.
///
/// # Examples
///
/// ```
/// use ricemath_solar::relative_air_mass;
/// let am = relative_air_mass(60.0_f64)?;
/// assert!((1.0..2.0).contains(&am));
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`absolute_air_mass`] applies pressure correction;
/// [`crate::solar_position`] supplies apparent zenith;
/// [`crate::ineichen_perez`] consumes absolute air mass.
///
/// Adjust this result for pressure with [`crate::geometry::absolute_air_mass`]. That corrected
/// value supplies the air-mass input of [`crate::clearsky::ineichen_perez`].
///
/// Optional reading: [air mass](https://en.wikipedia.org/wiki/Air_mass_(solar_energy)). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn relative_air_mass<T: Float>(zenith: T) -> Result<T, Error> {
    check_range("zenith", zenith, T::ZERO, T::from_f64(180.0))?;
    if zenith > T::from_f64(90.0) {
        return Err(Error::NoValue {
            reason: "the zenith angle is above 90 degrees",
        });
    }
    // D45: the published Kasten and Young coefficients are evaluated in f64, then the
    // result is rounded once to the caller's type.
    let z = zenith.to_f64();
    let tail = Float::powf(96.079_95 - z, -1.6364);
    let am = 1.0 / (Float::cos(Float::radians(z)) + 0.505_72 * tail);
    value(T::from_f64(am))
}

/// Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea
/// level.
///
/// The absolute (pressure-corrected) air mass: `relative_air_mass * (pressure / 101325)`.
///
/// # Usage
///
/// Use to pressure-correct dimensionless relative air mass from
/// [`relative_air_mass`] for models such as [`crate::ineichen_perez`].
/// `relative_air_mass` is finite and positive; `pressure` is finite and positive
/// in Pa. Output is dimensionless. Pressure is in pascals, whereas [`crate::Site`]
/// uses millibar; zero pressure is invalid.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite or nonpositive
/// `relative_air_mass`, then `pressure`. Returns [`Error::NoValue`] if the
/// pressure-corrected result is nonfinite, for example after overflow.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::absolute_air_mass;
/// assert_eq!(absolute_air_mass(2.0_f64, 101_325.0).unwrap(), 2.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/geometry.md#absolute_air_mass`.
///
/// # See also
///
/// [`relative_air_mass`] estimates air mass without pressure correction;
/// [`crate::ineichen_perez`] uses the corrected value.
///
/// Call [`crate::geometry::relative_air_mass`] first. Pass the corrected amount of air to
/// [`crate::clearsky::ineichen_perez`].
///
/// Optional reading: [air mass](https://en.wikipedia.org/wiki/Air_mass_(solar_energy)). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn absolute_air_mass<T: Float>(relative_air_mass: T, pressure: T) -> Result<T, Error> {
    check_positive("relative_air_mass", relative_air_mass)?;
    check_positive("pressure", pressure)?;
    value(relative_air_mass * (pressure / T::from_f64(101_325.0)))
}

/// Estimates sunlight power outside the air around Earth for a day of the year. Use it as the
/// starting light level for a sunlight model.
///
/// The extraterrestrial normal irradiance of a day of the year (Spencer's Fourier series of
/// the Earth-Sun distance factor), in the unit of `solar_constant`.
///
/// # Usage
///
/// Use to obtain normal extraterrestrial irradiance for [`crate::erbs`] or
/// [`crate::ineichen_perez`]; use [`crate::haurwitz_ghi`] for surface clear-sky GHI.
/// `day_of_year` is finite in `[1, 367)` (1 is January 1 at 0 h; fractions allowed).
/// `solar_constant` is finite and positive, typically supplied in W/m²;
/// the output has the same unit. Use a day of year, not a Julian day;
/// this returns normal irradiance, not its horizontal projection.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `day_of_year` or a value outside
/// `[1, 367)`, then for nonfinite or nonpositive `solar_constant`.
/// Returns [`Error::NoValue`] if the computed irradiance is nonfinite.
///
/// # f32 rule
///
/// Published `f64` coefficient set (owner decision D45): computes in `f64` and rounds the
/// result once to the caller's type.
///
/// # Examples
///
/// ```
/// use ricemath_solar::extraterrestrial_irradiance;
/// let e = extraterrestrial_irradiance(1.0_f64, 1361.0)?;
/// assert!(e > 1361.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`crate::clearness_index`] normalizes GHI using this normal irradiance;
/// [`crate::ineichen_perez`] uses it for clear-sky components.
///
/// Use this outside-air value in [`crate::decomposition::clearness_index`],
/// [`crate::clearsky::ineichen_perez`] or [`crate::position::daily_extraterrestrial_horizontal`].
///
/// Optional reading: [direct normal irradiance](https://en.wikipedia.org/wiki/Solar_irradiance).
/// These articles explain the ideas; they are not scientific citations for this implementation.
pub fn extraterrestrial_irradiance<T: Float>(
    day_of_year: T,
    solar_constant: T,
) -> Result<T, Error> {
    // D45: the published coefficients are evaluated in f64, then the result is
    // rounded once to the caller's type.
    value(T::from_f64(extraterrestrial_irradiance_in_f64::<f64>(
        day_of_year.to_f64(),
        solar_constant.to_f64(),
    )?))
}

/// The method of [`extraterrestrial_irradiance`], in the type it is called with.
fn extraterrestrial_irradiance_in_f64<T: Float>(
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

/// Checks the four angles shared by the tracker functions, in argument order.
fn check_tracker_frame<T: Float>(
    solar_zenith: T,
    solar_azimuth: T,
    axis_tilt: T,
    axis_azimuth: T,
) -> Result<(), Error> {
    let d360 = T::from_f64(360.0);
    check_range("solar_zenith", solar_zenith, T::ZERO, T::from_f64(180.0))?;
    check_range("solar_azimuth", solar_azimuth, -d360, d360)?;
    check_half_open("axis_tilt", axis_tilt, T::ZERO, T::from_f64(90.0))?;
    check_range("axis_azimuth", axis_azimuth, -d360, d360)
}

/// The sun angle in the tracker frame, in degrees, for checked inputs.
fn ideal_angle<T: Float>(solar_zenith: T, solar_azimuth: T, axis_tilt: T, axis_azimuth: T) -> T {
    let z = solar_zenith.radians();
    let d = (solar_azimuth - axis_azimuth).radians();
    let b = axis_tilt.radians();
    let across = z.sin() * d.sin();
    let normal = b.cos() * z.cos() - b.sin() * z.sin() * d.cos();
    across.atan2(normal).degrees()
}

/// Finds the turn that points a panel toward the Sun around one axis. Use it before you apply
/// movement limits or row shade control.
///
/// The single-axis tracker rotation that points the panel normal at the sun, in degrees.
///
/// # Usage
///
/// Use for the rotation without row shading or travel limit; use [`tracker_rotation`] for a
/// real plant. The sun vector is written in the tracker frame (the axis, the normal
/// to the axis in the vertical plane, and their cross product); the angle is `atan2(x, z)`.
/// Angles are finite degrees: `solar_zenith` in `[0, 180]`, `solar_azimuth` and `axis_azimuth`
/// in `[-360, 360]`, `axis_tilt` in `[0, 90)`. The axis rises toward `axis_azimuth`. A positive
/// rotation is clockwise when you look along the axis azimuth.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite angle or one outside its range, checked in
/// argument order. Returns [`Error::NoValue`] if the result is nonfinite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::geometry::tracker_ideal_rotation;
/// let noon = tracker_ideal_rotation(40.0_f64, 180.0, 0.0, 180.0)?;
/// assert!(noon.abs() < 1e-12);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/geometry.md#tracker_ideal_rotation` (derived in this repository).
/// - Marion et al. (2013), Rotation Angle for the Optimum Tracking of One-Axis Trackers; see-also; locator: missing; read: none.
/// - Anderson et al. (2020), Slope-Aware Backtracking for Single-Axis Trackers; see-also; locator: missing; read: none.
///
/// # See also
///
/// [`tracker_rotation`] adds backtracking and the travel limit;
/// [`tracker_surface`] gives the tilt and azimuth of the panel.
///
/// [`crate::geometry::tracker_rotation`] adds movement limits and optional shade control. Convert
/// either turn to panel angles with [`crate::geometry::tracker_surface`].
///
/// Optional reading: [solar tracker](https://en.wikipedia.org/wiki/Solar_tracker). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn tracker_ideal_rotation<T: Float>(
    solar_zenith: T,
    solar_azimuth: T,
    axis_tilt: T,
    axis_azimuth: T,
) -> Result<T, Error> {
    check_tracker_frame(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth)?;
    value(ideal_angle(
        solar_zenith,
        solar_azimuth,
        axis_tilt,
        axis_azimuth,
    ))
}

/// Finds a panel turn within its movement limits. You can also reduce shade between rows.
///
/// The single-axis tracker rotation with optional backtracking and a travel limit, in degrees.
///
/// # Usage
///
/// Use for the rotation of a real plant. Start from [`tracker_ideal_rotation`]. When
/// `backtrack` is true and `|cos(theta)| / gcr < 1`, the result is
/// `theta - sign(theta) * acos(|cos(theta)| / gcr)`, so rows do not shade each other.
/// Then the result is clamped to `[-max_angle, max_angle]`. `max_angle` is in `(0, 90]` degrees
/// and `gcr` (ground coverage ratio) is in `(0, 1]`. Other inputs follow
/// [`tracker_ideal_rotation`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite or out-of-range input, checked in argument
/// order. Returns [`Error::NoValue`] if `solar_zenith` is 90 degrees or more, or the result
/// is nonfinite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::geometry::tracker_rotation;
/// let r = tracker_rotation(80.0_f64, 100.0, 0.0, 180.0, 60.0, 0.4, true)?;
/// assert!(r.abs() <= 60.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`tracker_ideal_rotation`] is the rotation without limits;
/// [`tracker_surface`] converts the rotation to a surface tilt and azimuth.
///
/// Use [`crate::geometry::tracker_ideal_rotation`] for the unrestricted turn. Feed the limited turn
/// into [`crate::geometry::tracker_surface`] before calculating sunlight on the panel.
///
/// Optional reading: [backtracking](https://en.wikipedia.org/wiki/Solar_tracker). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn tracker_rotation<T: Float>(
    solar_zenith: T,
    solar_azimuth: T,
    axis_tilt: T,
    axis_azimuth: T,
    max_angle: T,
    gcr: T,
    backtrack: bool,
) -> Result<T, Error> {
    check_tracker_frame(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth)?;
    check_positive("max_angle", max_angle)?;
    check_range("max_angle", max_angle, T::ZERO, T::from_f64(90.0))?;
    check_positive("gcr", gcr)?;
    check_range("gcr", gcr, T::ZERO, T::ONE)?;
    if solar_zenith >= T::from_f64(90.0) {
        return Err(Error::NoValue {
            reason: "the solar zenith angle is 90 degrees or more",
        });
    }
    let mut theta = ideal_angle(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth);
    let ratio = theta.radians().cos().abs() / gcr;
    if backtrack && ratio < T::ONE {
        let turn = ratio.acos().degrees();
        theta = if theta < T::ZERO {
            theta + turn
        } else {
            theta - turn
        };
    }
    value(theta.max(-max_angle).min(max_angle))
}

/// Tells you the slope and direction of a panel after a tracker turns it. Use these angles to
/// calculate light on the panel.
///
/// The tilt and azimuth of the panel normal of a single-axis tracker, in degrees.
///
/// # Usage
///
/// Use to feed [`cos_angle_of_incidence`] with the rotation from [`tracker_rotation`].
/// `rotation` is in `[-180, 180]` degrees; the axis angles follow [`tracker_ideal_rotation`].
/// The result is `(surface_tilt, surface_azimuth)`, tilt in `[0, 180]` and azimuth in `[0, 360)`
/// eastward from north. A flat panel has no defined azimuth and gives 0.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite or out-of-range input, checked in argument
/// order. Returns [`Error::NoValue`] if a result is nonfinite.
///
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::geometry::tracker_surface;
/// let (tilt, azimuth) = tracker_surface(30.0_f64, 0.0, 180.0)?;
/// assert!((tilt - 30.0).abs() < 1e-9 && (azimuth - 270.0).abs() < 1e-9);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/geometry.md#tracker_surface` (derived in this repository).
///
/// # See also
///
/// [`tracker_rotation`] supplies the rotation; [`cos_angle_of_incidence`] uses the result.
///
/// Supply a turn from [`crate::geometry::tracker_rotation`]. Pass the returned angles to
/// [`crate::geometry::cos_angle_of_incidence`] or [`crate::transposition::hay_davies_sky_diffuse`].
///
/// Optional reading: [solar irradiance](https://en.wikipedia.org/wiki/Solar_irradiance). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn tracker_surface<T: Float>(
    rotation: T,
    axis_tilt: T,
    axis_azimuth: T,
) -> Result<(T, T), Error> {
    let d360 = T::from_f64(360.0);
    check_range(
        "rotation",
        rotation,
        T::from_f64(-180.0),
        T::from_f64(180.0),
    )?;
    check_half_open("axis_tilt", axis_tilt, T::ZERO, T::from_f64(90.0))?;
    check_range("axis_azimuth", axis_azimuth, -d360, d360)?;
    let (sb, cb) = (axis_tilt.radians().sin(), axis_tilt.radians().cos());
    let (sg, cg) = (axis_azimuth.radians().sin(), axis_azimuth.radians().cos());
    let (st, ct) = (rotation.radians().sin(), rotation.radians().cos());
    let east = cg * st - sb * sg * ct;
    let north = -(sb * cg * ct) - sg * st;
    let up = cb * ct;
    let tilt = (east * east + north * north).sqrt().atan2(up).degrees();
    let mut azimuth = east.atan2(north).degrees();
    if azimuth < T::ZERO {
        azimuth = azimuth + d360;
    }
    // A tiny negative angle plus 360 rounds to 360; keep the half-open range [0, 360).
    if azimuth >= d360 {
        azimuth = T::ZERO;
    }
    Ok((value(tilt)?, value(azimuth)?))
}

/// Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the
/// row in front.
///
/// The sun elevation in the vertical plane perpendicular to fixed rows, in degrees.
///
/// # Usage
/// All angles are finite degrees; zenith is in `[0, 180]`, azimuths in `[-360, 360]`.
/// Azimuths use the convention of [`cos_angle_of_incidence`]. Output is in `[0, 180]`.
/// # Errors
/// Invalid inputs are checked in argument order; zenith above 90 gives [`Error::NoValue`].
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::geometry::profile_angle(0.0_f64, 0.0, 0.0)?, 90.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
/// # References
///
/// Method: `docs/methods/geometry.md#profile_angle` (derived in this repository).
/// - Passias et al. (1984), Shading effects in rows of solar cell panels; see-also; locator: missing; read: none.
///
/// # See also
/// [`row_shaded_fraction`] uses this angle for beam shading.
///
/// Use Sun angles from [`crate::position::solar_position`]. Pass the result to
/// [`crate::geometry::row_shaded_fraction`] with the row slope and spacing.
///
/// Optional reading: [projection](https://en.wikipedia.org/wiki/Vector_projection). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn profile_angle<T: Float>(
    solar_zenith: T,
    solar_azimuth: T,
    surface_azimuth: T,
) -> Result<T, Error> {
    let d360 = T::from_f64(360.0);
    check_range("solar_zenith", solar_zenith, T::ZERO, T::from_f64(180.0))?;
    check_range("solar_azimuth", solar_azimuth, -d360, d360)?;
    check_range("surface_azimuth", surface_azimuth, -d360, d360)?;
    if solar_zenith > T::from_f64(90.0) {
        return Err(Error::NoValue {
            reason: "the sun is below the horizon",
        });
    }
    let z = solar_zenith.radians();
    let across = z.sin() * (solar_azimuth - surface_azimuth).radians().cos();
    value(z.cos().max(T::ZERO).atan2(across).degrees())
}
/// Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky
/// light.
///
/// The angle to the adjacent row top from a fractional slant height, in degrees.
///
/// # Usage
/// Finite tilt is in `[0, 90]` degrees, ground coverage ratio in `(0, 1]`, height in `[0, 1]`.
/// Height zero is the row bottom; one is the top. Rows are long on flat ground.
/// # Errors
/// Returns [`Error::InvalidInput`] for inputs outside these ranges, in argument order.
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::geometry::masking_angle(30.0_f64, 0.5, 1.0)?, 0.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
/// # See also
/// [`masked_sky_view_factor`] applies this sky obstruction angle.
///
/// Pass this obstruction angle to [`crate::geometry::masked_sky_view_factor`]. Use
/// [`crate::geometry::row_shaded_fraction`] for direct-beam shade rather than blocked sky light.
///
/// Optional reading: [sky view factor](https://en.wikipedia.org/wiki/View_factor). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn masking_angle<T: Float>(surface_tilt: T, gcr: T, slant_height: T) -> Result<T, Error> {
    check_range("surface_tilt", surface_tilt, T::ZERO, T::from_f64(90.0))?;
    check_positive("gcr", gcr)?;
    check_range("gcr", gcr, T::ZERO, T::ONE)?;
    check_range("slant_height", slant_height, T::ZERO, T::ONE)?;
    let b = surface_tilt.radians();
    let span = gcr * (T::ONE - slant_height);
    value((span * b.sin()).atan2(T::ONE - span * b.cos()).degrees())
}
/// Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat
/// ground.
///
/// The beam-shaded fraction of a fixed row, clamped to `[0, 1]`.
///
/// # Usage
/// Finite profile angle is in `[0, 180]` degrees, tilt in `[0, 90]`, gcr in `(0, 1]`.
/// Uses `1 - sin(a) / (gcr sin(a + b))` for long rows on flat ground.
/// # Errors
/// Invalid inputs are checked in argument order. A sum at least 180 degrees or
/// a zero sum gives [`Error::NoValue`] (backside sun or a degenerate horizontal ray).
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::geometry::row_shaded_fraction(60.0_f64, 30.0, 0.3)?, 0.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
/// # See also
/// [`profile_angle`] projects the sun; [`masking_angle`] gives the shading threshold.
///
/// Calculate the slice’s Sun height with [`crate::geometry::profile_angle`] first. For blocked
/// scattered light, combine [`crate::geometry::masking_angle`] with
/// [`crate::geometry::masked_sky_view_factor`].
///
/// Optional reading: [geometric model](https://en.wikipedia.org/wiki/Mathematical_model). These
/// articles explain the ideas; they are not scientific citations for this implementation.
pub fn row_shaded_fraction<T: Float>(
    profile_angle: T,
    surface_tilt: T,
    gcr: T,
) -> Result<T, Error> {
    check_range("profile_angle", profile_angle, T::ZERO, T::from_f64(180.0))?;
    check_range("surface_tilt", surface_tilt, T::ZERO, T::from_f64(90.0))?;
    check_positive("gcr", gcr)?;
    check_range("gcr", gcr, T::ZERO, T::ONE)?;
    let sum = profile_angle + surface_tilt;
    if sum >= T::from_f64(180.0) || sum == T::ZERO {
        return Err(Error::NoValue {
            reason: "the sun is behind or parallel to the module plane",
        });
    }
    Ok(
        (T::ONE - profile_angle.radians().sin() / (gcr * sum.radians().sin()))
            .max(T::ZERO)
            .min(T::ONE),
    )
}
/// Estimates how much sky light remains after another row blocks part of the view. Use it to reduce
/// sky light on a fixed row.
///
/// The isotropic sky view factor with a masking angle, dimensionless in `[0, 1]`.
///
/// # Usage
/// Finite tilt and masking angle are in `[0, 90]` degrees. Evaluates
/// `(1 + cos(tilt + mask)) / 2` through its stable half-angle form.
/// # Errors
/// Returns [`Error::InvalidInput`] for inputs outside these ranges, in argument order.
/// # f32 rule
///
/// General algorithm (owner decision D45): computes in the caller's type, `f32` or `f64`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_solar::geometry::masked_sky_view_factor(0.0_f64, 0.0)?, 1.0);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
/// # See also
/// [`masking_angle`] supplies the obstruction; [`crate::isotropic_sky_diffuse`] assumes open sky.
///
/// Calculate the obstruction with [`crate::geometry::masking_angle`]. Multiply DHI by this factor
/// instead of using the unobstructed sky term from [`crate::transposition::isotropic_sky_diffuse`].
///
/// Optional reading: [view factor](https://en.wikipedia.org/wiki/View_factor). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn masked_sky_view_factor<T: Float>(surface_tilt: T, masking_angle: T) -> Result<T, Error> {
    check_range("surface_tilt", surface_tilt, T::ZERO, T::from_f64(90.0))?;
    check_range("masking_angle", masking_angle, T::ZERO, T::from_f64(90.0))?;
    let c = ((surface_tilt + masking_angle).radians() * T::HALF).cos();
    Ok(c * c)
}
mod uncertain_forms;
pub use uncertain_forms::{
    TrackerSurfaceP, TrackerSurfaceU, absolute_air_mass_propagate, absolute_air_mass_u,
    cos_angle_of_incidence_propagate, cos_angle_of_incidence_u,
    extraterrestrial_irradiance_propagate, extraterrestrial_irradiance_u,
    masked_sky_view_factor_propagate, masked_sky_view_factor_u, masking_angle_propagate,
    masking_angle_u, profile_angle_propagate, profile_angle_u, relative_air_mass_propagate,
    relative_air_mass_u, row_shaded_fraction_propagate, row_shaded_fraction_u,
    tracker_ideal_rotation_propagate, tracker_ideal_rotation_u, tracker_rotation_propagate,
    tracker_rotation_u, tracker_surface_propagate, tracker_surface_u,
};

#[rustfmt::skip]
#[path = "generated/geometry.rs"]
mod forms;
pub use forms::*;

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
