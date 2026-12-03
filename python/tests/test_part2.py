"""Given Rust core results, verify the remaining Python bindings and C error details."""

import ast
import ctypes as ct
import inspect
import os
import re
import struct
from dataclasses import astuple
from pathlib import Path

import pytest
import ricemath_solar as solar
from ricemath_solar._functions import PART2_FUNCTIONS, _arguments
from ricemath_solar._native import LIB, ErrorDetail

ROOT = Path(__file__).resolve().parents[2]
NAMES = re.findall(r'c"(\w+)"', (ROOT / "wasm/src/lib.rs").read_text().split("];", 1)[0])
ROWS = {row[0][9:]: row for row in PART2_FUNCTIONS}


def cases() -> list:
    """Read hex bits from one Rust core run; choose two distinct valid inputs per export."""
    groups = {}
    for line in Path(os.environ["RICEMATH_SOLAR_RESULTS"]).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, kind, number, label, args, values, status, field = line.split("\t")
        name = NAMES[int(number)] + ("_f32" if kind == "f32" else "")
        if name not in ROWS:
            continue
        groups.setdefault((name, status == "0"), {})[args] = (
            name,
            [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in args.split(",")],
            values,
            int(status),
            field,
            label,
        )
    for name in ROWS:
        assert len(groups.get((name, True), {})) >= 2, name
    return [entry for group in groups.values() for entry in list(group.values())[:2]]


def arguments(name: str, args: list) -> list:
    """Map the independent Rust replay's flat arguments to the public Python objects."""
    base = name.removesuffix("_f32")
    if base == "julian_day":
        return [int(args[0]), int(args[1]), args[2]]
    if base == "spa_topocentric":
        return [solar.Geocentric(*args[:11]), solar.Site(*args[11:])]
    if base in {"solar_position", "sun_rise_transit_set"}:
        return [*args[:2], solar.Site(*args[2:])]
    if base == "sapm_iam":
        return [args[0], args[1:]]
    if base == "table_iam":
        middle = 1 + (len(args) - 1) // 2
        return [args[0], args[1:middle], args[middle:]]
    return args


@pytest.mark.parametrize("case", cases())
def test_native_bits_and_errors(case: tuple) -> None:
    """Given Rust inputs, when Python calls C, then results or per-call details agree."""
    name, args, values, status, field, label = case
    args = arguments(name, args)
    function, row = getattr(solar, name), ROWS[name]
    if status:
        detail, result = ErrorDetail(), row[2][-2]._type_()
        bound = inspect.signature(function).bind(*args)
        code = getattr(LIB, row[0])(
            *_arguments(row, bound.arguments), ct.byref(result), ct.byref(detail)
        )
        error_type = solar.InvalidInputError if status & 255 == 1 else solar.NoValueError
        with pytest.raises(error_type) as caught:
            function(*args)
        error = caught.value
        assert error.status == code == detail.code, label
        assert error.name == detail.field.decode() == ("" if field == "-" else field)
        assert error.reason == detail.reason.decode()
        assert error.position == ((code >> 8) - 1 if code >= 256 else None)
        return
    result = function(*args)
    actual = astuple(result) if hasattr(result, "__dataclass_fields__") else (result,)
    expected = [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in values.split(",")]
    # Rust promotes f32 results to f64; pack back to f32 to compare their original bits.
    fmt = "<f" if name.endswith("_f32") else "<d"
    assert [struct.pack(fmt, v) for v in actual] == [struct.pack(fmt, v) for v in expected], label
    assert (
        function(**dict(zip(inspect.signature(function).parameters, args, strict=True))) == result
    )


def test_interface() -> None:
    """Given type stubs, when inspected, then all 23 functions and their twins match."""
    stub = ast.parse((ROOT / "python/ricemath_solar/__init__.pyi").read_text())
    declared = {n.name: n for n in stub.body if isinstance(n, ast.FunctionDef)}
    assert len(ROWS) == 40
    for name in ROWS:
        parameters = list(inspect.signature(getattr(solar, name)).parameters)
        assert parameters == [a.arg for a in declared[name].args.args]
        assert name in solar.__all__


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_array_boundaries(suffix: str) -> None:
    """Given malformed arrays, when called, then lengths and knots are checked safely."""
    sapm, table = getattr(solar, "sapm_iam" + suffix), getattr(solar, "table_iam" + suffix)
    with pytest.raises(ValueError, match="six coefficients"):
        sapm(20, [1])
    for angles, values, name, position in [
        ([], [], "angles", 1),
        ([0, 90], [1], "values", 3),
        ([0, 0], [1, 0], "angles", 1),
    ]:
        with pytest.raises(solar.InvalidInputError) as caught:
            table(20, angles, values)
        assert (caught.value.name, caught.value.position) == (name, position)
    assert table(0, [0, 90], [1, 0]) == 1
    assert table(90, [0, 90], [1, 0]) == 0
