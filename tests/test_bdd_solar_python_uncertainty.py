"""Scenarios of features/solar_python_uncertainty.feature, one plain pytest test per scenario.

pytest-bdd is not installed here, so each scenario is a plain test (as python/tests does).
The C library comes from RICEMATH_SOLAR_LIB or target/release; the caller type is
tests/support/lin_uncertain.py. Reference rows come from tests/data/uncertain_reference.tsv.
"""

import ast
import importlib
import inspect
import os
import re
import struct
import sys
import time
import warnings
from pathlib import Path
from typing import Any, cast

import pytest

ROOT = Path(__file__).resolve().parents[1]
os.environ.setdefault("RICEMATH_SOLAR_LIB", str(ROOT / "target/release/libricemath_solar_capi.so"))
sys.path[:0] = [str(ROOT / "python"), str(ROOT / "tests/support")]
solar = importlib.import_module("pyrmathsolar")
Lin = importlib.import_module("lin_uncertain").Lin

START = time.monotonic()
FIELD = {"tilt": "surface_tilt", "azimuth": "surface_azimuth"}


def bits(x: float) -> bytes:
    """Return the IEEE-754 bytes of x, so equality is bit-exact."""
    return struct.pack("<d", x)


def rows() -> list[tuple]:
    """Read the reference rows: name, field, values, sigmas, expected std_dev, id."""
    lines = (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines()[1:]
    out = []
    for line in lines:
        c = line.split("\t")
        v = [float(x) for x in c[2:9] if x != "-"]
        u = [float(x) for x in c[9:16] if x != "-"]
        name, _, field = c[0].partition(".")
        out.append((name, field, v, u, float(c[-1]), c[0] + c[1]))
    return out


def call(name: str, values: list, tail: tuple = ()) -> object:
    """Call the named binding function with the values and the plain tail."""
    return getattr(solar, name)(*values, *tail)


def pick(result: object, name: str, field: str) -> object:
    """Select one field of a multi-field result, or the result itself."""
    if not field:
        return result
    attr = FIELD.get(field, field)
    if name == "tracker_surface" or not hasattr(result, field):
        return getattr(result, attr)
    return getattr(result, field)


@pytest.mark.parametrize("row", rows(), ids=lambda r: r[5])
def test_scalar_uncertainty(row: tuple) -> None:
    """Given uncertain scalar arguments, when each function runs, then bits and std_dev match."""
    name, field, v, u, expected, _ = row
    tail = (True,) if name == "tracker_rotation" else ()
    plain = pick(call(name, v, tail), name, field)
    atoms = [Lin.atom(x, s) for x, s in zip(v, u, strict=True)]
    got = cast("Any", pick(call(name, atoms, tail), name, field))
    assert bits(got.nominal) == bits(cast("float", plain))
    assert got.std_dev == pytest.approx(expected, rel=1e-9, abs=1e-12)
    # mixed: the first input uncertain, the others plain numbers
    mixed = cast("Any", pick(call(name, [atoms[0], *v[1:]], tail), name, field))
    assert bits(mixed.nominal) == bits(cast("float", plain))


def test_plain_python_compatibility() -> None:
    """Given plain numbers, when functions run, then results are unchanged, nothing imported."""
    assert "pyrmathuncertain" not in sys.modules
    r = solar.faiman_temperature(800.0, 25.0, 2.0, 25.0, 6.0)
    assert type(r) is float
    assert bits(r) == bits(solar.faiman_temperature.__wrapped__(800.0, 25.0, 2.0, 25.0, 6.0))
    assert list(inspect.signature(solar.erbs).parameters) == ["ghi", "zenith", "dni_extra"]
    with pytest.raises(solar.InvalidInputError):
        solar.relative_air_mass(-5.0)
    with pytest.raises((TypeError, Exception)) as info:
        solar.relative_air_mass("x")
    assert not isinstance(info.value, solar.SolarError)


def test_correlation_across_calls() -> None:
    """Given a reused input, when results are subtracted or combined, then derivatives combine."""
    x = Lin.atom(800.0, 5.0)
    args = (25.0, 2.0, 25.0, 6.0)
    a, b = solar.faiman_temperature(x, *args), solar.faiman_temperature(x * 2.0, *args)
    assert (a - a).std_dev == 0.0
    assert (a - b).std_dev == pytest.approx(5.0 / 37.0, rel=1e-9)  # b = f(2x): slope 2g, g - 2g
    g = 1.0 / 37.0
    assert (a + a).std_dev == pytest.approx(2 * g * 5.0, rel=1e-9)
    # correlations from before the call survive: a is x-linked, so a - g*(x - x.nominal) is exact
    assert (a - (x - x.nominal) * g).std_dev == pytest.approx(0.0, abs=1e-12)
    # linked inputs: poa and temp_air are one atom; covariance reaches _propagate
    t = Lin.atom(25.0, 1.0)
    linked = solar.faiman_temperature(t * 1.0, t, 2.0, 25.0, 6.0)  # poa = t, temp_air = t
    assert linked.std_dev == pytest.approx(abs(g + 1.0) * 1.0, rel=1e-9)
    # the caller type's covariance method is asked for the linked pair (x[i], x[j])
    calls = []

    class Spy(Lin):
        def _covariance(self, other: object) -> float:
            calls.append(other)
            return 0.0

    first, second = Spy.atom(800.0, 5.0), Spy.atom(25.0, 1.0)
    solar.faiman_temperature(first, second, 2.0, 25.0, 6.0)
    assert calls, "covariance was not supplied to _propagate"
    # a type without covariance still gets the exact result from its own operators
    t2 = Lin.atom(25.0, 1.0, covariant=False)
    exact = solar.faiman_temperature(t2, t2, 2.0, 25.0, 6.0)
    assert exact.std_dev == pytest.approx(g + 1.0, rel=1e-9)


def test_propagation_diagnostics() -> None:
    """Given limits and jumps, when bound, then warnings, None fields and error classes follow."""
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        solar.relative_air_mass(Lin.atom(90.0, 1.0))
    assert any(issubclass(w.category, solar.NearLimitWarning) for w in seen)
    assert issubclass(solar.NearLimitWarning, UserWarning)
    assert "zenith" in str(seen[0].message)
    r = solar.tracker_surface(Lin.atom(0.2, 1.0), 10.0, 180.0)
    assert r.surface_azimuth is None
    assert r.surface_tilt.std_dev > 0
    assert "unavailable" in r.unavailable["surface_azimuth"]  # the C note text is the reason
    assert "surface_azimuth unavailable" in str(r)
    with pytest.raises(solar.NoValueError):
        solar.erbs_diffuse_fraction(Lin.atom(0.22, 0.01))

    class Bad:
        nominal, std_dev = 800.0, -1.0

    with pytest.raises(solar.InvalidInputError) as info:
        solar.faiman_temperature(Bad(), 25.0, 2.0, 25.0, 6.0)
    assert info.value.name == "std_dev"
    zero = solar.faiman_temperature(Lin(800.0), 25.0, 2.0, 25.0, 6.0)
    assert zero.std_dev == 0.0


def test_batch_and_typing_contracts() -> None:
    """Given uncertain array elements and stubs, then TypeError and plain-first overloads."""
    with pytest.raises(TypeError, match="uncertain elements are not accepted"):
        solar.sapm_iam(30.0, [Lin.atom(1.0, 0.1)] * 6)
    with pytest.raises(TypeError, match="no uncertain form"):
        solar.julian_day(2000, 1, Lin.atom(1.0, 0.1))
    tree = ast.parse((ROOT / "python/pyrmathsolar/__init__.pyi").read_text())
    defs = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == "erbs"]
    assert len(defs) == 2
    first, second = (d.args.args[0].annotation for d in defs)
    assert first is not None
    assert second is not None
    assert ast.unparse(first) == "float"
    assert "U" in ast.unparse(second)
    assert all(ast.unparse(d.decorator_list[0]) == "overload" for d in defs)


def test_fixed_guardrails() -> None:
    """Given the child, when validated, then tests are fast and nothing reads a board or logs."""
    assert time.monotonic() - START < 60
    text = (ROOT / "python/pyrmathsolar/_uncertain.py").read_text()
    assert not re.search(r"\bopen\(|requests|urllib|sqlite|\.log\b", text)
    assert "import pyrmathuncertain" not in text
    assert "from pyrmathuncertain" not in text


def test_python_gate() -> None:
    """Given the head, when the stub generator checks, then generated outputs are current."""
    sys.path.insert(0, str(ROOT / "tools"))
    generator = importlib.import_module("gen_python_uncertain_stubs")
    stubs = generator.STUBS.read_text(encoding="utf-8")
    assert generator.build(stubs) == stubs, "stubs stale"
    feature = (ROOT / "tests/features/solar_python_uncertainty.feature").read_text()
    names = set(re.findall(r"Scenario: (.+)", feature))
    tests = set(re.findall(r"^def test_(\w+)", Path(__file__).read_text(), re.MULTILINE))
    assert {n.lower().replace(" ", "_") for n in names} <= tests
