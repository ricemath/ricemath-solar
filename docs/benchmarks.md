# Benchmarks of the batch functions

The table shows the time for each element, in nanoseconds. Lower is better.
Each value is the best of seven runs.

- Scalar loop: a loop that calls the scalar function.
- Scalar kernel: the batch function with the scalar kernel.
- Simd kernel: the batch function with the SIMD kernel (feature `simd`).

Processor family: Intel Xeon E5 v4, x86-64 with AVX2 (the kernel was `avx2`).
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile.

To repeat the measurement:

```sh
cargo bench --features simd --bench batch
```

| function | elements | scalar loop (ns) | scalar kernel (ns) | simd kernel (ns) |
|---|---|---|---|---|
| faiman_temperature | 64 | 15.75 | 16.12 | 32.72 |
| pvsyst_temperature | 64 | 14.17 | 22.31 | 48.86 |
| ross_temperature | 64 | 6.87 | 8.90 | 23.70 |
| faiman_temperature | 1000 | 11.88 | 14.04 | 22.28 |
| pvsyst_temperature | 1000 | 9.92 | 22.58 | 43.05 |
| ross_temperature | 1000 | 8.51 | 9.77 | 16.15 |
| faiman_temperature | 100000 | 10.28 | 16.01 | 24.61 |
| pvsyst_temperature | 100000 | 9.86 | 22.32 | 39.75 |
| ross_temperature | 100000 | 4.52 | 5.59 | 17.06 |

## Result

The gain is smaller than expected. There is no gain. The SIMD kernel is slower than the scalar
loop for all three functions and all three sizes.
The reason: each lane must give the same bits and the same error as the scalar function.
So the batch function runs the scalar function on each lane and also runs the vector kernel.
The vector work is extra work.
The feature `simd` is off by default. Use it only if your own measurement shows a gain.
The ARM64 (NEON) kernel was not measured here.

## Plain calls (head before uncertain numbers)

Time per call of three much used scalar functions with plain arguments, in nanoseconds. Each value
is the best of seven runs of 200000 calls. This is the reference for the change that adds
uncertain numbers: a caller who does not want uncertainty must see no slowdown.

Compiler: rustc 1.100.0 (0ef1bc386 2026-11-09), release profile.
Measured on 2026-12-23; the benchmark uses the standard test harness and runs only when requested.

```sh
cargo test --release --bench plain_calls -- --ignored --nocapture
```

| function | f64 (ns per call) | f32 (ns per call) |
|---|---|---|
| solar_position | 5324.10 | not available |
| cos_angle_of_incidence | 30.69 | 26.87 |
| relative_air_mass | 76.37 | 111.99 |

## Bulk call (Python loop, bulk call, Rust loop)

Time for each row of `ross_temperature`, in nanoseconds. Each value is the best of seven runs.

- Python loop: one plain call of the Python package for each row.
- Bulk call: one `call_batch` call for all rows (ctypes form, `array.array` data, inputs of length 1 for the constants).
- Rust loop: a loop in Rust that calls the plain function for each row.

The numbers are from this project only. They were measured on 2026-12-25 with the release build of the C library. Times change from run to run: the gate does not measure them again.

```sh
cargo build --release -p ricemath-solar-capi
python3 tools/bench/bulk_bench.py --rows 1000
python3 tools/bench/bulk_bench.py --rows 100000
```

| function | rows | Python loop (ns) | bulk call (ns) | Rust loop (ns) |
|---|---|---|---|---|
| ross_temperature | 1000 | 10221.97 | 39.74 | 5.25 |
| ross_temperature | 100000 | 10211.69 | 16.69 | 7.50 |

## Bulk call with statistics (Rust)

`call_batch` is not changed: the code of the call with no statistics is the code that was there before, and `call_batch_stats` is a separate function. `tests/bulk_statistics_rust.rs` (`call_without_statistics_is_unchanged`) checks that the result bits equal those of `call_batch`. The slowdown of `call_batch` is 0 %, so it is not more than 3 %; it was not measured again because no instruction of that path changed. The time of `call_batch_stats` was not measured in this run.
