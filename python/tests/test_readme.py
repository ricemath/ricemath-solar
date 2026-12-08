"""Check the README that PyPI shows as the page of the package."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pyrmathsolar as solar

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")


def test_example_prints_the_output_block() -> None:
    """Given the first Python block, when run, then it prints the block that follows it."""
    match = re.search(r"```python\n(.*?)```\n.*?```text\n(.*?)```", README, re.DOTALL)
    assert match is not None, "missing example or output block"
    result = subprocess.run(
        [sys.executable, "-"],
        input=match[1],
        cwd=PYTHON.parent,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stderr == ""
    assert result.stdout == match[2]


def test_project_metadata() -> None:
    """Given pyproject.toml, when read, then it names the README and the four URLs."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text.splitlines()
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])


def test_sections() -> None:
    """Given the README, when read, then the title and the sections are in order."""
    assert README.splitlines()[0] == "# pyrmathsolar"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathsolar" in README


def test_links_are_absolute() -> None:
    """Given the README, when its links are read, then each starts with https://."""
    inline = re.findall(r"\]\(([^)]*)\)", README)
    reference = re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    automatic = re.findall(r"<([a-z]+:[^>\s]*)>", README)
    links = inline + reference + automatic
    assert links
    assert all(link.startswith("https://") for link in links), links


def test_no_repository_work_text() -> None:
    """Given the README, when searched, then no text about the repository work occurs."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        # Case matters: the class name UnknownError holds "ownEr".
        assert text not in README


def test_every_function_is_named() -> None:
    """Given the exports, when compared, then the README names each function without _f32."""
    named = set(re.findall(r"`([a-z_0-9]+)`", README))
    functions = {
        name for name in vars(solar)["__all__"] if name.islower() and not name.endswith("_f32")
    }
    assert functions <= named, functions - named
