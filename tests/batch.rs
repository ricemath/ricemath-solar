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
    for name in [
        "absolute_air_mass",
        "erbs_diffuse_fraction",
        "faiman_temperature",
    ] {
        let (rows, _, _) = common::replay::<T, _>(name, |_, a| {
            let mut out = [Ok(T::ZERO)];
            let want = match name {
                "absolute_air_mass" => {
                    absolute_air_mass_batch(&[a[0]], &[a[1]], &mut out).unwrap();
                    absolute_air_mass(a[0], a[1])
                }
                "erbs_diffuse_fraction" => {
                    erbs_diffuse_fraction_batch(&[a[0]], &mut out).unwrap();
                    erbs_diffuse_fraction(a[0])
                }
                _ => {
                    faiman_temperature_batch(&[a[0]], &[a[1]], &[a[2]], &[a[3]], &[a[4]], &mut out)
                        .unwrap();
                    faiman_temperature(a[0], a[1], a[2], a[3], a[4])
                }
            };
            same(out[0], want);
            out[0]
        });
        assert!(rows > 0);
    }
}

fn sizes<T: Float>() {
    let mut out = [Ok(T::ZERO); 2];
    absolute_air_mass_batch(&[T::MAX, T::ONE], &[T::MAX, T::ONE], &mut out).unwrap();
    same(out[0], absolute_air_mass(T::MAX, T::MAX));
    same(out[1], absolute_air_mass(T::ONE, T::ONE));
    assert!(matches!(out[0], Err(Error::NoValue { .. })));
    faiman_temperature_batch(
        &[T::MAX, T::ONE],
        &[T::MAX, T::ONE],
        &[T::ZERO; 2],
        &[T::ONE; 2],
        &[T::ZERO; 2],
        &mut out,
    )
    .unwrap();
    same(
        out[0],
        faiman_temperature(T::MAX, T::MAX, T::ZERO, T::ONE, T::ZERO),
    );
    same(
        out[1],
        faiman_temperature(T::ONE, T::ONE, T::ZERO, T::ONE, T::ZERO),
    );
    assert!(matches!(out[0], Err(Error::NoValue { .. })));
    for n in [0, 1, 63, 64, 65, 200] {
        let mut input = vec![T::from_f64(0.5); n];
        let pressure = vec![T::from_f64(101_325.0); n];
        let mut out = vec![Ok(T::ZERO); n];
        for bad in [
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

fn lengths<T: Float>() {
    let a = [T::ONE; 2];
    let short = [T::ONE];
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
            assert_eq!(
                got,
                Err(BatchError {
                    name: field,
                    expected: 2,
                    actual
                })
            );
            assert_eq!(out, [sentinel; 2]);
        }
        for function in 0..3 {
            let mut out = vec![sentinel; actual];
            let got = match function {
                0 => absolute_air_mass_batch(&a, &a, &mut out),
                1 => erbs_diffuse_fraction_batch(&a, &mut out),
                _ => faiman_temperature_batch(&a, &a, &a, &a, &a, &mut out),
            };
            assert_eq!(
                got,
                Err(BatchError {
                    name: "out",
                    expected: 2,
                    actual
                })
            );
            assert_eq!(out, vec![sentinel; actual]);
        }
    }
    let mut out = [sentinel; 2];
    assert!(absolute_air_mass_batch(&short, &a, &mut out).is_err());
    assert!(erbs_diffuse_fraction_batch(&short, &mut out).is_err());
    assert!(faiman_temperature_batch(&short, &a, &a, &a, &a, &mut out).is_err());
    assert_eq!(out, [sentinel; 2]);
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
