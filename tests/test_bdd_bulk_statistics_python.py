"""Scenarios of features/bulk_statistics_python.feature, one plain pytest test per scenario.

pytest-bdd is not installed in the gate, so each scenario is a plain test (as
test_bdd_bulk_statistics_rust.py does); test_feature_matches_scenarios keeps the feature file and
this module equal. The C library comes from RICEMATH_SOLAR_LIB or target/release. The checks
compare the library statistics with a second pass over the stored results.
"""

import contextlib
import importlib
import io
import math
import os
import re
import runpy
import sys
import tempfile
import threading
from array import array
from operator import itemgetter
from pathlib import Path
from typing import Any, Protocol

import pytest

ROOT = Path(__file__).resolve().parents[1]
os.environ.setdefault("RICEMATH_SOLAR_LIB", str(ROOT / "target/release/libricemath_solar_capi.so"))
sys.path.insert(0, str(ROOT / "python"))
p = importlib.import_module("pyrmathsolar")

FEATURE = Path(__file__).with_name("features") / "bulk_statistics_python.feature"
GUIDE = ROOT / "docs/guide/bulk-data.md"
SCENARIOS = [
    "Python summary equals a second pass",
    "Statistics only",
    "Call without statistics is unchanged",
    "Chunks keep whole-file row numbers",
    "Limits, histogram and groups in Python",
    "Four threads with merge",
    "Zero rows and all rows failed",
    "Guide example runs",
]


class Summary(Protocol):
    """The fields of the summary object that the checks read."""

    count: int
    failed: int
    mean: float
    std_dev: float
    min: float | None
    min_row: int
    max: float | None
    max_row: int


NAME = "ross_temperature"
CONST = [[20.0], [45.0]]


def column(rows: int, bad: tuple[int, ...] = ()) -> list[float]:
    """Return irradiance values; a negative value is a failed row."""
    return [-1.0 if r in bad else 100.0 + (r * 37) % 900 for r in range(rows)]


def run_batch(ghi: list[float], **kw: object) -> tuple[array, array, Any]:
    """Run call_batch on a column; return (results, status, statistics)."""
    out, status = array("d", [0.0] * len(ghi)), array("i", [0] * len(ghi))
    cols = [array("d", ghi), *(array("d", c) for c in CONST)]
    stats = p.call_batch(NAME, cols, [out], status, **kw)
    return out, status, stats


def second_pass(out: array, status: array, first: int = 0) -> dict[str, Any]:
    """Return the summary of the stored results, calculated in Python."""
    good = [(v, first + r) for r, (v, s) in enumerate(zip(out, status, strict=True)) if s == 0]
    vals = [v for v, _ in good]
    mean = math.fsum(vals) / len(vals) if vals else math.nan
    var = math.fsum((v - mean) ** 2 for v in vals) / (len(vals) - 1) if len(vals) > 1 else math.nan
    lo = min(good, key=itemgetter(0, 1), default=None)
    hi = max(good, key=lambda g: (g[0], -g[1]), default=None)
    std = math.sqrt(var) if vals and len(vals) > 1 else math.nan
    return {
        "count": len(vals),
        "failed": len(out) - len(vals),
        "mean": mean,
        "std": std,
        "min": lo,
        "max": hi,
    }


def check_summary(s: Summary, ref: dict[str, Any]) -> None:
    """Check the summary equals the second pass (mean within 1e-9 relative)."""
    assert (s.count, s.failed) == (ref["count"], ref["failed"])
    if ref["count"]:
        assert s.mean == pytest.approx(ref["mean"], rel=1e-9)
        assert (s.min, s.min_row) == ref["min"]
        assert (s.max, s.max_row) == ref["max"]
    else:
        assert s.min is None
        assert s.max is None
    if ref["count"] > 1:
        assert s.std_dev == pytest.approx(ref["std"], rel=1e-9)


def test_feature_matches_scenarios() -> None:
    """The feature file has exactly the scenarios of this module."""
    names = re.findall(r"^\s+Scenario: (.+)$", FEATURE.read_text(encoding="utf-8"), re.MULTILINE)
    assert names == SCENARIOS


def test_python_summary_equals_a_second_pass() -> None:
    """Summary with failed rows equals a second pass; call_array and call_batch agree."""
    ghi = column(500, bad=(3, 77, 499))
    out, status, stats = run_batch(ghi, summary=True)
    ref = second_pass(out, status)
    assert ref["failed"] == 3
    check_summary(stats.summary, ref)
    np = pytest.importorskip("numpy")
    (res,), st, stats2 = p.call_array(NAME, [np.array(ghi), [20.0], [45.0]], summary=True)
    check_summary(stats2.summary, second_pass(res, st))
    assert stats2.summary.count == stats.summary.count


def test_statistics_only() -> None:
    """values=False makes no result array and gives the same statistics."""
    np = pytest.importorskip("numpy")
    args = [np.array(column(300, bad=(5,))), [20.0], [45.0]]
    full = p.call_array(NAME, args, summary=True)
    only = p.call_array(NAME, args, summary=True, values=False)
    assert only[0] == ()
    a, b = full[2].summary, only[2].summary
    assert (a.count, a.failed, a.min, a.min_row, a.max, a.max_row) == (
        b.count, b.failed, b.min, b.min_row, b.max, b.max_row)  # fmt: skip
    assert a.mean == b.mean


