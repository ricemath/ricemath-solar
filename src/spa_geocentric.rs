//! The geocentric part of the solar position algorithm (SPA) of Reda and Andreas (2004).
//!
//! Implements row `SPA-GEOCENTRIC`; validation is in `tests/spa_geocentric.rs`.
//!
//! Function to write (keep the signature exactly; `f64` only, design point C2 of `PLAN.md`):
//!
//! ```text
//! pub fn spa_geocentric(jd: f64, delta_t: f64) -> Result<Geocentric, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, function `spa_geocentric`, one row per field of
//! [`crate::Geocentric`] (the column `variant` names the field).
//!
//! Inputs, checked in this order with `crate::error::check_range`: `jd` (the Julian day, UT)
//! in `[990_557.5, 3_912_880.5]` (from -2000-01-01 to 6001-01-01, the range of the
//! algorithm), name `"jd"`; `delta_t` (TT - UT in seconds) in `[-8000, 8000]`, name
//! `"delta_t"`.
//!
//! The periodic terms are in the private child module `spa_terms` declared at the end of this
//! file (`L_TERMS`, `B_TERMS`, `R_TERMS`, `NUTATION`; the file `src/generated/spa_terms.rs`
//! is generated: do not edit it). This row removes the `dead_code` expect attribute of that
//! declaration (the tables are no longer dead code) and the line `src/spa_geocentric.rs 1` of
//! `tools/lint/baseline.txt` (the list of lint exceptions only shrinks): that one line is the
//! only change outside the file set of the row.
//!
//! Method (all `f64` through the `Float` trait; keep the operation order: the fixture
//! tolerances were measured for it, `tools/oracle/formulas.py` function `spa_geocentric`):
//!
//! ```text
//! limit(x)  = x - 360 * floor(x / 360)
//! poly(x, [c0, c1, .., cn]) = Horner: t = 0; for c from cn down to c0: t = t * x + c
//! series(T) = Horner over the powers: t = 0; for i from the last table down to 0:
//!             t = t * jme + S_i, S_i = sum of a * cos(b + c * jme) over the rows in order
//!             (start 0); result t / 1e8
//! jde = jd + delta_t / 86400
//! jc  = (jd - 2451545) / 36525;  jce = (jde - 2451545) / 36525;  jme = jce / 10
//! L = limit(degrees(series(L_TERMS)));  B = degrees(series(B_TERMS));  R = series(R_TERMS)
//! theta = limit(L + 180);  beta = -B
//! X0 = poly(jce, [297.85036, 445267.111480, -0.0019142, 1 / 189474])
//! X1 = poly(jce, [357.52772, 35999.050340, -0.0001603, -(1 / 300000)])
//! X2 = poly(jce, [134.96298, 477198.867398, 0.0086972, 1 / 56250])
//! X3 = poly(jce, [93.27191, 483202.017538, -0.0036825, 1 / 327270])
//! X4 = poly(jce, [125.04452, -1934.136261, 0.0020708, 1 / 450000])
//! for each row [y0, y1, y2, y3, y4, a, b, c, d] of NUTATION in order:
//!     arg = 0; arg = arg + y_i * X_i for i = 0..4;  r = radians(arg)
//!     dpsi = dpsi + (a + b * jce) * sin(r);  deps = deps + (c + d * jce) * cos(r)
//! dpsi = dpsi / 36000000;  deps = deps / 36000000
//! eps = poly(jme / 10, [84381.448, -4680.93, -1.55, 1999.25, -51.38, -249.67, -39.05,
//!                       7.12, 27.87, 5.79, 2.45]) / 3600 + deps
//! dtau = -20.4898 / (3600 * R);  lambda = theta + dpsi + dtau
//! nu0 = limit(280.46061837 + 360.98564736629 * (jd - 2451545)
//!             + jc * jc * (0.000387933 - jc / 38710000))
//! e = radians(eps);  nu = nu0 + dpsi * cos(e)
//! l = radians(lambda), b = radians(beta)
//! alpha = limit(degrees(atan2(sin(l) * cos(e) - tan(b) * sin(e), cos(l))))
//! delta = degrees(asin(sin(b) * cos(e) + cos(b) * sin(e) * sin(l)))
//! M = limit(poly(jme, [280.4664567, 360007.6982779, 0.03032028, 1 / 49931, -(1 / 15300),
//!                      -(1 / 2000000)]))
//! E = 4 * (M - 0.0057183 - alpha + dpsi * cos(e));  E > 20: E - 1440;  E < -20: E + 1440
//! ```
//!
//! A fraction `1 / n` is the `f64` division of the two literals. The result fields:
//! `heliocentric_longitude` L, `heliocentric_latitude` B, `radius_vector` R,
//! `nutation_longitude` dpsi, `nutation_obliquity` deps, `true_obliquity` eps,
//! `apparent_longitude` lambda, `apparent_sidereal_time` nu, `right_ascension` alpha,
//! `declination` delta, `equation_of_time` E (minutes). Each field must be finite (else
//! `Error::NoValue` through `crate::error::value`).

