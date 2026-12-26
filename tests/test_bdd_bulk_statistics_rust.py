"""Scenarios of features/bulk_statistics_rust.feature, one plain pytest test per scenario.

pytest-bdd is not installed in the gate, so each scenario is a plain test (as test_bdd_bulk_docs.py
does); test_feature_matches_scenarios keeps the feature file and this module equal. A scenario
runs the named Rust test of tests/bulk_statistics_rust.rs offline with cargo.
"""

import re
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
FEATURE = Path(__file__).with_name("features") / "bulk_statistics_rust.feature"
BENCH = ROOT / "docs/benchmarks.md"
SCENARIOS = {
    "Summary equals a second pass": "summary_equals_a_second_pass",
    "Zero rows and all rows failed": "zero_rows_and_all_rows_failed",
    "Limits and histogram equal a second pass": "limits_and_histogram_equal_a_second_pass",
    "Chunks keep whole-file row numbers": "chunks_keep_whole_file_row_numbers",
    "Each group has its summary": "each_group_has_its_summary",
    "Four threads with merge": "four_threads_with_merge",
    "Statistics without a stored column": "statistics_without_a_stored_column",
    "Call without statistics is unchanged": "call_without_statistics_is_unchanged",
}


def run_rust_test(name: str) -> str:
    """Run one Rust test of this task offline and return its output; fail if it does not pass."""
    args = ["cargo", "test", "--offline", "--locked", "-j", "2", "--test",
            "bulk_statistics_rust", name, "--", "--exact"]
    done = subprocess.run(args, cwd=ROOT, capture_output=True, text=True, timeout=600, check=False)
    assert done.returncode == 0, done.stdout + done.stderr
    assert f"test {name} ... ok" in done.stdout
    return done.stdout


def test_feature_matches_scenarios() -> None:
    """The feature file has exactly the scenarios of this module."""
    names = re.findall(r"^\s+Scenario: (.+)$", FEATURE.read_text(encoding="utf-8"), re.MULTILINE)
    assert names == list(SCENARIOS)


@pytest.mark.parametrize("scenario", list(SCENARIOS))
def test_scenario(scenario: str) -> None:
    """Each scenario passes when its named Rust test passes."""
    run_rust_test(SCENARIOS[scenario])


def test_benchmark_records_the_slowdown() -> None:
    """The benchmark document says that the call without statistics is not slower than 3 percent."""
    text = BENCH.read_text(encoding="utf-8")
    assert "Bulk call with statistics" in text
    assert "not more than 3 %" in text
