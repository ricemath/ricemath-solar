//! Independent reference replay and route P checks for the Schlick, SAPM and table IAM models.
#[path = "common/data.rs"]
mod data;
use ricemath_solar::iam::{sapm_iam, schlick_iam, table_iam};
use ricemath_solar::{Error, Float};

const DATA_F64: &str = include_str!("data/iam_more.tsv");
const DATA_F32: &str = include_str!("data/iam_more_f32.tsv");

fn arity(function: &str) -> usize {
    match function {
        "schlick_iam" => 1,
        "sapm_iam" => 7,
        "table_iam" => 11,
        other => panic!("unknown function {other}"),
    }
}

fn eval<T: Float>(function: &str, a: &[T]) -> Result<T, Error> {
    match function {
        "schlick_iam" => schlick_iam(a[0]),
        "sapm_iam" => sapm_iam(a[0], &[a[1], a[2], a[3], a[4], a[5], a[6]]),
        _ => table_iam(a[0], &a[1..6], &a[6..11]),
    }
}

fn replay<T: Float>(data: &str, eps: f64) -> usize {
    let mut rows = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let n = arity(c[0]);
        let args: Vec<T> = c[1..=n]
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap_or(0.0)))
            .collect();
        let result = eval(c[0], &args);
        if c[12] == "-" {
            let y = result.unwrap_or_else(|e| panic!("{line}: {e}")).to_f64();
            let o: f64 = c[13].parse().unwrap();
            let scale: f64 = c[14].parse().unwrap();
            let k: f64 = c[15].parse().unwrap();
            let x: f64 = c[16].parse().unwrap();
            assert!((y - o).abs() <= k * eps * scale, "{line}: y {y}");
            assert!(
                (y - x).abs() <= k * eps * scale + (x - o).abs(),
                "{line}: route X y {y}"
            );
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if c[12] == format!("InvalidInput:{name}")),
                "{line}: {result:?}"
            );
        }
        rows += 1;
    }
    rows
}

#[test]
fn replay_f64() {
    assert!(replay::<f64>(DATA_F64, 2.0_f64.powi(-52)) > 50);
}

#[test]
fn replay_f32() {
    assert!(replay::<f32>(DATA_F32, 2.0_f64.powi(-23)) > 50);
}

fn route_p<T: Float>() {
    let one = T::ONE;
    assert_eq!(schlick_iam(T::ZERO).unwrap(), one);
    assert_eq!(schlick_iam(T::from_f64(90.0)).unwrap(), T::ZERO);
    assert_eq!(schlick_iam(T::from_f64(120.0)).unwrap(), T::ZERO);
    let b = [
        T::from_f64(0.9),
        T::from_f64(-0.001),
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ZERO,
    ];
    assert_eq!(sapm_iam(T::ZERO, &b).unwrap(), b[0]);
    assert_eq!(sapm_iam(T::from_f64(90.0), &b).unwrap(), T::ZERO);
    let angles = [
        T::ZERO,
        T::from_f64(30.0),
        T::from_f64(60.0),
        T::from_f64(90.0),
    ];
    let values = [one, T::from_f64(0.9), T::from_f64(0.6), T::ZERO];
    for (a, v) in angles.iter().zip(values.iter()) {
        assert_eq!(table_iam(*a, &angles, &values).unwrap(), *v);
    }
    assert_eq!(
        table_iam(T::from_f64(180.0), &angles, &values).unwrap(),
        T::ZERO
    );
    assert_eq!(table_iam(T::from_f64(-0.0), &angles, &values).unwrap(), one);
}

#[test]
fn route_p_both_types() {
    route_p::<f64>();
    route_p::<f32>();
}

fn invalid<T: Float>(result: Result<T, Error>, expected: &str) {
    match result {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, expected),
        other => panic!("expected InvalidInput {expected}, got {other:?}"),
    }
}

#[test]
fn input_checks() {
    let nan = f64::NAN;
    invalid(schlick_iam(nan), "aoi");
    invalid(schlick_iam(-1.0_f64), "aoi");
    invalid(schlick_iam(181.0_f64), "aoi");
    let b = [1.0_f64, 0.0, 0.0, 0.0, 0.0, nan];
    invalid(sapm_iam(10.0, &b), "b");
    let angles = [0.0_f64, 30.0, 60.0, 90.0];
    let values = [1.0_f64, 0.9, 0.6, 0.0];
    invalid(table_iam(10.0, &angles[..1], &values[..1]), "angles");
    invalid(table_iam(10.0, &angles, &values[..3]), "values");
    invalid(table_iam(10.0, &[0.0, 30.0, 30.0, 90.0], &values), "angles");
    invalid(table_iam(10.0, &[0.0, 30.0, 60.0, 95.0], &values), "angles");
    invalid(table_iam(10.0, &angles, &[1.0, 0.9, -0.1, 0.0]), "values");
    invalid(table_iam(nan, &angles, &values), "aoi");
}

/// Replays `tests/data/iam_more.tsv` (f64) or `iam_more_f32.tsv` (f32) through the shared
/// helper `tests/common/data.rs` (routes O and X, and the input error rows).
fn common_routes<T: Float>(file: &str) -> std::collections::BTreeMap<String, data::Seen> {
    let seen = data::replay::<T, _>(file, |f, _, a| eval(f, a));
    for (function, s) in &seen {
        assert!(
            s.value_rows > 0 && s.x_rows > 0,
            "{file}: {function} has no route O/X rows"
        );
        println!(
            "{file} {function}: arity {}, invalid {:?}",
            s.arity, s.invalid
        );
    }
    seen
}

#[test]
fn common_data_routes_both_types() {
    let f64_seen = common_routes::<f64>("iam_more.tsv");
    let f32_seen = common_routes::<f32>("iam_more_f32.tsv");
    assert_eq!(
        f64_seen.keys().collect::<Vec<_>>(),
        f32_seen.keys().collect::<Vec<_>>()
    );
}