use crate::error::{check_range, value};
use crate::{Error, Float, Geocentric};

fn limit(x: f64) -> f64 {
    x - 360.0 * Float::floor(x / 360.0)
}

fn poly(x: f64, coefficients: &[f64]) -> f64 {
    coefficients.iter().rev().fold(0.0, |t, c| t * x + c)
}

fn series(jme: f64, tables: &[&[[f64; 3]]]) -> f64 {
    tables.iter().rev().fold(0.0, |t, table| {
        let sum = table
            .iter()
            .fold(0.0, |sum, &[a, b, c]| sum + a * Float::cos(b + c * jme));
        t * jme + sum
    }) / 1e8
}

fn nutation(jce: f64) -> (f64, f64) {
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
    let mut dpsi = 0.0;
    let mut deps = 0.0;
    for &[y0, y1, y2, y3, y4, a, b, c, d] in &spa_terms::NUTATION {
        let arg = [y0, y1, y2, y3, y4]
            .iter()
            .zip(arguments)
            .fold(0.0, |arg, (y, x)| arg + y * x);
        let r = arg.radians();
        dpsi += (a + b * jce) * Float::sin(r);
        deps += (c + d * jce) * Float::cos(r);
    }
    (dpsi / 36_000_000.0, deps / 36_000_000.0)
}

fn equation_of_time(jme: f64, alpha: f64, dpsi: f64, e: f64) -> f64 {
    let mean_longitude = limit(poly(
        jme,
        &[
            280.466_456_7,
            360_007.698_277_9,
            0.030_320_28,
            1.0 / 49_931.0,
            -(1.0 / 15_300.0),
            -(1.0 / 2_000_000.0),
        ],
    ));
    let minutes = 4.0 * (mean_longitude - 0.005_718_3 - alpha + dpsi * Float::cos(e));
    if minutes > 20.0 {
        minutes - 1440.0
    } else if minutes < -20.0 {
        minutes + 1440.0
    } else {
        minutes
    }
}

/// Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites
/// need the position at the same time.
///
/// Computes geocentric solar quantities from the SPA periodic series and nutation terms.
///
/// # Usage
///
/// Use for site-independent solar quantities, or to share one instant across
/// calls to [`crate::spa_topocentric()`]; use [`crate::solar_position`] for one site.
/// `jd` is finite UT Julian day in `[990557.5, 3912880.5]` (years -2000 to 6000);
/// `delta_t` is finite TT minus UT in `[-8000, 8000]` seconds, not hours.
/// Uses `f64` only: `f32` Julian days lose time resolution.
/// Outputs are angles in degrees, radius vector in AU and equation of time in
/// minutes; do not interpret the latter as seconds.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `jd` or a value outside
/// `[990557.5, 3912880.5]`, then for nonfinite `delta_t` or a value outside
/// `[-8000, 8000]`. Returns [`Error::NoValue`] for a nonfinite computed field.
///
/// # f32 rule
///
/// `f64` only: it takes and gives no `f32` (design point C2 and adjustment 4 of `PLAN.md`).
///
/// # Examples
///
/// ```
/// use ricemath_solar::spa_geocentric;
/// let g = spa_geocentric(2_451_545.0, 64.0)?;
/// assert!((0.98..1.02).contains(&g.radius_vector));
/// assert!(g.declination.abs() <= g.true_obliquity);
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`crate::spa_topocentric()`] converts these quantities to a site's position;
/// [`crate::solar_position`] runs both parts in one call;
/// [`crate::julian_day`] constructs UT Julian day from a calendar date.
///
/// Reuse one result in [`crate::spa_topocentric::spa_topocentric`] for several sites at the same
/// time. For one site, [`crate::position::solar_position`] performs both stages.
///
/// Optional reading: [equatorial
/// coordinates](https://en.wikipedia.org/wiki/Equatorial_coordinate_system). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn spa_geocentric(jd: f64, delta_t: f64) -> Result<Geocentric, Error> {
    check_range("jd", jd, 990_557.5, 3_912_880.5)?;
    check_range("delta_t", delta_t, -8000.0, 8000.0)?;
    let jde = jd + delta_t / 86_400.0;
    let jc = (jd - 2_451_545.0) / 36_525.0;
    let jce = (jde - 2_451_545.0) / 36_525.0;
    let jme = jce / 10.0;
    let longitude = limit(series(jme, &spa_terms::L_TERMS).degrees());
    let latitude = series(jme, &spa_terms::B_TERMS).degrees();
    let radius = series(jme, &spa_terms::R_TERMS);
    let theta = limit(longitude + 180.0);
    let beta = -latitude;
    let (dpsi, deps) = nutation(jce);
    let eps = poly(
        jme / 10.0,
        &[
            84_381.448, -4680.93, -1.55, 1999.25, -51.38, -249.67, -39.05, 7.12, 27.87, 5.79, 2.45,
        ],
    ) / 3600.0
        + deps;
    let dtau = -20.4898 / (3600.0 * radius);
    let lambda = theta + dpsi + dtau;
    let nu0 = limit(
        280.460_618_37
            + 360.985_647_366_29 * (jd - 2_451_545.0)
            + jc * jc * (0.000_387_933 - jc / 38_710_000.0),
    );
    let e = eps.radians();
    let nu = nu0 + dpsi * Float::cos(e);
    let l = lambda.radians();
    let b = beta.radians();
    let alpha = limit(
        Float::atan2(
            Float::sin(l) * Float::cos(e) - Float::tan(b) * Float::sin(e),
            Float::cos(l),
        )
        .degrees(),
    );
    let delta =
        Float::asin(Float::sin(b) * Float::cos(e) + Float::cos(b) * Float::sin(e) * Float::sin(l))
            .degrees();
    let minutes = equation_of_time(jme, alpha, dpsi, e);
    Ok(Geocentric {
        heliocentric_longitude: value(longitude)?,
        heliocentric_latitude: value(latitude)?,
        radius_vector: value(radius)?,
        nutation_longitude: value(dpsi)?,
        nutation_obliquity: value(deps)?,
        true_obliquity: value(eps)?,
        apparent_longitude: value(lambda)?,
        apparent_sidereal_time: value(nu)?,
        right_ascension: value(alpha)?,
        declination: value(delta)?,
        equation_of_time: value(minutes)?,
    })
}

#[path = "generated/spa_terms.rs"]
mod spa_terms;

#[rustfmt::skip]
#[path = "generated/spa_geocentric.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::equation_of_time;

    #[test]
    fn equation_of_time_wraps_only_outside_closed_limits() {
        // Given an exactly cancelled mean longitude, then retain +/-20 and wrap outside it.
        let alpha = 280.466_456_7 - 0.005_718_3;
        for (nutation, expected) in [(5.0, 20.0_f64), (-5.0, -20.0), (-6.0, 1416.0)] {
            assert_eq!(
                equation_of_time(0.0, alpha, nutation, 0.0).to_bits(),
                expected.to_bits()
            );
        }
    }
}

mod uncertain_forms;
pub(crate) use uncertain_forms::{GEO_SEAMS, geo_seams, geocentric_dual, wrap};
pub use uncertain_forms::{GeocentricP, GeocentricU, spa_geocentric_propagate, spa_geocentric_u};
