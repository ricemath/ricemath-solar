//! The uncertain forms (`_u` and `_propagate`) of the decomposition functions.
//!
//! Each function gives the value of the plain call with the same bits. The derivatives are exact
//! (forward mode). The seams (breakpoints, floors, caps and branches) are decided at run time as
//! corner or jump, as `docs/uncertainty-scope.md` describes.

use super::{
    airmass_kasten1966, boland, boland_diffuse_fraction, clearness_index, clearsky_index,
    closure_dhi, closure_dni, closure_ghi, erbs, erbs_diffuse_fraction, orgill_hollands,
    orgill_hollands_diffuse_fraction,
};
use crate::uncertain::{
    Call, ComponentsP, ComponentsU, Correlation, Dual, Measured, Model, Propagated, Seam, Spec,
    Uncertain, UncertainError, Warning, assemble, multi, pick, single, single_forms,
};
use crate::{Components, Error, Float};

type Seams5 = [Seam; 5];

/// Clearness index as a dual number; the decisions are bits `k0` and `k0 + 1` of `sel`.
fn kt_dual<const N: usize>(
    ghi: Dual<N>,
    zen: Dual<N>,
    ex: Dual<N>,
    sel: u32,
    k0: usize,
) -> (Dual<N>, [Dual<N>; 2]) {
    let cz = zen.cos_deg();
    let floor = Dual::c(0.065);
    let czc = if pick(cz.v >= 0.065, sel, k0) {
        cz
    } else {
        floor
    };
    let ratio = ghi / (ex * czc);
    let one = Dual::c(1.0);
    let kt = if pick(ratio.v <= 1.0, sel, k0 + 1) {
        ratio
    } else {
        one
    };
    (kt, [cz - floor, one - ratio])
}

fn erbs_df_dual<const N: usize>(kt: Dual<N>, sel: u32, k0: usize) -> (Dual<N>, [Dual<N>; 2]) {
    let df = if pick(kt.v <= 0.22, sel, k0) {
        Dual::c(1.0) - Dual::c(0.09) * kt
    } else if pick(kt.v <= 0.8, sel, k0 + 1) {
        let mut t = Dual::c(0.0);
        for c in [12.336, -16.638, 4.388, -0.1604, 0.9511] {
            t = t * kt + Dual::c(c);
        }
        t
    } else {
        Dual::c(0.165)
    };
    (df, [Dual::c(0.22) - kt, Dual::c(0.8) - kt])
}

fn oh_df_dual<const N: usize>(kt: Dual<N>, sel: u32, k0: usize) -> (Dual<N>, [Dual<N>; 2]) {
    let df = if pick(kt.v < 0.35, sel, k0) {
        Dual::c(1.0) - Dual::c(0.249) * kt
    } else if pick(kt.v <= 0.75, sel, k0 + 1) {
        Dual::c(1.557) - Dual::c(1.84) * kt
    } else {
        Dual::c(0.177)
    };
    (df, [Dual::c(0.35) - kt, Dual::c(0.75) - kt])
}

fn boland_df_dual<const N: usize>(kt: Dual<N>, a: Dual<N>, b: Dual<N>) -> Dual<N> {
    Dual::c(1.0) / (Dual::c(1.0) + (a * (kt - b)).exp())
}

/// The model of `erbs` (kind 0), `orgill_hollands` (kind 1) and `boland` (kind 2, `N` = 5).
fn decomposition_model<const N: usize>(x: &[f64; N], sel: u32, kind: u8) -> Model<N, 3, 5> {
    let ghi = Dual::var(x[0], 0);
    let zen = Dual::var(x[1], 1);
    let ex = Dual::var(x[2], 2);
    let (kt, kd) = kt_dual(ghi, zen, ex, sel, 0);
    let pad = Dual::c(1.0);
    let (df, dd) = match kind {
        0 => erbs_df_dual(kt, sel, 2),
        1 => oh_df_dual(kt, sel, 2),
        _ => {
            let (a, b) = (N - 2, N - 1);
            (
                boland_df_dual(
                    kt,
                    Dual::var(x.get(a).copied().unwrap_or(0.0), a),
                    Dual::var(x.get(b).copied().unwrap_or(0.0), b),
                ),
                [pad, pad],
            )
        }
    };
    let cz = zen.cos_deg();
    let (dni, dhi) = if pick(zen.v >= 87.0, sel, 4) {
        (Dual::c(0.0), ghi)
    } else {
        (ghi * (Dual::c(1.0) - df) / cz, ghi * df)
    };
    Model {
        out: [ghi, dni, dhi],
        dec: [kd[0], kd[1], dd[0], dd[1], zen - Dual::c(87.0)],
    }
}

