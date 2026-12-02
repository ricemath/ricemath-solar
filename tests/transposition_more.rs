//! Independent reference replay and route P checks for the Reindl, Klucher and King transposition models.
use ricemath_solar::transposition::{
    isotropic_sky_diffuse, king_sky_diffuse, klucher_sky_diffuse, reindl_sky_diffuse,
};
use ricemath_solar::{Error, Float};

const DATA_F64: &str = include_str!("data/transposition_more.tsv");
const DATA_F32: &str = include_str!("data/transposition_more_f32.tsv");

fn eval<T: Float>(function: &str, a: &[T]) -> Result<T, Error> {
    match function {
        "reindl_sky_diffuse" => reindl_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]),
        "klucher_sky_diffuse" => klucher_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5]),
        "king_sky_diffuse" => king_sky_diffuse(a[0], a[1], a[2], a[3]),
        other => panic!("unknown function {other}"),
    }
}

fn replay<T: Float>(data: &str, eps: f64) -> usize {
    let mut rows = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let n = c[1..12].iter().take_while(|v| **v != "-").count();
        let args: Vec<T> = c[1..=n]
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap()))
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
                matches!(result, Err(Error::InvalidInput { name, .. }) if c[12] == format!("InvalidInput:{name}"))
                    || matches!(result, Err(Error::NoValue { .. }) if c[12] == "NoValue"),
                "{line}: {result:?}"
            );
        }
        rows += 1;
    }
    rows
}

#[test]
fn replay_f64() {
    assert!(replay::<f64>(DATA_F64, 2.0_f64.powi(-52)) >= 120);
}

#[test]
fn replay_f32() {
    assert!(replay::<f32>(DATA_F32, 2.0_f64.powi(-23)) >= 120);
}

fn route_p<T: Float>() {
    for tilt in [0.0, 30.0, 90.0, 180.0] {
        for name in ["reindl_sky_diffuse", "klucher_sky_diffuse"] {
            let mut a = vec![tilt, 180.0, 40.0, 180.0];
            a.extend(if name == "reindl_sky_diffuse" {
                vec![0.0, 120.0, 120.0, 1361.0]
            } else {
                vec![120.0, 120.0]
            });
            let args: Vec<T> = a.into_iter().map(T::from_f64).collect();
            let iso = isotropic_sky_diffuse(args[0], T::from_f64(120.0)).unwrap();
            let sky = eval(name, &args).unwrap();
            assert!((sky - iso).abs() <= T::from_f64(1920.0) * T::EPSILON);
        }
    }
    // Horizontal rows in the generated replay cover King and Reindl with nonzero DNI.
    // Klucher retains its final angular factor on a horizontal plane unless F is zero.
}

#[test]
fn route_p_both_types() {
    route_p::<f64>();
    route_p::<f32>();
}
