//! The uncertain forms (`_u` and `_propagate`) of the transposition functions.
//!
//! Each function gives the value of the plain call with the same bits. The derivatives are exact
//! (forward mode). Each clamp is a seam that is a corner (the value is continuous); a division by
//! a zero `ghi` is a seam that is a jump.

use super::{
    beam_component, ground_diffuse, hay_davies_sky_diffuse, isotropic_sky_diffuse,
    king_sky_diffuse, klucher_sky_diffuse, perez_sky_diffuse, reindl_sky_diffuse,
};
use crate::Float;
use crate::uncertain::{
    Call, Correlation, Dual, Measured, Model, Propagated, Range, Seam, Spec, Uncertain,
    UncertainError, pick, single, single_forms,
};

const POS: Range = (Some(0.0), None);
const TILT: Range = (Some(0.0), Some(180.0));
const ANGLE_360: Range = (Some(-360.0), Some(360.0));
const COS_FLOOR: f64 = 0.01745;

const CLAMP_HI: Seam = Seam {
    input: "surface_tilt",
    reason: "the cosine of the angle of incidence is clamped at 1",
};
const CLAMP_LO: Seam = Seam {
    input: "surface_tilt",
    reason: "the cosine of the angle of incidence is clamped at -1",
};
const AOI_FLOOR: Seam = Seam {
    input: "surface_tilt",
    reason: "the cosine of the angle of incidence is clamped at 0",
};
const ZENITH_FLOOR: Seam = Seam {
    input: "solar_zenith",
    reason: "the cosine of the zenith has the floor 0.01745",
};
const RESULT_FLOOR: Seam = Seam {
    input: "dhi",
    reason: "the result is clamped at 0",
};
const GHI_ZERO: Seam = Seam {
    input: "ghi",
    reason: "the formula changes at ghi 0",
};

/// `cos(angle of incidence)` of the inputs 0 to 3 with the clamps at 1 and -1 as seam bits `k` and
/// `k + 1`. Gives the clamped cosine and the two deciding quantities.
fn cos_aoi<const N: usize>(x: &[f64; N], sel: u32, k: usize) -> (Dual<N>, [Dual<N>; 2]) {
    let b = Dual::var(x[0], 0).rad();
    let z = Dual::var(x[2], 2).rad();
    let d = (Dual::var(x[3], 3) - Dual::var(x[1], 1)).rad();
    let v = b.cos() * z.cos() + b.sin() * z.sin() * d.cos();
    let out = if !pick(v.v <= 1.0, sel, k) {
        Dual::c(1.0)
    } else if !pick(v.v >= -1.0, sel, k + 1) {
        Dual::c(-1.0)
    } else {
        v
    };
    (out, [Dual::c(1.0) - v, v + Dual::c(1.0)])
}

/// `max(v, 0)` at seam bit `k`.
fn floor0<const N: usize>(v: Dual<N>, sel: u32, k: usize) -> Dual<N> {
    if pick(v.v >= 0.0, sel, k) {
        v
    } else {
        Dual::c(0.0)
    }
}

/// `sin(tilt / 2)` and `cos(tilt / 2)` of the tilt `v`, input number `i`.
fn half<const N: usize>(v: f64, i: usize) -> (Dual<N>, Dual<N>) {
    let h = Dual::var(v, i).rad().scale(0.5);
    (h.sin(), h.cos())
}

/// Writes the private function `(values, std_devs, correlation, strict)` of one function.
macro_rules! with_fn {
    ($name:ident, $n:literal, $spec:ident, $seams:expr, $plain:expr, $model:expr) => {
        fn $name<T: Float>(
            values: &[T; $n],
            std_devs: &[T; $n],
            corr: Correlation<'_, T, $n>,
            strict: bool,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            let call = Call {
                values,
                std_devs,
                corr,
                strict,
            };
            let plain: fn(&[T; $n]) -> Result<T, crate::Error> = $plain;
            single(&$spec, plain(values), &call, &$seams, $model)
        }
    };
}

// ---------------------------------------------------------------- isotropic_sky_diffuse