fn decomposition_seams(names: [&'static str; 2]) -> Seams5 {
    [
        Seam {
            input: "zenith",
            reason: "cos(zenith) floor of the clearness index",
        },
        Seam {
            input: "ghi",
            reason: "clearness index capped at 1",
        },
        Seam {
            input: "ghi",
            reason: names[0],
        },
        Seam {
            input: "ghi",
            reason: names[1],
        },
        Seam {
            input: "zenith",
            reason: "zenith 87 degrees: the split changes to the fraction-only branch",
        },
    ]
}

const KT_RANGES: [crate::uncertain::Range; 3] = [
    (Some(0.0), None),
    (Some(0.0), Some(180.0)),
    (Some(0.0), None),
];

const CLEARNESS_INDEX_SPEC: Spec<3> = Spec {
    names: ["ghi", "zenith", "dni_extra"],
    ranges: KT_RANGES,
};
const FRACTION_SPEC: Spec<1> = Spec {
    names: ["clearness_index"],
    ranges: [(Some(0.0), Some(1.0))],
};
const BOLAND_SPEC: Spec<5> = Spec {
    names: ["ghi", "zenith", "dni_extra", "a", "b"],
    ranges: [
        KT_RANGES[0],
        KT_RANGES[1],
        KT_RANGES[2],
        (None, None),
        (None, None),
    ],
};
const CLOSURE_DNI_SPEC: Spec<3> = Spec {
    names: ["ghi", "dhi", "zenith"],
    ranges: [
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), Some(90.0)),
    ],
};
const CLOSURE_GHI_SPEC: Spec<3> = Spec {
    names: ["dni", "dhi", "zenith"],
    ranges: [
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), Some(180.0)),
    ],
};

/// Calculates `clearness_index` for numbers with an uncertainty. Pass one [`Measured`] for each
/// input, in the order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. The cos(zenith) floor and the cap at 1 are
/// corners (the value is continuous there): a nominal point within 2 standard deviations gives
/// the full result with a near-limit warning.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`clearness_index`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::{clearness_index, clearness_index_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = clearness_index(500.0, 30.0, 1361.0)?;
/// let r = clearness_index_u(Measured::new(500.0, 5.0)?, Measured::exact(30.0), Measured::exact(1361.0))?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`clearness_index`] is the plain call; [`clearness_index_propagate`] is the other uncertain form.
pub fn clearness_index_u<T: Float>(
    ghi: Measured<T>,
    zenith: Measured<T>,
    dni_extra: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    clearness_index_with(
        &[ghi.value(), zenith.value(), dni_extra.value()],
        &[ghi.std_dev(), zenith.std_dev(), dni_extra.std_dev()],
        None,
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `clearness_index` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`clearness_index`].
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::clearness_index_propagate;
/// let r = clearness_index_propagate(&[500.0, 30.0, 1361.0], &[5.0, 0.0, 0.0], None)?;
/// assert!(r.gradient[0] > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`clearness_index`] is the plain call; [`clearness_index_u`] is the other uncertain form.
pub fn clearness_index_propagate<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
) -> Result<Propagated<T, 3>, UncertainError> {
    clearness_index_with(values, std_devs, correlation, true)
}

fn clearness_index_with<T: Float>(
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
            input: "zenith",
            reason: "cos(zenith) floor of the clearness index",
        },
        Seam {
            input: "ghi",
            reason: "clearness index capped at 1",
        },
    ];
    single(
        &CLEARNESS_INDEX_SPEC,
        clearness_index(values[0], values[1], values[2]),
        &call,
        &seams,
        |x: &[f64; 3], sel| {
            let (kt, dec) = kt_dual(
                Dual::var(x[0], 0),
                Dual::var(x[1], 1),
                Dual::var(x[2], 2),
                sel,
                0,
            );
            Model { out: [kt], dec }
        },
    )
}

