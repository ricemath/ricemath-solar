//! The uncertain forms (`_u` and `_propagate`) of `spa_geocentric`, and the model (the same
//! algorithm on numbers with derivatives) that `solar_position` and `sun_rise_transit_set` reuse.
//!
//! The angle wraps (`limit`) and the clamp of the equation of time are the seams.

use super::{spa_geocentric, spa_terms};
use crate::uncertain::{
    Call, Correlation, Dual, Measured, Model, Seam, Spec, UncertainError, multi, output_structs,
    pick,
};

output_structs!(
    GeocentricU,
    GeocentricP,
    11,
    "let r = ricemath_solar::spa_geocentric::spa_geocentric_propagate(&[2_451_545.0, 64.0], &[0.01, 1.0], None)?;",
    [
        (heliocentric_longitude, "Heliocentric longitude in degrees."),
        (heliocentric_latitude, "Heliocentric latitude in degrees."),
        (radius_vector, "Earth radius vector in AU."),
        (nutation_longitude, "Nutation in longitude in degrees."),
        (nutation_obliquity, "Nutation in obliquity in degrees."),
        (true_obliquity, "True obliquity of the ecliptic in degrees."),
        (apparent_longitude, "Apparent Sun longitude in degrees."),
        (
            apparent_sidereal_time,
            "Apparent sidereal time at Greenwich in degrees."
        ),
        (right_ascension, "Geocentric right ascension in degrees."),
        (declination, "Geocentric declination in degrees."),
        (equation_of_time, "Equation of time in minutes.")
    ]
);

/// The number of seams of the geocentric model.
pub(crate) const GEO_SEAMS: usize = 7;

pub(crate) const fn geo_seams() -> [Seam; GEO_SEAMS] {
    const fn s(reason: &'static str) -> Seam {
        Seam {
            input: "jd",
            reason,
        }
    }
    [
        s("the heliocentric longitude wraps by 360 degrees"),
        s("the apparent longitude wraps by 360 degrees"),
        s("the mean sidereal time wraps by 360 degrees"),
        s("the right ascension wraps by 360 degrees"),
        s("the mean longitude of the equation of time wraps by 360 degrees"),
        s("the equation of time changes by 1440 minutes above 20 minutes"),
        s("the equation of time changes by 1440 minutes below -20 minutes"),
    ]
}

/// A wrap into `[0, 360)`: the value, and the signed distance to the nearest wrap point.
pub(crate) fn wrap<const N: usize>(x: Dual<N>, sel: u32, k: usize) -> (Dual<N>, Dual<N>) {
    let kn = crate::float::Float::floor(x.v / 360.0 + 0.5);
    let dec = x - Dual::c(360.0 * kn);
    let turns = if pick(dec.v >= 0.0, sel, k) {
        kn
    } else {
        kn - 1.0
    };
    (x - Dual::c(360.0 * turns), dec)
}

fn poly<const N: usize>(x: Dual<N>, c: &[f64]) -> Dual<N> {
    c.iter()
        .rev()
        .fold(Dual::c(0.0), |t, k| t * x + Dual::c(*k))
}

fn series<const N: usize>(jme: Dual<N>, tables: &[&[[f64; 3]]]) -> Dual<N> {
    tables
        .iter()
        .rev()
        .fold(Dual::c(0.0), |t, table| {
            let mut sum = Dual::c(0.0);
            for &[a, b, c] in *table {
                sum = sum + (jme.scale(c) + Dual::c(b)).cos().scale(a);
            }
            t * jme + sum
        })
        .scale(1e-8)
}

