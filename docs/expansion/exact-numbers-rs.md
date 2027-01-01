# Exact numbers in Rust

An exact number has no measurement in it: an integer, a fraction of two integers
in a formula, a number defined by a standard, or a mathematical constant. Round
it to the float type only once. These are the arithmetic rules:

- a. Write a fraction as two integers and one division in the float type:
  `1.0 / 3.0`, never `0.3333333333333333`.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the one
  fraction `3/2`.
- c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and
  `cbrt` for `1/3`. For another fixed `p/q`, use `pow` with one constant.
- e. Take a mathematical constant from `core::f64::consts` or
  `core::f32::consts`, or use one constant with 17 significant digits and its
  exact formula in a comment. Write every digit of a number defined by a standard.
- f. Write a power of ten as `1eN` with `N >= 0`. Divide instead of using
  a negative power of ten: `x / 1e7`.
- g. A measured, fitted, or chosen number is not exact. Write it as its source
  prints it, with the mark `cited`.

## Automated check and marks

`python3 -I tools/check_exact_numbers.py` checks the paths in
`tools/exact_scope.txt`, relative to the repository root. Empty lines are ignored;
a missing file fails. The check reads code before a `#[cfg(test)]` line. It
ignores comments (including nested block comments), strings, raw strings, and
character literals, while retaining lifetimes as code. Integers, base-prefixed
integers, tuple indices, ranges, and integer method calls are not decimal literals.
Underscores and float suffixes do not change the exact decimal value used by the
check. An integer value or a fraction with a power-of-two denominator passes.

Other decimal literals need one of these real `//` comments. The mark must
start the comment; `// note: cited: x` is not a mark.

| Mark | Permitted use |
|---|---|
| `// cited: <source>` | Measured, fitted, or chosen values on that line; cite their documentation. |
| `// cited-begin: <source>` through `// cited-end` | A block of measured, fitted, or chosen values. |
| `// exact-ok: <reason>` | A tolerance or algorithm limit on that line, never a formula number. |
| `// exact-ok-begin: <reason>` through `// exact-ok-end` | Only a table of mathematical constants under rule e; give the formula or generator. |

A mark with no source or reason after its colon fails even if the line has no
number. A block ends at its end mark; later values need their own marks.
The checker validates literal values and marks. Review must also enforce the
arithmetic rules and the permitted meaning of each mark; the checker cannot
establish whether a value is measured or whether exact factors were combined.

An unmarked inexact decimal produces exit status 1 and this diagnostic:

```text
<file>:<line>: literal <literal> is not exact; use a fraction or mark
```

Success prints `check_exact_numbers: ok`. The in-memory regression suite runs
with `python3 -I tools/check_exact_numbers.py --self-test` and prints
`check_exact_numbers self-test: ok`. The gate part
`tools/gate.d/15-exact-numbers.sh` runs the self-test and then the scope check.

## Initial scope and deferred files

The inventory of tracked `src/**/*.rs` files has 36 hand-written files outside
`generated` folders. Their first comments identify no additional generated file.
The scope contains all 16 passing files. A new source file with new functions
must be added to the scope. Existing arithmetic and public names are unchanged.

The following 20 hand-written files stay outside the scope for later work. Counts
are refused decimal literal occurrences in production code, not distinct values.
There are 400 occurrences in total; no existing number is corrected by this task.

| Source file outside the scope | Refused literals |
|---|---:|
| `src/clearsky.rs` | 12 |
| `src/clearsky/uncertain_forms.rs` | 13 |
| `src/decomposition.rs` | 43 |
| `src/decomposition/uncertain_forms.rs` | 23 |
| `src/delta_t.rs` | 56 |
| `src/delta_t/uncertain_forms.rs` | 57 |
| `src/geometry.rs` | 8 |
| `src/geometry/uncertain_forms.rs` | 14 |
| `src/iam/uncertain_forms.rs` | 9 |
| `src/position.rs` | 2 |
| `src/position/uncertain_forms.rs` | 7 |
| `src/position/uncertain_spa.rs` | 2 |
| `src/single_diode.rs` | 4 |
| `src/spa_geocentric.rs` | 33 |
| `src/spa_geocentric/uncertain_forms.rs` | 36 |
| `src/spa_topocentric.rs` | 7 |
| `src/spa_topocentric/uncertain_forms.rs` | 7 |
| `src/transposition.rs` | 57 |
| `src/transposition/uncertain_forms.rs` | 8 |
| `src/uncertain.rs` | 2 |