/// Calculates `erbs_diffuse_fraction` for numbers with an uncertainty.
///
/// # Usage
///
/// The value has the same bits as the plain call. The seams at 0.22 and 0.8 are jumps for a small
/// `std_dev` (the step is about 0.0003, and the limit is 1 % of the result standard deviation):
/// within 2 standard deviations of a seam the call gives [`UncertainError::Unavailable`] with the
/// reason. For a large `std_dev` the seam is a corner and the result has a near-limit warning. The
/// choice is calculated at run time from both sides of the seam.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`erbs_diffuse_fraction`],
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, and [`UncertainError::Unavailable`]
/// at a jump.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::{erbs_diffuse_fraction, erbs_diffuse_fraction_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = erbs_diffuse_fraction(0.5)?;
/// let r = erbs_diffuse_fraction_u(Measured::new(0.5, 0.01)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`erbs_diffuse_fraction`] is the plain call; [`erbs_diffuse_fraction_propagate`] is the other
/// uncertain form.
pub fn erbs_diffuse_fraction_u<T: Float>(
    clearness_index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    erbs_diffuse_fraction_with(
        &[clearness_index.value()],
        &[clearness_index.std_dev()],
        None,
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `erbs_diffuse_fraction` from arrays of values and standard deviations, with an
/// optional correlation matrix, and gives the full gradient.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a bad matrix, [`UncertainError::InvalidStdDev`]
/// for a bad `std_dev`, [`UncertainError::Plain`] for the errors of [`erbs_diffuse_fraction`] and
/// [`UncertainError::Unavailable`] at a jump.
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::erbs_diffuse_fraction_propagate;
/// let r = erbs_diffuse_fraction_propagate(&[0.5], &[0.01], None)?;
/// assert!(r.gradient[0] != 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`erbs_diffuse_fraction`] is the plain call; [`erbs_diffuse_fraction_u`] is the other uncertain form.
pub fn erbs_diffuse_fraction_propagate<T: Float>(
    values: &[T; 1],
    std_devs: &[T; 1],
    correlation: Correlation<'_, T, 1>,
) -> Result<Propagated<T, 1>, UncertainError> {
    erbs_diffuse_fraction_with(values, std_devs, correlation, true)
}

fn erbs_diffuse_fraction_with<T: Float>(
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
    let seams = [
        Seam {
            input: "clearness_index",
            reason: "jump at clearness_index 0.22",
        },
        Seam {
            input: "clearness_index",
            reason: "jump at clearness_index 0.8",
        },
    ];
    single(
        &FRACTION_SPEC,
        erbs_diffuse_fraction(values[0]),
        &call,
        &seams,
        |x: &[f64; 1], sel| {
            let (df, dec) = erbs_df_dual(Dual::var(x[0], 0), sel, 0);
            Model { out: [df], dec }
        },
    )
}

/// Calculates `orgill_hollands_diffuse_fraction` for numbers with an uncertainty.
///
/// # Usage
///
/// The value has the same bits as the plain call. The seams at 0.35 and 0.75 are corners or jumps,
/// decided at run time from the step and the slopes of both sides (see
/// [`erbs_diffuse_fraction_u`]). A jump gives [`UncertainError::Unavailable`].
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`orgill_hollands_diffuse_fraction`],
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, and [`UncertainError::Unavailable`] at a jump.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::{orgill_hollands_diffuse_fraction, orgill_hollands_diffuse_fraction_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = orgill_hollands_diffuse_fraction(0.5)?;
/// let r = orgill_hollands_diffuse_fraction_u(Measured::new(0.5, 0.01)?)?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`orgill_hollands_diffuse_fraction`] is the plain call;
/// [`orgill_hollands_diffuse_fraction_propagate`] is the other uncertain form.
pub fn orgill_hollands_diffuse_fraction_u<T: Float>(
    clearness_index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    oh_df_with(
        &[clearness_index.value()],
        &[clearness_index.std_dev()],
        None,
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `orgill_hollands_diffuse_fraction` from arrays of values and standard deviations,
/// with an optional correlation matrix, and gives the full gradient.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a bad matrix, [`UncertainError::InvalidStdDev`]
/// for a bad `std_dev`, [`UncertainError::Plain`] for the errors of
/// [`orgill_hollands_diffuse_fraction`] and [`UncertainError::Unavailable`] at a jump.
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::orgill_hollands_diffuse_fraction_propagate;
/// let r = orgill_hollands_diffuse_fraction_propagate(&[0.5], &[0.01], None)?;
/// assert!(r.gradient[0] < 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`orgill_hollands_diffuse_fraction`] is the plain call;
/// [`orgill_hollands_diffuse_fraction_u`] is the other uncertain form.
pub fn orgill_hollands_diffuse_fraction_propagate<T: Float>(
    values: &[T; 1],
    std_devs: &[T; 1],
    correlation: Correlation<'_, T, 1>,
) -> Result<Propagated<T, 1>, UncertainError> {
    oh_df_with(values, std_devs, correlation, true)
}

fn oh_df_with<T: Float>(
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
    let seams = [
        Seam {
            input: "clearness_index",
            reason: "jump at clearness_index 0.35",
        },
        Seam {
            input: "clearness_index",
            reason: "jump at clearness_index 0.75",
        },
    ];
    single(
        &FRACTION_SPEC,
        orgill_hollands_diffuse_fraction(values[0]),
        &call,
        &seams,
        |x: &[f64; 1], sel| {
            let (df, dec) = oh_df_dual(Dual::var(x[0], 0), sel, 0);
            Model { out: [df], dec }
        },
    )
}

fn components_with<T: Float, const N: usize>(
    spec: &Spec<N>,
    plain: Result<Components<T>, Error>,
    call: &Call<'_, T, N>,
    seams: &Seams5,
    kind: u8,
) -> Result<ComponentsP<T, N>, UncertainError> {
    multi(
        spec,
        plain.map(|c| [c.ghi, c.dni, c.dhi]),
        call,
        seams,
        |x: &[f64; N], sel| decomposition_model(x, sel, kind),
    )
    .map(ComponentsP::from_array)
}

fn erbs_with<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    corr: Correlation<'_, T, 3>,
    strict: bool,
) -> Result<ComponentsP<T, 3>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let seams = decomposition_seams([
        "jump at clearness_index 0.22",
        "jump at clearness_index 0.8",
    ]);
    components_with(
        &CLEARNESS_INDEX_SPEC,
        erbs(values[0], values[1], values[2]),
        &call,
        &seams,
        0,
    )
}

/// Calculates `erbs` for numbers with an uncertainty. Pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The values have the same bits as the plain call. Seams: the clearness index floor and cap
/// (corners), the Erbs breakpoints 0.22 and 0.8 and the zenith 87 degrees branch. Each is decided at
/// run time as corner or jump. At a jump the outputs that jump are
/// [`crate::uncertain::Output::Unavailable`] with a reason; the other outputs are normal. When no
/// output is left the call gives [`UncertainError::Unavailable`].
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`erbs`] and
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::{erbs, erbs_u};
/// use ricemath_solar::uncertain::{Measured, Output};
/// let plain = erbs(500.0_f64, 30.0, 1361.0)?;
/// let r = erbs_u(Measured::new(500.0, 5.0)?, Measured::exact(30.0), Measured::exact(1361.0))?;
/// assert!(matches!(r.dni, Output::Available(u) if f64::to_bits(u.value) == plain.dni.to_bits()));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`erbs`] is the plain call; [`erbs_propagate`] is the other uncertain form.
pub fn erbs_u<T: Float>(
    ghi: Measured<T>,
    zenith: Measured<T>,
    dni_extra: Measured<T>,
) -> Result<ComponentsU<T>, UncertainError> {
    erbs_with(
        &[ghi.value(), zenith.value(), dni_extra.value()],
        &[ghi.std_dev(), zenith.std_dev(), dni_extra.std_dev()],
        None,
        false,
    )
    .map(ComponentsP::into_components)
}

/// Calculates `erbs` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient of each output.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a bad matrix, [`UncertainError::InvalidStdDev`]
/// for a bad `std_dev` and [`UncertainError::Plain`] for the errors of [`erbs`].
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::erbs_propagate;
/// use ricemath_solar::uncertain::OutputP;
/// let r = erbs_propagate(&[500.0, 30.0, 1361.0], &[5.0, 0.0, 0.0], None)?;
/// assert!(matches!(r.dhi, OutputP::Available(p) if p.gradient[0] > 0.0));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`erbs`] is the plain call; [`erbs_u`] is the other uncertain form.
pub fn erbs_propagate<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
) -> Result<ComponentsP<T, 3>, UncertainError> {
    erbs_with(values, std_devs, correlation, true)
}

