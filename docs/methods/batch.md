# Methods: batch

## batch_kernel

**What it calculates.** The name of the processor kernel that the batch functions use now: `"avx2"`, `"neon"` or `"scalar"`. It is a helper, not a physical model.

**Equation.** None. The result is a text label.

**Steps the code does.**

1. With the feature `simd`, ask `crate::simd::available()` whether a vector kernel can run on this processor.
2. If it can, return `"neon"` on `aarch64` and `"avx2"` on the other targets that have a vector kernel.
3. In all other cases (no `simd` feature, no vector support, or the scalar kernel forced for tests), return `"scalar"`.

**Valid range and errors.** It takes no input and cannot fail.

**Source.** This is a definition of a helper: the label reports a run-time choice of this library. No publication gives it, and no result of a batch function depends on it, because each lane keeps the bits of the scalar function.
