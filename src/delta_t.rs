//! Delta-T (`TT - UT`, seconds) for a decimal year, from the polynomial expressions by year range
//! of Espenak and Meeus, as published on the NASA eclipse site (`docs/sources/` holds the fetched
//! page; `PROVENANCE.md` has its row; `spec/delta_t.yaml` the citations).
//!
//! Row `SOLAR-DELTA-T-RS`; validated by `tests/delta_t.rs` and specified in `spec/delta_t.yaml`.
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
//! The Canon correction `c = -0.000012932 (y - 1955)^2` of the page, for the lunar acceleration of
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
/// use ricemath_solar::delta_t;
/// let dt = delta_t(2000.0_f64)?;
/// assert!((dt - 63.86).abs() < 1e-9);
/// assert!(delta_t(f64::NAN).is_err());
/// # Ok::<(), ricemath_solar::Error>(())
/// ```
///
/// # See also
///
/// [`crate::solar_position`] and [`crate::spa_geocentric`] take the result as their `delta_t`.
pub fn delta_t<T: Float>(year: T) -> Result<T, Error> {
    check_range("year", year, T::from_f64(-2000.0), T::from_f64(6000.0))?;
    let y = year;
    let c = T::from_f64;
    let at = |v: f64| y - c(v);
    let r = if y < c(-500.0) {
        parabola(y)
    } else if y < c(500.0) {
        horner(
            y / c(100.0),
            &[
                10583.6,
                -1014.41,
                33.78311,
                -5.952053,
                -0.1798452,
                0.022174192,
                0.0090316521,
            ],
        )
    } else if y < c(1600.0) {
        horner(
            at(1000.0) / c(100.0),
            &[
                1574.2,
                -556.01,
                71.23472,
                0.319781,
                -0.8503463,
                -0.005050998,
                0.0083572073,
            ],
        )
    } else if y < c(1700.0) {
        let t = at(1600.0);
        horner(t, &[120.0, -0.9808, -0.01532]) + t * t * t / c(7129.0)
    } else if y < c(1800.0) {
        let t = at(1700.0);
        horner(t, &[8.83, 0.1603, -0.0059285, 0.00013336]) - (t * t) * (t * t) / c(1174000.0)
    } else if y < c(1860.0) {
        horner(
            at(1800.0),
            &[
                13.72,
                -0.332447,
                0.0068612,
                0.0041116,
                -0.00037436,
                0.0000121272,
                -0.0000001699,
                0.000000000875,
            ],
        )
    } else if y < c(1900.0) {
        let t = at(1860.0);
        horner(t, &[7.62, 0.5737, -0.251754, 0.01680668, -0.0004473624])
            + (t * t) * (t * t) * t / c(233174.0)
    } else if y < c(1920.0) {
        horner(
            at(1900.0),
            &[-2.79, 1.494119, -0.0598939, 0.0061966, -0.000197],
        )
    } else if y < c(1941.0) {
        horner(at(1920.0), &[21.20, 0.84493, -0.076100, 0.0020936])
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
                -0.060374,
                0.0017275,
                0.000651814,
                0.00002373599,
            ],
        )
    } else if y < c(2050.0) {
        horner(at(2000.0), &[62.92, 0.32217, 0.005589])
    } else if y < c(2150.0) {
        parabola(y) - c(0.5628) * (c(2150.0) - y)
    } else {
        parabola(y)
    };
    value(r)
}