fn nutation<const N: usize>(jce: Dual<N>) -> (Dual<N>, Dual<N>) {
    let arguments = [
        poly(
            jce,
            &[297.850_36, 445_267.111_480, -0.001_914_2, 1.0 / 189_474.0],
        ),
        poly(
            jce,
            &[357.527_72, 35_999.050_340, -0.000_160_3, -(1.0 / 300_000.0)],
        ),
        poly(
            jce,
            &[134.962_98, 477_198.867_398, 0.008_697_2, 1.0 / 56_250.0],
        ),
        poly(
            jce,
            &[93.271_91, 483_202.017_538, -0.003_682_5, 1.0 / 327_270.0],
        ),
        poly(
            jce,
            &[125.044_52, -1_934.136_261, 0.002_070_8, 1.0 / 450_000.0],
        ),
    ];
    let mut dpsi = Dual::c(0.0);
    let mut deps = Dual::c(0.0);
    for &[y0, y1, y2, y3, y4, a, b, c, d] in &spa_terms::NUTATION {
        let mut arg = Dual::c(0.0);
        for (y, x) in [y0, y1, y2, y3, y4].iter().zip(arguments) {
            arg = arg + x.scale(*y);
        }
        let r = arg.rad();
        dpsi = dpsi + (Dual::c(a) + jce.scale(b)) * r.sin();
        deps = deps + (Dual::c(c) + jce.scale(d)) * r.cos();
    }
    (
        dpsi.scale(1.0 / 36_000_000.0),
        deps.scale(1.0 / 36_000_000.0),
    )
}

/// The geocentric quantities as numbers with derivatives, in the order of `Geocentric`.
pub(crate) struct GeoDual<const N: usize> {
    pub out: [Dual<N>; 11],
    pub dec: [Dual<N>; GEO_SEAMS],
}

/// The algorithm of `spa_geocentric`; `sel` flips the seams (bits `k0` to `k0 + 6`).
pub(crate) fn geocentric_dual<const N: usize>(
    jd: Dual<N>,
    delta_t: Dual<N>,
    sel: u32,
    k0: usize,
) -> GeoDual<N> {
    let c = Dual::<N>::c;
    let t0 = c(2_451_545.0);
    let jde = jd + delta_t.scale(1.0 / 86_400.0);
    let jc = (jd - t0).scale(1.0 / 36_525.0);
    let jce = (jde - t0).scale(1.0 / 36_525.0);
    let jme = jce.scale(0.1);
    let (longitude, d0) = wrap(series(jme, &spa_terms::L_TERMS).deg(), sel, k0);
    let latitude = series(jme, &spa_terms::B_TERMS).deg();
    let radius = series(jme, &spa_terms::R_TERMS);
    let (theta, d1) = wrap(longitude + c(180.0), sel, k0 + 1);
    let beta = -latitude;
    let (dpsi, deps) = nutation(jce);
    let eps = poly(
        jme.scale(0.1),
        &[
            84_381.448, -4680.93, -1.55, 1999.25, -51.38, -249.67, -39.05, 7.12, 27.87, 5.79, 2.45,
        ],
    )
    .scale(1.0 / 3600.0)
        + deps;
    let dtau = c(-20.4898) / (c(3600.0) * radius);
    let lambda = theta + dpsi + dtau;
    let (nu0, d2) = wrap(
        c(280.460_618_37)
            + (jd - t0).scale(360.985_647_366_29)
            + jc * jc * (c(0.000_387_933) - jc.scale(1.0 / 38_710_000.0)),
        sel,
        k0 + 2,
    );
    let e = eps.rad();
    let nu = nu0 + dpsi * e.cos();
    let l = lambda.rad();
    let b = beta.rad();
    let (alpha, d3) = wrap(
        (l.sin() * e.cos() - b.tan() * e.sin()).atan2(l.cos()).deg(),
        sel,
        k0 + 3,
    );
    let delta = (b.sin() * e.cos() + b.cos() * e.sin() * l.sin())
        .asin()
        .deg();
    let (mean_longitude, d4) = wrap(
        poly(
            jme,
            &[
                280.466_456_7,
                360_007.698_277_9,
                0.030_320_28,
                1.0 / 49_931.0,
                -(1.0 / 15_300.0),
                -(1.0 / 2_000_000.0),
            ],
        ),
        sel,
        k0 + 4,
    );
    let minutes = (mean_longitude - c(0.005_718_3) - alpha + dpsi * e.cos()).scale(4.0);
    let hi = c(20.0) - minutes;
    let lo = minutes + c(20.0);
    let eot = if !pick(hi.v >= 0.0, sel, k0 + 5) {
        minutes - c(1440.0)
    } else if !pick(lo.v >= 0.0, sel, k0 + 6) {
        minutes + c(1440.0)
    } else {
        minutes
    };
    GeoDual {
        out: [
            longitude, latitude, radius, dpsi, deps, eps, lambda, nu, alpha, delta, eot,
        ],
        dec: [d0, d1, d2, d3, d4, hi, lo],
    }
}

