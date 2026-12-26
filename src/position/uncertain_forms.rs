//! The uncertain forms (`_u` and `_propagate`) of the simple position functions.
//!
//! Each value has the same bits as the plain call. The derivatives are exact (forward mode). The
//! seams (angle wraps, polar day and night, clamps) are decided at run time as corner or jump, as
//! `docs/uncertainty-scope.md` describes.

use super::{
    analytic_sun_position, daily_extraterrestrial_horizontal, hour_angle, sunset_hour_angle,
};
use crate::Float;
use crate::uncertain::{
    Call, Correlation, Dual, Measured, Model, Output, OutputP, Propagated, Seam, Spec, Uncertain,
    UncertainError, multi, pick, single, single_forms,
};

const HOUR_ANGLE_SPEC: Spec<3> = Spec {
    names: ["hours_ut", "longitude", "equation_of_time"],
    ranges: [
        (Some(0.0), Some(24.0)),
        (Some(-180.0), Some(180.0)),
        (Some(-30.0), Some(30.0)),
    ],
};

fn hour_angle_with<T: Float>(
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
    let seams = [Seam {
        input: "hours_ut",
        reason: "the angle wraps by 360 degrees at -180 and 180",
    }];
    single(
        &HOUR_ANGLE_SPEC,
        hour_angle(values[0], values[1], values[2]),
        &call,
        &seams,
        |x: &[f64; 3], sel| {
            let c = Dual::<3>::c;
            let a = c(15.0) * (Dual::var(x[0], 0) - c(12.0))
                + Dual::var(x[1], 1)
                + Dual::var(x[2], 2).scale(0.25);
            // Distance to the nearest wrap point, and the number of turns on the natural side.
            let kn = Float::floor((a.v + 180.0) / 360.0 + 0.5);
            let dec = a + c(180.0 - 360.0 * kn);
            let turns = if pick(dec.v >= 0.0, sel, 0) {
                kn
            } else {
                kn - 1.0
            };
            Model {
                out: [a - c(360.0 * turns)],
                dec: [dec],
            }
        },
    )
}

single_forms!(
    position,
    hour_angle,
    hour_angle_u,
    hour_angle_propagate,
    hour_angle_with,
    3,
    [
        (hours_ut, 10.0, 0.05),
        (longitude, 20.0, 0.1),
        (equation_of_time, 1.0, 0.1)
    ],
    "The angle wraps by 360 degrees at -180 and 180: a nominal point within 2 standard deviations of the wrap is a jump, so the call gives an error."
);

const SUNSET_SPEC: Spec<2> = Spec {
    names: ["latitude", "declination"],
    ranges: [(Some(-90.0), Some(90.0)), (Some(-24.0), Some(24.0))],
};

/// The sunset hour angle in degrees as a dual number; the decisions are bits `k0` and `k0 + 1`
/// of `sel`. Also gives the two decision quantities.
fn sunset_dual<const N: usize>(
    lat: Dual<N>,
    dec: Dual<N>,
    sel: u32,
    k0: usize,
) -> (Dual<N>, [Dual<N>; 2]) {
    let (p, d) = (lat.rad(), dec.rad());
    let a = p.sin() * d.sin();
    let b = p.cos() * d.cos();
    let day = b - a;
    let night = b + a;
    let ws = if !pick(day.v > 0.0, sel, k0) {
        Dual::c(180.0)
    } else if !pick(night.v > 0.0, sel, k0 + 1) {
        Dual::c(0.0)
    } else {
        (-a / b).acos().deg()
    };
    (ws, [day, night])
}

fn sunset_hour_angle_with<T: Float>(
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
    let seams = [
        Seam {
            input: "declination",
            reason: "polar day starts",
        },
        Seam {
            input: "declination",
            reason: "polar night starts",
        },
    ];
    single(
        &SUNSET_SPEC,
        sunset_hour_angle(values[0], values[1]),
        &call,
        &seams,
        |x: &[f64; 2], sel| {
            let (ws, dec) = sunset_dual(Dual::var(x[0], 0), Dual::var(x[1], 1), sel, 0);
            Model { out: [ws], dec }
        },
    )
}

