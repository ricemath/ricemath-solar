//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O, X and P are written in the header of
//! each fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|variant, args|`: `variant` is the text of the
//! column `variant` (`-`, the name of a field of a struct result, or `year/month` for
//! `julian_day`) and `args` holds the numeric arguments `a1` .. `a10` of the row (those that
//! are not `-`) in the order of the signature. Examples:
//! `|_, a| relative_air_mass(a[0])`,
//! `|v, a| ineichen_perez(a[0], a[1], a[2], a[3], a[4]).map(|c| pick(v, c))`.
//!
//! Every item of this module is used by [`replay`], so a test file that calls [`replay`] has
//! no dead code here (lint standard v1: no `allow` of a lint).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_solar::{Error, Float};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    /// The file name.
    pub(crate) name: String,
    /// The column names.
    pub(crate) columns: Vec<String>,
    /// The data rows, as text fields.
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    pub(crate) fn read<T: Float>() -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file("values.tsv")
        } else {
            Self::read_file("values_f32.tsv")
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// The numeric arguments of a row, in the order of the signature: `a1` .. `a10` (each one
/// only when its field is not `-`), rounded to `T` (exact: the f32 file holds f32 values).
pub(crate) fn args<T: Float>(t: &Table, r: &[String]) -> Vec<T> {
    (1..=10)
        .filter_map(|i| opt(&r[t.col(&format!("a{i}"))]).map(T::from_f64))
        .collect()
}

/// The columns that the checks read.
struct Cols {
    function: usize,
    variant: usize,
    error: usize,
    o: usize,
    scale: usize,
    k: usize,
    x: usize,
    mono: usize,
}

impl Cols {
    fn of(t: &Table) -> Self {
        Self {
            function: t.col("function"),
            variant: t.col("variant"),
            error: t.col("error"),
            o: t.col("o"),
            scale: t.col("scale"),
            k: t.col("k"),
            x: t.col("x"),
            mono: t.col("mono"),
        }
    }
}

/// The checks of one error row. Returns the failure text, if there is one.
fn error_row<T: Float>(at: &str, want: &str, got: &Result<T, Error>) -> Option<String> {
    let ok = match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    };
    (!ok).then(|| format!("{at}: expected {want}, got {got:?}"))
}

/// The state of the monotonic check: the last value and bound of each group.
type Last = HashMap<(String, Vec<String>), (f64, f64)>;

/// Route P (column `mono`): the group of a row is its variant and its arguments `a2` ..
/// `a10`; in file order a step the other way may not exceed `2 * k * eps * scale` (the larger
/// bound of the two rows). Returns the failure text, if there is one.
fn mono_row(
    at: &str,
    way: &str,
    key: (String, Vec<String>),
    y: f64,
    bound: f64,
    last: &mut Last,
) -> Option<String> {
    let previous = last.insert(key, (y, bound));
    let (py, pb) = previous?;
    let step = if way == "up" { py - y } else { y - py };
    (step > 2.0 * bound.max(pb)).then(|| format!("{at}: route P: not {way}: {py:e} then {y:e}"))
}

/// Replays every row of `function` through `f(variant, args)`. Returns the number of rows,
/// the number of error rows, and the largest route O error in units of `eps * scale`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give exactly
///   `o`).
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
/// - Route P: the column `mono` (see `mono_row`).
pub(crate) fn replay<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> (usize, usize, f64) {
    let t = Table::read::<T>();
    let c = Cols::of(&t);
    let eps = T::EPSILON.to_f64();
    let (mut rows, mut error_rows, mut worst) = (0, 0, 0.0_f64);
    let mut failures = Vec::new();
    let mut last = Last::new();
    for r in t.rows.iter().filter(|r| r[c.function] == function) {
        rows += 1;
        let a = args::<T>(&t, r);
        let at = format!("{} {function} {} {:?}", t.name, r[c.variant], &r[2..12]);
        let got = f(&r[c.variant], &a);
        if r[c.error] != "-" {
            error_rows += 1;
            failures.extend(error_row(&at, &r[c.error], &got));
            continue;
        }
        let o = num(&r[c.o]);
        let y = match got {
            Ok(y) => y.to_f64(),
            Err(err) => {
                failures.push(format!("{at}: expected {o:e}, got the error {err:?}"));
                continue;
            }
        };
        let unit = eps * num(&r[c.scale]);
        let bound = num(&r[c.k]) * unit;
        if unit > 0.0 {
            worst = worst.max((y - o).abs() / unit);
        }
        if (y - o).abs() > bound || y.is_nan() {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, bound {bound:e}"
            ));
        }
        if let Some(x) = opt(&r[c.x]) {
            if (y - x).abs() > bound + (x - o).abs() || y.is_nan() {
                failures.push(format!("{at}: route X: got {y:e}, reference {x:e}"));
            }
        }
        if r[c.mono] != "-" {
            let key = (r[c.variant].clone(), r[3..12].to_vec());
            failures.extend(mono_row(&at, &r[c.mono], key, y, bound, &mut last));
        }
    }
    assert!(rows > 0, "{}: no rows of {function}", t.name);
    assert!(
        failures.is_empty(),
        "{}: {} failed rows:\n{}",
        t.name,
        failures.len(),
        failures.join("\n")
    );
    (rows, error_rows, worst)
}