fn orgill_hollands_with<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    corr: Correlation<'_, T, 3>,
    strict: bool,
) -> Result<ComponentsP<T, 3>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let seams = decomposition_seams([
        "jump at clearness_index 0.35",
        "jump at clearness_index 0.75",
    ]);
    components_with(
        &CLEARNESS_INDEX_SPEC,
        orgill_hollands(values[0], values[1], values[2]),
        &call,
        &seams,
        1,
    )
}

/// Calculates `orgill_hollands` for numbers with an uncertainty. Pass one [`Measured`] for each
/// input, in the order of the plain function.
///
/// # Usage
///
/// The values have the same bits as the plain call. The seams are those of [`erbs_u`] with the
/// breakpoints 0.35 and 0.75; each output is a corner (result with a near-limit warning) or a jump
/// (that output is [`crate::uncertain::Output::Unavailable`]).
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`orgill_hollands`],
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, and [`UncertainError::Unavailable`] when
/// no output is left.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::{orgill_hollands, orgill_hollands_u};
/// use ricemath_solar::uncertain::{Measured, Output};
/// let plain = orgill_hollands(500.0_f64, 30.0, 1361.0)?;
/// let r = orgill_hollands_u(Measured::new(500.0, 5.0)?, Measured::exact(30.0), Measured::exact(1361.0))?;
/// assert!(matches!(r.dhi, Output::Available(u) if f64::to_bits(u.value) == plain.dhi.to_bits()));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`orgill_hollands`] is the plain call; [`orgill_hollands_propagate`] is the other uncertain form.
pub fn orgill_hollands_u<T: Float>(
    ghi: Measured<T>,
    zenith: Measured<T>,
    dni_extra: Measured<T>,
) -> Result<ComponentsU<T>, UncertainError> {
    orgill_hollands_with(
        &[ghi.value(), zenith.value(), dni_extra.value()],
        &[ghi.std_dev(), zenith.std_dev(), dni_extra.std_dev()],
        None,
        false,
    )
    .map(ComponentsP::into_components)
}