single_forms!(
    position,
    sunset_hour_angle,
    sunset_hour_angle_u,
    sunset_hour_angle_propagate,
    sunset_hour_angle_with,
    2,
    [(latitude, 40.0, 0.1), (declination, 10.0, 0.1)],
    "The edges of polar day and polar night are corners (the value is continuous there, the slope is large): a nominal point within 2 standard deviations gives the result with a near-limit warning."
);

const DAILY_SPEC: Spec<3> = Spec {
    names: ["latitude", "declination", "dni_extra"],
    ranges: [
        (Some(-90.0), Some(90.0)),
        (Some(-24.0), Some(24.0)),
        (Some(0.0), None),
    ],
};

fn daily_with<T: Float>(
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
            input: "declination",
            reason: "polar day starts",
        },
        Seam {
            input: "declination",
            reason: "polar night starts",
        },
        Seam {
            input: "declination",
            reason: "the daily integral is clamped at 0",
        },
    ];
    single(
        &DAILY_SPEC,
        daily_extraterrestrial_horizontal(values[0], values[1], values[2]),
        &call,
        &seams,
        |x: &[f64; 3], sel| {
            let (lat, dec, ex) = (Dual::var(x[0], 0), Dual::var(x[1], 1), Dual::var(x[2], 2));
            let (ws_deg, [day, night]) = sunset_dual(lat, dec, sel, 0);
            let (p, d, ws) = (lat.rad(), dec.rad(), ws_deg.rad());
            let raw = p.cos() * d.cos() * ws.sin() + ws * p.sin() * d.sin();
            let integral = if pick(raw.v >= 0.0, sel, 2) {
                raw
            } else {
                Dual::c(0.0)
            };
            let out = ex * (Dual::c(24.0) / Dual::c(core::f64::consts::PI) * integral);
            Model {
                out: [out],
                dec: [day, night, raw],
            }
        },
    )
}

single_forms!(
    position,
    daily_extraterrestrial_horizontal,
    daily_extraterrestrial_horizontal_u,
    daily_extraterrestrial_horizontal_propagate,
    daily_with,
    3,
    [
        (latitude, 40.0, 0.1),
        (declination, 10.0, 0.1),
        (dni_extra, 1361.0, 5.0)
    ],
    "The edges of polar day and polar night are corners: a nominal point within 2 standard deviations gives the result with a near-limit warning."
);

/// The zenith and azimuth of [`analytic_sun_position_u`]: each is available or has a reason.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnglesU<T> {
    /// Zenith angle in degrees.
    pub zenith: Output<T>,
    /// Azimuth in degrees, eastward from north.
    pub azimuth: Output<T>,
}

/// The zenith and azimuth of [`analytic_sun_position_propagate`], with their gradients.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnglesP<T, const N: usize> {
    /// Zenith angle in degrees.
    pub zenith: OutputP<T, N>,
    /// Azimuth in degrees, eastward from north.
    pub azimuth: OutputP<T, N>,
}

impl<T, const N: usize> AnglesP<T, N> {
    /// Drops the gradients.
    ///
    /// # Usage
    ///
    /// Use it to get the `_u` result struct from the `_propagate` result struct.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_solar::position::AnglesP;
    /// use ricemath_solar::uncertain::OutputP;
    /// let u = || OutputP::<f64, 3>::Unavailable { reason: "r" };
    /// let _ = AnglesP { zenith: u(), azimuth: u() }.into_angles();
    /// ```
    ///
    /// # See also
    ///
    /// [`AnglesP`] and [`AnglesU`].
    pub fn into_angles(self) -> AnglesU<T> {
        AnglesU {
            zenith: self.zenith.into_output(),
            azimuth: self.azimuth.into_output(),
        }
    }
}

const ANALYTIC_SPEC: Spec<3> = Spec {
    names: ["latitude", "declination", "hour_angle"],
    ranges: [
        (Some(-90.0), Some(90.0)),
        (Some(-24.0), Some(24.0)),
        (Some(-180.0), Some(180.0)),
    ],
};