const ISOTROPIC_SPEC: Spec<2> = Spec {
    names: ["surface_tilt", "dhi"],
    ranges: [TILT, POS],
};

with_fn!(
    isotropic_with,
    2,
    ISOTROPIC_SPEC,
    [],
    |v| isotropic_sky_diffuse(v[0], v[1]),
    |x: &[f64; 2], _sel| {
        let (_, c) = half(x[0], 0);
        Model {
            out: [Dual::var(x[1], 1) * c * c],
            dec: [],
        }
    }
);

single_forms!(
    transposition,
    isotropic_sky_diffuse,
    isotropic_sky_diffuse_u,
    isotropic_sky_diffuse_propagate,
    isotropic_with,
    2,
    [(surface_tilt, 40.0, 1.0), (dhi, 120.0, 5.0)],
    "One closed form on the whole domain: no seam. A nominal tilt or dhi within 2 standard deviations of the limit of its range gives the result with a near-limit warning."
);

// ---------------------------------------------------------------- ground_diffuse

const GROUND_SPEC: Spec<3> = Spec {
    names: ["surface_tilt", "ghi", "albedo"],
    ranges: [TILT, POS, (Some(0.0), Some(1.0))],
};

with_fn!(
    ground_with,
    3,
    GROUND_SPEC,
    [],
    |v| ground_diffuse(v[0], v[1], v[2]),
    |x: &[f64; 3], _sel| {
        let (s, _) = half(x[0], 0);
        Model {
            out: [Dual::var(x[1], 1) * Dual::var(x[2], 2) * s * s],
            dec: [],
        }
    }
);

single_forms!(
    transposition,
    ground_diffuse,
    ground_diffuse_u,
    ground_diffuse_propagate,
    ground_with,
    3,
    [
        (surface_tilt, 40.0, 1.0),
        (ghi, 600.0, 20.0),
        (albedo, 0.25, 0.02)
    ],
    "One closed form on the whole domain: no seam. A nominal input within 2 standard deviations of the limit of its range gives the result with a near-limit warning."
);

// ---------------------------------------------------------------- beam_component

const BEAM_SPEC: Spec<5> = Spec {
    names: [
        "surface_tilt",
        "surface_azimuth",
        "solar_zenith",
        "solar_azimuth",
        "dni",
    ],
    ranges: [TILT, ANGLE_360, TILT, ANGLE_360, POS],
};

with_fn!(
    beam_with,
    5,
    BEAM_SPEC,
    [CLAMP_HI, CLAMP_LO, AOI_FLOOR],
    |v| beam_component(v[0], v[1], v[2], v[3], v[4]),
    |x: &[f64; 5], sel| {
        let (c, [d0, d1]) = cos_aoi(x, sel, 0);
        let out = Dual::var(x[4], 4) * floor0(c, sel, 2);
        Model {
            out: [out],
            dec: [d0, d1, c],
        }
    }
);

single_forms!(
    transposition,
    beam_component,
    beam_component_u,
    beam_component_propagate,
    beam_with,
    5,
    [
        (surface_tilt, 30.0, 0.5),
        (surface_azimuth, 180.0, 1.0),
        (solar_zenith, 40.0, 0.5),
        (solar_azimuth, 150.0, 1.0),
        (dni, 800.0, 20.0)
    ],
    "The clamps of the cosine at 1, 0 and -1 are corners (the value is continuous): a nominal point within 2 standard deviations gives the result with a near-limit warning."
);

// ---------------------------------------------------------------- hay_davies_sky_diffuse

const HAY_SPEC: Spec<7> = Spec {
    names: [
        "surface_tilt",
        "surface_azimuth",
        "solar_zenith",
        "solar_azimuth",
        "dni",
        "dhi",
        "dni_extra",
    ],
    ranges: [TILT, ANGLE_360, TILT, ANGLE_360, POS, POS, POS],
};