def test_call_without_statistics_is_unchanged() -> None:
    """No statistics keyword: the same return types and bits as the plain function."""
    np = pytest.importorskip("numpy")
    ghi = column(50, bad=(4,))
    out, status, stats = run_batch(ghi)
    assert stats is None
    res = p.call_array(NAME, [np.array(ghi), [20.0], [45.0]])
    assert len(res) == 2
    assert isinstance(res[0], tuple)
    assert res[0][0].tobytes() == out.tobytes()
    assert list(res[1]) == list(status)
    assert out[0] == p.ross_temperature(ghi[0], 20.0, 45.0)


def test_chunks_keep_whole_file_row_numbers() -> None:
    """Statistics continued over chunks name the row in the whole file."""
    ghi = column(1000, bad=(10,))
    whole = run_batch(ghi, summary=True)[2].summary
    stats: Any = None
    for first in range(0, 1000, 256):
        _, _, stats = run_batch(ghi[first : first + 256], summary=True, first_row=first,
                                statistics=stats)  # fmt: skip
    s = stats.summary
    assert (s.count, s.failed, s.max_row, s.max, s.min_row, s.min) == (
        whole.count, whole.failed, whole.max_row, whole.max, whole.min_row, whole.min)  # fmt: skip
    assert s.max_row >= 256
    assert s.mean == pytest.approx(whole.mean, rel=1e-9)


def test_limits_histogram_and_groups_in_python() -> None:
    """Limits, bins and group summaries equal a second pass over the stored results."""
    rows = 400
    ghi = column(rows, bad=(8, 9))
    ids = [r % 3 for r in range(rows)]
    out, status, stats = run_batch(ghi, limits=[30.0, 40.0], histogram=(25.0, 55.0, 6),
                                   groups=ids, summary=True)  # fmt: skip
    good = [(r, v) for r, (v, s) in enumerate(zip(out, status, strict=True)) if s == 0]
    for limit, below, above in stats.limits:
        assert below == sum(v < limit for _, v in good)
        assert above == sum(v >= limit for _, v in good)
    h = stats.histogram
    width = 30.0 / 6
    for b in range(6):
        lo = 25.0 + b * width
        assert h["counts"][b] == sum(lo <= v < lo + width for _, v in good)
    assert h["below"] == sum(v < 25.0 for _, v in good)
    assert h["above"] == sum(v >= 55.0 for _, v in good)
    for g, gs in enumerate(stats.groups):
        sub_o = array("d", [out[r] for r in range(rows) if ids[r] == g])
        sub_s = array("i", [status[r] for r in range(rows) if ids[r] == g])
        assert (gs.count, gs.failed) == (
            sum(1 for s in sub_s if s == 0), sum(1 for s in sub_s if s != 0))  # fmt: skip
        assert gs.mean == pytest.approx(second_pass(sub_o, sub_s)["mean"], rel=1e-9)


def test_four_threads_with_merge() -> None:
    """Four threads, merged, equal one call (mean and deviation within 1e-9 relative)."""
    rows = 2000
    ghi = column(rows, bad=(100, 1500))
    whole = run_batch(ghi, summary=True)[2].summary
    parts: list[Any] = [None] * 4

    def work(k: int) -> None:
        first = k * 500
        parts[k] = run_batch(ghi[first : first + 500], summary=True, first_row=first)[2]

    threads = [threading.Thread(target=work, args=(k,)) for k in range(4)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    total = parts[0]
    for other in parts[1:]:
        total.merge(other)
    s = total.summary
    assert (s.count, s.failed, s.min, s.min_row, s.max, s.max_row) == (
        whole.count, whole.failed, whole.min, whole.min_row, whole.max, whole.max_row)  # fmt: skip
    assert s.mean == pytest.approx(whole.mean, rel=1e-9)
    assert s.std_dev == pytest.approx(whole.std_dev, rel=1e-9)


def test_zero_rows_and_all_rows_failed() -> None:
    """Zero rows and all failed rows raise no error."""
    s = run_batch([], summary=True)[2].summary
    assert (s.count, s.failed) == (0, 0)
    assert s.min is None
    s = run_batch([-1.0] * 7, summary=True)[2].summary
    assert (s.count, s.failed) == (0, 7)
    assert s.max_row is None


def test_guide_example_runs() -> None:
    """The statistics example of the guide runs and prints what the guide shows."""
    text = GUIDE.read_text(encoding="utf-8")
    m = re.search(r"<!-- example: statistics -->\n```python\n(.*?)```", text, re.DOTALL)
    assert m
    assert "prints `2 1 0 2`" in text
    with tempfile.TemporaryDirectory() as tmp:
        script = Path(tmp) / "guide_example.py"
        script.write_text(m.group(1), encoding="utf-8")
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            runpy.run_path(str(script), run_name="__main__")
    assert buf.getvalue().strip() == "2 1 0 2"