fn analytic_with<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    corr: Correlation<'_, T, 3>,
    strict: bool,
) -> Result<AnglesP<T, 3>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let seams = [
        Seam {
            input: "hour_angle",
            reason: "the azimuth wraps by 360 degrees at north",
        },
        Seam {
            input: "hour_angle",
            reason: "the cosine of the zenith is clamped at 1",
        },
        Seam {
            input: "hour_angle",
            reason: "the cosine of the zenith is clamped at -1",
        },
    ];
    let plain = analytic_sun_position(values[0], values[1], values[2]).map(|(z, a)| [z, a]);
    multi(&ANALYTIC_SPEC, plain, &call, &seams, |x: &[f64; 3], sel| {
        let (lat, dec, ha) = (Dual::var(x[0], 0), Dual::var(x[1], 1), Dual::var(x[2], 2));
        let (p, d, h) = (lat.rad(), dec.rad(), ha.rad());
        let cosine = p.sin() * d.sin() + p.cos() * d.cos() * h.cos();
        let one = Dual::<3>::c(1.0);
        let hi = one - cosine;
        let lo = one + cosine;
        let zenith = if !pick(hi.v >= 0.0, sel, 1) {
            Dual::c(0.0)
        } else if !pick(lo.v >= 0.0, sel, 2) {
            Dual::c(180.0)
        } else {
            cosine.acos().deg()
        };
        let sinh = h.sin();
        let south = h.cos() * p.sin() - d.tan() * p.cos();
        let a = sinh.atan2(south).deg() + Dual::c(180.0);
        // The branch cut of atan2 lies at sin(h) = 0 with a negative south component.
        let cut = if south.v < 0.0 { sinh } else { Dual::c(1e30) };
        let azimuth = if pick(true, sel, 0) {
            a
        } else if cut.v >= 0.0 {
            a - Dual::c(360.0)
        } else {
            a + Dual::c(360.0)
        };
        Model {
            out: [zenith, azimuth],
            dec: [cut, hi, lo],
        }
    })
    .map(|[zenith, azimuth]| AnglesP { zenith, azimuth })
}

/// Calculates `analytic_sun_position` for numbers with an uncertainty. Pass one [`Measured`] for
/// each input, in the order of the plain function.
///
/// # Usage
///
/// The values have the same bits as the plain call. The zenith clamp is a corner and the azimuth
/// wrap at north is a jump: within 2 standard deviations of it the azimuth is
/// [`Output::Unavailable`] and the zenith stays available.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`analytic_sun_position`],
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, and [`UncertainError::Unavailable`] when
/// no output is left.
///
/// # Examples
///
/// ```
/// use ricemath_solar::position::{analytic_sun_position, analytic_sun_position_u};
/// use ricemath_solar::uncertain::{Measured, Output};
/// let (z, _) = analytic_sun_position(40.0_f64, 10.0, 30.0)?;
/// let r = analytic_sun_position_u(
///     Measured::new(40.0, 0.1)?, Measured::new(10.0, 0.1)?, Measured::new(30.0, 0.5)?)?;
/// assert!(matches!(r.zenith, Output::Available(u) if f64::to_bits(u.value) == z.to_bits()));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`analytic_sun_position`] is the plain call; [`analytic_sun_position_propagate`] is the other
/// uncertain form.
pub fn analytic_sun_position_u<T: Float>(
    latitude: Measured<T>,
    declination: Measured<T>,
    hour_angle: Measured<T>,
) -> Result<AnglesU<T>, UncertainError> {
    analytic_with(
        &[latitude.value(), declination.value(), hour_angle.value()],
        &[
            latitude.std_dev(),
            declination.std_dev(),
            hour_angle.std_dev(),
        ],
        None,
        false,
    )
    .map(AnglesP::into_angles)
}

/// Calculates `analytic_sun_position` from arrays of values and standard deviations, with an
/// optional correlation matrix, and gives the full gradient of each output.
///
/// # Usage
///
/// Pass arrays in the order of the plain function. The gradient holds the partial derivative of
/// every input, also of an exact input.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; [`UncertainError::Plain`] for the errors of [`analytic_sun_position`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::position::analytic_sun_position_propagate;
/// use ricemath_solar::uncertain::OutputP;
/// let r = analytic_sun_position_propagate(&[40.0, 10.0, 30.0], &[0.1, 0.1, 0.5], None)?;
/// assert!(matches!(r.zenith, OutputP::Available(p) if p.std_dev > 0.0));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`analytic_sun_position`] is the plain call; [`analytic_sun_position_u`] is the other uncertain
/// form.
pub fn analytic_sun_position_propagate<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
) -> Result<AnglesP<T, 3>, UncertainError> {
    analytic_with(values, std_devs, correlation, true)
}
