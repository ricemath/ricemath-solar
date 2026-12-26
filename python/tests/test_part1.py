"""Given native Rust results, verify ctypes values, signatures, loading and errors."""

import ast
import ctypes as ct
import inspect
import os
import re
import struct
import subprocess
import sys
from dataclasses import FrozenInstanceError, astuple
from pathlib import Path

import pyrmathsolar as solar
import pytest
from pyrmathsolar import _errors, _native
from pyrmathsolar._functions import FUNCTIONS

ROOT = Path(__file__).resolve().parents[2]
NAMES = re.findall(r'c"(\w+)"', (ROOT / "wasm/src/lib.rs").read_text().split("];", 1)[0])


def cases() -> list:
    """Select this row from one run of Rust core results, written as hex bit patterns."""
    path = Path(os.environ["RICEMATH_SOLAR_RESULTS"])
    groups = {}
    for line in path.read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, kind, number, label, args, values, status, field = line.split("\t")
        name = NAMES[int(number)] + ("_f32" if kind == "f32" else "")
        if name not in {row[0][9:] for row in FUNCTIONS}:
            continue
        key = (name, status == "0")
        groups.setdefault(key, {})[args] = (
            name,
            [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in args.split(",")],
            values,
            int(status),
            field,
            label,
        )
    for row in FUNCTIONS:
        if row[0][9:].removesuffix("_f32") not in NAMES or row[0][9:].startswith(
            ("airmass_kasten1966", "disc")
        ):
            continue  # No shared replay row: test_single_diode.py and test_disc.py cover it.
        assert len(groups.get((row[0][9:], True), {})) >= 2, row[0]
    selected = []
    for group in groups.values():
        entries = list(group.values())
        selected.extend([entries[0], entries[len(entries) // 2]])
    return selected


@pytest.mark.parametrize("case", cases())
def test_native_bits_and_errors(case: tuple) -> None:
    """Given Rust inputs, when called, then bits or per-call errors match native results."""
    name, args, values, status, field, label = case
    function = getattr(solar, name)
    if name.removesuffix("_f32") == "tracker_rotation":
        args[-1] = bool(args[-1])
    if status:
        with pytest.raises(solar.SolarError) as caught:
            function(*args)
        error = caught.value
        row = next(r for r in FUNCTIONS if r[0][9:] == name)
        detail, result = _native.ErrorDetail(), row[2][-2]._type_()
        code = getattr(_native.LIB, row[0])(*args, ct.byref(result), ct.byref(detail))
        assert error.status == code == status, label
        assert error.name == detail.field.decode() == ("" if field == "-" else field)
        assert error.reason == detail.reason.decode()
        assert error.position == ((status >> 8) - 1 if status >= 256 else None)
        assert isinstance(error, ValueError if status & 255 == 1 else ArithmeticError)
        return
    result = function(*args)
    actual = astuple(result) if hasattr(result, "__dataclass_fields__") else (result,)
    expected = [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in values.split(",")]
    # Rust serializes promoted f32 as f64; pack back to f32 to compare the original bits.
    fmt = "<f" if name.endswith("_f32") else "<d"
    assert [struct.pack(fmt, v) for v in actual] == [struct.pack(fmt, v) for v in expected], label


def test_interface() -> None:
    """Given declarations, when inspected, then exports, signatures and version agree."""
    stub = ast.parse((ROOT / "python/pyrmathsolar/__init__.pyi").read_text())
    declared = {
        node.name: node for node in stub.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    imports = {
        a.asname or a.name for n in stub.body if isinstance(n, ast.ImportFrom) for a in n.names
    }
    assert set(solar.__all__) <= declared.keys() | imports
    assert len(FUNCTIONS) == 80
    for row in FUNCTIONS:
        name = row[0][9:]
        function = getattr(solar, name)
        parameters = list(inspect.signature(function).parameters)
        assert parameters == [a.arg for a in declared[name].args.args] == list(row[1][:-2])
        assert function.__name__ == name
        assert function.__doc__
        signature = inspect.signature(function)
        assert function.__annotations__ == {
            **{n: p.annotation for n, p in signature.parameters.items()},
            "return": signature.return_annotation,
        }
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)[1]
    assert solar.__version__ == version
    with pytest.raises(FrozenInstanceError):
        solar.Components(1, 2, 3).ghi = 4
    with pytest.raises(TypeError):
        solar.haurwitz_ghi()
    assert solar.haurwitz_ghi(zenith=30) == solar.haurwitz_ghi(30)


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then the exception names both paths."""
    missing = tmp_path / "missing.so"
    env = os.environ | {"RICEMATH_SOLAR_LIB": str(missing)}
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathsolar"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(missing) in result.stderr
    assert str(ROOT / "target/release") in result.stderr


@pytest.mark.parametrize("kind", range(1, 6))
def test_error_kinds_and_numbers(kind: int) -> None:
    """Given flagged details, when checked, then only valid numbers are exposed."""
    detail = _native.ErrorDetail(set=9, expected=7, found=8, expected_value=0.5)
    with pytest.raises(solar.SolarError) as caught:
        _errors.check(kind, detail)
    error = caught.value
    assert error.kind == solar.ErrorKind(kind)
    assert error.kind_name == _native.LIB.rm_solar_error_kind_name(kind).decode()
    assert error.position is None
    assert error.expected == 7
    assert error.expected_value == 0.5
    assert error.found is None
    assert error.index is None
    assert error.found_value is None
