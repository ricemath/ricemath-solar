//! Independent reference replay and route P checks for the Reindl, Klucher and King transposition models.
use ricemath_solar::transposition::{
    isotropic_sky_diffuse, king_sky_diffuse, klucher_sky_diffuse, reindl_sky_diffuse,
};
use ricemath_solar::{Error, Float};

const DATA_F64: &str = include_str!("data/transposition_more.tsv");
const DATA_F32: &str = include_str!("data/transposition_more_f32.tsv");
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
        let a = &args;
        let result = match c[0] {
            "reindl_sky_diffuse" => {
                reindl_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
            }
            "klucher_sky_diffuse" => klucher_sky_diffuse(a[0], a[1], a[2], a[3], a[4], a[5]),
            "king_sky_diffuse" => king_sky_diffuse(a[0], a[1], a[2], a[3]),
            other => panic!("unknown function {other}"),
        };
        if c[12] == "-" {
            let y = result.unwrap_or_else(|e| panic!("{line}: {e}")).to_f64();
            let [o, scale, k, x]: [f64; 4] = core::array::from_fn(|i| c[13 + i].parse().unwrap());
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
    for tilt in [0.0, 30.0, 90.0, 180.0] {
        let b = T::from_f64(tilt);
        let south = T::from_f64(180.0);
        let z = T::from_f64(40.0);
        let dhi = T::from_f64(120.0);
        let extra = T::from_f64(1361.0);
        let iso = isotropic_sky_diffuse(b, dhi).unwrap();
        for sky in [
            reindl_sky_diffuse(b, south, z, south, T::ZERO, dhi, dhi, extra),
            klucher_sky_diffuse(b, south, z, south, dhi, dhi),
        ] {
            assert!((sky.unwrap() - iso).abs() <= T::from_f64(1920.0) * T::EPSILON);
        }
        // Horizontal Reindl is away from the horizon floor; Klucher has F=0.
        for sky in [
            reindl_sky_diffuse(
                T::ZERO,
                south,
                z,
                south,
                T::from_f64(800.0),
                dhi,
                dhi,
                extra,
            ),
            klucher_sky_diffuse(T::ZERO, south, z, south, dhi, dhi),
            king_sky_diffuse(T::ZERO, z, dhi, dhi),
        ] {
            assert!((sky.unwrap() - dhi).abs() <= T::from_f64(1920.0) * T::EPSILON);
        }
    }
    rows
}

#[test]
fn replay_both_types() {
    assert!(replay::<f64>(DATA_F64, 2.0_f64.powi(-52)) >= 120);
    assert!(replay::<f32>(DATA_F32, 2.0_f64.powi(-23)) >= 120);
}
