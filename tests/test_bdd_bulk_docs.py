"""Scenarios of features/bulk_docs.feature, one plain pytest test per scenario.

pytest-bdd is not installed in the gate, so each scenario is a plain test (as
test_bdd_bulk_bindings.py does); test_feature_matches_scenarios keeps the feature file and this
module equal. The checks are functions of a text or a path, so the edge cases run on copies.
"""

import json
import os
import re
import socket
import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
FEATURE = Path(__file__).with_name("features") / "bulk_docs.feature"
GUIDE = ROOT / "docs/guide/bulk-data.md"
BENCH = ROOT / "docs/benchmarks.md"
FACTS = ROOT / "docs/bulk-facts.json"
SITE = "https://github.com/ricemath/ricemath-solar/blob/main/"
EXAMPLES = ("one-column", "constant-input", "failed-rows", "large-file-chunks", "threads")
LANGUAGES = {"rust", "c", "python"}
PAGES = (
    ROOT / "docs/pages/functions.md",
    ROOT / "README.md",
    ROOT / "docs/c-api.md",
    ROOT / "docs/python.md",
    ROOT / "python/README.md",
)
SCENARIOS = {
    "The gate runs every guide example": "test_guide_examples",
    "A failed guide example stops the gate": "test_failed_example",
    "The benchmark table is complete": "test_benchmark_table",
    "The benchmark command runs": "test_benchmark_command",
    "The bulk facts agree with the code": "test_facts_agree",
    "The check finds a wrong count": "test_wrong_count",
    "The user pages link to the guide": "test_pages_link",
}


def environment() -> dict[str, str]:
    """Return the environment for an example: the package and the C library of this checkout."""
    lib = os.environ.get("RICEMATH_SOLAR_LIB", str(ROOT / "target/release/libricemath_solar_capi.so"))
    return {
        **os.environ,
        "PYTHONPATH": str(ROOT / "python"),
        "PYTHONDONTWRITEBYTECODE": "1",
        "RICEMATH_SOLAR_LIB": lib,
    }


def examples(text: str) -> dict[str, str]:
    """Return the named python examples of a guide: `<!-- example: name -->` and a python block."""
    pattern = r"<!-- example: ([a-z-]+) -->\n```python\n(.*?)```"
    return {m.group(1): m.group(2) for m in re.finditer(pattern, text, re.DOTALL)}


def check_examples(text: str) -> list[str]:
    """Run every example of the guide text; return the problems, each one naming the example."""
    found = examples(text)
    problems = [f"example missing: {name}" for name in EXAMPLES if name not in found]
    for name, code in found.items():
        done = subprocess.run(
            [sys.executable, "-I", "-c", code],
            env=environment(), capture_output=True, text=True, check=False, timeout=50,
        )
        if done.returncode != 0:
            problems.append(f"example failed: {name}: {done.stderr.strip()[-200:]}")
    return problems


def code_count() -> int:
    """Return the number of rows of the Rust table, counted in src/bulk.rs."""
    source = (ROOT / "src/bulk.rs").read_text(encoding="utf-8")
    return len(re.findall(r"^    row!\(", source, re.MULTILINE))


def code_languages() -> set[str]:
    """Return the languages that have a bulk call, found from their files."""
    found = set()
    if "pub fn call_batch" in (ROOT / "src/bulk.rs").read_text(encoding="utf-8"):
        found.add("rust")
    if list((ROOT / "capi/include").glob("*bulk*.h")):
        found.add("c")
    if "def call_batch" in (ROOT / "python/pyrmathsolar/_bulk.py").read_text(encoding="utf-8"):
        found.add("python")
    return found


def check_facts(text: str) -> list[str]:
    """Compare the facts file text with the code; return the problems, each one naming a value."""
    facts = json.loads(text)
    problems = []
    if facts.get("functions_with_bulk_call") != code_count():
        problems.append(f"functions_with_bulk_call is not {code_count()}")
    if set(facts.get("languages", [])) != code_languages():
        problems.append(f"languages is not {sorted(code_languages())}")
    keys = ("function", "rows", "python_loop_ns_per_row", "bulk_call_ns_per_row", "rust_loop_ns_per_row")
    measured = facts.get("measurements") or []
    if not measured:
        problems.append("measurements is empty")
    for row in measured:
        problems += [f"measurements: {k} is missing" for k in keys if k not in row]
        problems += [f"measurements: {k} is not a positive number"
                     for k in keys[2:] if not isinstance(row.get(k), (int, float)) or row[k] <= 0]
    if socket.gethostname().lower() in text.lower():
        problems.append("the file has the name of a machine")
    return problems


