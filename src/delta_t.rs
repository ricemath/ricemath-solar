//! Delta-T (`TT - UT`, seconds) for a decimal year, from the polynomial expressions by year range
//! of Espenak and Meeus, as published on the NASA eclipse site (`docs/sources/` holds the fetched
//! page; `PROVENANCE.md` has its row; `spec/delta_t.yaml` the citations).
//!
//! The specification is in `spec/delta_t.yaml` and the tests are in `tests/delta_t.rs`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn delta_t<T: Float>(year: T) -> Result<T, Error>
//! ```
//!
//! The decimal year is `y = year + (month - 0.5) / 12`, the middle of the month (the page's
//! definition). The ranges are half-open, `[lo, hi)`: the page does not say which side owns a
//! border year, so the border year belongs to the range that starts there. The steps at the borders
//! are small (the page builds the ranges to join) and are listed in `tests/delta_t.rs`.
//!
//! Values for years after the present are predictions, not measurements: the 2005 to 2050 and
//! 2050 to 2150 expressions come from extrapolated rates, and later years use a parabola.
//! The Canon correction `c = -0.000_012_932 (y - 1955)^2` of the page, for the lunar acceleration of
//! the Canon, is not applied (`docs/expansion/`).

use crate::error::{check_range, value};
use crate::{Error, Float};

/// Value of a polynomial with the coefficients `c` (lowest power first) at `t` (Horner form).
fn horner<T: Float>(t: T, c: &[f64]) -> T {
    c.iter()
        .rev()
        .fold(T::ZERO, |acc, &k| acc * t + T::from_f64(k))
}

/// The parabola `-20 + 32 u^2`, `u = (y - 1820) / 100`.
fn parabola<T: Float>(y: T) -> T {
    let u = (y - T::from_f64(1820.0)) / T::from_f64(100.0);
    T::from_f64(32.0) * (u * u) - T::from_f64(20.0)
}

/// Gives the difference between terrestrial time and universal time, in seconds, for a decimal
/// year. Pass the result as `delta_t` to the Sun position functions.
///
/// Delta-T in seconds, `TT - UT`, for the decimal year `year`.
///
/// `year` is a decimal year (for example `2024.5`), finite and in `[-2000, 6000]`. The page
/// of the source gives its expressions for -1999 to 3000; outside that interval the parabola
/// `-20 + 32 u^2` is an extrapolation. The result is in seconds. Values after the present are
/// predictions, not measurements.
///
/// # Usage
///
/// Call `delta_t(2024.5)` and pass the result as the `delta_t` argument of
/// [`crate::solar_position`], which still takes delta-T as an input.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming `year` when it is not finite or is outside
/// `[-2000, 6000]`. Returns [`Error::NoValue`] if the result is not finite.
///
/// # f32 rule
///
/// General algorithm: computes in the caller's type, `f32` or `f64`; the coefficients are
/// rounded to the type.
///
/// # Examples
///
/// ```
/// use ricemath_solar::delta_t::delta_t;
/// let dt = delta_t(2000.0_f64)?;
/// assert!((dt - 63.86).abs() < 1e-9);
/// assert!(delta_t(f64::NAN).is_err());
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/delta_t.md#delta_t`.
/// - Espenak (n.d.), Polynomial Expressions for Delta T; formula; locator: section: expressions by year range (the page has no equation numbers); read: direct.
///
/// # See also
///
/// [`crate::solar_position`] and [`crate::spa_geocentric()`] take the result as their `delta_t`.
///
/// Use this estimate as the time correction in [`crate::position::solar_position`],
/// [`crate::spa_geocentric::spa_geocentric`] or [`crate::position::sun_rise_transit_set`].
///
/// Optional reading: [Delta-T](https://en.wikipedia.org/wiki/%CE%94T_(timekeeping)). These articles
/// explain the ideas; they are not scientific citations for this implementation.
pub fn delta_t<T: Float>(year: T) -> Result<T, Error> {
    check_range("year", year, T::from_f64(-2000.0), T::from_f64(6000.0))?;
    value(if year < T::from_f64(1700.0) {
        before_1700(year)
    } else {
        from_1700(year)
    })
}

/// Expressions for the years before 1700.
fn before_1700<T: Float>(y: T) -> T {
    let c = T::from_f64;
    let at = |v: f64| y - c(v);
    if y < c(-500.0) {
        parabola(y)
    } else if y < c(500.0) {
        horner(
            y / c(100.0),
            &[
                10_583.6,
                -1014.41,
                33.783_11,
                -5.952_053,
                -0.179_845_2,
                0.022_174_192,
                0.009_031_652_1,
            ],
        )
    } else if y < c(1600.0) {
        horner(
            at(1000.0) / c(100.0),
            &[
                1574.2,
                -556.01,
                71.234_72,
                0.319_781,
                -0.850_346_3,
                -0.005_050_998,
                0.008_357_207_3,
            ],
        )
    } else {
        let t = at(1600.0);
        horner(t, &[120.0, -0.9808, -0.015_32]) + t * t * t / c(7129.0)
    }
}

/// Expressions for the years from 1700.
fn from_1700<T: Float>(y: T) -> T {
    let c = T::from_f64;
    let at = |v: f64| y - c(v);
    if y < c(1800.0) {
        let t = at(1700.0);
        horner(t, &[8.83, 0.1603, -0.005_928_5, 0.000_133_36]) - (t * t) * (t * t) / c(1_174_000.0)
    } else if y < c(1860.0) {
        horner(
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
        )
    } else if y < c(1900.0) {
        let t = at(1860.0);
        horner(
            t,
            &[7.62, 0.5737, -0.251_754, 0.016_806_68, -0.000_447_362_4],
        ) + (t * t) * (t * t) * t / c(233_174.0)
    } else if y < c(1920.0) {
        horner(
            at(1900.0),
            &[-2.79, 1.494_119, -0.059_893_9, 0.006_196_6, -0.000_197],
        )
    } else if y < c(1941.0) {
        horner(at(1920.0), &[21.20, 0.844_93, -0.076_100, 0.002_093_6])
    } else if y < c(1961.0) {
        let t = at(1950.0);
        horner(t, &[29.07, 0.407]) - t * t / c(233.0) + t * t * t / c(2547.0)
    } else if y < c(1986.0) {
        let t = at(1975.0);
        horner(t, &[45.45, 1.067]) - t * t / c(260.0) - t * t * t / c(718.0)
    } else if y < c(2005.0) {
        horner(
            at(2000.0),
            &[
                63.86,
                0.3345,
                -0.060_374,
                0.001_727_5,
                0.000_651_814,
                0.000_023_735_99,
            ],
        )
    } else if y < c(2050.0) {
        horner(at(2000.0), &[62.92, 0.322_17, 0.005_589])
    } else if y < c(2150.0) {
        parabola(y) - c(0.5628) * (c(2150.0) - y)
    } else {
        parabola(y)
    }
}

mod uncertain_forms;
pub use uncertain_forms::delta_t_propagate;
pub use uncertain_forms::delta_t_u;

#[rustfmt::skip]
#[path = "generated/delta_t.rs"]
mod forms;
pub use forms::*;
