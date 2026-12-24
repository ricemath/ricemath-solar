//! Perl measured calls: layout of docs/perl.md and coverage of the C propagate exports.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("read file")
}

// Given docs/perl.md, when its layout is checked, then the plain pages come first and a later
// section shows both calls, states the rules and shows gradient use.
#[test]
fn perl_page_explains_measured_calls_after_the_plain_pages() {
    let doc = read("docs/perl.md");
    let section = doc.find("## Measured inputs").expect("section");
    let functions = doc.find("## Functions").expect("functions");
    assert!(functions < section);
    let intro = &doc[..functions].to_lowercase();
    for word in ["uncertain", "std_dev", "measured"] {
        assert!(!intro.contains(word), "intro mentions {word}");
    }
    let body = &doc[section..];
    let end = body[3..].find("\n## ").map_or(body.len(), |i| i + 3);
    let body = &body[..end];
    for need in [
        "Plain calls do not change",
        "independent",
        "side by side",
        "gradient",
        "near_limit",
        "unavailable",
        "correlat",
    ] {
        assert!(body.contains(need), "section lacks {need}");
    }
    assert!(body.matches("```perl").count() >= 2);
}

// Given the C header, when each propagate export is listed, then Perl wraps its plain name.
#[test]
fn every_propagate_export_is_wrapped_by_perl() {
    let header = read("capi/include/ricemath_solar_uncertain.h");
    let perl =
        read("perl/lib/Math/RiceMath/Solar.pm") + &read("perl/lib/Math/RiceMath/Solar/Measured.pm");
    let mut seen = 0;
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_solar_") else {
            continue;
        };
        let Some(name) = rest
            .split("_propagate(")
            .next()
            .filter(|_| rest.contains("_propagate("))
        else {
            continue;
        };
        seen += 1;
        assert!(perl.contains(name), "Perl has no {name}");
    }
    assert!(seen >= 40, "found {seen} exports");
}

// Given the Perl sources, when the plain path is read, then a record check is a reference test only.
#[test]
fn perl_plain_path_keeps_the_plain_binding_and_rejects_uncertain_objects() {
    let measured = read("perl/lib/Math/RiceMath/Solar/Measured.pm");
    assert!(measured.contains("return $plain->(@_)"));
    assert!(measured.contains("would lose correlation"));
    assert!(measured.contains("near_limit"));
    assert!(read("perl/MANIFEST").contains("Measured.pm"));
}
