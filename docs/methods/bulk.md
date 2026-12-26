# Methods: bulk table and kernel switch

These are helpers of this library. No publication gives them, and no physical result depends on them.

## function_by_id

**What it calculates.** The entry of the bulk function table with a given number, or none.

**Equation.** None.

**Steps the code does.** Search the static table `FUNCTIONS` in order for the first entry whose `id` equals the number. Return it, or `None`.

**Valid range and errors.** Any `u32`; an unknown number gives `None`.

**Source.** A definition of a table lookup.

## function_by_name

**What it calculates.** The entry of the bulk function table with a given name, or none.

**Equation.** None.

**Steps the code does.** Search `FUNCTIONS` in order for the first entry whose `name` equals the text. Return it, or `None`.

**Valid range and errors.** Any text; an unknown name gives `None`.

**Source.** A definition of a table lookup.

## call_batch

**What it calculates.** One function of the table on many rows in `f64`. Each row has the bits of the plain function.

**Equation.** None; the function of the table is the one that the row names.

**Steps the code does.** Find the entry by number (else `BulkError::UnknownFunction`). Check that the counts and lengths of the input, output and status slices fit the entry (`check_call`; on a fault nothing is written). Run the `f64` function of the entry over the rows. A row that fails gets NaN and a status code (1 for invalid input, 2 for no value; 0 for success).

**Valid range and errors.** A `BulkError` for an unknown function or a wrong shape.

**Source.** A definition of a loop over the plain functions.

## call_batch_f32

**What it calculates.** The same as `call_batch`, with `f32` data.

**Equation.** None.

**Steps the code does.** As `call_batch`, but the `f32` function of the entry runs.

**Valid range and errors.** As `call_batch`.

**Source.** A definition of a loop over the plain functions.

## force_scalar_kernel

**What it calculates.** Nothing. It sets a flag (for tests) that makes the batch functions use the scalar kernel.

**Equation.** None.

**Steps the code does.** Store the argument in a thread-local flag. `crate::simd::available()` reads it: when it is true, no vector kernel runs. It exists only with the feature `std`, and it is hidden from the documentation.

**Valid range and errors.** It cannot fail. Each lane of a vector kernel has the bits of the scalar function, so no result changes.

**Source.** A definition of a test switch.

## call_batch_stats

**What it calculates.** The same results as `call_batch`, and in the same pass the statistics of the result column: count, failed rows, mean, standard deviation, the smallest and the largest value with their rows, the rows below and at or above each limit, a histogram, and a summary for each group.

**Equation.** With `n` good values, mean `m` and `s` the sum of `(x - m)^2`, a new value `x` gives `n' = n + 1`, `d = x - m`, `m' = m + d / n'` and `s' = s + d * (x - m')`. The sample variance is `s / (n - 1)`. Two parts A and B merge with `d = mb - ma`, `m = ma + d * nb / n` and `s = sa + sb + d^2 * na * nb / n`.

**Steps the code does.**

1. Check the arrays and the group numbers; write nothing if they are wrong.
2. For each row, run the plain function. A row with a code that is not 0, or a result that is not finite, is counted as failed and left out of every other statistic.
3. Write the result when a result array is given; give the value and the row number (`first_row` plus the place in the call) to each part of the statistics.

**Valid range and errors.** The statistics describe the results of the formula, not the uncertainty of the inputs. A percentile from a histogram is a range between two bin edges. An error of the call or of a group number is returned before a value is written.

**Derivation.** Update: `s' - s = sum of (x_i - m')^2 - sum of (x_i - m)^2` over the old values plus `(x - m')^2`. With `m' = m + d / n'` and the old deviations summing to 0, this is `n * (d / n')^2 + (d - d / n')^2 = d^2 * n / n'`, and `d * (x - m') = d * (d - d / n') = d^2 * n / n'` is the same number. Merge: write each value as its part mean plus a deviation; the cross terms vanish because the deviations of each part sum to 0, and the two part means differ from the common mean by `d * nb / n` and `d * na / n`, which gives `n_a * (d nb / n)^2 + nb * (d na / n)^2 = d^2 * na * nb / n`.

**Source.** This repository derives both formulas above. The update is the method of Welford (1962) and the merge is the method of Chan, Golub and LeVeque (1983); they are named as further reading only, and neither work was read for this entry (locator missing, read none). The limit counts and the histogram are plain counting.
