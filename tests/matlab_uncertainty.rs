//! MATLAB measured calls: layout of docs/matlab.md and coverage of the C propagate exports.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("read file")
}

// Given docs/matlab.md, when its layout is checked, then the plain pages come first and a later
// section shows both calls, states the rules, shows gradient use and explains handles.
#[test]
fn matlab_page_explains_measured_calls_after_the_plain_pages() {
    let doc = read("docs/matlab.md");
    let functions = doc.find("\n## Functions").expect("functions");
    let section = doc.find("\n## Measured inputs").expect("section");
    assert!(functions < section);
    let intro = doc[..functions].to_lowercase();
    for word in ["uncertain", "std_dev"] {
        assert!(!intro.contains(word), "intro mentions {word}");
    }
    let body = &doc[section + 3..];
    let end = body.find("\n## ").unwrap_or(body.len());
    let body = &body[..end];
    for need in [
        "Plain calls do not change",
        "independent",
        "side by side",
        "gradient",
        "near_limit",
        "unavailable",
        "correlated",
        "RiceMath Uncertain handle",
        "plain double",
    ] {
        assert!(body.contains(need), "section lacks {need}");
    }
    assert!(body.matches("```matlab").count() >= 2);
}

// Given the C header, when each propagate export is listed, then the MEX generator knows it.
#[test]
fn every_propagate_export_is_in_the_mex_header() {
    let header = read("capi/include/ricemath_solar_uncertain.h");
    let mex = read("matlab/generated/ricemath_solar_mex_propagate.h");
    let mut seen = 0;
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_solar_") else {
            continue;
        };
        let Some((name, _)) = rest.split_once("_propagate(") else {
            continue;
        };
        seen += 1;
        assert!(mex.contains(name), "MEX header has no {name}");
    }
    assert!(seen >= 40, "found {seen} exports");
}
