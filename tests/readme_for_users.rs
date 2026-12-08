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
    let intro = README.lines().nth(2).unwrap_or_default();
    assert!(intro.contains("calculates"), "intro: {intro}");
}

/// Given the README, when its headings are read, then Install, Example and Citations come in this order.
#[test]
fn main_headings_come_in_order() {
    let install = heading(README, "## Install").expect("## Install");
    let example = heading(README, "## Example").expect("## Example");
    let citations = heading(README, "## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    let cargo_add = README.find("cargo add ricemath-solar").expect("cargo add");
    assert!(install < cargo_add && cargo_add < example);
    if let Some(languages) = heading(README, "## Other languages") {
        assert!(example < languages);
    }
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

/// Given the README, when Other languages is read, then each language has a header, a status and a link.
#[test]
fn each_language_has_a_header_status_and_link() {
    let start = heading(README, "## Other languages").expect("## Other languages");
    let section = &README[start..];
    let section = section[3..].split("\n## ").next().unwrap_or_default();
    let mut last = 0;
    for (title, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let at = heading(section, title).unwrap_or_else(|| panic!("missing {title}"));
        assert!(at > last || last == 0, "{title} is out of order");
        last = at;
        let body = section[at + title.len()..]
            .split("\n###")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{title} has no status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{title} has no link"
        );
        assert!(
            body.contains("The repository of this crate also contains"),
            "{title} has no description"
        );
    }
}
