"""Replay the Perez reference files of tests/data (read in place) through the Python package."""

from pathlib import Path

import pyrmathsolar as solar
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
EPS = {"": 2.0**-52, "_f32": 2.0**-23}


def rows(suffix: str) -> list[list[str]]:
    """Read the reference rows of one precision."""
    lines = (DATA / f"perez_sky_diffuse{suffix}.tsv").read_text().splitlines()
    return [x.split("\t") for x in lines if not x.startswith(("#", "function"))]


def call(row: list[str], suffix: str) -> float:
    """Call the function that the row names."""
    args = [float(v) for v in row[1:9]]
    if row[9] == "-":
        return getattr(solar, "perez_sky_diffuse" + suffix)(*args)
    parts = getattr(solar, "perez_components" + suffix)(*args)
    return (parts.isotropic, parts.circumsolar, parts.horizon)[int(row[9])]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_reference_rows_match_the_oracle(suffix: str) -> None:
    """Given the reference rows, when each is called, then it is within k eps scale."""
    valid = 0
    for row in rows(suffix):
        if row[10] != "-":
            continue
        o, scale, k = (float(v) for v in row[11:14])
        assert abs(call(row, suffix) - o) <= k * EPS[suffix] * scale, row
        valid += 1
    assert valid > 100


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_rows_raise(suffix: str) -> None:
    """Given the invalid reference rows, when each is called, then the matching error is raised."""
    count = 0
    for row in rows(suffix):
        if row[10] == "-":
            continue
        expected = solar.NoValueError if row[10] == "NoValue" else solar.InvalidInputError
        with pytest.raises(expected):
            call(row, suffix)
        count += 1
    assert count > 0


def test_tilt_out_of_range_raises_invalid_input() -> None:
    """Given a negative tilt, when perez_sky_diffuse is called, then InvalidInputError is raised."""
    with pytest.raises(solar.InvalidInputError):
        solar.perez_sky_diffuse(-1, 180, 40, 170, 800, 100, 1367, 1.3)


def test_parts_add_up_to_the_sum() -> None:
    """Given a valid input, when both functions are called, then the parts add up to the sum."""
    args = (30, 180, 40, 170, 800, 100, 1367, 1.3)
    p = solar.perez_components(*args)
    assert abs(p.isotropic + p.circumsolar + p.horizon - solar.perez_sky_diffuse(*args)) < 1e-9
