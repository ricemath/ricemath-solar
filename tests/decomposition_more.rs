//! Independent reference replay and route P checks for additional decomposition models.
#[path = "common/data.rs"]
mod data;
use std::collections::{BTreeMap, BTreeSet};

use ricemath_solar::decomposition::{
    boland, boland_diffuse_fraction, orgill_hollands, orgill_hollands_diffuse_fraction,
};
use ricemath_solar::{Error, Float};

fn eval<T: Float>(function: &str, variant: &str, a: &[T]) -> Result<T, Error> {
    let parts = match function {
        "boland_diffuse_fraction" => return boland_diffuse_fraction(a[0], a[1], a[2]),
        "orgill_hollands_diffuse_fraction" => return orgill_hollands_diffuse_fraction(a[0]),
        "boland" => boland(a[0], a[1], a[2], a[3], a[4])?,
        "orgill_hollands" => orgill_hollands(a[0], a[1], a[2])?,
        other => panic!("unknown function {other}"),
    };
    Ok(match variant {
        "ghi" => parts.ghi,
        "dni" => parts.dni,
        "dhi" => parts.dhi,
        other => panic!("unknown variant {other}"),
    })
}

/// Asserts that every function of `expected` has route O and route X rows and an
/// `InvalidInput` row for each of its arguments, and that the file has no other function.
fn check(file: &str, seen: &BTreeMap<String, data::Seen>, expected: &[(&str, &[&str])]) {
    let names: Vec<&str> = expected.iter().map(|e| e.0).collect();
    assert_eq!(seen.keys().map(String::as_str).collect::<Vec<_>>(), {
        let mut n = names.clone();
        n.sort_unstable();
        n
    });
    for (function, arguments) in expected {
        let s = &seen[*function];
        assert!(
            s.value_rows > 0 && s.x_rows > 0,
            "{file}: {function} has no route O/X rows"
        );
        let want: BTreeSet<String> = arguments.iter().map(|a| (*a).to_string()).collect();
        assert_eq!(s.invalid, want, "{file}: {function}: input error rows");
    }
}

const EXPECTED: [(&str, &[&str]); 4] = [
    ("boland", &["a", "b", "dni_extra", "ghi", "zenith"]),
    ("boland_diffuse_fraction", &["a", "b", "clearness_index"]),
    ("orgill_hollands", &["dni_extra", "ghi", "zenith"]),
    ("orgill_hollands_diffuse_fraction", &["clearness_index"]),
];

/// Replays `tests/data/decomposition_more*.tsv` through `tests/common/data.rs`.
fn routes<T: Float>(file: &str) {
    let seen = data::replay::<T, _>(file, eval);
    check(file, &seen, &EXPECTED);
    assert!(seen.values().all(|s| s.value_rows > 100), "{file}");
}

#[test]
fn replay_f64() {
    routes::<f64>("decomposition_more.tsv");
}
#[test]
fn replay_f32() {
    routes::<f32>("decomposition_more_f32.tsv");
}

fn properties<T: Float>() {
    let t = T::from_f64;
    let mut previous = T::ONE;
    for i in 0..=100 {
        let kt = t(f64::from(i) / 100.0);
        let b = boland_diffuse_fraction(kt, t(6.63), t(5.38 / 6.63)).unwrap();
        let o = orgill_hollands_diffuse_fraction(kt).unwrap();
        assert!(b >= T::ZERO && b <= previous && o >= T::ZERO && o <= T::ONE);
        previous = b;
    }
    for point in [0.35, 0.75] {
        let at = orgill_hollands_diffuse_fraction(t(point)).unwrap();
        assert_eq!(at, t(1.557) - t(1.84) * t(point));
        let left = orgill_hollands_diffuse_fraction(t(point - 1e-5)).unwrap();
        let right = orgill_hollands_diffuse_fraction(t(point + 1e-5)).unwrap();
        assert!((left - right).abs() < t(0.01));
    }
    for z in [0.0, 45.0, 80.0, 86.999, 87.0, 89.9, 180.0] {
        for ghi in [0.0_f64, 1.0, 500.0, 1200.0] {
            for c in [
                boland(t(ghi), t(z), t(1361.0), t(6.63), t(5.38 / 6.63)).unwrap(),
                orgill_hollands(t(ghi), t(z), t(1361.0)).unwrap(),
            ] {
                assert_eq!(c.ghi, t(ghi));
                assert!(
                    (c.dhi + c.dni * t(z).radians().cos() - c.ghi).abs()
                        <= t(16.0 * ghi.max(1.0)) * T::EPSILON
                );
                if z >= 87.0 {
                    assert_eq!((c.dni, c.dhi), (T::ZERO, t(ghi)));
                }
            }
        }
    }
}
#[test]
fn route_p_both_types() {
    properties::<f64>();
    properties::<f32>();
}