with_fn!(
    hay_with,
    7,
    HAY_SPEC,
    [CLAMP_HI, CLAMP_LO, AOI_FLOOR, ZENITH_FLOOR],
    |v| hay_davies_sky_diffuse(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
    |x: &[f64; 7], sel| {
        let (c, [d0, d1]) = cos_aoi(x, sel, 0);
        let zc = Dual::var(x[2], 2).rad().cos();
        let cz = if pick(zc.v >= COS_FLOOR, sel, 3) {
            zc
        } else {
            Dual::c(COS_FLOOR)
        };
        let rb = floor0(c, sel, 2) / cz;
        let ai = Dual::var(x[4], 4) / Dual::var(x[6], 6);
        let (_, hc) = half(x[0], 0);
        let out = Dual::var(x[5], 5) * (ai * rb + (Dual::c(1.0) - ai) * hc * hc);
        Model {
            out: [out],
            dec: [d0, d1, c, zc - Dual::c(COS_FLOOR)],
        }
    }
);

single_forms!(
    transposition,
    hay_davies_sky_diffuse,
    hay_davies_sky_diffuse_u,
    hay_davies_sky_diffuse_propagate,
    hay_with,
    7,
    [
        (surface_tilt, 30.0, 0.5),
        (surface_azimuth, 180.0, 1.0),
        (solar_zenith, 40.0, 0.5),
        (solar_azimuth, 150.0, 1.0),
        (dni, 800.0, 20.0),
        (dhi, 100.0, 5.0),
        (dni_extra, 1361.0, 2.0)
    ],
    "The clamps of the cosine of the angle of incidence and the floor of the cosine of the zenith are corners (the value is continuous): a nominal point within 2 standard deviations gives the result with a near-limit warning."
);

// ---------------------------------------------------------------- reindl_sky_diffuse

const REINDL_SPEC: Spec<8> = Spec {
    names: [
        "surface_tilt",
        "surface_azimuth",
        "solar_zenith",
        "solar_azimuth",
        "dni",
        "ghi",
        "dhi",
        "dni_extra",
    ],
    ranges: [TILT, ANGLE_360, TILT, ANGLE_360, POS, POS, POS, POS],
};

with_fn!(
    reindl_with,
    8,
    REINDL_SPEC,
    [
        CLAMP_HI,
        CLAMP_LO,
        AOI_FLOOR,
        ZENITH_FLOOR,
        GHI_ZERO,
        RESULT_FLOOR
    ],
    |v| reindl_sky_diffuse(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]),
    |x: &[f64; 8], sel| {
        let (c, [d0, d1]) = cos_aoi(x, sel, 0);
        let zc = Dual::var(x[2], 2).rad().cos();
        let cz = if pick(zc.v >= COS_FLOOR, sel, 3) {
            zc
        } else {
            Dual::c(COS_FLOOR)
        };
        let rb = floor0(c, sel, 2) / cz;
        let ai = Dual::var(x[4], 4) / Dual::var(x[7], 7);
        let ghi = Dual::var(x[5], 5);
        let f = if pick(ghi.v > 0.0, sel, 4) {
            (Dual::var(x[4], 4) * zc / ghi).sqrt()
        } else {
            Dual::c(0.0)
        };
        let (s, hc) = half(x[0], 0);
        let raw = Dual::var(x[6], 6)
            * (ai * rb + (Dual::c(1.0) - ai) * hc * hc * (Dual::c(1.0) + f * s * s * s));
        Model {
            out: [floor0(raw, sel, 5)],
            dec: [d0, d1, c, zc - Dual::c(COS_FLOOR), ghi, raw],
        }
    }
);

single_forms!(
    transposition,
    reindl_sky_diffuse,
    reindl_sky_diffuse_u,
    reindl_sky_diffuse_propagate,
    reindl_with,
    8,
    [
        (surface_tilt, 30.0, 0.5),
        (surface_azimuth, 180.0, 1.0),
        (solar_zenith, 40.0, 0.5),
        (solar_azimuth, 150.0, 1.0),
        (dni, 800.0, 20.0),
        (ghi, 900.0, 20.0),
        (dhi, 100.0, 5.0),
        (dni_extra, 1361.0, 2.0)
    ],
    "The clamps of the cosine and of the result are corners. The formula changes at ghi 0 (the horizon term is left out): that is a jump, and the output is unavailable with a reason. Where dni is 0 the square root has no finite slope: the output is unavailable when dni has a `std_dev` above 0."
);