/// Calculates `orgill_hollands` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient of each output.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a bad matrix, [`UncertainError::InvalidStdDev`]
/// for a bad `std_dev` and [`UncertainError::Plain`] for the errors of [`orgill_hollands`].
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::orgill_hollands_propagate;
/// use ricemath_solar::uncertain::OutputP;
/// let r = orgill_hollands_propagate(&[500.0, 30.0, 1361.0], &[5.0, 0.0, 0.0], None)?;
/// assert!(matches!(r.ghi, OutputP::Available(p) if p.gradient[0] == 1.0));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`orgill_hollands`] is the plain call; [`orgill_hollands_u`] is the other uncertain form.
pub fn orgill_hollands_propagate<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
) -> Result<ComponentsP<T, 3>, UncertainError> {
    orgill_hollands_with(values, std_devs, correlation, true)
}

fn boland_with<T: Float>(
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
    let seams = decomposition_seams(["no seam", "no seam"]);
    components_with(
        &BOLAND_SPEC,
        boland(values[0], values[1], values[2], values[3], values[4]),
        &call,
        &seams,
        2,
    )
}

/// Calculates `boland` for numbers with an uncertainty. Pass one [`Measured`] for each input, in the
/// order of the plain function.
///
/// # Usage
///
/// The values have the same bits as the plain call. The seams are the clearness index floor and
/// cap (corners) and the zenith 87 degrees branch (decided at run time as corner or jump; at a jump
/// that output is [`crate::uncertain::Output::Unavailable`]).
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`boland`], [`UncertainError::InvalidStdDev`]
/// for a bad `std_dev`, and [`UncertainError::Unavailable`] when no output is left.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::{boland, boland_u};
/// use ricemath_solar::uncertain::{Measured, Output};
/// let plain = boland(500.0_f64, 30.0, 1361.0, 6.63, 0.8115)?;
/// let r = boland_u(Measured::new(500.0, 5.0)?, Measured::exact(30.0), Measured::exact(1361.0),
///     Measured::exact(6.63), Measured::exact(0.8115))?;
/// assert!(matches!(r.dhi, Output::Available(u) if f64::to_bits(u.value) == plain.dhi.to_bits()));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`boland`] is the plain call; [`boland_propagate`] is the other uncertain form.
pub fn boland_u<T: Float>(
    ghi: Measured<T>,
    zenith: Measured<T>,
    dni_extra: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
) -> Result<ComponentsU<T>, UncertainError> {
    boland_with(
        &[
            ghi.value(),
            zenith.value(),
            dni_extra.value(),
            a.value(),
            b.value(),
        ],
        &[
            ghi.std_dev(),
            zenith.std_dev(),
            dni_extra.std_dev(),
            a.std_dev(),
            b.std_dev(),
        ],
        None,
        false,
    )
    .map(ComponentsP::into_components)
}

/// Calculates `boland` from arrays of values and standard deviations, with an optional correlation
/// matrix, and gives the full gradient of each output.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a bad matrix, [`UncertainError::InvalidStdDev`]
/// for a bad `std_dev` and [`UncertainError::Plain`] for the errors of [`boland`].
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::boland_propagate;
/// use ricemath_solar::uncertain::OutputP;
/// let r = boland_propagate(&[500.0, 30.0, 1361.0, 6.63, 0.8115], &[5.0, 0.0, 0.0, 0.0, 0.0], None)?;
/// assert!(matches!(r.ghi, OutputP::Available(p) if p.gradient[0] == 1.0));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`boland`] is the plain call; [`boland_u`] is the other uncertain form.
pub fn boland_propagate<T: Float>(
    values: &[T; 5],
    std_devs: &[T; 5],
    correlation: Correlation<'_, T, 5>,
) -> Result<ComponentsP<T, 5>, UncertainError> {
    boland_with(values, std_devs, correlation, true)
}

