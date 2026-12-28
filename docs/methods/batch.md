# Methods: batch

## batch_kernel

**What it calculates.** The name of the processor kernel that the batch functions use now: always `"scalar"`. It is a helper, not a physical model.

**Equation.** None. The result is a text label.

**Steps the code does.** Return `"scalar"`. No vector kernel runs: none was faster than the scalar loop (see `docs/benchmarks.md`).

**Valid range and errors.** It takes no input and cannot fail.

**Source.** This is a definition of a helper: the label reports a run-time choice of this library. No publication gives it, and no result of a batch function depends on it, because each lane keeps the bits of the scalar function.