// ---------------------------------------------------------------- klucher_sky_diffuse

const KLUCHER_SPEC: Spec<6> = Spec {
    names: [
        "surface_tilt",
        "surface_azimuth",
        "solar_zenith",
        "solar_azimuth",
        "ghi",
        "dhi",
    ],
    ranges: [TILT, ANGLE_360, TILT, ANGLE_360, POS, POS],
};

with_fn!(
    klucher_with,
    6,
    KLUCHER_SPEC,
    [CLAMP_HI, CLAMP_LO, GHI_ZERO, RESULT_FLOOR],
    |v| klucher_sky_diffuse(v[0], v[1], v[2], v[3], v[4], v[5]),
    |x: &[f64; 6], sel| {
        let (c, [d0, d1]) = cos_aoi(x, sel, 0);
        let ghi = Dual::var(x[4], 4);
        let dhi = Dual::var(x[5], 5);
        let ratio = if pick(ghi.v > 0.0, sel, 2) {
            dhi / ghi
        } else {
            Dual::c(1.0)
        };
        let f = Dual::c(1.0) - ratio * ratio;
        let (s, hc) = half(x[0], 0);
        let sz = Dual::var(x[2], 2).rad().sin();
        let raw = dhi
            * hc
            * hc
            * (Dual::c(1.0) + f * s * s * s)
            * (Dual::c(1.0) + f * c * c * sz * sz * sz);
        Model {
            out: [floor0(raw, sel, 3)],
            dec: [d0, d1, ghi, raw],
        }
    }
);

single_forms!(
    transposition,
    klucher_sky_diffuse,
    klucher_sky_diffuse_u,
    klucher_sky_diffuse_propagate,
    klucher_with,
    6,
    [
        (surface_tilt, 30.0, 0.5),
        (surface_azimuth, 180.0, 1.0),
        (solar_zenith, 40.0, 0.5),
        (solar_azimuth, 150.0, 1.0),
        (ghi, 600.0, 20.0),
        (dhi, 100.0, 5.0)
    ],
    "The clamps of the cosine and of the result are corners. The formula changes at ghi 0 (the ratio dhi/ghi is replaced by 1): that is a jump, and the output is unavailable with a reason."
);

// ---------------------------------------------------------------- king_sky_diffuse

const KING_SPEC: Spec<4> = Spec {
    names: ["surface_tilt", "solar_zenith", "ghi", "dhi"],
    ranges: [TILT, TILT, POS, POS],
};

with_fn!(
    king_with,
    4,
    KING_SPEC,
    [RESULT_FLOOR],
    |v| king_sky_diffuse(v[0], v[1], v[2], v[3]),
    |x: &[f64; 4], sel| {
        let (s, c) = half(x[0], 0);
        let raw = Dual::var(x[3], 3) * c * c
            + Dual::var(x[2], 2) * (Dual::var(x[1], 1).scale(0.012) - Dual::c(0.04)) * s * s;
        Model {
            out: [floor0(raw, sel, 0)],
            dec: [raw],
        }
    }
);

single_forms!(
    transposition,
    king_sky_diffuse,
    king_sky_diffuse_u,
    king_sky_diffuse_propagate,
    king_with,
    4,
    [
        (surface_tilt, 30.0, 0.5),
        (solar_zenith, 40.0, 0.5),
        (ghi, 600.0, 20.0),
        (dhi, 100.0, 5.0)
    ],
    "The clamp of the result at 0 is a corner (the value is continuous): a nominal point within 2 standard deviations gives the result with a near-limit warning."
);

// ---------------------------------------------------------------- perez_sky_diffuse

const PEREZ_SPEC: Spec<8> = Spec {
    names: [
        "surface_tilt",
        "surface_azimuth",
        "solar_zenith",
        "solar_azimuth",
        "dni",
        "dhi",
        "dni_extra",
        "airmass_absolute",
    ],
    ranges: [TILT, ANGLE_360, TILT, ANGLE_360, POS, POS, POS, POS],
};

