//! Batch lanes preserve scalar bits and errors, with atomic length validation.
mod common;

use ricemath_solar::{
    BatchError, Error, Float, absolute_air_mass, absolute_air_mass_batch, batch_kernel,
    erbs_diffuse_fraction, erbs_diffuse_fraction_batch, faiman_temperature,
    faiman_temperature_batch,
};

// Widening f32 to f64 is exact and preserves signed zero, so these bits also prove f32 equality.
fn same<T: Float>(got: Result<T, Error>, want: Result<T, Error>) {
    match (got, want) {
        (Ok(got), Ok(want)) => assert_eq!(got.to_f64().to_bits(), want.to_f64().to_bits()),
        (got, want) => assert_eq!(got, want),
    }
}

fn fixtures<T: Float>() {
    macro_rules! replay {
        ($scalar:ident, $batch:ident, $($i:literal),+) => {
            let (rows, _, _) = common::replay::<T, _>(stringify!($scalar), |_, a| {
                let mut out = [Ok(T::ZERO)];
                $batch($(&[a[$i]],)+ &mut out).unwrap();
                same(out[0], $scalar($(a[$i]),+));
                out[0]
            });
            assert!(rows > 0);
        };
    }
    replay!(absolute_air_mass, absolute_air_mass_batch, 0, 1);
    replay!(erbs_diffuse_fraction, erbs_diffuse_fraction_batch, 0);
    replay!(faiman_temperature, faiman_temperature_batch, 0, 1, 2, 3, 4);
}

fn sizes<T: Float>() {
    for n in [0, 1, 63, 64, 65, 200] {
        let mut input = vec![T::from_f64(0.5); n];
        let pressure = vec![T::from_f64(101_325.0); n];
        let mut out = vec![Ok(T::ZERO); n];
        for bad in [
            T::MAX,
            T::NAN,
            T::from_f64(f64::INFINITY),
            -T::ONE,
            T::from_f64(0.5),
        ] {
            if let Some(lane) = input.get_mut(n / 2) {
                *lane = bad;
            }
            absolute_air_mass_batch(&input, &pressure, &mut out).unwrap();
            for ((&a, &p), &got) in input.iter().zip(&pressure).zip(&out) {
                same(got, absolute_air_mass(a, p));
            }
            erbs_diffuse_fraction_batch(&input, &mut out).unwrap();
            for (&a, &got) in input.iter().zip(&out) {
                same(got, erbs_diffuse_fraction(a));
            }
            faiman_temperature_batch(&input, &input, &input, &pressure, &input, &mut out).unwrap();
            for ((&a, &p), &got) in input.iter().zip(&pressure).zip(&out) {
                same(got, faiman_temperature(a, a, a, p, a));
            }
        }
    }
}

fn length_error(got: Result<(), BatchError>, name: &'static str, actual: usize) {
    assert_eq!(
        got.map_err(|e| (e.name, e.expected, e.actual)),
        Err((name, 2, actual))
    );
}

fn lengths<T: Float>() {
    let a = [T::ONE; 2];
    let sentinel = Err(Error::NoValue { reason: "sentinel" });
    for actual in [0, 1, 3] {
        let wrong = vec![T::ONE; actual];
        for field in ["pressure", "temp_air", "wind_speed", "u0", "u1"] {
            let mut out = [sentinel; 2];
            let got = if field == "pressure" {
                absolute_air_mass_batch(&a, &wrong, &mut out)
            } else {
                faiman_temperature_batch(
                    &a,
                    if field == "temp_air" { &wrong } else { &a },
                    if field == "wind_speed" { &wrong } else { &a },
                    if field == "u0" { &wrong } else { &a },
                    if field == "u1" { &wrong } else { &a },
                    &mut out,
                )
            };
            length_error(got, field, actual);
            assert_eq!(out, [sentinel; 2]);
        }
        for function in 0..3 {
            let mut out = vec![sentinel; actual];
            let got = match function {
                0 => absolute_air_mass_batch(&a, &a, &mut out),
                1 => erbs_diffuse_fraction_batch(&a, &mut out),
                _ => faiman_temperature_batch(&a, &a, &a, &a, &a, &mut out),
            };
            length_error(got, "out", actual);
            assert_eq!(out, vec![sentinel; actual]);
        }
    }
}

#[test]
fn fixture_bits_and_routes() {
    fixtures::<f64>();
    fixtures::<f32>();
}
#[test]
fn chunk_sizes_and_isolated_errors() {
    sizes::<f64>();
    sizes::<f32>();
}
#[test]
fn length_errors_write_nothing() {
    lengths::<f64>();
    lengths::<f32>();
}
#[test]
fn scalar_backend() {
    assert_eq!(batch_kernel(), "scalar");
}
