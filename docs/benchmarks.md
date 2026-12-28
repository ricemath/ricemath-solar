# Benchmarks of the batch functions

The table shows the time for each element, in nanoseconds. Lower is better.
Each value is the best of seven runs.

- Scalar loop: a loop that calls the scalar function.
- Scalar kernel: the batch function with the scalar kernel.
- Simd kernel: the batch function with the SIMD kernel (feature `simd`).

Processor family: Intel Xeon E5 v4, x86-64 with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile.

To repeat the measurement:

```sh
cargo bench --features simd --bench batch
```

Before the change (the AVX2 kernel ran; best of seven runs):

| function | elements | scalar loop (ns) | scalar kernel (ns) | simd kernel (ns) |
|---|---|---|---|---|
| faiman_temperature | 64 | 9.57 | 10.62 | 14.33 |
| pvsyst_temperature | 64 | 10.90 | 27.39 | 43.46 |
| ross_temperature | 64 | 7.21 | 7.32 | 19.88 |
| faiman_temperature | 1000 | 11.79 | 7.71 | 20.32 |
| pvsyst_temperature | 1000 | 7.28 | 14.19 | 26.76 |
| ross_temperature | 1000 | 5.60 | 4.68 | 12.19 |
| faiman_temperature | 100000 | 6.25 | 12.75 | 17.64 |
| pvsyst_temperature | 100000 | 9.69 | 22.69 | 35.07 |
| ross_temperature | 100000 | 6.43 | 7.04 | 17.95 |

After the change (no AVX2 or NEON path; the last two columns run the same scalar kernel, so their
difference is noise of the shared machine):

| function | elements | scalar loop (ns) | scalar kernel (ns) | simd kernel (ns) |
|---|---|---|---|---|
| faiman_temperature | 64 | 12.27 | 10.77 | 11.57 |
| pvsyst_temperature | 64 | 7.23 | 11.45 | 12.43 |
| ross_temperature | 64 | 5.59 | 5.48 | 3.91 |
| faiman_temperature | 1000 | 7.76 | 9.60 | 8.07 |
| pvsyst_temperature | 1000 | 7.25 | 7.95 | 8.80 |
| ross_temperature | 1000 | 4.98 | 3.60 | 3.69 |
| faiman_temperature | 100000 | 7.90 | 9.56 | 10.22 |
| pvsyst_temperature | 100000 | 10.48 | 10.57 | 10.68 |
| ross_temperature | 100000 | 5.38 | 5.49 | 5.91 |

## Result

No kernel uses AVX2 or NEON now. The SIMD kernel was slower than the scalar loop in 9 of 9 rows.
The cause: each lane must give the bits and the error of the scalar function, so the batch
function ran the scalar function on every lane and then also ran the vector kernel. The
arithmetic of one element is only a few operations, so the vector work was extra work and could
not win. Before each vector call, the scalar lanes were also converted through `f64` and copied
into arrays. A vector kernel can win only if it checks the lanes itself and skips the scalar
function; the checks of the three scalar functions are not worth that duplicate code here.
Each kernel was measured at 64, 1000 and 100000 elements; none was faster at 1000 elements,
so the batch functions use the scalar kernel. The public functions and the feature `simd` stay;
`batch_kernel` returns `"scalar"`. The ARM64 (NEON) kernel had the same design and is removed too.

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
