//! Batch functions: each lane has the bits or the error of the scalar function.

use ricemath_solar::Error;
use ricemath_solar::batch::{
    BatchError, batch_kernel, faiman_temperature_batch, pvsyst_temperature_batch,
    ross_temperature_batch,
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
    let poa: Vec<f64> = (0..n).map(|i| i as f64 * 7.3).collect();
    let mut air: Vec<f64> = (0..n).map(|i| 10.0 + i as f64 * 0.11).collect();
    let wind: Vec<f64> = (0..n).map(|i| (i % 17) as f64 * 0.5).collect();
    if n > 2 {
        air[1] = f64::NAN;
        air[2] = f64::INFINITY;
    }
    (poa, air, wind)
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
        let p: Vec<f32> = p.iter().map(|v| *v as f32).collect();
        let a: Vec<f32> = a.iter().map(|v| *v as f32).collect();
        let w: Vec<f32> = w.iter().map(|v| *v as f32).collect();
        let mut out = vec![Ok(0.0_f32); n];
        pvsyst_temperature_batch(&p, &a, &w, [29.0, 0.0, 0.1, 0.9], &mut out).unwrap();
        for i in 0..n {
            let s = pvsyst_temperature(p[i], a[i], w[i], 29.0, 0.0, 0.1, 0.9);
            same(&out[i], &s, |v| u64::from(v.to_bits()));
        }
        ross_temperature_batch(&p, &a, 45.0, &mut out).unwrap();
        for i in 0..n {
            same(&out[i], &ross_temperature(p[i], a[i], 45.0), |v| {
                u64::from(v.to_bits())
            });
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
    let e = faiman_temperature_batch(&[1.0, 2.0], &[1.0], &[1.0, 2.0], (25.0, 6.0), &mut out);
    assert_eq!(
        e,
        Err(BatchError::LengthMismatch {
            name: "temp_air",
            expected: 2,
            found: 1
        })
    );
    let e = faiman_temperature_batch(&[1.0, 2.0], &[1.0; 2], &[1.0], (25.0, 6.0), &mut out);
    assert_eq!(
        e,
        Err(BatchError::LengthMismatch {
            name: "wind_speed",
            expected: 2,
            found: 1
        })
    );
    let e = pvsyst_temperature_batch(
        &[1.0; 3],
        &[1.0; 3],
        &[1.0; 3],
        [29.0, 0.0, 0.1, 0.9],
        &mut out,
    );
    assert_eq!(
        e,
        Err(BatchError::LengthMismatch {
            name: "out",
            expected: 3,
            found: 2
        })
    );
    let e = ross_temperature_batch(&[1.0; 3], &[1.0; 3], 45.0, &mut out);
    assert!(e.is_err());
    assert_eq!(out, [mark; 2]);
}

#[test]
fn kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}
