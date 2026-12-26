//! The uncertain forms (`_u` and `_propagate`) of the geometry functions.
//!
//! Each function gives the value of the plain call with the same bits. The derivatives are exact
//! (forward mode). Each seam (clamp, branch cut or branch) is decided at run time as corner or
//! jump, as `docs/uncertainty-scope.md` describes.

use super::{
    absolute_air_mass, cos_angle_of_incidence, extraterrestrial_irradiance, masked_sky_view_factor,
    masking_angle, profile_angle, relative_air_mass, row_shaded_fraction, tracker_ideal_rotation,
    tracker_rotation, tracker_surface,
};
use crate::Float;
use crate::uncertain::{
    Call, Correlation, Dual, Measured, Model, Output, OutputP, Propagated, Range, Seam, Spec,
    Uncertain, UncertainError, multi, pick, single, single_forms,
};

const POS: Range = (Some(0.0), None);
const ANGLE_360: Range = (Some(-360.0), Some(360.0));

/// The angle `atan2(y, x)` in degrees with the branch cut at +-180 as seam bit `k` of `sel`; the
/// second value is the deciding quantity (a constant when `x` is not negative: no seam).
fn atan2_cut<const N: usize>(y: Dual<N>, x: Dual<N>, sel: u32, k: usize) -> (Dual<N>, Dual<N>) {
    let ang = y.atan2(x).deg();
    if x.v >= 0.0 {
        return (ang, Dual::c(1.0));
    }
    let ang = if (sel >> k) & 1 == 1 {
        if y.v >= 0.0 {
            ang - Dual::c(360.0)
        } else {
            ang + Dual::c(360.0)
        }
    } else {
        ang
    };
    (ang, y)
}

const CUT: Seam = Seam {
    input: "solar_azimuth",
    reason: "the angle wraps at +-180 degrees",
};

// ---------------------------------------------------------------- cos_angle_of_incidence

const COS_AOI_SPEC: Spec<4> = Spec {
    names: [
        "surface_tilt",
        "surface_azimuth",
        "solar_zenith",
        "solar_azimuth",
    ],
    ranges: [
        (Some(0.0), Some(180.0)),
        ANGLE_360,
        (Some(0.0), Some(180.0)),
        ANGLE_360,
    ],
};

fn cos_aoi_with<T: Float>(
    values: &[T; 4],
    std_devs: &[T; 4],
    corr: Correlation<'_, T, 4>,
    strict: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let seams = [
        Seam {
            input: "surface_tilt",
            reason: "the cosine is clamped at 1",
        },
        Seam {
            input: "surface_tilt",
            reason: "the cosine is clamped at -1",
        },
    ];
    single(
        &COS_AOI_SPEC,
        cos_angle_of_incidence(values[0], values[1], values[2], values[3]),
        &call,
        &seams,
        |x: &[f64; 4], sel| {
            let b = Dual::var(x[0], 0).rad();
            let z = Dual::var(x[2], 2).rad();
            let d = (Dual::var(x[3], 3) - Dual::var(x[1], 1)).rad();
            let v = b.cos() * z.cos() + b.sin() * z.sin() * d.cos();
            let out = if !pick(v.v <= 1.0, sel, 0) {
                Dual::c(1.0)
            } else if !pick(v.v >= -1.0, sel, 1) {
                Dual::c(-1.0)
            } else {
                v
            };
            Model {
                out: [out],
                dec: [Dual::c(1.0) - v, v + Dual::c(1.0)],
            }
        },
    )
}

single_forms!(
    geometry,
    cos_angle_of_incidence,
    cos_angle_of_incidence_u,
    cos_angle_of_incidence_propagate,
    cos_aoi_with,
    4,
    [
        (surface_tilt, 30.0, 0.5),
        (surface_azimuth, 180.0, 1.0),
        (solar_zenith, 40.0, 0.5),
        (solar_azimuth, 150.0, 1.0)
    ],
    "The clamp of the cosine at 1 and -1 is a corner (the value is continuous): a nominal point within 2 standard deviations gives the result with a near-limit warning."
);

// ---------------------------------------------------------------- relative_air_mass

const RELATIVE_AIR_MASS_SPEC: Spec<1> = Spec {
    names: ["zenith"],
    ranges: [(Some(0.0), Some(90.0))],
};

