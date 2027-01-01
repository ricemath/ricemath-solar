"""The ratio and integer forms: each form of the list, the limits, and the coverage of the list."""

import csv
import math
from fractions import Fraction
from operator import itemgetter
from pathlib import Path

import pyrmathsolar as solar
import pytest

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")


def rows() -> list[dict[str, str]]:
    """Return the rows of the list of number forms."""
    with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


EXACT = [r for r in rows() if r["ratio"] == "exact"]


def example(row: dict[str, str]) -> list[float]:
    """Return the example values of a row."""
    return [float(a.strip().removesuffix("_f64")) for a in row["example"].split(",")]


def test_coverage_of_the_list() -> None:
    """Each exact form of the list exists here; each other form is named with a reason."""
    section = README.split("## Number types")[1]
    for row in rows():
        name = row["function"]
        if row["ratio"] == "exact":
            assert hasattr(solar, f"{name}_ratio"), name
            assert hasattr(solar, f"{name}_i64"), name
        elif row["ratio"] != "-" or row["integer"] != "-":
            assert f"`{name}`" in section, f"{name}: the page does not say why there is no form"


@pytest.mark.parametrize("row", EXACT, ids=itemgetter("function"))
def test_each_form_against_the_plain_function(row: dict[str, str]) -> None:
    """Each form gives the same value as the plain function."""
    name = row["function"]
    values = example(row)
    plain = getattr(solar, name)(*values)
    exact = getattr(solar, f"{name}_ratio")(*(Fraction(v) for v in values))
    assert isinstance(exact, Fraction)
    assert float(exact) == pytest.approx(plain, rel=1e-12, abs=1e-12)
    assert getattr(solar, f"{name}_ratio")(*values) == plain  # float: the plain form
    whole = [int(v) for v in values]
    if all(float(w) == v for w, v in zip(whole, values, strict=True)):
        by_int = getattr(solar, f"{name}_i64")(*whole)
        assert by_int == getattr(solar, f"{name}_ratio")(*whole)
        assert float(by_int) == pytest.approx(getattr(solar, name)(*map(float, whole)), abs=1e-12)


def test_two_to_the_53_plus_one_is_exact_or_an_error() -> None:
    """The integer 2^53 + 1 is exact, or an error when a float must hold it."""
    big = 2**53 + 1
    assert solar.faiman_temperature_i64(big, 0, 0, 1, 0) == Fraction(big)
    assert solar.faiman_temperature_ratio(big, 0, 0, 1, 0) == Fraction(big)
    with pytest.raises(ValueError, match="float"):
        solar.faiman_temperature_ratio(big, 0, 0, 1, 0.5)  # a float beside it: plain form
    with pytest.raises(ValueError, match="64"):
        solar.faiman_temperature_i64(2**63, 0, 0, 1, 0)


def test_denominator_zero_and_bool() -> None:
    """A zero divisor is an error and a bool is refused."""
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)
    with pytest.raises(solar.SolarError):
        solar.faiman_temperature_i64(1, 0, 0, 0, 0)  # u0 + u1 * wind = 0 divides by zero
    flag = True
    with pytest.raises(TypeError):
        solar.faiman_temperature_ratio(flag, 0, 0, 1, 0)
    with pytest.raises(TypeError):
        solar.faiman_temperature_i64(1, 0, 0, 1, 0.5)  # type: ignore[arg-type]


def test_value_above_the_range_of_f32() -> None:
    """A value above the range of f32 is an error or not finite."""
    try:
        result = solar.faiman_temperature_f32(3.5e38, 25.0, 0.0, 25.0, 6.84)
    except solar.SolarError:
        return
    assert result in (float("inf"), float("-inf")) or math.isnan(result) or abs(result) > 3.4e38
