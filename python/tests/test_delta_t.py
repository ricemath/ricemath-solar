"""Delta-T reference values, invalid years and both Python implementations."""

import inspect
import re
import struct
from pathlib import Path
from types import ModuleType

import pyrmathsolar as solar
import pytest
import test_bdd_pyo3_package
from pyrmathsolar import _functions

ROOT = Path(__file__).resolve().parents[2]
native = test_bdd_pyo3_package.native


def check_reference(module: ModuleType) -> None:
    """Given independent rows, when evaluated, then O/X bounds and error fields agree."""
    function = module.delta_t
    rows = 0
    for line in (ROOT / "tests/data/delta_t.tsv").read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        columns = line.split("\t")
        year = float(columns[2])
        if columns[12] != "-":
            with pytest.raises(module.InvalidInputError) as caught:
                function(year)
            assert (caught.value.status, caught.value.name) == (257, "year")
            continue
        actual = function(year)
        expected, scale, k, other = map(float, (columns[13], columns[15], columns[16], columns[17]))
        bound = k * 2**-52 * scale
        assert abs(actual - expected) <= bound, year
        assert abs(actual - other) <= bound + abs(other - expected), year
        rows += 1
    assert rows > 100


def check_f32(module: ModuleType) -> None:
    """Given the Rust test's f32 years, when called, then rounding and errors agree."""
    single = module.delta_t_f32
    double = module.delta_t
    for year in (-1000.0, 0.0, 1700.0, 1950.5, 2000.0, 2024.5, 2100.0, 3000.0):
        actual, expected = single(year), double(year)
        assert abs(actual - expected) <= 1e-4 * (1 + abs(expected)), year
        assert actual == struct.unpack("f", struct.pack("f", actual))[0]
    for year in (-2001.0, 6001.0, float("nan"), float("inf"), -float("inf")):
        with pytest.raises(module.InvalidInputError) as caught:
            single(year)
        assert (caught.value.status, caught.value.name) == (257, "year")


def test_ctypes_reference_and_f32() -> None:
    """Given ctypes calls, when evaluated, then reference values and invalid years agree."""
    # Exceptions live in the public package for the ctypes implementation.
    check_reference(solar)
    check_f32(solar)


def test_pyo3_reference_and_f32(native: ModuleType) -> None:
    """Given pyo3 calls, when evaluated, then both precisions agree with ctypes."""
    check_reference(native)
    check_f32(native)
    for name in ("delta_t", "delta_t_f32"):
        compiled, ctypes = getattr(native, name), getattr(_functions, name)
        assert inspect.signature(compiled) == inspect.signature(ctypes).replace(
            parameters=[
                p.replace(annotation=inspect.Parameter.empty)
                for p in inspect.signature(ctypes).parameters.values()
            ],
            return_annotation=inspect.Signature.empty,
        )
        for year in (-2000.0, 0.0, 1700.0, 2024.5, 6000.0):
            assert struct.pack("d", compiled(year)) == struct.pack("d", ctypes(year))


def test_documented_example() -> None:
    """Given the documented plain calls, when run, then each output block agrees."""
    pattern = (
        r"```python\n(import pyrmathsolar as solar\n"
        r'\n?print\(f"\{solar.delta_t\(2000.0\):.2f\}"\)\n)'
        r"```\n\nOutput:\n\n```text\n([^`]+)```"
    )
    for page in (ROOT / "docs/python.md", ROOT / "python/README.md"):
        match = re.search(pattern, page.read_text())
        assert match is not None, page
        assert f"{solar.delta_t(2000.0):.2f}\n" == match[2]
