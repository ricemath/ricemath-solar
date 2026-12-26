# Methods: bulk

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