fn closure_dni_with<T: Float>(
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
    let seams: [Seam; 0] = [];
    let mut p = single(
        &CLOSURE_DNI_SPEC,
        closure_dni(values[0], values[1], values[2]),
        &call,
        &seams,
        |x: &[f64; 3], _sel| {
            let (ghi, dhi, zen) = (Dual::var(x[0], 0), Dual::var(x[1], 1), Dual::var(x[2], 2));
            Model {
                out: [(ghi - dhi) / zen.cos_deg()],
                dec: [],
            }
        },
    )?;
    // dhi has the range [0, ghi]: its limit depends on the nominal ghi.
    if p.warning.is_none() {
        let (g, d) = (values[0].to_f64(), values[1].to_f64());
        let (sg, sd) = (std_devs[0].to_f64(), std_devs[1].to_f64());
        if sd > 0.0 && (d + 2.0 * sd > g || d - 2.0 * sd < 0.0) {
            p.warning = Some(Warning::NearLimit { input: "dhi" });
        } else if sg > 0.0 && g - 2.0 * sg < d {
            p.warning = Some(Warning::NearLimit { input: "ghi" });
        }
    }
    Ok(p)
}

/// Calculates `closure_dni` for numbers with an uncertainty. Pass one [`Measured`] for each input,
/// in the order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A zenith of 90 degrees or more is an error in the
/// plain call, so a nominal zenith within 2 standard deviations of 90 gives the result with a
/// near-limit warning. The slope is finite for every zenith below 90 degrees.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`closure_dni`] and
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::{closure_dni, closure_dni_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = closure_dni(800.0, 100.0, 30.0)?;
/// let r = closure_dni_u(Measured::new(800.0, 5.0)?, Measured::new(100.0, 2.0)?, Measured::exact(30.0))?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`closure_dni`] is the plain call; [`closure_dni_propagate`] is the other uncertain form.
pub fn closure_dni_u<T: Float>(
    ghi: Measured<T>,
    dhi: Measured<T>,
    zenith: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    closure_dni_with(
        &[ghi.value(), dhi.value(), zenith.value()],
        &[ghi.std_dev(), dhi.std_dev(), zenith.std_dev()],
        None,
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `closure_dni` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a bad matrix, [`UncertainError::InvalidStdDev`]
/// for a bad `std_dev` and [`UncertainError::Plain`] for the errors of [`closure_dni`].
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::closure_dni_propagate;
/// let r = closure_dni_propagate(&[800.0, 100.0, 30.0], &[5.0, 2.0, 0.0], None)?;
/// assert!(r.gradient[0] > 0.0 && r.gradient[1] < 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`closure_dni`] is the plain call; [`closure_dni_u`] is the other uncertain form.
pub fn closure_dni_propagate<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
) -> Result<Propagated<T, 3>, UncertainError> {
    closure_dni_with(values, std_devs, correlation, true)
}

fn closure_ghi_with<T: Float>(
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
        input: "zenith",
        reason: "cos(zenith) clamped at 0",
    }];
    single(
        &CLOSURE_GHI_SPEC,
        closure_ghi(values[0], values[1], values[2]),
        &call,
        &seams,
        |x: &[f64; 3], sel| {
            let (dni, dhi, zen) = (Dual::var(x[0], 0), Dual::var(x[1], 1), Dual::var(x[2], 2));
            let cz = zen.cos_deg();
            let c = if pick(cz.v > 0.0, sel, 0) {
                cz
            } else {
                Dual::c(0.0)
            };
            Model {
                out: [dhi + dni * c],
                dec: [cz],
            }
        },
    )
}

