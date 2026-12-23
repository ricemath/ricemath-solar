//! The uncertain forms (`_u` and `_propagate`) of the incidence angle modifier functions.
//!
//! Each function gives the value of the plain call with the same bits. The derivatives are exact
//! (forward mode). The seam at 90 degrees and the clamp are decided at run time as corner or jump.

use super::{ashrae_iam, martin_ruiz_iam, physical_iam, schlick_iam};
use crate::Float;
use crate::uncertain::{
    Call, Correlation, Dual, Measured, Model, Propagated, Range, Seam, Spec, Uncertain,
    UncertainError, pick, single, single_forms,
};

const AOI: Range = (Some(0.0), Some(180.0));
const POS: Range = (Some(0.0), None);

const AOI_SEAM: Seam = Seam {
    input: "aoi",
    reason: "the modifier is 0 from 90 degrees",
};

/// `2 sin^2(t / 2)` for an angle `t` in radians.
fn half_sin_sq<const N: usize>(t: Dual<N>) -> Dual<N> {
    let s = t.scale(0.5).sin();
    (s * s).scale(2.0)
}

// ---------------------------------------------------------------- ashrae_iam

const ASHRAE_SPEC: Spec<2> = Spec {
    names: ["aoi", "b0"],
    ranges: [AOI, POS],
};

fn ashrae_with<T: Float>(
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
        AOI_SEAM,
        Seam {
            input: "aoi",
            reason: "the modifier is clamped at 0",
        },
    ];
    single(
        &ASHRAE_SPEC,
        ashrae_iam(values[0], values[1]),
        &call,
        &seams,
        |x: &[f64; 2], sel| {
            let aoi = Dual::var(x[0], 0);
            let t = aoi.rad();
            let v = Dual::c(1.0) - Dual::var(x[1], 1) * half_sin_sq(t) / t.cos();
            let out = if !pick(aoi.v < 90.0, sel, 0) || !pick(v.v >= 0.0, sel, 1) {
                Dual::c(0.0)
            } else {
                v
            };
            Model {
                out: [out],
                dec: [aoi - Dual::c(90.0), v],
            }
        },
    )
}

single_forms!(
    iam,
    ashrae_iam,
    ashrae_iam_u,
    ashrae_iam_propagate,
    ashrae_with,
    2,
    [(aoi, 40.0, 1.0), (b0, 0.05, 0.005)],
    "The clamp at 0 and the branch at 90 degrees are corners (the value is continuous): a nominal point within 2 standard deviations gives the result with a near-limit warning."
);

// ---------------------------------------------------------------- martin_ruiz_iam

const MARTIN_SPEC: Spec<2> = Spec {
    names: ["aoi", "a_r"],
    ranges: [AOI, POS],
};

fn martin_with<T: Float>(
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
        &MARTIN_SPEC,
        martin_ruiz_iam(values[0], values[1]),
        &call,
        &[AOI_SEAM],
        |x: &[f64; 2], sel| {
            let aoi = Dual::var(x[0], 0);
            let a = Dual::var(x[1], 1);
            let em1 = |d: Dual<2>| d.exp() - Dual::c(1.0);
            let v = em1(-(aoi.rad().cos() / a)) / em1(-(Dual::c(1.0) / a));
            let out = if pick(aoi.v < 90.0, sel, 0) {
                v
            } else {
                Dual::c(0.0)
            };
            Model {
                out: [out],
                dec: [aoi - Dual::c(90.0)],
            }
        },
    )
}

single_forms!(
    iam,
    martin_ruiz_iam,
    martin_ruiz_iam_u,
    martin_ruiz_iam_propagate,
    martin_with,
    2,
    [(aoi, 40.0, 1.0), (a_r, 0.16, 0.01)],
    "The branch at 90 degrees is a corner (the value is continuous): a nominal angle within 2 standard deviations gives the result with a near-limit warning."
);

// ---------------------------------------------------------------- physical_iam

const PHYSICAL_SPEC: Spec<4> = Spec {
    names: ["aoi", "n", "extinction", "thickness"],
    ranges: [AOI, (Some(1.0), None), POS, POS],
};

fn physical_with<T: Float>(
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
        &PHYSICAL_SPEC,
        physical_iam(values[0], values[1], values[2], values[3]),
        &call,
        &[AOI_SEAM],
        |x: &[f64; 4], sel| {
            let aoi = Dual::var(x[0], 0);
            let n = Dual::var(x[1], 1);
            let (ext, th) = (Dual::var(x[2], 2), Dual::var(x[3], 3));
            let t = aoi.rad();
            let out = if !pick(aoi.v < 90.0, sel, 0) {
                Dual::c(0.0)
            } else if aoi.v == 0.0 {
                // The limit of the formula at 0 degrees is 1 for every n, so every slope is 0.
                Dual::c(1.0)
            } else {
                let tr = (t.sin() / n).asin();
                let (sm, sp) = ((tr - t).sin(), (tr + t).sin());
                let (tm, tp) = ((tr - t).tan(), (tr + t).tan());
                let rs = (sm * sm) / (sp * sp);
                let rp = (tm * tm) / (tp * tp);
                let absorb = (-(ext * th) * half_sin_sq(tr) / tr.cos()).exp();
                let n1 = n + Dual::c(1.0);
                absorb
                    * (Dual::c(1.0) - (rs + rp).scale(0.5))
                    * ((n1 * n1) / (n.scale(4.0)))
            };
            Model {
                out: [out],
                dec: [aoi - Dual::c(90.0)],
            }
        },
    )
}

single_forms!(
    iam,
    physical_iam,
    physical_iam_u,
    physical_iam_propagate,
    physical_with,
    4,
    [(aoi, 40.0, 1.0), (n, 1.526, 0.01), (extinction, 4.0, 0.2), (thickness, 0.002, 0.0001)],
    "The branch at 90 degrees is a corner (the value is continuous): a nominal angle within 2 standard deviations gives the result with a near-limit warning."
);

// ---------------------------------------------------------------- schlick_iam

const SCHLICK_SPEC: Spec<1> = Spec {
    names: ["aoi"],
    ranges: [AOI],
};

fn schlick_with<T: Float>(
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
        &SCHLICK_SPEC,
        schlick_iam(values[0]),
        &call,
        &[AOI_SEAM],
        |x: &[f64; 1], sel| {
            let aoi = Dual::var(x[0], 0);
            let r = half_sin_sq(aoi.rad());
            let r2 = r * r;
            let v = Dual::c(1.0) - r2 * r2 * r;
            let out = if pick(aoi.v < 90.0, sel, 0) {
                v
            } else {
                Dual::c(0.0)
            };
            Model {
                out: [out],
                dec: [aoi - Dual::c(90.0)],
            }
        },
    )
}

single_forms!(
    iam,
    schlick_iam,
    schlick_iam_u,
    schlick_iam_propagate,
    schlick_with,
    1,
    [(aoi, 40.0, 1.0)],
    "The branch at 90 degrees is a corner (the value is continuous): a nominal angle within 2 standard deviations gives the result with a near-limit warning."
);
