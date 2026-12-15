# Benchmarks of the batch functions

The table shows the time for each element, in nanoseconds. Lower is better.
Each value is the best of seven runs.

- Scalar loop: a loop that calls the scalar function.
- Scalar kernel: the batch function with the scalar kernel.
- Simd kernel: the batch function with the SIMD kernel (feature `simd`).

Processor family: x86-64 with AVX2 (the kernel was `avx2`).
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile.

To repeat the measurement:

```sh
cargo bench --features simd --bench batch
```

| function | elements | scalar loop (ns) | scalar kernel (ns) | simd kernel (ns) |
|---|---|---|---|---|
| faiman_temperature | 64 | 15.96 | 15.38 | 28.40 |
| pvsyst_temperature | 64 | 39.94 | 26.16 | 43.85 |
| ross_temperature | 64 | 10.05 | 10.05 | 22.06 |
| faiman_temperature | 1000 | 18.40 | 16.12 | 23.44 |
| pvsyst_temperature | 1000 | 30.96 | 33.48 | 53.62 |
| ross_temperature | 1000 | 6.61 | 7.62 | 18.69 |
| faiman_temperature | 100000 | 15.08 | 15.37 | 24.50 |
| pvsyst_temperature | 100000 | 34.54 | 28.09 | 41.23 |
| ross_temperature | 100000 | 6.64 | 8.27 | 20.45 |

## Result

The gain is smaller than expected. There is no gain. The SIMD kernel is slower than the scalar
loop for all three functions and all three sizes.
The reason: each lane must give the same bits and the same error as the scalar function.
So the batch function runs the scalar function on each lane and also runs the vector kernel.
The vector work is extra work.
The feature `simd` is off by default. Use it only if your own measurement shows a gain.
The ARM64 (NEON) kernel was not measured here.
