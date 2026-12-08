"""Check the runnable Python example and the documented public API."""

import os
import re
import subprocess
import sys
from pathlib import Path

import pyrmathsolar as solar

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Read the nonempty text block immediately after the example marker."""
    marker = f"<!-- expected output of {example} -->"
    match = re.search(re.escape(marker) + r"\s*```text\n([^`]+)```", document)
    assert match is not None, f"missing output block for {example}"
    assert match[1].strip(), "empty example output"
    return match[1]


def test_example_output() -> None:
    """Given the example, when run, then stdout matches both Python and C documents."""
    document = (ROOT / "docs/python.md").read_text()
    expected = expected_output(document, "python/examples/example.py")
    c_expected = expected_output((ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c")
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        env=os.environ | {"PYTHONPATH": str(ROOT / "python")},
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stderr == ""
    assert result.stdout == expected == c_expected


def test_documented_api() -> None:
    """Given the document, when inspected, then required sections and every export exist."""
    document = (ROOT / "docs/python.md").read_text()
    headings = set(re.findall(r"^## (.+)$", document, re.MULTILINE))
    required = {
        "Status",
        "Install",
        "Compiled module and ctypes layer",
        "Setup",
        "API",
        "Threads",
        "Equal bits",
        "Example",
    }
    assert required <= headings
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = set(re.findall(r"^\| `([a-zA-Z_][a-zA-Z_0-9]*)` \|", api, re.MULTILINE))
    exports = set(vars(solar)["__all__"])
    assert exports <= names, exports - names
