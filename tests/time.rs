//! Tests of the Julian day functions (seed): the replay of every fixture row with the routes O,
//! X and P, and properties of the calendar.

mod common;

use ricemath_solar::Error;
use ricemath_solar::time::{julian_day, unix_to_julian_day};

/// The year and the month of the column `variant` of a `julian_day` row (`year/month`).
fn year_month(variant: &str) -> (i32, u32) {
    let (y, m) = variant.split_once('/').expect("year/month");
    (y.parse().expect("year"), m.parse().expect("month"))
}

#[test]
fn replay_f64() {
    let (rows, errors, _) = common::replay::<f64, _>("julian_day", |v, a| {
        let (y, m) = year_month(v);
        julian_day(y, m, a[0])
    });
    assert_eq!((rows, errors), (36, 8));
    let (rows, errors, _) =
        common::replay::<f64, _>("unix_to_julian_day", |_, a| unix_to_julian_day(a[0]));
    assert_eq!((rows, errors), (10, 2));
}

/// Route P: consecutive days differ by 1, also over the end of February and the calendar
/// reform; the Julian calendar has February 29 in 1700 and 1500.
#[test]
fn consecutive_days() {
    let pairs = [
        ((2024, 2, 29.0), (2024, 3, 1.0)),
        ((2023, 2, 28.0), (2023, 3, 1.0)),
        ((1999, 12, 31.0), (2000, 1, 1.0)),
        ((1582, 10, 4.0), (1582, 10, 15.0)),
        ((1500, 2, 29.0), (1500, 3, 1.0)),
        ((-1, 12, 31.0), (0, 1, 1.0)),
    ];
    for ((y1, m1, d1), (y2, m2, d2)) in pairs {
        let a = julian_day(y1, m1, d1).unwrap();
        let b = julian_day(y2, m2, d2).unwrap();
        assert_eq!(b - a, 1.0, "{y1}-{m1}-{d1}");
    }
    // 1700 is not a leap year in the Gregorian calendar: February 29 is March 1.
    assert_eq!(julian_day(1700, 2, 29.0), julian_day(1700, 3, 1.0));
}

/// Route P: the Unix epoch and J2000.0 agree in both functions.
#[test]
fn unix_and_calendar_agree() {
    assert_eq!(unix_to_julian_day(0.0), julian_day(1970, 1, 1.0));
    assert_eq!(unix_to_julian_day(946_728_000.0), julian_day(2000, 1, 1.5));
    assert!(matches!(
        julian_day(-2001, 1, 1.0),
        Err(Error::InvalidInput { name: "year", .. })
    ));
}
