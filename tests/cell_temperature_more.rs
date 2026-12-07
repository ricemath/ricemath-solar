//! Independent reference replay and route P checks for added cell-temperature models.
#[path = "common/data.rs"]
mod data;
use ricemath_solar::cell_temperature::{
    generic_linear_temperature, noct_simple_temperature, ross_temperature,
};
use ricemath_solar::{Error, Float};

const DATA_F64: &str = include_str!("data/cell_temperature_more.tsv");
const DATA_F32: &str = include_str!("data/cell_temperature_more_f32.tsv");

fn arity(function: &str) -> usize {
    match function {
        "ross_temperature" => 3,
        "noct_simple_temperature" => 5,
        "generic_linear_temperature" => 7,
        other => panic!("unknown function {other}"),
    }
}

fn eval<T: Float>(function: &str, a: &[T]) -> Result<T, Error> {
    match function {
        "ross_temperature" => ross_temperature(a[0], a[1], a[2]),
        "noct_simple_temperature" => noct_simple_temperature(a[0], a[1], a[2], a[3], a[4]),
        _ => generic_linear_temperature(a[0], a[1], a[2], a[3], a[4], a[5], a[6]),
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
        if c[8] == "-" {
            let y = result.unwrap_or_else(|e| panic!("{line}: {e}")).to_f64();
            let o: f64 = c[9].parse().unwrap();
            let scale: f64 = c[10].parse().unwrap();
            let k: f64 = c[11].parse().unwrap();
            let x: f64 = c[12].parse().unwrap();
            assert!((y - o).abs() <= k * eps * scale, "{line}: y={y}, o={o}");
            assert!(
                (y - x).abs() <= k * eps * scale + (x - o).abs(),
                "{line}: route X y={y}"
            );
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if c[8] == format!("InvalidInput:{name}")),
                "{line}: {result:?}"
            );
        }
        rows += 1;
    }
    rows
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(DATA_F64, 2.0_f64.powi(-52)), 378);
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(DATA_F32, 2.0_f64.powi(-23)), 378);
}

fn check_properties<T: Float>() {
    let z = T::ZERO;
    for air in [-40.0, 0.0, 25.0, 50.0] {
        let t = T::from_f64(air);
        assert_eq!(ross_temperature(z, t, T::from_f64(45.0)).unwrap(), t);
        assert_eq!(
            noct_simple_temperature(z, t, T::from_f64(45.0), T::from_f64(0.1), T::from_f64(0.9))
                .unwrap(),
            t
        );
        assert_eq!(
            generic_linear_temperature(
                z,
                t,
                z,
                T::from_f64(20.0),
                z,
                T::from_f64(0.1),
                T::from_f64(0.6)
            )
            .unwrap(),
            t
        );
    }
    let n = T::from_f64(45.0);
    assert_eq!(
        ross_temperature(T::from_f64(800.0), T::from_f64(25.0), n).unwrap(),
        T::from_f64(50.0)
    );
    assert_eq!(
        noct_simple_temperature(T::from_f64(800.0), T::from_f64(25.0), n, z, T::ONE).unwrap(),
        T::from_f64(50.0)
    );
    for pair in [(0.0, 400.0), (400.0, 800.0), (800.0, 1400.0)] {
        let a = T::from_f64(pair.0);
        let b = T::from_f64(pair.1);
        assert!(
            ross_temperature(a, T::from_f64(25.0), n).unwrap()
                < ross_temperature(b, T::from_f64(25.0), n).unwrap()
        );
    }
    let cold = generic_linear_temperature(
        T::from_f64(800.0),
        T::from_f64(25.0),
        z,
        T::from_f64(20.0),
        T::from_f64(5.0),
        T::from_f64(0.1),
        T::from_f64(0.6),
    )
    .unwrap();
    let windy = generic_linear_temperature(
        T::from_f64(800.0),
        T::from_f64(25.0),
        T::from_f64(10.0),
        T::from_f64(20.0),
        T::from_f64(5.0),
        T::from_f64(0.1),
        T::from_f64(0.6),
    )
    .unwrap();
    assert!(windy < cold);
}

#[test]
fn route_p_both_types() {
    check_properties::<f64>();
    check_properties::<f32>();
}

#[test]
fn input_checks() {
    assert!(matches!(
        ross_temperature(-1.0_f64, 25.0, 45.0),
        Err(Error::InvalidInput {
            name: "poa_global",
            ..
        })
    ));
    assert!(matches!(
        ross_temperature(1.0_f64, 25.0, 20.0),
        Err(Error::InvalidInput { name: "noct", .. })
    ));
    assert!(matches!(
        noct_simple_temperature(1.0_f64, 25.0, 45.0, 0.1, 0.0),
        Err(Error::InvalidInput {
            name: "transmittance_absorptance",
            ..
        })
    ));
    assert!(matches!(
        generic_linear_temperature(1.0_f64, 25.0, 0.0, 0.0, 0.0, 0.1, 0.6),
        Err(Error::InvalidInput {
            name: "u_const",
            ..
        })
    ));
    assert!(matches!(
        generic_linear_temperature(1.0_f64, 25.0, 0.0, 1.0, -1.0, 0.1, 0.6),
        Err(Error::InvalidInput {
            name: "du_wind",
            ..
        })
    ));
}

/// Replays `tests/data/cell_temperature_more.tsv` (f64) or `cell_temperature_more_f32.tsv` (f32) through the shared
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
    let f64_seen = common_routes::<f64>("cell_temperature_more.tsv");
    let f32_seen = common_routes::<f32>("cell_temperature_more_f32.tsv");
    assert_eq!(
        f64_seen.keys().collect::<Vec<_>>(),
        f32_seen.keys().collect::<Vec<_>>()
    );
}
