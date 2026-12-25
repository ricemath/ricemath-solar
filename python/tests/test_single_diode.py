"""Replay the single-diode reference files through the public Python package."""

from dataclasses import asdict
from pathlib import Path

import pyrmathsolar as solar
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
ARITY = {"desoto_parameters": 10, "current_at_voltage": 6, "voltage_at_current": 6}


def rows(name: str) -> list[list[str]]:
    """Read the data rows of a reference file."""
    lines = (DATA / name).read_text(encoding="utf-8").splitlines()
    return [x.split("\t") for x in lines if not x.startswith(("#", "function"))]


@pytest.mark.parametrize(
    ("file", "suffix"), [("single_diode.tsv", ""), ("single_diode_f32.tsv", "_f32")]
)
def test_replay_matches_reference(file: str, suffix: str) -> None:
    """Given the reference rows, when called, values meet the tolerance and errors are raised."""
    checked = raised = 0
    for col in rows(file):
        function = getattr(solar, col[0] + suffix)
        args = [float(v) for v in col[1 : 1 + ARITY.get(col[0], 5)]]
        if col[11] != "-":
            with pytest.raises(solar.InvalidInputError):
                function(*args)
            raised += 1
            continue
        result = function(*args)
        got = asdict(result)[col[15]] if hasattr(result, "__dataclass_fields__") else result
        expected, tol = float(col[12]), float(col[13])
        assert got == expected or abs(got - expected) <= tol, col
        checked += 1
    assert checked > 100
    assert raised > 0


def test_invalid_input_names_the_position() -> None:
    """Given a NaN voltage, when called, then the error names argument 0."""
    with pytest.raises(solar.InvalidInputError) as caught:
        solar.current_at_voltage(float("nan"), 5.0, 1e-10, 1.5, 0.3, 300.0)
    assert caught.value.position == 0