/// Calculates `closure_ghi` for numbers with an uncertainty. Pass one [`Measured`] for each input,
/// in the order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. The cos(zenith) clamp at 90 degrees is a corner
/// (the value is continuous): a nominal zenith within 2 standard deviations gives the result with a
/// near-limit warning and the standard deviation of the larger side.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`closure_ghi`] and
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::{closure_ghi, closure_ghi_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = closure_ghi(700.0, 100.0, 30.0)?;
/// let r = closure_ghi_u(Measured::new(700.0, 5.0)?, Measured::new(100.0, 2.0)?, Measured::exact(30.0))?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`closure_ghi`] is the plain call; [`closure_ghi_propagate`] is the other uncertain form.
pub fn closure_ghi_u<T: Float>(
    dni: Measured<T>,
    dhi: Measured<T>,
    zenith: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    closure_ghi_with(
        &[dni.value(), dhi.value(), zenith.value()],
        &[dni.std_dev(), dhi.std_dev(), zenith.std_dev()],
        None,
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `closure_ghi` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a bad matrix, [`UncertainError::InvalidStdDev`]
/// for a bad `std_dev` and [`UncertainError::Plain`] for the errors of [`closure_ghi`].
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::closure_ghi_propagate;
/// let r = closure_ghi_propagate(&[700.0, 100.0, 30.0], &[5.0, 2.0, 0.0], None)?;
/// assert!(r.gradient[1] == 1.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`closure_ghi`] is the plain call; [`closure_ghi_u`] is the other uncertain form.
pub fn closure_ghi_propagate<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
) -> Result<Propagated<T, 3>, UncertainError> {
    closure_ghi_with(values, std_devs, correlation, true)
}

const BOLAND_DIFFUSE_FRACTION_SPEC: Spec<3> = Spec {
    names: ["clearness_index", "a", "b"],
    ranges: [(Some(0.0), Some(1.0)), (None, None), (None, None)],
};

fn boland_diffuse_fraction_gradient<T: Float>(values: &[T; 3]) -> [f64; 3] {
    let (k, a, b) = (values[0].to_f64(), values[1].to_f64(), values[2].to_f64());
    let e = (a * (k - b)).exp();
    let d = (1.0 + e) * (1.0 + e);
    [-e * a / d, -e * (k - b) / d, e * a / d]
}

/// Calculates `boland_diffuse_fraction` for numbers with an uncertainty. Pass one [`Measured`]
/// for each input, in the order of the plain function.
///
/// # Usage
///
/// The value has the same bits as the plain call. A nominal `clearness_index` within 2 standard
/// deviations of 0 or 1 gives the full result with a near-limit warning. This function has no
/// seam and no jump.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`boland_diffuse_fraction`], and
/// [`UncertainError::InvalidStdDev`] for a negative, infinite or NaN `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::{boland_diffuse_fraction, boland_diffuse_fraction_u};
/// use ricemath_solar::uncertain::Measured;
/// let plain: f64 = boland_diffuse_fraction(0.5, 6.63, 0.5)?;
/// let r = boland_diffuse_fraction_u(Measured::new(0.5, 0.01)?, Measured::exact(6.63), Measured::exact(0.5))?;
/// assert_eq!(f64::to_bits(r.value), plain.to_bits());
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`boland_diffuse_fraction`] is the plain call; [`boland_diffuse_fraction_propagate`] is the
/// other uncertain form.
pub fn boland_diffuse_fraction_u<T: Float>(
    clearness_index: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    boland_diffuse_fraction_with(
        &[clearness_index.value(), a.value(), b.value()],
        &[clearness_index.std_dev(), a.std_dev(), b.std_dev()],
        None,
        false,
    )
    .map(Propagated::into_uncertain)
}

/// Calculates `boland_diffuse_fraction` from arrays of values and standard deviations, with an
/// optional correlation matrix, and gives the full gradient.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; and [`UncertainError::Plain`] for the errors of [`boland_diffuse_fraction`].
///
/// # Usage
///
/// Takes arrays of values and standard deviations and gives the gradient of every input.
///
/// # Examples
///
/// ```
/// use ricemath_solar::decomposition::boland_diffuse_fraction_propagate;
/// let r = boland_diffuse_fraction_propagate(&[0.5, 6.63, 0.5], &[0.01, 0.0, 0.0], None)?;
/// assert!(r.gradient[0] < 0.0);
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`boland_diffuse_fraction`] is the plain call; [`boland_diffuse_fraction_u`] is the other
/// uncertain form.
pub fn boland_diffuse_fraction_propagate<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
) -> Result<Propagated<T, 3>, UncertainError> {
    boland_diffuse_fraction_with(values, std_devs, correlation, true)
}

fn boland_diffuse_fraction_with<T: Float>(
    values: &[T; 3],
    std_devs: &[T; 3],
    correlation: Correlation<'_, T, 3>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    assemble(
        &BOLAND_DIFFUSE_FRACTION_SPEC,
        boland_diffuse_fraction(values[0], values[1], values[2]),
        values,
        std_devs,
        correlation,
        boland_diffuse_fraction_gradient(values),
        strict,
    )
}

