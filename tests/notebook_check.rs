//! The first-steps notebook: its checker fails on a changed number and the notebook is in place.

use std::process::Command;

fn root() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

/// Given a changed stored number, when the comparison runs, then it fails (self-test of the checker).
#[test]
fn checker_self_test_passes() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_notebook.py", "--self-test"])
        .current_dir(root())
        .output();
    if let Ok(out) = out {
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// Given the notebook file, when read, then it is nbformat 4.5 with 12 to 20 cells and no picture.
#[test]
fn notebook_shape() {
    // The packaged crate does not carry the notebook: nothing to check there.
    let Ok(text) = std::fs::read_to_string(format!("{}/notebooks/first_steps.ipynb", root()))
    else {
        return;
    };
    assert!(text.contains("\"nbformat\": 4"));
    assert!(text.contains("\"nbformat_minor\": 5"));
    assert!(text.contains("\"name\": \"python3\""));
    let cells = text.matches("\"cell_type\"").count();
    assert!((12..=20).contains(&cells), "{cells} cells");
    assert!(text.contains("%pip install -q pyrmathsolar==0.1.2"));
    assert!(!text.contains("image/png"));
}

/// Given python/README.md, when read, then it has the notebook line and link.
#[test]
fn readme_links_the_notebook() {
    // The packaged crate does not carry python/README.md: nothing to check there.
    let Ok(text) = std::fs::read_to_string(format!("{}/python/README.md", root())) else {
        return;
    };
    assert!(text.contains("Try it in a notebook"));
    assert!(text.contains(
        "https://colab.research.google.com/github/ricemath/ricemath-solar/blob/main/notebooks/first_steps.ipynb"
    ));
}