fn relative_air_mass_with<T: Float>(
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Correlation<'_, T, 1>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    single(
        &RELATIVE_AIR_MASS_SPEC,
        relative_air_mass(values[0]),
        &call,
        &[],
        |x: &[f64; 1], _sel| {
            let z = Dual::var(x[0], 0);
            let tail = (Dual::c(96.079_95) - z).powf_c(-1.6364);
            let am = (z.rad().cos() + tail.scale(0.505_72)).powf_c(-1.0);
            Model { out: [am], dec: [] }
        },
    )
}

single_forms!(
    geometry,
    relative_air_mass,
    relative_air_mass_u,
    relative_air_mass_propagate,
    relative_air_mass_with,
    1,
    [(zenith, 40.0, 0.5)],
    "The zenith limit of 90 degrees is the edge of the range: a nominal zenith within 2 standard deviations of it gives the full result with a near-limit warning."
);

// ---------------------------------------------------------------- absolute_air_mass

const ABSOLUTE_AIR_MASS_SPEC: Spec<2> = Spec {
    names: ["relative_air_mass", "pressure"],
    ranges: [POS, POS],
};

fn absolute_air_mass_with<T: Float>(
    values: &[T; 2],
    std_devs: &[T; 2],
    corr: Correlation<'_, T, 2>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    single(
        &ABSOLUTE_AIR_MASS_SPEC,
        absolute_air_mass(values[0], values[1]),
        &call,
        &[],
        |x: &[f64; 2], _sel| {
            let r = Dual::var(x[0], 0);
            let p = Dual::var(x[1], 1);
            Model {
                out: [r * (p / Dual::c(101_325.0))],
                dec: [],
            }
        },
    )
}

single_forms!(
    geometry,
    absolute_air_mass,
    absolute_air_mass_u,
    absolute_air_mass_propagate,
    absolute_air_mass_with,
    2,
    [(relative_air_mass, 1.5, 0.05), (pressure, 95_000.0, 500.0)],
    "The result is the product of the two inputs scaled by the standard pressure; it has no seam."
);

// ---------------------------------------------------------------- extraterrestrial_irradiance

const EXTRA_SPEC: Spec<2> = Spec {
    names: ["day_of_year", "solar_constant"],
    ranges: [(Some(1.0), Some(367.0)), POS],
};

fn extra_with<T: Float>(
    values: &[T; 2],
    std_devs: &[T; 2],
    corr: Correlation<'_, T, 2>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    single(
        &EXTRA_SPEC,
        extraterrestrial_irradiance(values[0], values[1]),
        &call,
        &[],
        |x: &[f64; 2], _sel| {
            let g = (Dual::var(x[0], 0) - Dual::c(1.0)).scale(2.0 * core::f64::consts::PI / 365.0);
            let g2 = g.scale(2.0);
            let f = Dual::c(1.000_11)
                + g.cos().scale(0.034_221)
                + g.sin().scale(0.001_28)
                + g2.cos().scale(0.000_719)
                + g2.sin().scale(0.000_077);
            Model {
                out: [Dual::var(x[1], 1) * f],
                dec: [],
            }
        },
    )
}

single_forms!(
    geometry,
    extraterrestrial_irradiance,
    extraterrestrial_irradiance_u,
    extraterrestrial_irradiance_propagate,
    extra_with,
    2,
    [(day_of_year, 100.0, 1.0), (solar_constant, 1361.0, 0.5)],
    "The day of year may be a decimal number; the result has no seam."
);

// ---------------------------------------------------------------- tracker angles

/// The two arguments of the angle of the ideal tracker rotation.
fn ideal_parts<const N: usize>(
    zen: Dual<N>,
    az: Dual<N>,
    tilt: Dual<N>,
    axaz: Dual<N>,
) -> (Dual<N>, Dual<N>) {
    let z = zen.rad();
    let d = (az - axaz).rad();
    let b = tilt.rad();
    let across = z.sin() * d.sin();
    let normal = b.cos() * z.cos() - b.sin() * z.sin() * d.cos();
    (across, normal)
}

const IDEAL_SPEC: Spec<4> = Spec {
    names: ["solar_zenith", "solar_azimuth", "axis_tilt", "axis_azimuth"],
    ranges: [
        (Some(0.0), Some(180.0)),
        ANGLE_360,
        (Some(0.0), Some(90.0)),
        ANGLE_360,
    ],
};

