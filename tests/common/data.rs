//! The replay helper of the generated families in `tests/data/` (routes O and X, and the
//! input error rows), shared by the test files of the extended modules:
//! `#[path = "common/data.rs"] mod data;`.
//!
//! The column line is the first line that starts with `function` (or the comment line
//! `# function ...`). The arguments of a row are the fields between `function` (or `variant`)
//! and `error` that are not `-`, in the order of the signature. The rules are those of
//! `common::replay`: `error` names `InvalidInput:<name>` (or only `<name>`) or `NoValue`; route O is
//! `|y - o| <= k * eps * scale`; route X is `|y - x| <= k * eps * scale + |x - o|`. A function
//! whose name ends in `azimuth` compares its distances modulo 360 degrees (the headers of
//! `sun_geometry` and `tracker` say so).
//! The files are checked by sha256 in `tests/data/MANIFEST` (`tools/check_fixtures.py`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use ricemath_solar::{Error, Float};

/// What a replay of one file found for one function.
#[derive(Default)]
pub(crate) struct Seen {
    /// The number of rows that expect a value.
    pub(crate) value_rows: usize,
    /// The number of rows that have a reference `x` (route X).
    pub(crate) x_rows: usize,
    /// The largest number of arguments of a row.
    pub(crate) arity: usize,
    /// The argument names of the `InvalidInput` rows.
    pub(crate) invalid: BTreeSet<String>,
}

/// The column names of a file.
fn columns(text: &str) -> Vec<String> {
    for line in text.lines() {
        if line.starts_with("function\t") {
            return line.split('\t').map(str::to_string).collect();
        }
        if let Some(rest) = line.strip_prefix("# function ") {
            let words = rest.split(['(', ';']).next().unwrap_or("");
            let mut out = vec!["function".to_string()];
            out.extend(words.split_whitespace().map(str::to_string));
            return out;
        }
    }
    panic!("no column line")
}

/// Replays every row of `tests/data/<name>` through `f(function, variant, args)` and returns
/// what it found per function; panics with the list of failed rows.
pub(crate) fn replay<T: Float, F: Fn(&str, &str, &[T]) -> Result<T, Error>>(
    name: &str,
    f: F,
) -> BTreeMap<String, Seen> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "data", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let cols = columns(&text);
    let at = |c: &str| cols.iter().position(|n| n == c);
    let pos = |c: &str| at(c).unwrap_or_else(|| panic!("{name}: no column {c}"));
    let (error, o, scale, k) = (pos("error"), pos("o"), pos("scale"), pos("k"));
    let (variant, x) = (at("variant"), at("x"));
    let first = variant.map_or(1, |v| v + 1);
    let eps = T::EPSILON.to_f64();
    let number = |s: &str| -> f64 { s.parse().unwrap_or_else(|e| panic!("{name}: {s:?}: {e}")) };
    let mut seen: BTreeMap<String, Seen> = BTreeMap::new();
    let mut failures = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let r: Vec<&str> = line.split('\t').collect();
        assert_eq!(r.len(), cols.len(), "{name}: bad row {line:?}");
        let args: Vec<T> = r[first..error]
            .iter()
            .filter(|s| **s != "-")
            .map(|s| T::from_f64(number(s)))
            .collect();
        let v = variant.map_or("-", |i| r[i]);
        let got = f(r[0], v, &args);
        let gap = |a: f64, b: f64| {
            let d = (a - b).abs();
            if r[0].ends_with("azimuth") {
                d.min((360.0 - d).abs())
            } else {
                d
            }
        };
        let s = seen.entry(r[0].to_string()).or_default();
        s.arity = s.arity.max(args.len());
        if r[error] != "-" {
            // `InvalidInput:<name>` or a bare argument name (row_shading) is an input error.
            let want = (r[error] != "NoValue")
                .then(|| r[error].strip_prefix("InvalidInput:").unwrap_or(r[error]));
            let ok = match (&got, want) {
                (Err(Error::InvalidInput { name: n, .. }), Some(want)) => *n == want,
                (Err(Error::NoValue { .. }), None) => true,
                _ => false,
            };
            if let Some(want) = want {
                s.invalid.insert(want.to_string());
            }
            if !ok {
                failures.push(format!("{line}: expected {}, got {got:?}", r[error]));
            }
            continue;
        }
        s.value_rows += 1;
        let Ok(y) = got.map(Float::to_f64) else {
            failures.push(format!("{line}: expected a value, got {got:?}"));
            continue;
        };
        let (o, bound) = (number(r[o]), number(r[k]) * eps * number(r[scale]));
        if gap(y, o) > bound || y.is_nan() {
            failures.push(format!("{line}: route O: got {y:e}, bound {bound:e}"));
        }
        if let Some(xv) = x.and_then(|i| (r[i] != "-").then(|| number(r[i]))) {
            s.x_rows += 1;
            if gap(y, xv) > bound + gap(xv, o) || y.is_nan() {
                failures.push(format!("{line}: route X: got {y:e}, reference {xv:e}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{name}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    seen
}
