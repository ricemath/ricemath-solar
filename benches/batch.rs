//! Benchmark of the batch functions. Run: `cargo bench --features simd --bench batch`.
//! It prints a Markdown table: nanoseconds for each element, best of seven runs.

use core::hint::black_box;
use std::io::Write;
use std::time::Instant;

use ricemath_solar::Error;
use ricemath_solar::batch::{
    faiman_temperature_batch, pvsyst_temperature_batch, ross_temperature_batch,
};
use ricemath_solar::cell_temperature::{faiman_temperature, pvsyst_temperature, ross_temperature};

const SIZES: [usize; 3] = [64, 1_000, 100_000];

type Out = Vec<Result<f64, Error>>;

/// Best time in nanoseconds for each element over seven runs.
fn best(n: usize, run: &mut dyn FnMut()) -> f64 {
    let reps = (2_000_000 / n).max(1);
    let mut least = f64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..reps {
            run();
        }
        let ns = start.elapsed().as_secs_f64() * 1e9;
        least = least.min(ns / as_f64(reps * n));
    }
    least
}

fn as_f64(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

fn say(line: &str) {
    writeln!(std::io::stdout(), "{line}").ok();
}

fn set_scalar(force: bool) {
    #[cfg(feature = "simd")]
    ricemath_solar::batch::force_scalar_kernel(force);
    #[cfg(not(feature = "simd"))]
    let _ = force;
}

fn row(name: &str, n: usize, scalar: &mut dyn FnMut(), batch: &mut dyn FnMut()) {
    let loop_ns = best(n, scalar);
    set_scalar(true);
    let kernel_ns = best(n, batch);
    set_scalar(false);
    let simd_ns = best(n, batch);
    say(&format!(
        "| {name} | {n} | {loop_ns:.2} | {kernel_ns:.2} | {simd_ns:.2} |"
    ));
}

fn main() {
    say(&format!(
        "kernel: {}",
        ricemath_solar::batch::batch_kernel()
    ));
    say("| function | elements | scalar loop (ns) | scalar kernel (ns) | simd kernel (ns) |");
    say("|---|---|---|---|---|");
    for n in SIZES {
        let poa: Vec<f64> = (0_u32..)
            .take(n)
            .map(|i| f64::from(i % 1200) + 1.0)
            .collect();
        let air: Vec<f64> = (0_u32..).take(n).map(|i| 5.0 + f64::from(i % 35)).collect();
        let wind: Vec<f64> = (0_u32..).take(n).map(|i| f64::from(i % 17) * 0.5).collect();

        let mut out: Out = vec![Ok(0.0); n];
        let mut loop_out: Out = vec![Ok(0.0); n];
        let mut a = || {
            for (slot, ((p, t), w)) in loop_out.iter_mut().zip(poa.iter().zip(&air).zip(&wind)) {
                *slot = faiman_temperature(*p, *t, *w, 25.0, 6.84);
            }
            black_box(&loop_out);
        };
        let mut b = || {
            let _ = faiman_temperature_batch(&poa, &air, &wind, (25.0, 6.84), &mut out);
            black_box(&out);
        };
        row("faiman_temperature", n, &mut a, &mut b);

        let mut out: Out = vec![Ok(0.0); n];
        let mut loop_out: Out = vec![Ok(0.0); n];
        let mut a = || {
            for (slot, ((p, t), w)) in loop_out.iter_mut().zip(poa.iter().zip(&air).zip(&wind)) {
                *slot = pvsyst_temperature(*p, *t, *w, 29.0, 0.0, 0.1, 0.9);
            }
            black_box(&loop_out);
        };
        let mut b = || {
            let _ = pvsyst_temperature_batch(&poa, &air, &wind, [29.0, 0.0, 0.1, 0.9], &mut out);
            black_box(&out);
        };
        row("pvsyst_temperature", n, &mut a, &mut b);

        let mut out: Out = vec![Ok(0.0); n];
        let mut loop_out: Out = vec![Ok(0.0); n];
        let mut a = || {
            for (slot, (p, t)) in loop_out.iter_mut().zip(poa.iter().zip(&air)) {
                *slot = ross_temperature(*p, *t, 45.0);
            }
            black_box(&loop_out);
        };
        let mut b = || {
            let _ = ross_temperature_batch(&poa, &air, 45.0, &mut out);
            black_box(&out);
        };
        row("ross_temperature", n, &mut a, &mut b);
    }
}