def bulk_table(text: str) -> dict[int, list[float]]:
    """Return {rows: [python loop, bulk call, rust loop]} of the bulk table of benchmarks.md."""
    out = {}
    for line in text.splitlines():
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) == 5 and cells[0] == "ross_temperature" and cells[1].isdigit():
            out[int(cells[1])] = [float(c) for c in cells[2:]]
    return out


def test_feature_matches_scenarios() -> None:
    """Given the feature file, when it is read, then each scenario has its test here."""
    text = FEATURE.read_text(encoding="utf-8")
    listed = {m.group(1) for m in re.finditer(r"^\s*Scenario: (.+?)\s*$", text, re.MULTILINE)}
    assert listed == set(SCENARIOS)
    assert all(callable(globals().get(test)) for test in SCENARIOS.values())


def test_guide_examples() -> None:
    """Given the guide, when the gate runs its examples, then all five are present and pass."""
    assert check_examples(GUIDE.read_text(encoding="utf-8")) == []


def test_failed_example() -> None:
    """Given a guide copy with a wrong result, when the check runs, then it names the example."""
    text = GUIDE.read_text(encoding="utf-8")
    broken = text.replace("assert list(status) == [0, 1, 0]", "assert list(status) == [0, 0, 0]", 1)
    assert broken != text
    problems = check_examples(broken)
    assert len(problems) == 1
    assert problems[0].startswith("example failed: failed-rows")


def test_benchmark_table() -> None:
    """Given benchmarks.md, when the bulk table is read, then it is complete with the command."""
    text = BENCH.read_text(encoding="utf-8")
    table = bulk_table(text)
    assert set(table) >= {1000, 100000}
    assert all(v > 0 for row in table.values() for v in row)
    assert "python3 tools/bench/bulk_bench.py --rows 1000" in text
    assert "python3 tools/bench/bulk_bench.py --rows 100000" in text


def test_benchmark_command() -> None:
    """Given the command with 50 rows, when it runs, then it exits 0 and prints three numbers."""
    command = [sys.executable, "-I", str(ROOT / "tools/bench/bulk_bench.py"), "--rows", "50"]
    done = subprocess.run(command, env=environment(), cwd=ROOT, capture_output=True, text=True,
                          check=False, timeout=55)
    assert done.returncode == 0, done.stderr[-300:]
    parts = done.stdout.split()
    assert parts[0] == "ross_temperature" and parts[1] == "50"
    assert len(parts) == 5
    assert all(float(p) > 0 for p in parts[2:])


def test_facts_agree() -> None:
    """Given the facts file, when it is compared with the code, then there is no problem."""
    text = FACTS.read_text(encoding="utf-8")
    assert check_facts(text) == []
    assert {m["rows"] for m in json.loads(text)["measurements"]} >= {1000, 100000}
    table = bulk_table(BENCH.read_text(encoding="utf-8"))
    for m in json.loads(text)["measurements"]:
        assert table[m["rows"]] == [m["python_loop_ns_per_row"], m["bulk_call_ns_per_row"],
                                    m["rust_loop_ns_per_row"]]


def test_wrong_count() -> None:
    """Given facts with a wrong count or a missing language, then the check names the value."""
    facts = json.loads(FACTS.read_text(encoding="utf-8"))
    wrong = {**facts, "functions_with_bulk_call": facts["functions_with_bulk_call"] + 1}
    problems = check_facts(json.dumps(wrong))
    assert len(problems) == 1 and problems[0].startswith("functions_with_bulk_call")
    short = {**facts, "languages": ["rust", "c"]}
    problems = check_facts(json.dumps(short))
    assert len(problems) == 1 and problems[0].startswith("languages")
    named = {**facts, "note": socket.gethostname()}
    assert any("machine" in p for p in check_facts(json.dumps(named)))


@pytest.mark.parametrize("page", PAGES, ids=lambda p: str(p.relative_to(ROOT)))
def test_pages_link(page: Path) -> None:
    """Given a user page, when it is read, then it names the bulk call and links to the guide."""
    text = page.read_text(encoding="utf-8")
    assert "call_batch" in text or "bulk call" in text
    targets = []
    for target in re.findall(r"\]\(([^)\s]*bulk-data\.md)\)", text):
        local = ROOT / target.removeprefix(SITE) if target.startswith(SITE) else page.parent / target
        targets.append(local.resolve())
    assert targets, f"{page} has no link to the guide"
    assert all(t == GUIDE.resolve() and t.is_file() for t in targets)