const SPEC: Spec<2> = Spec {
    names: ["jd", "delta_t"],
    ranges: [
        (Some(990_557.5), Some(3_912_880.5)),
        (Some(-8000.0), Some(8000.0)),
    ],
};

fn spa_geocentric_with(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    corr: Correlation<'_, f64, 2>,
    strict: bool,
) -> Result<GeocentricP<2>, UncertainError> {
    let call = Call {
        values,
        std_devs,
        corr,
        strict,
    };
    let seams = geo_seams();
    let plain = spa_geocentric(values[0], values[1]).map(|g| {
        [
            g.heliocentric_longitude,
            g.heliocentric_latitude,
            g.radius_vector,
            g.nutation_longitude,
            g.nutation_obliquity,
            g.true_obliquity,
            g.apparent_longitude,
            g.apparent_sidereal_time,
            g.right_ascension,
            g.declination,
            g.equation_of_time,
        ]
    });
    multi(&SPEC, plain, &call, &seams, |x: &[f64; 2], sel| {
        let g = geocentric_dual(Dual::var(x[0], 0), Dual::var(x[1], 1), sel, 0);
        Model {
            out: g.out,
            dec: g.dec,
        }
    })
    .map(GeocentricP::from_array)
}

/// Calculates `spa_geocentric` for numbers with an uncertainty. Pass one [`Measured`] for each
/// input, in the order of the plain function.
///
/// # Usage
///
/// The values have the same bits as the plain call. The angle wraps and the clamp of the
/// equation of time are seams: an output that jumps there is
/// [`crate::uncertain::Output::Unavailable`] within 2 standard deviations of the seam; the others
/// are normal. When no output is left the call gives [`UncertainError::Unavailable`].
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] for the errors of [`spa_geocentric`],
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::spa_geocentric::{spa_geocentric, spa_geocentric_u};
/// use ricemath_solar::uncertain::{Measured, Output};
/// let g = spa_geocentric(2_451_545.0, 64.0)?;
/// let r = spa_geocentric_u(Measured::new(2_451_545.0, 0.01)?, Measured::new(64.0, 1.0)?)?;
/// assert!(matches!(r.declination, Output::Available(u) if u.value.to_bits() == g.declination.to_bits()));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`spa_geocentric`] is the plain call; [`spa_geocentric_propagate`] is the other uncertain form.
pub fn spa_geocentric_u(
    jd: Measured<f64>,
    delta_t: Measured<f64>,
) -> Result<GeocentricU, UncertainError> {
    spa_geocentric_with(
        &[jd.value(), delta_t.value()],
        &[jd.std_dev(), delta_t.std_dev()],
        None,
        false,
    )
    .map(GeocentricP::into_outputs)
}

/// Calculates `spa_geocentric` from arrays of values and standard deviations, with an optional
/// correlation matrix, and gives the full gradient of each output.
///
/// # Usage
///
/// Pass `[jd, delta_t]`. The gradient holds the partial derivative of every input, also of an
/// exact input.
///
/// # Errors
///
/// Returns [`UncertainError::InvalidCorrelation`] for a matrix that is not symmetric, has a
/// diagonal other than 1, or is not positive semidefinite; [`UncertainError::InvalidStdDev`] for a
/// bad `std_dev`; [`UncertainError::Plain`] for the errors of [`spa_geocentric`].
///
/// # Examples
///
/// ```
/// use ricemath_solar::spa_geocentric::spa_geocentric_propagate;
/// use ricemath_solar::uncertain::OutputP;
/// let r = spa_geocentric_propagate(&[2_451_545.0, 64.0], &[0.01, 1.0], None)?;
/// assert!(matches!(r.declination, OutputP::Available(p) if p.std_dev > 0.0));
/// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`spa_geocentric`] is the plain call; [`spa_geocentric_u`] is the other uncertain form.
pub fn spa_geocentric_propagate(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Correlation<'_, f64, 2>,
) -> Result<GeocentricP<2>, UncertainError> {
    spa_geocentric_with(values, std_devs, correlation, true)
}
