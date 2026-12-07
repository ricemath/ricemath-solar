//! Independent closure replay (routes O/X) and round trips (route P).
#[path = "common/data.rs"]
mod data;
use ricemath_solar::decomposition::{clearsky_index, closure_dhi, closure_dni, closure_ghi, erbs};
use ricemath_solar::{Error, Float};

fn validate<T: Float>(data: &str) {
    let mut count = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        let n = |i: usize| c[i].parse::<f64>().unwrap();
        let (a, b, z) = (T::from_f64(n(1)), T::from_f64(n(2)), T::from_f64(n(3)));
        let result = match c[0] {
            "closure_dni" => closure_dni(a, b, z),
            "closure_ghi" => closure_ghi(a, b, z),
            "closure_dhi" => closure_dhi(a, b, z),
            "clearsky_index" => clearsky_index(a, b, z),
            f => panic!("unknown function {f}"),
        };
        match c[4] {
            "-" => {
                let y = result.unwrap().to_f64();
                let (o, scale, k, x) = (n(5), n(6), n(7), n(8));
                let bound = k * T::EPSILON.to_f64() * scale;
                assert!((y - o).abs() <= bound, "O: {line}; y={y}, bound={bound}");
                assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}");
            }
            "NoValue" => assert!(matches!(result, Err(Error::NoValue { .. })), "{line}"),
            error => assert!(
                matches!(result, Err(Error::InvalidInput { name, .. })
                if error == format!("InvalidInput:{name}")),
                "{line}: {result:?}"
            ),
        }
        count += 1;
    }
    assert!(count >= 25);
}

fn call<T: Float>(f: &str, a: T, b: T, c: T) -> Result<T, Error> {
    match f {
        "closure_dni" => closure_dni(a, b, c),
        "closure_ghi" => closure_ghi(a, b, c),
        "closure_dhi" => closure_dhi(a, b, c),
        "clearsky_index" => clearsky_index(a, b, c),
        _ => panic!("unknown function {f}"),
    }
}

fn round_trips<T: Float>() {
    let t = T::from_f64;
    let close = |a: T, b: T| assert!((a - b).abs() <= t(8.0) * T::EPSILON * b.abs().max(T::ONE));
    for z in [0.0, 30.0, 60.0, 85.0, 87.0, 89.9, 90.0, 120.0, 180.0] {
        for g in [0.0, 1.0, 500.0, 1200.0] {
            let (g, d, z) = (t(g), t(g / 2.0), t(z));
            if z < t(90.0) {
                close(closure_ghi(closure_dni(g, d, z).unwrap(), d, z).unwrap(), g);
            }
            close(closure_dhi(closure_ghi(g, d, z).unwrap(), g, z).unwrap(), d);
            if z >= t(87.0) {
                let e = erbs(g, z, t(1361.0)).unwrap();
                close(closure_ghi(e.dni, e.dhi, z).unwrap(), e.ghi);
            }
            for clear in [0.0, 0.01, 500.0] {
                let index = clearsky_index(g, t(clear), t(1.5)).unwrap();
                assert!(index >= T::ZERO && index <= t(1.5));
            }
        }
    }
}

fn bad_inputs<T: Float>() {
    for (f, names) in [
        ("closure_dni", ["ghi", "dhi", "zenith"]),
        ("closure_ghi", ["dni", "dhi", "zenith"]),
        ("closure_dhi", ["ghi", "dni", "zenith"]),
        ("clearsky_index", ["ghi", "clearsky_ghi", "max_index"]),
    ] {
        for (i, name) in names.into_iter().enumerate() {
            for bad in [T::NAN, T::MAX + T::MAX, -T::ONE] {
                let mut args = [T::ONE; 3];
                args[i..].fill(bad);
                assert!(matches!(call(f, args[0], args[1], args[2]),
                    Err(Error::InvalidInput { name: actual, .. }) if actual == name));
            }
        }
    }
    edge_cases::<T>();
}

fn edge_cases<T: Float>() {
    let t = T::from_f64;
    assert!(matches!(
        closure_dni(T::MAX, T::ZERO, t(89.9)),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        closure_ghi(T::MAX, T::MAX, T::ZERO),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(clearsky_index(T::MAX, T::MIN_POSITIVE, T::ONE), Ok(T::ONE));
    assert_eq!(closure_dni(T::ONE, T::ONE, t(89.9)), Ok(T::ZERO));
    assert!(matches!(
        closure_dni(T::ZERO, T::ONE, T::NAN),
        Err(Error::InvalidInput { name: "dhi", .. })
    ));
    assert!(matches!(
        clearsky_index(T::ONE, T::ZERO, T::ZERO),
        Err(Error::InvalidInput {
            name: "max_index",
            ..
        })
    ));
}
#[test]
fn closure_both_types() {
    validate::<f64>(include_str!("data/closure.tsv"));
    validate::<f32>(include_str!("data/closure_f32.tsv"));
    round_trips::<f64>();
    round_trips::<f32>();
    bad_inputs::<f64>();
    bad_inputs::<f32>();
}

/// Replays `tests/data/closure.tsv` (f64) or `closure_f32.tsv` (f32) through the shared
/// helper `tests/common/data.rs` (routes O and X, and the input error rows).
fn common_routes<T: Float>(file: &str) -> std::collections::BTreeMap<String, data::Seen> {
    let seen = data::replay::<T, _>(file, |f, _, a| call(f, a[0], a[1], a[2]));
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
    let f64_seen = common_routes::<f64>("closure.tsv");
    let f32_seen = common_routes::<f32>("closure_f32.tsv");
    assert_eq!(
        f64_seen.keys().collect::<Vec<_>>(),
        f32_seen.keys().collect::<Vec<_>>()
    );
}