fn ideal_with<T: Float>(
    values: &[T; 4],
    std_devs: &[T; 4],
    corr: Correlation<'_, T, 4>,
    strict: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    single(
        &IDEAL_SPEC,
        tracker_ideal_rotation(values[0], values[1], values[2], values[3]),
        &call,
        &[CUT],
        |x: &[f64; 4], sel| {
            let (across, normal) = ideal_parts(
                Dual::var(x[0], 0),
                Dual::var(x[1], 1),
                Dual::var(x[2], 2),
                Dual::var(x[3], 3),
            );
            let (ang, dec) = atan2_cut(across, normal, sel, 0);
            Model {
                out: [ang],
                dec: [dec],
            }
        },
    )
}

single_forms!(
    geometry,
    tracker_ideal_rotation,
    tracker_ideal_rotation_u,
    tracker_ideal_rotation_propagate,
    ideal_with,
    4,
    [
        (solar_zenith, 40.0, 0.5),
        (solar_azimuth, 100.0, 1.0),
        (axis_tilt, 10.0, 0.5),
        (axis_azimuth, 180.0, 1.0)
    ],
    "At the place where the angle wraps from +180 to -180 degrees the output is a jump: a nominal point within 2 standard deviations of it gives an error. Where the sun is on the axis the slope has no single value."
);

const ROTATION_SPEC: Spec<6> = Spec {
    names: [
        "solar_zenith",
        "solar_azimuth",
        "axis_tilt",
        "axis_azimuth",
        "max_angle",
        "gcr",
    ],
    ranges: [
        (Some(0.0), Some(90.0)),
        ANGLE_360,
        (Some(0.0), Some(90.0)),
        ANGLE_360,
        (Some(0.0), Some(90.0)),
        (Some(0.0), Some(1.0)),
    ],
};

fn rotation_with<T: Float>(
    values: &[T; 6],
    std_devs: &[T; 6],
    corr: Correlation<'_, T, 6>,
    backtrack: bool,
    strict: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let seams = [
        CUT,
        Seam {
            input: "solar_zenith",
            reason: "the backtracking starts where the row ratio is 1",
        },
        Seam {
            input: "max_angle",
            reason: "the rotation is clamped at the largest angle",
        },
        Seam {
            input: "max_angle",
            reason: "the rotation is clamped at the smallest angle",
        },
    ];
    single(
        &ROTATION_SPEC,
        tracker_rotation(
            values[0], values[1], values[2], values[3], values[4], values[5], backtrack,
        ),
        &call,
        &seams,
        |x: &[f64; 6], sel| {
            let (across, normal) = ideal_parts(
                Dual::var(x[0], 0),
                Dual::var(x[1], 1),
                Dual::var(x[2], 2),
                Dual::var(x[3], 3),
            );
            let (ang, d0) = atan2_cut(across, normal, sel, 0);
            let m = Dual::var(x[4], 4);
            let ratio = ang.rad().cos().abs() / Dual::var(x[5], 5);
            let (theta, d1) = if backtrack {
                let turn = ratio.acos().deg();
                let theta = if pick(ratio.v < 1.0, sel, 1) {
                    if ang.v < 0.0 { ang + turn } else { ang - turn }
                } else {
                    ang
                };
                (theta, ratio - Dual::c(1.0))
            } else {
                (ang, Dual::c(1.0))
            };
            let out = if !pick(theta.v <= m.v, sel, 2) {
                m
            } else if !pick(theta.v >= -m.v, sel, 3) {
                -m
            } else {
                theta
            };
            Model {
                out: [out],
                dec: [d0, d1, m - theta, theta + m],
            }
        },
    )
}

