//! The uncertain forms (`_u` and `_propagate`) of `ineichen_perez`.

use super::{haurwitz_ghi, ineichen_perez};
use crate::Float;
use crate::uncertain::{
    Call, ComponentsP, ComponentsU, Correlation, Dual, Measured, Model, Propagated, Seam, Spec,
    Uncertain, UncertainError, Warning, assemble, multi, pick,
};

const INEICHEN_PEREZ_SPEC: Spec<5> = Spec {
    names: [
        "zenith",
        "air_mass",
        "linke_turbidity",
        "altitude",
        "dni_extra",
    ],
    ranges: [
        (Some(0.0), Some(180.0)),
        (Some(0.0), None),
        (Some(1.0), None),
        (Some(-1000.0), Some(10000.0)),
        (Some(0.0), None),
    ],
};

/// The model: decision 0 is `zenith >= 90`, decision 1 is `dni2 <= dni1`.
fn ineichen_perez_model(x: &[f64; 5], sel: u32) -> Model<5, 3, 2> {
    let c = Dual::<5>::c;
    let (zen, am, lt, alt, ex) = (
        Dual::var(x[0], 0),
        Dual::var(x[1], 1),
        Dual::var(x[2], 2),
        Dual::var(x[3], 3),
        Dual::var(x[4], 4),
    );
    let cz = zen.cos_deg();
    let fh1 = (-alt / c(8000.0)).exp();
    let fh2 = (-alt / c(1250.0)).exp();
    let cg1 = c(5.09e-5) * alt + c(0.868);
    let cg2 = c(3.92e-5) * alt + c(0.0387);
    let tl1 = lt - c(1.0);
    let ghi = cg1 * ex * cz * (-(cg2 * am * (fh1 + fh2 * tl1))).exp();
    let b = c(0.664) + c(0.163) / fh1;
    let dni1 = b * ex * (-(c(0.09) * am * tl1)).exp();
    let q = (c(0.1) - c(0.2) * (-lt).exp()) / (c(0.1) + c(0.882) / fh1);
    let dni2 = ghi * (c(1.0) - q) / cz;
    let (dni, dhi) = if pick(dni2.v <= dni1.v, sel, 1) {
        (dni2, ghi * q)
    } else {
        (dni1, ghi - dni1 * cz)
    };
    let out = if pick(zen.v >= 90.0, sel, 0) {
        [c(0.0), c(0.0), c(0.0)]
    } else {
        [ghi, dni, dhi]
    };
    Model {
        out,
        dec: [zen - c(90.0), dni1 - dni2],
    }
}

fn ineichen_perez_with<T: Float>(
    values: &[T; 5],
    std_devs: &[T; 5],
    corr: Correlation<'_, T, 5>,
    strict: bool,
) -> Result<ComponentsP<T, 5>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let seams = [
        Seam {
            input: "zenith",
            reason: "zenith 90 degrees: the output changes to 0",
        },
        Seam {
            input: "zenith",
            reason: "the direct beam changes from the Perez form to the Ineichen form",
        },
    ];
    let plain = ineichen_perez(values[0], values[1], values[2], values[3], values[4])
        .map(|c| [c.ghi, c.dni, c.dhi]);
    multi(
        &INEICHEN_PEREZ_SPEC,
        plain,
        &call,
        &seams,
        ineichen_perez_model,
    )
    .map(ComponentsP::from_array)
}

/// Calculates `ineichen_perez` for numbers with an uncertainty. Pass one [`Measured`] for each real
/// input, in the order of the plain function.
///
/// # Usage
///
/// The values have the same bits as the plain call. Two seams: at zenith 90 degrees the outputs
/// change to 0 (`ghi` and `dhi` are continuous there, so they are corners; the direct normal
/// irradiance jumps and is [`crate::uncertain::Output::Unavailable`] within 2 standard deviations of
/// 90), and where the two direct-beam estimates meet (a corner). The step is calculated at run time.
/// When no output is left the call gives [`UncertainError::Unavailable`].
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`ineichen_perez`] and
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::clearsky::{ineichen_perez, ineichen_perez_u};
/// use ricemath_solar::uncertain::{Measured, Output};
/// let plain = ineichen_perez(30.0_f64, 1.15, 3.0, 100.0, 1361.0)?;
/// let r = ineichen_perez_u(
///     Measured::new(30.0, 0.5)?, Measured::exact(1.15), Measured::new(3.0, 0.2)?,
///     Measured::exact(100.0), Measured::exact(1361.0))?;
/// assert!(matches!(r.ghi, Output::Available(u) if f64::to_bits(u.value) == plain.ghi.to_bits()));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`ineichen_perez`] is the plain call; [`ineichen_perez_propagate`] is the other uncertain form.
pub fn ineichen_perez_u<T: Float>(
    zenith: Measured<T>,
    air_mass: Measured<T>,
    linke_turbidity: Measured<T>,
    altitude: Measured<T>,
    dni_extra: Measured<T>,
) -> Result<ComponentsU<T>, UncertainError> {
    ineichen_perez_with(
        &[
            zenith.value(),
            air_mass.value(),
            linke_turbidity.value(),
            altitude.value(),
            dni_extra.value(),
        ],
        &[
            zenith.std_dev(),
            air_mass.std_dev(),
            linke_turbidity.std_dev(),
            altitude.std_dev(),
            dni_extra.std_dev(),
        ],
        None,
        false,
    )
    .map(ComponentsP::into_components)
}

