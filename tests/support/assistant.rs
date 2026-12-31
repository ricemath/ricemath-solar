//! Focused assistant checks, compiled by tools/gate.d/15-assistant.sh.

use std::process::Command;

fn python(arguments: &[&str]) {
    let interpreter = std::env::var("ASSISTANT_PYTHON").unwrap_or_else(|_| "python3".into());
    let output = Command::new(interpreter)
        .args(arguments)
        .output()
        .expect("Python must be available for the assistant checks");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_function_bad_example_and_unmatched_question_are_rejected() {
    python(&["tools/check_assistant.py", "pyrmathsolar", "--self-test"]);
}

#[test]
fn every_example_and_question_passes() {
    python(&["tools/check_assistant.py", "pyrmathsolar"]);
}

#[test]
fn installed_resource_equals_documented_catalogue() {
    python(&[
        "-c",
        r#"import importlib.resources
from pathlib import Path
import pyrmathsolar
resource = importlib.resources.files("pyrmathsolar").joinpath("assistant.json")
assert resource.read_bytes() == Path("docs/assistant/functions.json").read_bytes()
print("assistant resource equals documentation:", resource)
"#,
    ]);
}