/// Calculates `tracker_rotation` for numbers with an uncertainty. Pass one [`Measured`] for each
/// real input, in the order of the plain function; `backtrack` stays a plain flag.
///
/// # Usage
///
/// The clamp at the largest angle and the start of the backtracking are corners (the value is
/// continuous): a nominal point within 2 standard deviations gives the result with a near-limit
/// warning. The wrap at +-180 degrees is a jump and gives an error.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`tracker_rotation`],
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev` and [`UncertainError::Unavailable`] for a
/// jump or no slope.
///
/// # Examples
///
/// ```
/// use ricemath_solar::geometry::{tracker_rotation, tracker_rotation_u};
/// use ricemath_solar::uncertain::Measured;
/// let p: f64 = tracker_rotation(40.0, 100.0, 0.0, 180.0, 60.0, 0.4, true)?;
/// let m = |v, s| Measured::new(v, s);
/// let r = tracker_rotation_u(
///     m(40.0, 0.5)?, m(100.0, 1.0)?, m(0.0, 0.0)?, m(180.0, 0.0)?, m(60.0, 0.0)?, m(0.4, 0.0)?, true,
/// )?;
/// assert_eq!(f64::to_bits(r.value), p.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`tracker_rotation`] is the plain call; [`tracker_rotation_propagate`] is the other uncertain form.
pub fn tracker_rotation_u<T: Float>(
    solar_zenith: Measured<T>,
    solar_azimuth: Measured<T>,
    axis_tilt: Measured<T>,
    axis_azimuth: Measured<T>,
    max_angle: Measured<T>,
    gcr: Measured<T>,
    backtrack: bool,
) -> Result<Uncertain<T>, UncertainError> {
    rotation_with(
        &[
            solar_zenith.value(),
            solar_azimuth.value(),
            axis_tilt.value(),
            axis_azimuth.value(),
            max_angle.value(),
            gcr.value(),
        ],
        &[
            solar_zenith.std_dev(),
            solar_azimuth.std_dev(),
            axis_tilt.std_dev(),
            axis_azimuth.std_dev(),
            max_angle.std_dev(),
            gcr.std_dev(),
        ],
        None,
        backtrack,
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `tracker_rotation` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient.
///
/// # Usage
///
/// Pass the six real inputs in the order of the plain function; `backtrack` stays a plain flag.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a bad matrix, [`UncertainError::InvalidStdDev`]
/// for a bad `std_dev`, [`UncertainError::Plain`] for the errors of [`tracker_rotation`] and
/// [`UncertainError::Unavailable`] for a jump or no slope.
///
/// # Examples
///
/// ```
/// use ricemath_solar::geometry::tracker_rotation_propagate;
/// let r = tracker_rotation_propagate(
///     &[40.0, 100.0, 0.0, 180.0, 60.0, 0.4], &[0.5, 1.0, 0.0, 0.0, 0.0, 0.0], None, true,
/// )?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`tracker_rotation`] is the plain call; [`tracker_rotation_u`] is the other uncertain form.
pub fn tracker_rotation_propagate<T: Float>(
    values: &[T; 6],
    std_devs: &[T; 6],
    correlation: Correlation<'_, T, 6>,
    backtrack: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    rotation_with(values, std_devs, correlation, backtrack, true)
}

// ---------------------------------------------------------------- tracker_surface

const SURFACE_SPEC: Spec<3> = Spec {
    names: ["rotation", "axis_tilt", "axis_azimuth"],
    ranges: [
        (Some(-180.0), Some(180.0)),
        (Some(0.0), Some(90.0)),
        ANGLE_360,
    ],
};

/// The result of [`tracker_surface_u`]: each angle is available or has a reason.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackerSurfaceU<T> {
    /// Surface tilt in degrees.
    pub surface_tilt: Output<T>,
    /// Surface azimuth in degrees, in [0, 360).
    pub surface_azimuth: Output<T>,
}

/// The result of [`tracker_surface_propagate`]: each angle is available (with its gradient) or has
/// a reason.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackerSurfaceP<T> {
    /// Surface tilt in degrees.
    pub surface_tilt: OutputP<T, 3>,
    /// Surface azimuth in degrees, in [0, 360).
    pub surface_azimuth: OutputP<T, 3>,
}

fn surface_with<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    corr: Correlation<'_, T, 3>,
    strict: bool,
) -> Result<TrackerSurfaceP<T>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let seams = [Seam {
        input: "rotation",
        reason: "the azimuth wraps from 360 to 0 degrees",
    }];
    let [surface_tilt, surface_azimuth] = multi(
        &SURFACE_SPEC,
        tracker_surface(values[0], values[1], values[2]).map(|(a, b)| [a, b]),
        &call,
        &seams,
        |x: &[f64; 3], sel| {
            let (sb, cb) = (
                Dual::var(x[1], 1).rad().sin(),
                Dual::var(x[1], 1).rad().cos(),
            );
            let (sg, cg) = (
                Dual::var(x[2], 2).rad().sin(),
                Dual::var(x[2], 2).rad().cos(),
            );
            let (st, ct) = (
                Dual::var(x[0], 0).rad().sin(),
                Dual::var(x[0], 0).rad().cos(),
            );
            let east = cg * st - sb * sg * ct;
            let north = -(sb * cg * ct) - sg * st;
            let up = cb * ct;
            let tilt = (east * east + north * north).sqrt().atan2(up).deg();
            let raw = east.atan2(north).deg();
            let azimuth = if pick(raw.v < 0.0, sel, 0) {
                raw + Dual::c(360.0)
            } else {
                raw
            };
            Model {
                out: [tilt, azimuth],
                dec: [raw],
            }
        },
    )?;
    Ok(TrackerSurfaceP {
        surface_tilt,
        surface_azimuth,
    })
}

