//! Batch functions: each lane has the bits or the error of the scalar function.

use ricemath_solar::Error;
use ricemath_solar::batch::{
    BatchError, faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch,
};
use ricemath_solar::cell_temperature::{faiman_temperature, pvsyst_temperature, ross_temperature};

const COUNTS: [usize; 6] = [0, 1, 63, 64, 65, 200];

fn same<T: PartialEq + Copy + core::fmt::Debug>(
    a: &Result<T, Error>,
    b: &Result<T, Error>,
    bits: impl Fn(T) -> u64,
) {
    match (a, b) {
        (Ok(x), Ok(y)) => assert_eq!(bits(*x), bits(*y)),
        _ => assert_eq!(a, b),
    }
}

fn inputs(n: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = u16::try_from(n).unwrap();
    let poa: Vec<f64> = (0..n).map(|i| f64::from(i) * 7.3).collect();
    let mut air: Vec<f64> = (0..n).map(|i| 10.0 + f64::from(i) * 0.11).collect();
    let wind: Vec<f64> = (0..n).map(|i| f64::from(i % 17) * 0.5).collect();
    if n > 2 {
        air[1] = f64::NAN;
        air[2] = f64::INFINITY;
    }
    (poa, air, wind)
}

fn to_f32(v: &[f64]) -> Vec<f32> {
    v.iter()
        .map(|x| <f32 as ricemath_solar::Float>::from_f64(*x))
        .collect()
}

#[test]
fn faiman_lanes_match_scalar_f64() {
    for n in COUNTS {
        let (p, a, w) = inputs(n);
        let mut out = vec![Ok(0.0); n];
        faiman_temperature_batch(&p, &a, &w, (25.0, 6.84), &mut out).unwrap();
        for i in 0..n {
            same(
                &out[i],
                &faiman_temperature(p[i], a[i], w[i], 25.0, 6.84),
                f64::to_bits,
            );
        }
    }
}

#[test]
fn pvsyst_and_ross_lanes_match_scalar_f32() {
    for n in COUNTS {
        let (p, a, w) = inputs(n);
        let p = to_f32(&p);
        let a = to_f32(&a);
        let w = to_f32(&w);
        let mut out = vec![Ok(0.0_f32); n];
        pvsyst_temperature_batch(&p, &a, &w, [29.0, 0.0, 0.1, 0.9], &mut out).unwrap();
        for i in 0..n {
            let s = pvsyst_temperature(p[i], a[i], w[i], 29.0, 0.0, 0.1, 0.9);
            same(&out[i], &s, |v| u64::from(v.to_bits()));
        }
        ross_temperature_batch(&p, &a, 45.0, &mut out).unwrap();
        for i in 0..n {
            let s = ross_temperature(p[i], a[i], 45.0);
            same(&out[i], &s, |v| u64::from(v.to_bits()));
        }
    }
}

#[test]
fn invalid_lane_is_the_scalar_error() {
    let mut out = [Ok(0.0_f64); 3];
    ross_temperature_batch(&[1.0, -1.0, 2.0], &[0.0; 3], 45.0, &mut out).unwrap();
    assert!(out[0].is_ok() && out[2].is_ok());
    assert_eq!(out[1], ross_temperature(-1.0, 0.0, 45.0));
}

#[test]
fn wrong_lengths_error_and_write_nothing() {
    let mark = Ok(-1.0_f64);
    let mut out = [mark; 2];
    let (a, b, c, k) = (&[1.0, 2.0], &[1.0], &[1.0; 3], (25.0, 6.0));
    assert_eq!(
        bad(faiman_temperature_batch(a, b, a, k, &mut out)),
        "temp_air"
    );
    assert_eq!(
        bad(faiman_temperature_batch(a, a, b, k, &mut out)),
        "wind_speed"
    );
    let q = [29.0, 0.0, 0.1, 0.9];
    assert_eq!(bad(pvsyst_temperature_batch(c, c, c, q, &mut out)), "out");
    assert_eq!(bad(ross_temperature_batch(c, c, 45.0, &mut out)), "out");
    assert_eq!(out, [mark; 2]);
}

