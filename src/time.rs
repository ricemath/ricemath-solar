//! Time scales: the Julian day of a calendar date, and of a Unix time.
//!
//! Row: seed. Spec: `spec/time.yaml`. Fixture rows: `tests/fixtures/values.tsv`, functions
//! `julian_day` and `unix_to_julian_day` (`f64` only: design point C2 of `PLAN.md`).
//!
//! The Julian day (JD) counts days from noon of 4713 BC January 1 (Julian calendar). The
//! functions give JD in the time scale of their input (UT for the solar position algorithm).
//! The Julian ephemeris day is `JD + delta_t / 86400`, with `delta_t = TT - UT` in seconds from
//! the caller: this crate holds no table or model of `delta_t`.

use crate::error::{Error, check_finite, check_half_open, value};

/// Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position
/// calculation.
///
/// The Julian day of a calendar date.
///
/// `year` in `[-2000, 6000]` (astronomical numbering: the year 0 is 1 BC), `month` in
/// `[1, 12]`, `day` the day of the month with its fraction (for example `17.5` is noon of the
/// 17th), in `[1, 32)`. A day past the end of its month counts into the next month. Dates
/// before 1582-10-15 are in the Julian calendar, other dates in the Gregorian calendar.
///
/// Method (keep the operation order: the fixture tolerances were measured for it):
///
/// ```text
/// (y, m) = (year - 1, month + 12) if month < 3, else (year, month)
/// n0 = (36525 (y + 4716)) / 100 + (306001 (m + 1)) / 10000 - 1524      (exact i32 division)
/// Gregorian date: a = y / 100, n0 = n0 + 2 - a + a / 4
/// JD = (n0 + day) - 0.5                                                 (f64)
/// ```
///
/// # Usage
///
/// Use it for a calendar date; for a Unix time use [`unix_to_julian_day`].
/// `year` is in `[-2000, 6000]`, `month` in `[1, 12]`, `day` in `[1, 32)` days. `f64` only.
/// Give the date in UT when the result goes to the solar position algorithm.
/// Common mistakes: hours are a fraction of `day` (18 h on the 17th is `17.75`), and a day
/// past the end of its month is not an error: it counts into the next month.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"year"`, `"month"` or `"day"` for an input outside its domain
/// (also a `day` that is not finite).
///
/// # f32 rule
///
/// `f64` only: it takes and gives no `f32` (design point C2 and adjustment 4 of `PLAN.md`).
///
/// # Examples
///
/// ```
/// use ricemath_solar::julian_day;
/// # fn main() -> Result<(), ricemath_solar::Error> {
/// // J2000.0: 2000 January 1, 12 h.
/// assert_eq!(julian_day(2000, 1, 1.5)?, 2_451_545.0);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - [`unix_to_julian_day`]: the same quantity from seconds since 1970.
/// - [`spa_geocentric`](crate::spa_geocentric::spa_geocentric): takes the Julian day and `delta_t`.
/// - [`solar_position`](crate::solar_position): the Sun at a site for a Julian day.
///
/// Pass the result to [`crate::position::solar_position`] or
/// [`crate::spa_geocentric::spa_geocentric`]. Use [`crate::time::unix_to_julian_day`] instead when
/// your clock already supplies Unix seconds.
///
/// Optional reading: [Julian day](https://en.wikipedia.org/wiki/Julian_day). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn julian_day(year: i32, month: u32, day: f64) -> Result<f64, Error> {
    if !(-2000..=6000).contains(&year) {
        return Err(Error::InvalidInput {
            name: "year",
            reason: "must be in [-2000, 6000]",
        });
    }
    let mo = match i32::try_from(month) {
        Ok(m) if (1..=12).contains(&m) => m,
        _ => {
            return Err(Error::InvalidInput {
                name: "month",
                reason: "must be in [1, 12]",
            });
        }
    };
    check_half_open("day", day, 1.0, 32.0)?;
    let (y, m) = if mo < 3 {
        (year - 1, mo + 12)
    } else {
        (year, mo)
    };
    let mut n0 = (36525 * (y + 4716)) / 100 + (306_001 * (m + 1)) / 10000 - 1524;
    let gregorian = year > 1582 || (year == 1582 && (mo > 10 || (mo == 10 && day >= 15.0)));
    if gregorian {
        let a = y / 100;
        n0 += 2 - a + a / 4;
    }
    value((f64::from(n0) + day) - 0.5)
}

/// Turns a computer time stamp into a continuous day count. Use it when your time is in seconds
/// since 1970.
///
/// The Julian day of a Unix time: `seconds / 86400 + 2440587.5`.
///
/// `seconds` counts from 1970-01-01T00:00:00 UTC without leap seconds (finite). The result
/// is in the UTC time scale; the solar position algorithm takes it as UT (the difference is
/// below 0.9 s).
///
/// # Usage
///
/// Use it for a timestamp; for a calendar date use [`julian_day`].
/// `seconds` is any finite number of seconds since 1970-01-01T00:00:00 UTC. `f64` only.
/// Common mistakes: passing milliseconds instead of seconds, or a local time instead of UTC.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"seconds"` for a value that is not finite.
///
/// # f32 rule
///
/// `f64` only: it takes and gives no `f32` (design point C2 and adjustment 4 of `PLAN.md`).
///
/// # Examples
///
/// ```
/// use ricemath_solar::unix_to_julian_day;
/// # fn main() -> Result<(), ricemath_solar::Error> {
/// // 2000-01-01T12:00:00 UTC is J2000.0.
/// assert_eq!(unix_to_julian_day(946_728_000.0)?, 2_451_545.0);
/// # Ok(())
/// # }
/// ```
///
/// # References
///
/// Method: `docs/methods/time.md#unix_to_julian_day`.
///
/// # See also
///
/// - [`julian_day`]: the same quantity from a calendar date.
/// - [`solar_position`](crate::solar_position): takes the Julian day, `delta_t` and a site.
///
/// This is the timestamp alternative to [`crate::time::julian_day`]. Check the required UT time
/// reference before passing its result to [`crate::position::solar_position`].
///
/// Optional reading: [Unix time](https://en.wikipedia.org/wiki/Unix_time). These articles explain
/// the ideas; they are not scientific citations for this implementation.
pub fn unix_to_julian_day(seconds: f64) -> Result<f64, Error> {
    check_finite("seconds", seconds)?;
    value(seconds / 86400.0 + 2_440_587.5)
}

mod uncertain_forms;
pub use uncertain_forms::{unix_to_julian_day_propagate, unix_to_julian_day_u};

#[rustfmt::skip]
#[path = "generated/time.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{julian_day, unix_to_julian_day};
    use crate::error::Error;

    #[test]
    fn calendar_reform_and_errors() {
        // The day after 1582-10-04 (Julian) is 1582-10-15 (Gregorian).
        let a = julian_day(1582, 10, 4.0).unwrap();
        let b = julian_day(1582, 10, 15.0).unwrap();
        assert_eq!(b - a, 1.0);
        assert!(matches!(
            julian_day(6001, 1, 1.0),
            Err(Error::InvalidInput { name: "year", .. })
        ));
        assert!(matches!(
            julian_day(2000, 0, 1.0),
            Err(Error::InvalidInput { name: "month", .. })
        ));
        assert!(matches!(
            julian_day(2000, 1, 32.0),
            Err(Error::InvalidInput { name: "day", .. })
        ));
        assert!(unix_to_julian_day(f64::NAN).is_err());
        assert_eq!(unix_to_julian_day(946_728_000.0), Ok(2_451_545.0));
    }
}