/// Calculates `tracker_surface` for numbers with an uncertainty. Pass one [`Measured`] for each
/// input, in the order of the plain function.
///
/// # Usage
///
/// The azimuth wraps from 360 to 0 degrees: a nominal rotation within 2 standard deviations of
/// the wrap makes the azimuth unavailable with a reason, and the tilt stays normal.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`tracker_surface`],
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev` and [`UncertainError::Unavailable`] when
/// no angle is available.
///
/// # Examples
///
/// ```
/// use ricemath_solar::geometry::{tracker_surface, tracker_surface_u};
/// use ricemath_solar::uncertain::{Measured, Output};
/// let (tilt, azimuth) = tracker_surface(30.0_f64, 5.0, 170.0)?;
/// let r = tracker_surface_u(Measured::new(30.0, 1.0)?, Measured::exact(5.0), Measured::exact(170.0))?;
/// let Output::Available(t) = r.surface_tilt else { panic!("tilt") };
/// let Output::Available(a) = r.surface_azimuth else { panic!("azimuth") };
/// assert_eq!(f64::to_bits(t.value), tilt.to_bits());
/// assert_eq!(f64::to_bits(a.value), azimuth.to_bits());
/// assert!(t.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`tracker_surface`] is the plain call; [`tracker_surface_propagate`] is the other uncertain form.
pub fn tracker_surface_u<T: Float>(
    rotation: Measured<T>,
    axis_tilt: Measured<T>,
    axis_azimuth: Measured<T>,
) -> Result<TrackerSurfaceU<T>, UncertainError> {
    let p = surface_with(
        &[rotation.value(), axis_tilt.value(), axis_azimuth.value()],
        &[
            rotation.std_dev(),
            axis_tilt.std_dev(),
            axis_azimuth.std_dev(),
        ],
        None,
        false,
    )?;
    Ok(TrackerSurfaceU {
        surface_tilt: p.surface_tilt.into_output(),
        surface_azimuth: p.surface_azimuth.into_output(),
    })
}

/// Calculates `tracker_surface` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient of each angle.
///
/// # Usage
///
/// Pass arrays in the order of the plain function.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a bad matrix, [`UncertainError::InvalidStdDev`]
/// for a bad `std_dev`, [`UncertainError::Plain`] for the errors of [`tracker_surface`] and
/// [`UncertainError::Unavailable`] when no angle is available.
///
/// # Examples
///
/// ```
/// use ricemath_solar::geometry::tracker_surface_propagate;
/// use ricemath_solar::uncertain::OutputP;
/// let r = tracker_surface_propagate(&[30.0, 5.0, 170.0], &[1.0, 0.0, 0.0], None)?;
/// assert!(matches!(r.surface_tilt, OutputP::Available(_)));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`tracker_surface`] is the plain call; [`tracker_surface_u`] is the other uncertain form.
pub fn tracker_surface_propagate<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
) -> Result<TrackerSurfaceP<T>, UncertainError> {
    surface_with(values, std_devs, correlation, true)
}

// ---------------------------------------------------------------- profile_angle

const PROFILE_SPEC: Spec<3> = Spec {
    names: ["solar_zenith", "solar_azimuth", "surface_azimuth"],
    ranges: [(Some(0.0), Some(90.0)), ANGLE_360, ANGLE_360],
};

fn profile_with<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    corr: Correlation<'_, T, 3>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    single(
        &PROFILE_SPEC,
        profile_angle(values[0], values[1], values[2]),
        &call,
        &[],
        |x: &[f64; 3], _sel| {
            let z = Dual::var(x[0], 0).rad();
            let across = z.sin() * (Dual::var(x[1], 1) - Dual::var(x[2], 2)).rad().cos();
            Model {
                out: [z.cos().atan2(across).deg()],
                dec: [],
            }
        },
    )
}

single_forms!(
    geometry,
    profile_angle,
    profile_angle_u,
    profile_angle_propagate,
    profile_with,
    3,
    [
        (solar_zenith, 40.0, 0.5),
        (solar_azimuth, 100.0, 1.0),
        (surface_azimuth, 180.0, 1.0)
    ],
    "The zenith limit of 90 degrees is the edge of the range and gives a near-limit warning. Where the sun is at the horizon and on the axis plane the slope has no single value."
);