fn bad(e: Result<(), BatchError>) -> &'static str {
    let Err(BatchError::LengthMismatch { name, .. }) = e else {
        panic!("no length error")
    };
    name
}

/// Given SIMD, dispatch selects AVX2 only when the processor supports it.
#[test]
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
fn runtime_dispatch_and_forced_scalar() {
    use ricemath_solar::batch::{batch_kernel, force_scalar_kernel};
    assert_eq!(
        batch_kernel(),
        if std::is_x86_feature_detected!("avx2") {
            "avx2"
        } else {
            "scalar"
        }
    );
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    faiman_lanes_match_scalar_f64();
    pvsyst_and_ross_lanes_match_scalar_f32();
    all_models_both_precisions_and_tails();
    force_scalar_kernel(false);
}

fn thermal_edges<T: ricemath_solar::Float>() {
    let values = [
        T::ZERO,
        -T::ZERO,
        T::MIN_POSITIVE,
        T::MIN_POSITIVE * T::HALF,
        T::ONE + T::EPSILON,
        T::MAX,
        T::NAN,
        -T::ONE,
        T::from_f64(f64::INFINITY),
        T::from_f64(73.125),
    ];
    for n in 0..18 {
        let p: Vec<T> = (0..n)
            .map(|i| {
                if n % 2 == 0 {
                    values[i % values.len()]
                } else {
                    T::from_f64(f64::from(u16::try_from(i).unwrap()) * 71.31)
                }
            })
            .collect();
        let a: Vec<T> = (0..n)
            .map(|i| {
                if n % 2 == 0 {
                    values[(i + 3) % values.len()]
                } else {
                    T::from_f64(f64::from(u16::try_from(i).unwrap()) - 12.34)
                }
            })
            .collect();
        let w: Vec<T> = (0..n)
            .map(|i| {
                if n % 2 == 0 {
                    values[(i + 6) % values.len()]
                } else {
                    T::from_f64(f64::from(u16::try_from(i).unwrap()) * 0.17)
                }
            })
            .collect();
        let mut out = vec![Ok(T::ZERO); n];
        let bits = |v: T| v.to_f64().to_bits();
        for k in [
            [25.0, 6.84, 0.1, 0.9],
            [1.0, 0.0, 0.0, 1.0],
            [f64::MAX, f64::MAX, 0.5, 0.5],
            [0.0, -1.0, 1.0, f64::NAN],
        ] {
            let [uc, uv, efficiency, alpha] = k.map(T::from_f64);
            faiman_temperature_batch(&p, &a, &w, (uc, uv), &mut out).unwrap();
            for i in 0..n {
                same(&out[i], &faiman_temperature(p[i], a[i], w[i], uc, uv), bits);
            }
            pvsyst_temperature_batch(&p, &a, &w, [uc, uv, efficiency, alpha], &mut out).unwrap();
            for i in 0..n {
                same(
                    &out[i],
                    &pvsyst_temperature(p[i], a[i], w[i], uc, uv, efficiency, alpha),
                    bits,
                );
            }
            ross_temperature_batch(&p, &a, uc, &mut out).unwrap();
            for i in 0..n {
                same(&out[i], &ross_temperature(p[i], a[i], uc), bits);
            }
        }
    }
}

/// Given full vectors and tails, both caller types preserve scalar bits and errors.
#[test]
fn all_models_both_precisions_and_tails() {
    thermal_edges::<f32>();
    thermal_edges::<f64>();
}

/// Given ARM64 SIMD, when dispatch runs, then NEON preserves scalar bits and errors.
#[test]
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
fn neon_dispatch_and_scalar_parity() {
    use ricemath_solar::batch::batch_kernel;
    assert_eq!(batch_kernel(), "neon");
    all_models_both_precisions_and_tails();
    faiman_lanes_match_scalar_f64();
    pvsyst_and_ross_lanes_match_scalar_f32();
    #[cfg(feature = "std")]
    {
        use ricemath_solar::batch::force_scalar_kernel;
        force_scalar_kernel(true);
        assert_eq!(batch_kernel(), "scalar");
        all_models_both_precisions_and_tails();
        force_scalar_kernel(false);
        assert_eq!(batch_kernel(), "neon");
    }
}
