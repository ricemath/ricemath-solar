//! Pins the plain API: every public Rust signature, every function of the C header and the result
//! bits (f64 and f32) of each public scalar function at three points. A new function is allowed.
//! The data `tests/data/plain_api.txt` is written by this command (this test never writes it):
//!
//! `cargo test --test plain_api_write -- --ignored`
#[path = "plain_api/mod.rs"]
mod plain_api;

use std::collections::HashMap;

/// Key of a pinned line: the text before the first ` | `.
fn key_of(line: &str) -> &str {
    line.split_once(" | ").map_or(line, |(k, _)| k).trim_end()
}

/// Name of the function in a pinned line, for the failure message.
fn function_of(key: &str) -> String {
    let w: Vec<&str> = key.split_whitespace().collect();
    match w.first().copied() {
        Some("val") => format!(
            "{} ({})",
            w.get(2).unwrap_or(&"?"),
            w.get(1).unwrap_or(&"?")
        ),
        _ => w.last().copied().unwrap_or("?").to_string(),
    }
}

/// The pinned lines that the current sources do not give back, each named by its function.
fn differences(pinned: &str, current: &[String]) -> Vec<String> {
    let now: HashMap<&str, &str> = current.iter().map(|l| (key_of(l), l.as_str())).collect();
    let mut bad = Vec::new();
    for l in pinned
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let key = key_of(l);
        match now.get(key) {
            None => bad.push(format!("missing: {}", function_of(key))),
            Some(c) if *c != l => bad.push(format!("changed: {}", function_of(key))),
            Some(_) => {}
        }
    }
    bad
}

#[test]
fn plain_api_is_unchanged() {
    let pinned = std::fs::read_to_string(plain_api::data_path()).expect("tests/data/plain_api.txt");
    let bad = differences(&pinned, &plain_api::current_lines());
    assert!(bad.is_empty(), "plain API changed:\n{}", bad.join("\n"));
}

#[test]
fn pinned_data_has_enough_lines() {
    let pinned = std::fs::read_to_string(plain_api::data_path()).expect("data");
    let n = |p: &str| pinned.lines().filter(|l| l.starts_with(p)).count();
    assert!(n("sig ") >= 60, "signatures: {}", n("sig "));
    assert!(n("capi ") >= 40, "capi: {}", n("capi "));
    assert!(n("val f64 ") >= 150 && n("val f32 ") >= 130);
}

#[test]
fn a_changed_signature_or_result_is_found_and_named() {
    let current = plain_api::current_lines();
    let sig = current
        .iter()
        .find(|l| l.starts_with("sig geometry::relative_air_mass |"))
        .expect("sig");
    let value = current
        .iter()
        .find(|l| l.starts_with("val f32 haurwitz_ghi 1 "))
        .expect("val");
    let mut pinned = sig.replace("zenith", "zenith_angle");
    pinned.push('\n');
    pinned.push_str(&value.replace("| ", "| 0000000000000001 "));
    pinned.push_str("\nsig geometry::no_such_function | pub fn no_such_function()\n");
    let bad = differences(&pinned, &current);
    assert_eq!(bad.len(), 3, "{bad:?}");
    assert!(bad[0].contains("relative_air_mass"));
    assert!(bad[1].contains("haurwitz_ghi"));
    assert!(bad[2].contains("no_such_function"));
}

#[test]
fn a_new_function_is_allowed() {
    let current = plain_api::current_lines();
    let mut extended = current.clone();
    extended.push("sig geometry::brand_new | pub fn brand_new()".to_string());
    let pinned = current.join("\n");
    assert_eq!(differences(&pinned, &extended), Vec::<String>::new());
}

// not here: batch_kernel: gives a text with no numbers
// not here: force_scalar_kernel: switches the kernel; it has no numbers to pin
// not here: exact: a method of a value type; it has no numbers to pin
// not here: into_angles: a method of a value type; it has no numbers to pin
// not here: into_components: a method of a value type; it has no numbers to pin
// not here: into_output: a method of a value type; it has no numbers to pin
// not here: note_text: gives a text
// not here: bulk_call: the C form of call_batch, whose signature is pinned in tests/data/plain_api.txt
// not here: bulk_call_stats: the C form of call_batch_stats, whose signature is pinned in tests/data/plain_api.txt
// not here: bulk_function_id: the C form of function_by_id, whose signature is pinned in tests/data/plain_api.txt
// not here: bulk_stats_merge: merges the counters of the statistics; it has no numbers to pin

/// The version of libm is exact, so each build gives the same bits. All ricemath libraries use this one
/// version: another one makes two libraries unusable together.
#[test]
fn libm_version_is_exact() {
    let text = std::fs::read_to_string(plain_api::root().join("Cargo.toml")).expect("Cargo.toml");
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .expect("libm line");
    assert!(
        line.contains("\"=0.2.16\""),
        "libm is not pinned to =0.2.16: {line}"
    );
}
