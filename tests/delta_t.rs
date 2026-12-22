//! Delta-T by year: independent reference replay (`tests/data/delta_t.tsv`), the steps at the
//! range borders, the limits of `year`, and the `f32` type.
#[path = "common/data.rs"]
mod data;
use ricemath_solar::Error;
use ricemath_solar::delta_t::delta_t;

const FILE: &str = "delta_t.tsv";

/// Given the generated rows, when each is replayed, then route O and route X agree and every
/// invalid row names `year`.
#[test]
fn replay_f64() {
    let seen = data::replay::<f64, _>(FILE, |_, _, a| delta_t(a[0]));
    let s = &seen["delta_t"];
    assert!(s.value_rows > 100 && s.x_rows == s.value_rows);
    assert_eq!(s.arity, 1);
    assert!(s.invalid.contains("year"));
}

/// Given each range border, when the value just below and at the border are compared, then
/// the step equals the step of the generator (mpmath) and is under 0.3 s.
#[test]
fn border_steps() {
    let text = include_str!("data/delta_t.tsv");
    let mut count = 0;
    for line in text
        .lines()
        .filter_map(|l| l.strip_prefix("# border step: "))
    {
        let Some((year, step)) = line.split_once(' ') else {
            continue;
        };
        let (Ok(year), Ok(step)) = (year.parse::<f64>(), step.parse::<f64>()) else {
            continue;
        };
        let below = year - year.abs() * f64::EPSILON;
        let got = delta_t(year).unwrap() - delta_t(below).unwrap();
        assert!((got - step).abs() < 1e-6, "{year}: {got} vs {step}");
        assert!(got.abs() < 0.3);
        count += 1;
    }
    assert_eq!(count, 14);
}

/// Given years at and beyond the limits, when called, then `year` is the named invalid input.
#[test]
fn year_limits() {
    assert!(delta_t(-2000.0_f64).is_ok() && delta_t(6000.0_f64).is_ok());
    for bad in [
        -2_000.000_001,
        6_000.000_001,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(matches!(
            delta_t(bad),
            Err(Error::InvalidInput { name: "year", .. })
        ));
    }
}

/// Given an `f32` year, when called, then it agrees with `f64` within the type rounding.
#[test]
fn f32_agrees() {
    for y in [
        -1000.0_f32,
        0.0,
        1700.0,
        1950.5,
        2000.0,
        2024.5,
        2100.0,
        3000.0,
    ] {
        let a = f64::from(delta_t(y).unwrap());
        let b = delta_t(f64::from(y)).unwrap();
        assert!((a - b).abs() <= 1e-4 * (1.0 + b.abs()), "{y}: {a} vs {b}");
    }
}
