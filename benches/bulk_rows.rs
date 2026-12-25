//! Time of a loop in Rust over many rows of `ross_temperature`, for docs/benchmarks.md.
//! Run: `cargo bench --bench bulk_rows -- 1000`. It prints `rust_loop <rows> <ns for each row>`,
//! best of seven runs. The argument is the number of rows (default 1000).

use core::hint::black_box;
use std::io::Write;
use std::time::Instant;

use ricemath_solar::cell_temperature::ross_temperature;

fn main() {
    let rows: usize = std::env::args()
        .skip(1)
        .find_map(|a| a.parse().ok())
        .unwrap_or(1000);
    let ghi: Vec<f64> = (0..rows)
        .map(|i| 100.0 + f64::from(u32::try_from(i % 900).unwrap_or(0)))
        .collect();
    let mut out = vec![0.0_f64; rows];
    let reps = (2_000_000 / rows).max(1);
    let mut least = f64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..reps {
            for (o, g) in out.iter_mut().zip(&ghi) {
                *o = ross_temperature(black_box(*g), 20.0, 45.0).unwrap_or(f64::NAN);
            }
            black_box(&out);
        }
        let ns = start.elapsed().as_secs_f64() * 1e9;
        least = least.min(ns / f64::from(u32::try_from(reps * rows).unwrap_or(u32::MAX)));
    }
    writeln!(std::io::stdout(), "rust_loop {rows} {least:.2}").ok();
}