const BIN_JUMP: Seam = Seam {
    input: "dni",
    reason: "the sky clearness crosses a bound of a Perez bin and the coefficients change",
};
const DHI_ZERO: Seam = Seam {
    input: "dhi",
    reason: "the formula changes at dhi 0",
};
const F1_FLOOR: Seam = Seam {
    input: "airmass_absolute",
    reason: "the circumsolar factor F1 is clamped at 0",
};
const HORIZON_FLOOR: Seam = Seam {
    input: "solar_zenith",
    reason: "the cosine of the zenith has the floor cos 85 degrees",
};

with_fn!(
    perez_with,
    8,
    PEREZ_SPEC,
    [
        CLAMP_HI,
        CLAMP_LO,
        AOI_FLOOR,
        DHI_ZERO,
        BIN_JUMP,
        BIN_JUMP,
        BIN_JUMP,
        BIN_JUMP,
        BIN_JUMP,
        BIN_JUMP,
        BIN_JUMP,
        F1_FLOOR,
        HORIZON_FLOOR,
        RESULT_FLOOR
    ],
    |v| perez_sky_diffuse(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]),
    |x: &[f64; 8], sel| {
        let (c, [d0, d1]) = cos_aoi(x, sel, 0);
        let a = floor0(c, sel, 2);
        let zr = Dual::var(x[2], 2).rad();
        let (dni, dhi) = (Dual::var(x[4], 4), Dual::var(x[5], 5));
        let kz3 = (zr * zr * zr).scale(1.041);
        let on = pick(x[5] > 0.0, sel, 3);
        let e = if on {
            ((dhi + dni) / dhi + kz3) / (Dual::c(1.0) + kz3)
        } else {
            Dual::c(1.0)
        };
        let mut bin = 0_usize;
        let mut bins = [Dual::c(0.0); 7];
        for (i, bound) in super::PEREZ_BINS.iter().enumerate() {
            bins[i] = e - Dual::c(*bound);
            if pick(e.v >= *bound, sel, 4 + i) {
                bin += 1;
            }
        }
        let k = super::PEREZ_COEF[bin];
        let d = dhi * Dual::var(x[7], 7) / Dual::var(x[6], 6);
        let f1_raw = Dual::c(k[0]) + d.scale(k[1]) + zr.scale(k[2]);
        let f1 = if pick(f1_raw.v >= 0.0, sel, 11) {
            f1_raw
        } else {
            Dual::c(0.0)
        };
        let f2 = Dual::c(k[3]) + d.scale(k[4]) + zr.scale(k[5]);
        let floor85 = Dual::<0>::c(85.0).rad().cos().v;
        let cz = zr.cos();
        let b = if pick(cz.v >= floor85, sel, 12) {
            cz
        } else {
            Dual::c(floor85)
        };
        let (_, hc) = half(x[0], 0);
        let raw = dhi
            * ((Dual::c(1.0) - f1) * hc * hc + f1 * a / b + f2 * Dual::var(x[0], 0).rad().sin());
        Model {
            out: [floor0(raw, sel, 13)],
            dec: [
                d0,
                d1,
                c,
                dhi,
                bins[0],
                bins[1],
                bins[2],
                bins[3],
                bins[4],
                bins[5],
                bins[6],
                f1_raw,
                cz - Dual::c(floor85),
                raw,
            ],
        }
    }
);

single_forms!(
    transposition,
    perez_sky_diffuse,
    perez_sky_diffuse_u,
    perez_sky_diffuse_propagate,
    perez_with,
    8,
    [
        (surface_tilt, 30.0, 0.5),
        (surface_azimuth, 180.0, 1.0),
        (solar_zenith, 40.0, 0.5),
        (solar_azimuth, 150.0, 1.0),
        (dni, 800.0, 20.0),
        (dhi, 100.0, 5.0),
        (dni_extra, 1361.0, 2.0),
        (airmass_absolute, 1.3, 0.05)
    ],
    "The clamps of the cosine, of F1, of the cosine of the zenith and of the result are corners (the value is continuous). The coefficients change at each bound of the sky clearness bins: that is a jump, and the output is unavailable with a reason when a bound is within the uncertainty. perez_components has three outputs and no uncertain form: use this one for the sum."
);
