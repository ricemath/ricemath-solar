"""Replay the DISC reference files of tests/data through the public Python package."""

import struct
from pathlib import Path

import pyrmathsolar as solar
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"


def number(text: str) -> float:
    """Read one reference number."""
    return float(text)


def rows(name: str) -> list[list[str]]:
    """Read the data rows of one reference file."""
    lines = (DATA / name).read_text().splitlines()
    skip = ("#", "function\t")
    return [x.split("\t") for x in lines if not x.startswith(skip)]


@pytest.mark.parametrize("name", ["disc.tsv", "disc_f32.tsv"])
def test_reference_rows_agree(name: str) -> None:
    """Given the DISC reference rows, when replayed, then results are inside the tolerance."""
    single = name.endswith("_f32.tsv")
    eps = struct.unpack("f", struct.pack("I", 0x34000000))[0] if single else 2.0**-52
    suffix = "_f32" if single else ""
    count = invalid = 0
    for c in rows(name):
        args = [number(t) for t in c[2:12] if t != "-"]
        call = getattr(solar, c[0] + suffix)
        if c[12] != "-":
            with pytest.raises(solar.InvalidInputError):
                call(*args)
            invalid += 1
        else:
            assert abs(call(*args) - number(c[13])) <= number(c[16]) * eps * number(c[15]), c
        count += 1
    assert count > 100
    assert invalid > 0


def test_invalid_input() -> None:
    """Given a zenith of 90 degrees, when disc runs, then it raises InvalidInputError."""
    with pytest.raises(solar.InvalidInputError):
        solar.disc(500.0, 90.0, 1361.0, 1.0)
