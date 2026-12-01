//! Independent reference replay and route P checks for additional decomposition models.
use ricemath_solar::decomposition::{
    boland, boland_diffuse_fraction, orgill_hollands, orgill_hollands_diffuse_fraction,
};
use ricemath_solar::{Error, Float};

fn replay<T: Float>(data: &str) {
    let mut count = [0; 4];
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let c: Vec<_> = line.split('\t').collect();
        let mut a = c
            .iter()
            .skip(2)
            .take(10)
            .map(|s| T::from_f64(s.parse().unwrap_or(0.0)));
        let (g, z, e, p, q) = (
            a.next().unwrap(),
            a.next().unwrap(),
            a.next().unwrap(),
            a.next().unwrap(),
            a.next().unwrap(),
        );
        let (index, result) = match c[0] {
            "boland_diffuse_fraction" => (0, boland_diffuse_fraction(g, z, e)),
            "orgill_hollands_diffuse_fraction" => (1, orgill_hollands_diffuse_fraction(g)),
            function => {
                let (i, r) = if function == "boland" {
                    (2, boland(g, z, e, p, q))
                } else {
                    assert_eq!(function, "orgill_hollands");
                    (3, orgill_hollands(g, z, e))
                };
                (
                    i,
                    r.map(|v| match c[1] {
                        "ghi" => v.ghi,
                        "dni" => v.dni,
                        "dhi" => v.dhi,
                        _ => T::NAN,
                    }),
                )
            }
        };
        count[index] += 1;
        if c[12] == "-" {
            let y = result.unwrap().to_f64();
            let n = |i: usize| c[i].parse::<f64>().unwrap();
            let (o, scale, k, x) = (n(13), n(15), n(16), n(17));
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!((y - o).abs() <= bound, "O: {line}; y={y} bound={bound}");
            assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}");
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if c[12] == format!("InvalidInput:{name}")),
                "{line}: {result:?}"
            );
        }
    }
    assert!(count.iter().all(|n| *n > 100));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/decomposition_more.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/decomposition_more_f32.tsv"));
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