/// Calculates `ineichen_perez` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient of each output.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`ineichen_perez`].
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::clearsky::ineichen_perez_propagate;
/// use ricemath_solar::uncertain::OutputP;
/// let r = ineichen_perez_propagate(
///     &[30.0, 1.15, 3.0, 100.0, 1361.0], &[0.5, 0.0, 0.2, 0.0, 0.0], None)?;
/// assert!(matches!(r.ghi, OutputP::Available(p) if p.gradient[0] < 0.0));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`ineichen_perez`] is the plain call; [`ineichen_perez_u`] is the other uncertain form.
pub fn ineichen_perez_propagate<T: Float>(
    values: &[T; 5],
    std_devs: &[T; 5],
    correlation: Correlation<'_, T, 5>,
) -> Result<ComponentsP<T, 5>, UncertainError> {
    ineichen_perez_with(values, std_devs, correlation, true)
}

const HAURWITZ_GHI_SPEC: Spec<1> = Spec {
    names: ["zenith"],
    ranges: [(Some(0.0), Some(180.0))],
};

/// The partial derivative of [`haurwitz_ghi`] with respect to `zenith` (0 at and above 90 degrees).
fn haurwitz_ghi_gradient<T: Float>(values: &[T; 1]) -> [f64; 1] {
    let z = values[0].to_f64();
    if z >= 90.0 {
        return [0.0];
    }
    let rad = z.to_radians();
    let cz = rad.cos();
    let e = (-0.059 / cz).exp();
    [1098.0 * e * (1.0 + 0.059 / cz) * (-rad.sin()) * core::f64::consts::PI / 180.0]
}

/// Calculates `haurwitz_ghi` for a number with an uncertainty. Use it to get the result and its
/// standard deviation when the zenith is a measured value.
///
/// # Usage
///
/// The value has the same bits as the plain call. At 90 degrees the formula changes to 0; the
/// step there is 0 and both slopes are 0, so this seam is a corner: a nominal zenith within 2
/// standard deviations of 90, 0 or 180 gives the full result with a near-limit warning.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`haurwitz_ghi`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::clearsky::{haurwitz_ghi, haurwitz_ghi_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = haurwitz_ghi(30.0)?;
/// let r = haurwitz_ghi_u(Measured::new(30.0, 0.5)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`haurwitz_ghi`] is the plain call; [`haurwitz_ghi_propagate`] is the other uncertain form.
pub fn haurwitz_ghi_u<T: Float>(zenith: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let r = haurwitz_ghi_propagate(&[zenith.value()], &[zenith.std_dev()], None)?;
    Ok(r.into_uncertain())
}

/// Calculates `haurwitz_ghi` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`haurwitz_ghi`].
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::clearsky::haurwitz_ghi_propagate;
/// let r = haurwitz_ghi_propagate(&[30.0], &[0.5], None)?;
/// assert!(r.gradient[0] < 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`haurwitz_ghi`] is the plain call; [`haurwitz_ghi_u`] is the other uncertain form.
pub fn haurwitz_ghi_propagate<T: Float>(
    values: &[T; 1],
    std_devs: &[T; 1],
    correlation: Correlation<'_, T, 1>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let mut r = assemble(
        &HAURWITZ_GHI_SPEC,
        haurwitz_ghi(values[0]),
        values,
        std_devs,
        correlation,
        haurwitz_ghi_gradient(values),
        true,
    )?;
    // The seam at 90 degrees is a corner (step 0, both slopes 0): near-limit warning within 2 sd.
    let (z, sd) = (values[0].to_f64(), std_devs[0].to_f64());
    if r.warning.is_none() && sd > 0.0 && (z - 90.0).abs() <= 2.0 * sd {
        r.warning = Some(Warning::NearLimit { input: "zenith" });
    }
    Ok(r)
}
