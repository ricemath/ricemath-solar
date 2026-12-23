//! The uncertain forms (`_u` and `_propagate`) of `delta_t`.
//!
//! The value has the same bits as the plain call. The derivative is exact (forward mode) for the
//! polynomial piece of the year. Each edge between two pieces is a seam: it is a corner when the
//! step of the value is at most 1 % of the standard deviation, else a jump.

use super::delta_t;
use crate::Float;
use crate::uncertain::{
    Call, Correlation, Dual, Measured, Model, Propagated, Seam, Spec, Uncertain, UncertainError,
    pick, single, single_forms,
};

const EDGES: [f64; 14] = [
    -500.0, 500.0, 1600.0, 1700.0, 1800.0, 1860.0, 1900.0, 1920.0, 1941.0, 1961.0, 1986.0, 2005.0,
    2050.0, 2150.0,
];

const fn seam(reason: &'static str) -> Seam {
    Seam {
        input: "year",
        reason,
    }
}

const SEAMS: [Seam; 14] = [
    seam("the polynomial changes at the year -500"),
    seam("the polynomial changes at the year 500"),
    seam("the polynomial changes at the year 1600"),
    seam("the polynomial changes at the year 1700"),
    seam("the polynomial changes at the year 1800"),
    seam("the polynomial changes at the year 1860"),
    seam("the polynomial changes at the year 1900"),
    seam("the polynomial changes at the year 1920"),
    seam("the polynomial changes at the year 1941"),
    seam("the polynomial changes at the year 1961"),
    seam("the polynomial changes at the year 1986"),
    seam("the polynomial changes at the year 2005"),
    seam("the polynomial changes at the year 2050"),
    seam("the polynomial changes at the year 2150"),
];

const SPEC: Spec<1> = Spec {
    names: ["year"],
    ranges: [(Some(-2000.0), Some(6000.0))],
};

fn horner(t: Dual<1>, c: &[f64]) -> Dual<1> {
    c.iter()
        .rev()
        .fold(Dual::c(0.0), |acc, &k| acc * t + Dual::c(k))
}

fn parabola(y: Dual<1>) -> Dual<1> {
    let u = (y - Dual::c(1820.0)) / Dual::c(100.0);
    (u * u).scale(32.0) - Dual::c(20.0)
}

/// The polynomial piece `i` (0 to 14) as a dual number of the year.
fn piece(i: usize, y: Dual<1>) -> Dual<1> {
    let at = |v: f64| y - Dual::c(v);
    let c100 = Dual::c(100.0);
    match i {
        0 => parabola(y),
        1 => horner(
            y / c100,
            &[
                10_583.6,
                -1014.41,
                33.783_11,
                -5.952_053,
                -0.179_845_2,
                0.022_174_192,
                0.009_031_652_1,
            ],
        ),
        2 => horner(
            at(1000.0) / c100,
            &[
                1574.2,
                -556.01,
                71.234_72,
                0.319_781,
                -0.850_346_3,
                -0.005_050_998,
                0.008_357_207_3,
            ],
        ),
        3 => {
            let t = at(1600.0);
            horner(t, &[120.0, -0.9808, -0.015_32]) + t * t * t / Dual::c(7129.0)
        }
        4 => {
            let t = at(1700.0);
            horner(t, &[8.83, 0.1603, -0.005_928_5, 0.000_133_36])
                - (t * t) * (t * t) / Dual::c(1_174_000.0)
        }
        5 => horner(
            at(1800.0),
            &[
                13.72,
                -0.332_447,
                0.006_861_2,
                0.004_111_6,
                -0.000_374_36,
                0.000_012_127_2,
                -0.000_000_169_9,
                0.000_000_000_875,
            ],
        ),
        6 => {
            let t = at(1860.0);
            horner(
                t,
                &[7.62, 0.5737, -0.251_754, 0.016_806_68, -0.000_447_362_4],
            ) + (t * t) * (t * t) * t / Dual::c(233_174.0)
        }
        _ => piece_late(i, y),
    }
}

/// The polynomial pieces 7 to 14.
fn piece_late(i: usize, y: Dual<1>) -> Dual<1> {
    let at = |v: f64| y - Dual::c(v);
    match i {
        7 => horner(
            at(1900.0),
            &[-2.79, 1.494_119, -0.059_893_9, 0.006_196_6, -0.000_197],
        ),
        8 => horner(at(1920.0), &[21.20, 0.844_93, -0.076_100, 0.002_093_6]),
        9 => {
            let t = at(1950.0);
            horner(t, &[29.07, 0.407]) - t * t / Dual::c(233.0) + t * t * t / Dual::c(2547.0)
        }
        10 => {
            let t = at(1975.0);
            horner(t, &[45.45, 1.067]) - t * t / Dual::c(260.0) - t * t * t / Dual::c(718.0)
        }
        11 => horner(
            at(2000.0),
            &[
                63.86,
                0.3345,
                -0.060_374,
                0.001_727_5,
                0.000_651_814,
                0.000_023_735_99,
            ],
        ),
        12 => horner(at(2000.0), &[62.92, 0.322_17, 0.005_589]),
        13 => parabola(y) - Dual::c(0.5628) * (Dual::c(2150.0) - y),
        _ => parabola(y),
    }
}

fn delta_t_with<T: Float>(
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
        &SPEC,
        delta_t(values[0]),
        &call,
        &SEAMS,
        |x: &[f64; 1], sel| {
            let y = Dual::var(x[0], 0);
            let mut idx = 0;
            for (k, e) in EDGES.iter().enumerate() {
                if pick(y.v >= *e, sel, k) {
                    idx += 1;
                }
            }
            let mut dec = [Dual::c(0.0); 14];
            for (d, edge) in dec.iter_mut().zip(EDGES) {
                *d = y - Dual::c(edge);
            }
            Model {
                out: [piece(idx, y)],
                dec,
            }
        },
    )
}

single_forms!(
    delta_t,
    delta_t,
    delta_t_u,
    delta_t_propagate,
    delta_t_with,
    1,
    [(year, 2024.5, 0.1)],
    "Each edge between two polynomial pieces is a seam. The value is almost continuous there: a nominal year within 2 standard deviations of an edge gives the result with a near-limit warning when the step is small, and an error when it is large."
);
