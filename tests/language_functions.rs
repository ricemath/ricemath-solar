//! Exercise the language parity checker's CLI, diagnostics, and compiled exports.

use std::path::Path;
use std::process::Command;

#[test]
fn language_functions_cli_regressions() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        // Published crate sources do not include repository maintenance tools.
        return Ok(());
    }
    let output = Command::new("node")
        .arg("tests/language_functions.mjs")
        .current_dir(root)
        .output()?;
    assert!(
        output.status.success(),
        "language parity regressions failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
