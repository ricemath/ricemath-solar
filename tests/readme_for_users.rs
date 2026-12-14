//! Checks that README.md, the crate page on crates.io, is written for Rust users.

/// The README text, as crates.io shows it.
const README: &str = include_str!("../README.md");

/// Returns the byte position of a heading line, or `None` when the heading does not exist.
fn heading(text: &str, title: &str) -> Option<usize> {
    if text.starts_with(&format!("{title}\n")) {
        return Some(0);
    }
    text.find(&format!("\n{title}\n")).map(|at| at + 1)
}

/// Given the README, when its start is read, then the title, the Languages line and a plain description come before Install.
#[test]
fn start_has_title_languages_and_description() {
    assert_eq!(README.lines().next(), Some("# ricemath-solar"));
    assert!(
        README
            .lines()
            .nth(1)
            .is_some_and(|line| line.starts_with("**Languages:**"))
    );
    let install = heading(README, "## Install").expect("## Install");
    let start = &README[..install];
    assert!(start.contains("estimate sunlight on a solar panel"));
    assert!(!start.contains("Other languages"));
}

/// Given the README, when its headings are read, then they come in the planned order.
#[test]
fn main_headings_come_in_order() {
    let mut last = 0;
    for title in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading(README, title).unwrap_or_else(|| panic!("missing {title}"));
        assert!(at > last, "{title} is out of order");
        last = at;
    }
    let install = heading(README, "## Install").expect("## Install");
    let cargo_add = README.find("cargo add ricemath-solar").expect("cargo add");
    let quick = heading(README, "## Quick start").expect("## Quick start");
    assert!(install < cargo_add && cargo_add < quick);
    assert!(heading(README, "## Other languages").is_none());
}

/// Given the README, when it is searched, then it has no text about the work on the repository.
#[test]
fn no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
        "not yet published",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

/// Given the README, when it is searched, then it has dated release notes and the footer.
#[test]
fn release_notes_and_footer_exist() {
    assert!(README.contains("### Rust 0.1.1 — 2026-12-08"));
    assert!(README.contains("### Rust 0.1.0 — 2026-12-08"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

/// Given the README, when each function section is read, then it has the seven fields.
#[test]
fn each_function_section_has_the_seven_fields() {
    let functions = README.split("\n### `").skip(1);
    let mut count = 0;
    for section in functions {
        let section = section.split("\n## ").next().unwrap_or_default();
        for field in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(
                section.contains(field),
                "{} has no {field}",
                section.lines().next().unwrap_or_default()
            );
        }
        count += 1;
    }
    assert_eq!(count, 54 + 23, "54 model functions and 23 Float methods");
}