const CLOSURE_DHI_SPEC: Spec<3> = Spec {
    names: ["ghi", "dni", "zenith"],
    ranges: [
        (Some(0.0), None),
        (Some(0.0), None),
        (Some(0.0), Some(180.0)),
    ],
};

fn closure_dhi_with<T: Float>(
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
        input: "zenith",
        reason: "cos(zenith) clamped at 0",
    }];
    single(
        &CLOSURE_DHI_SPEC,
        closure_dhi(values[0], values[1], values[2]),
        &call,
        &seams,
        |x: &[f64; 3], sel| {
            let (ghi, dni, zen) = (Dual::var(x[0], 0), Dual::var(x[1], 1), Dual::var(x[2], 2));
            let cz = zen.cos_deg();
            let c = if pick(cz.v > 0.0, sel, 0) {
                cz
            } else {
                Dual::c(0.0)
            };
            Model {
                out: [ghi - dni * c],
                dec: [cz],
            }
        },
    )
}

single_forms!(
    decomposition,
    closure_dhi,
    closure_dhi_u,
    closure_dhi_propagate,
    closure_dhi_with,
    3,
    [(ghi, 700.0, 5.0), (dni, 600.0, 5.0), (zenith, 30.0, 0.5)],
    "The cos(zenith) clamp at 90 degrees is a corner (the value is continuous): a nominal zenith within 2 standard deviations gives the result with a near-limit warning. A negative diffuse result is an error, as in the plain call."
);

const CLEARSKY_INDEX_SPEC: Spec<3> = Spec {
    names: ["ghi", "clearsky_ghi", "max_index"],
    ranges: [(Some(0.0), None), (Some(0.0), None), (Some(0.0), None)],
};

fn clearsky_index_with<T: Float>(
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
        input: "ghi",
        reason: "the ratio is capped at max_index",
    }];
    single(
        &CLEARSKY_INDEX_SPEC,
        clearsky_index(values[0], values[1], values[2]),
        &call,
        &seams,
        |x: &[f64; 3], sel| {
            let (ghi, cg, mx) = (Dual::var(x[0], 0), Dual::var(x[1], 1), Dual::var(x[2], 2));
            if x[1] == 0.0 {
                // The ratio has no finite slope with respect to clearsky_ghi at 0.
                let mut g = [0.0; 3];
                g[1] = f64::INFINITY;
                return Model {
                    out: [Dual { v: 0.0, g }],
                    dec: [Dual::c(1.0)],
                };
            }
            let r = ghi / cg;
            let out = if pick(r.v <= mx.v, sel, 0) { r } else { mx };
            Model {
                out: [out],
                dec: [mx - r],
            }
        },
    )
}

single_forms!(
    decomposition,
    clearsky_index,
    clearsky_index_u,
    clearsky_index_propagate,
    clearsky_index_with,
    3,
    [
        (ghi, 500.0, 5.0),
        (clearsky_ghi, 800.0, 8.0),
        (max_index, 1.5, 0.05)
    ],
    "The cap at `max_index` is a corner (the value is continuous): a nominal point within 2 standard deviations gives the result with a near-limit warning. At `clearsky_ghi` 0 the plain result is 0 and the slope for `clearsky_ghi` has no finite value."
);

// ---------------------------------------------------------------- airmass_kasten1966

const AIRMASS_KASTEN1966_SPEC: Spec<1> = Spec {
    names: ["zenith"],
    ranges: [(Some(0.0), Some(90.0))],
};

fn airmass_kasten1966_with<T: Float>(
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
        &AIRMASS_KASTEN1966_SPEC,
        airmass_kasten1966(values[0]),
        &call,
        &[],
        |x: &[f64; 1], _sel| {
            let z = Dual::var(x[0], 0);
            let tail = (Dual::c(93.885) - z).powf_c(-1.253);
            let am = (z.rad().cos() + tail.scale(0.15)).powf_c(-1.0);
            Model { out: [am], dec: [] }
        },
    )
}

single_forms!(
    decomposition,
    airmass_kasten1966,
    airmass_kasten1966_u,
    airmass_kasten1966_propagate,
    airmass_kasten1966_with,
    1,
    [(zenith, 40.0, 0.5)],
    "One closed form on the whole domain: no seam. The zenith limit of 90 degrees is the edge of the range: a nominal zenith within 2 standard deviations of it gives the full result with a near-limit warning."
);
