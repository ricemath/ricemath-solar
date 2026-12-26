//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason, and the numbers that the README gives for the report are true.

use std::collections::BTreeSet;

const PAGE: &str = include_str!("../docs/pages/functions.md");
const REPORT: &str = include_str!("../docs/validation-report.json");
const README: &str = include_str!("../README.md");

/// Documented functions that have no reference rows, each with the reason.
/// A name here must not be in the report. A function with an error outside its tolerance
/// goes here with the words "open fault" and the numbers (there is none now).
const NOT_IN_REPORT: [(&str, &str); 33] = [
    (
        "abs",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "acos",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "asin",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "atan",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "atan2",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "call_batch",
        "batch helper: it calls other functions, no reference rows",
    ),
    (
        "call_batch_stats",
        "batch helper: it calls other functions and gathers statistics, no reference rows",
    ),
    (
        "call_batch_stats_f32",
        "batch helper: it calls other functions and gathers statistics, no reference rows",
    ),
    (
        "call_batch_f32",
        "batch helper: it calls other functions, no reference rows",
    ),
    (
        "cos",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "degrees",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "exp",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "exp_m1",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "faiman_temperature_batch",
        "batch helper: same results as the single call, no reference rows",
    ),
    (
        "floor",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "from_f64",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "function_by_id",
        "name table: checked by a test of the table, no reference rows",
    ),
    (
        "function_by_name",
        "name table: checked by a test of the table, no reference rows",
    ),
    (
        "is_finite",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "is_nan",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "ln",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "ln_1p",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "max",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "min",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "panel_energy_day",
        "whole-task record: it sums other functions over a day, each checked on its own, no reference rows",
    ),
    (
        "powf",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "pvsyst_temperature_batch",
        "batch helper: same results as the single call, no reference rows",
    ),
    (
        "radians",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "ross_temperature_batch",
        "batch helper: same results as the single call, no reference rows",
    ),
    (
        "sin",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "sqrt",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "tan",
        "Float method: checked by properties, no reference rows",
    ),
    (
        "to_f64",
        "Float method: checked by properties, no reference rows",
    ),
];

/// The names of the sections `### name` of the function page.
fn documented() -> BTreeSet<&'static str> {
    PAGE.split("\n### ")
        .skip(1)
        .map(|part| part.split_once('\n').unwrap().0)
        .collect()
}

/// The names of the report entries.
fn reported() -> BTreeSet<&'static str> {
    REPORT
        .lines()
        .filter_map(|line| line.split_once("{\"name\": \"")?.1.split_once('"'))
        .map(|(name, _)| name)
        .collect()
}

#[test]
fn every_documented_function_is_in_the_report_or_in_the_list() {
    // Given the function page, when each section is looked up, then it is in the report or listed.
    let (reported, listed) = (reported(), NOT_IN_REPORT.map(|e| e.0));
    for name in documented() {
        assert!(
            reported.contains(name) || listed.contains(&name),
            "{name}: not in docs/validation-report.json and not in NOT_IN_REPORT"
        );
    }
}

#[test]
fn the_list_names_documented_functions_with_a_reason_and_none_of_the_report() {
    // Given the list, when each name is looked up, then it is documented, not reported, with a reason.
    let (documented, reported) = (documented(), reported());
    for (name, reason) in NOT_IN_REPORT {
        assert!(documented.contains(name), "{name}: no section on the page");
        assert!(
            !reported.contains(name),
            "{name}: in the report and in the list"
        );
        assert!(reason.len() > 10, "{name}: no reason");
    }
}

#[test]
fn the_report_names_only_documented_functions() {
    // Given the report, when each entry is looked up, then the page has a section for it.
    let documented = documented();
    for name in reported() {
        assert!(documented.contains(name), "{name}: no section on the page");
    }
}

#[test]
fn the_readme_numbers_are_true() {
    // Given the sentence of the README, when its numbers are read, then they are those of the report.
    let functions = reported().len();
    assert!(README.contains(&format!("covers {functions} functions")));
    let sum = |kind: &str, field: &str| -> usize {
        REPORT
            .lines()
            .filter(|l| l.contains(&format!("\"type\": \"{kind}\"")))
            .map(|l| {
                let rest = l.split_once(&format!("\"{field}\": ")).unwrap().1;
                rest.split([',', '}'])
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap()
            })
            .sum()
    };
    for kind in ["f64", "f32"] {
        let line = format!(
            "{} `{kind}` rows ({} of them are error rows)",
            sum(kind, "rows"),
            sum(kind, "error_rows")
        );
        assert!(README.contains(&line), "README has no {line:?}");
    }
}
