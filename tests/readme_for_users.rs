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

/// Given the README, when its first line is read, then it is the crate name only.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-solar"));
    let languages = README.lines().nth(1).unwrap_or_default();
    assert!(
        languages.starts_with("**Languages:**"),
        "line 2: {languages}"
    );
    let intro = README.lines().nth(3).unwrap_or_default();
    assert!(intro.contains("helps you estimate"), "intro: {intro}");
}

/// Given the README, when its headings are read, then they come in the user page order.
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
    assert!(heading(README, "## Other languages").is_none());
    let languages = README.find("**Languages:**").expect("Languages line");
    assert!(languages < heading(README, "## Install").unwrap());
    let cargo_add = README.find("cargo add ricemath-solar").expect("cargo add");
    assert!(heading(README, "## Install").unwrap() < cargo_add);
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
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}