// ---------------------------------------------------------------- masking_angle

const MASKING_SPEC: Spec<3> = Spec {
    names: ["surface_tilt", "gcr", "slant_height"],
    ranges: [
        (Some(0.0), Some(90.0)),
        (Some(0.0), Some(1.0)),
        (Some(0.0), Some(1.0)),
    ],
};

fn masking_with<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    corr: Correlation<'_, T, 3>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    single(
        &MASKING_SPEC,
        masking_angle(values[0], values[1], values[2]),
        &call,
        &[],
        |x: &[f64; 3], _sel| {
            let b = Dual::var(x[0], 0).rad();
            let span = Dual::var(x[1], 1) * (Dual::c(1.0) - Dual::var(x[2], 2));
            Model {
                out: [(span * b.sin()).atan2(Dual::c(1.0) - span * b.cos()).deg()],
                dec: [],
            }
        },
    )
}

single_forms!(
    geometry,
    masking_angle,
    masking_angle_u,
    masking_angle_propagate,
    masking_with,
    3,
    [
        (surface_tilt, 30.0, 0.5),
        (gcr, 0.4, 0.02),
        (slant_height, 0.5, 0.05)
    ],
    "The result has no seam; an input within 2 standard deviations of its limit gives a near-limit warning."
);

// ---------------------------------------------------------------- row_shaded_fraction

const SHADED_SPEC: Spec<3> = Spec {
    names: ["profile_angle", "surface_tilt", "gcr"],
    ranges: [
        (Some(0.0), Some(180.0)),
        (Some(0.0), Some(90.0)),
        (Some(0.0), Some(1.0)),
    ],
};

fn shaded_with<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    corr: Correlation<'_, T, 3>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let seams = [
        Seam {
            input: "profile_angle",
            reason: "the shaded fraction is clamped at 0",
        },
        Seam {
            input: "profile_angle",
            reason: "the shaded fraction is clamped at 1",
        },
    ];
    single(
        &SHADED_SPEC,
        row_shaded_fraction(values[0], values[1], values[2]),
        &call,
        &seams,
        |x: &[f64; 3], sel| {
            let p = Dual::var(x[0], 0);
            let sum = p + Dual::var(x[1], 1);
            let v = Dual::c(1.0) - p.rad().sin() / (Dual::var(x[2], 2) * sum.rad().sin());
            let out = if !pick(v.v >= 0.0, sel, 0) {
                Dual::c(0.0)
            } else if !pick(v.v <= 1.0, sel, 1) {
                Dual::c(1.0)
            } else {
                v
            };
            Model {
                out: [out],
                dec: [v, Dual::c(1.0) - v],
            }
        },
    )
}

single_forms!(
    geometry,
    row_shaded_fraction,
    row_shaded_fraction_u,
    row_shaded_fraction_propagate,
    shaded_with,
    3,
    [
        (profile_angle, 20.0, 1.0),
        (surface_tilt, 30.0, 0.5),
        (gcr, 0.8, 0.02)
    ],
    "The clamps at 0 and 1 are corners (the value is continuous): a nominal point within 2 standard deviations gives the result with a near-limit warning."
);

// ---------------------------------------------------------------- masked_sky_view_factor

const SVF_SPEC: Spec<2> = Spec {
    names: ["surface_tilt", "masking_angle"],
    ranges: [(Some(0.0), Some(90.0)), (Some(0.0), Some(90.0))],
};

fn svf_with<T: Float>(
    values: &[T; 2],
    std_devs: &[T; 2],
    corr: Correlation<'_, T, 2>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    single(
        &SVF_SPEC,
        masked_sky_view_factor(values[0], values[1]),
        &call,
        &[],
        |x: &[f64; 2], _sel| {
            let c = (Dual::var(x[0], 0) + Dual::var(x[1], 1))
                .rad()
                .scale(0.5)
                .cos();
            Model {
                out: [c * c],
                dec: [],
            }
        },
    )
}

single_forms!(
    geometry,
    masked_sky_view_factor,
    masked_sky_view_factor_u,
    masked_sky_view_factor_propagate,
    svf_with,
    2,
    [(surface_tilt, 30.0, 0.5), (masking_angle, 20.0, 1.0)],
    "The result has no seam; an input within 2 standard deviations of its limit gives a near-limit warning."
);
