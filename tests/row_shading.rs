//! Generated route O/X replay and route P checks for fixed rows.
use ricemath_solar::geometry::{
    masked_sky_view_factor, masking_angle, profile_angle, row_shaded_fraction,
};
use ricemath_solar::{Error, Float, isotropic_sky_diffuse};

fn eval<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "profile_angle" => profile_angle(a[0], a[1], a[2]),
        "masking_angle" => masking_angle(a[0], a[1], a[2]),
        "row_shaded_fraction" => row_shaded_fraction(a[0], a[1], a[2]),
        "masked_sky_view_factor" => masked_sky_view_factor(a[0], a[1]),
        _ => panic!("unknown function {name}"),
    }
}

fn replay<T: Float>(data: &str) {
    let mut count = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        let args: Vec<_> = c[1..4]
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let result = eval(c[0], &args);
        match c[4] {
            "-" => {
                let y = result.unwrap().to_f64();
                let o: f64 = c[5].parse().unwrap();
                let scale: f64 = c[6].parse().unwrap();
                let k: f64 = c[7].parse().unwrap();
                let x: f64 = c[8].parse().unwrap();
                let bound = k * T::EPSILON.to_f64() * scale;
                assert!((y - o).abs() <= bound, "{line}: {y}");
                assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}");
            }
            "NoValue" => assert!(matches!(result, Err(Error::NoValue { .. })), "{line}"),
            name => assert!(
                matches!(result, Err(Error::InvalidInput { name: n, .. })
                if name == n),
                "{line}: {result:?}"
            ),
        }
        count += 1;
    }
    assert!(count >= 25);
}

#[test]
fn replay_both_types() {
    replay::<f64>(include_str!("data/row_shading.tsv"));
    replay::<f32>(include_str!("data/row_shading_f32.tsv"));
}

fn properties<T: Float>() {
    let f = T::from_f64;
    let tol = f(64.0) * T::EPSILON;
    for (name, fields) in [
        (
            "profile_angle",
            &["solar_zenith", "solar_azimuth", "surface_azimuth"][..],
        ),
        (
            "masking_angle",
            &["surface_tilt", "gcr", "slant_height"][..],
        ),
        (
            "row_shaded_fraction",
            &["profile_angle", "surface_tilt", "gcr"][..],
        ),
        (
            "masked_sky_view_factor",
            &["surface_tilt", "masking_angle"][..],
        ),
    ] {
        for (i, field) in fields.iter().enumerate() {
            for bad in [
                T::NAN,
                f(f64::INFINITY),
                f(f64::NEG_INFINITY),
                f(-361.0),
                f(361.0),
            ] {
                let mut a = [f(30.0), f(0.5), f(0.5)];
                a[i] = bad;
                assert!(
                    matches!(eval(name, &a), Err(Error::InvalidInput { name: n, .. }) if n == *field)
                );
            }
        }
    }
    assert!(matches!(
        row_shaded_fraction(T::ZERO, T::ZERO, T::ONE),
        Err(Error::NoValue { .. })
    ));
    for b in [0.0, 10.0, 45.0, 90.0] {
        for g in [0.3, 0.5, 1.0] {
            assert!(masking_angle(f(b), f(g), T::ONE).unwrap().abs() <= tol);
            let cutoff = masking_angle(f(b), f(g), T::ZERO).unwrap();
            if cutoff > tol {
                assert!(row_shaded_fraction(cutoff * T::HALF, f(b), f(g)).unwrap() > T::ZERO);
                assert!(row_shaded_fraction(cutoff, f(b), f(g)).unwrap() <= tol);
            }
            let mut previous = T::ONE;
            for a in 1..90 {
                let shade = row_shaded_fraction(f(f64::from(a)), f(b), f(g)).unwrap();
                assert!(shade <= previous + tol);
                if f(f64::from(a)) >= cutoff {
                    assert!(shade <= tol);
                }
                previous = shade;
            }
        }
        let sky = masked_sky_view_factor(f(b), T::ZERO).unwrap();
        assert!((sky - isotropic_sky_diffuse(f(b), T::ONE).unwrap()).abs() <= tol);
    }
}

#[test]
fn route_p_both_types() {
    properties::<f32>();
    properties::<f64>();
}
