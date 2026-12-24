"""Scenarios of features/pyo3_parity.feature: the pyo3 functions against the ctypes layer.

pytest-bdd is not installed in the gate, so each scenario is one plain pytest test with the
scenario name; test_feature_lists_every_scenario keeps the feature file and this module equal.
"""

import ast
import importlib
import inspect
import re
import sys
import threading
import time
from array import array
from pathlib import Path
from types import ModuleType

import pytest
import test_bdd_pyo3_package
from pyrmathsolar import _errors, _functions
from pyrmathsolar._names import FUNCTION_NAMES
from test_bdd_pyo3_package import CLASSES

FEATURE = Path(__file__).with_name("features") / "pyo3_parity.feature"
STUBS = Path(__file__).resolve().parents[1] / "pyrmathsolar" / "__init__.pyi"
SCENARIOS = {
    "public names and signatures match": "test_public_names_and_signatures_match",
    "f64 and f32 forms match": "test_f64_and_f32_forms_match",
    "buffer protocol inputs": "test_buffer_protocol_inputs",
    "bad buffer inputs raise the same errors": "test_bad_buffer_inputs_raise_the_same_errors",
    "GIL is released around pure math": "test_gil_is_released_around_pure_math",
    "import switch": "test_import_switch",
    "stubs match": "test_stubs_match",
}
# pytest finds the fixture by its module attribute name.
native = test_bdd_pyo3_package.native
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position", "expected", "found")


def shape(function: object) -> list[tuple]:
    """Return the parameter names, kinds and defaults of a function."""
    parameters = inspect.signature(function).parameters.values()  # type: ignore[arg-type]
    return [(p.name, p.kind, p.default) for p in parameters]


# The exception classes that a call can raise; the class is the compared outcome.
RAISED: tuple[type[Exception], ...] = (
    ArithmeticError,
    BufferError,
    LookupError,
    RuntimeError,
    TypeError,
    ValueError,
)


def outcome(function: object, *args: object, solar: type[Exception] = _errors.SolarError) -> tuple:
    """Return the result of a call, or the class name and the fields of its exception."""
    caught_classes: tuple[type[Exception], ...] = (solar, *RAISED)
    try:
        return ("ok", function(*args))  # type: ignore[operator]
    except _errors.SolarError as error:
        return ("solar", type(error).__name__, tuple(getattr(error, f) for f in FIELDS))
    except caught_classes as error:
        caught = [c.__name__ for c in type(error).__mro__]
        if "SolarError" in caught:
            return ("solar", caught[0], tuple(getattr(error, f) for f in FIELDS))
        return ("other", caught[0])


def same(native: ModuleType, name: str, *args: object) -> None:
    """Check that both layers give the same outcome for one call."""
    left, right = (
        outcome(getattr(_functions, name), *args),
        outcome(getattr(native, name), *args, solar=native.SolarError),
    )
    if left[0] == "ok" and right[0] == "ok":
        assert tuple(vars(left[1]).values()) if hasattr(left[1], "__dict__") else True
        left_value = vars(left[1]) if hasattr(left[1], "__dict__") else left[1]
        right_value = vars(right[1]) if hasattr(right[1], "__dict__") else right[1]
        assert left_value == right_value, (name, args)
    else:
        assert left == right, (name, args)


def test_feature_lists_every_scenario() -> None:
    """Given the feature file, when it is read, then each scenario has its test here."""
    text = FEATURE.read_text(encoding="utf-8")
    names = re.findall(r"^\s*Scenario: (.+?)\s*$", text, re.MULTILINE)
    assert sorted(names) == sorted(SCENARIOS)
    for test in SCENARIOS.values():
        assert callable(globals()[test])


def test_public_names_and_signatures_match(native: ModuleType) -> None:
    """Given both layers, when names are compared, then signatures and error classes match."""
    for name in FUNCTION_NAMES:
        assert shape(getattr(_functions, name)) == shape(getattr(native, name)), name
    for name in CLASSES:
        ctypes_mro = [c.__name__ for c in getattr(_errors, name).__mro__]
        assert [c.__name__ for c in getattr(native, name).__mro__] == ctypes_mro
    with pytest.raises(native.InvalidInputError) as caught:
        native.relative_air_mass(float("nan"))
    same(native, "relative_air_mass", float("nan"))
    assert caught.value.position == 0


def test_f64_and_f32_forms_match(native: ModuleType) -> None:
    """Given the f64 and f32 forms of the ctypes layer, then pyo3 has the same forms."""
    public = {n for n in dir(native) if not n.startswith("_") and callable(getattr(native, n))}
    forms = {n for n in FUNCTION_NAMES if n.endswith("_f32")}
    assert forms == {n for n in public if n.endswith("_f32")}
    for name in forms:
        assert name.removesuffix("_f32") in public
    same(native, "erbs_f32", 700.0, 40.0, 1361.0)
    same(native, "tracker_surface_f32", 10.0, 0.0, 180.0)


def test_buffer_protocol_inputs(native: ModuleType) -> None:
    """Given bytes-like, array.array and memoryview inputs, then both layers agree."""
    angles, values = [0.0, 30.0, 60.0, 90.0], [1.0, 0.99, 0.9, 0.0]
    for make in (list, lambda v: array("d", v), lambda v: memoryview(array("d", v))):
        same(native, "table_iam", 45.0, make(angles), make(values))
        same(native, "sapm_iam", 30.0, make([1.0, 0.0, 0.0, 0.0, 0.0, 0.0]))
    for make in (lambda v: array("f", v), lambda v: memoryview(array("f", v))):
        same(native, "table_iam_f32", 45.0, make(angles), make(values))
    same(native, "table_iam", 45.0, bytes([0, 30, 60, 90]), bytearray([1, 1, 1, 0]))
    result = native.table_iam(45.0, array("d", angles), memoryview(array("d", values)))
    assert result == _functions.table_iam(45.0, angles, values)


def test_bad_buffer_inputs_raise_the_same_errors(native: ModuleType) -> None:
    """Given bad buffers, when each layer is called, then the outcomes are the same."""
    angles, values = array("d", [0.0, 30.0, 60.0, 90.0]), array("d", [1.0, 0.99, 0.9, 0.0])
    cases = [
        ("table_iam", 45.0, array("d"), array("d")),
        ("table_iam", 45.0, b"", values),
        ("table_iam", 45.0, angles, array("d", [1.0, 0.5])),
        ("table_iam", 45.0, memoryview(array("d", [0.0, 9.0] * 4))[::2], values),
        ("table_iam", 45.0, memoryview(array("d", [*angles, *angles]))[::2], values),
        ("table_iam", 45.0, array("i", [0, 30, 60, 90]), values),
        ("table_iam", 45.0, array("f", angles), values),
        ("table_iam", 45.0, ["a", "b"], values),
        ("table_iam_f32", 45.0, angles, array("f", values)),
        ("sapm_iam", 30.0, array("d", [1.0] * 5)),
        ("sapm_iam", 30.0, array("d")),
        ("sapm_iam", 30.0, [1.0, 0.0, 0.0, 0.0, 0.0, float("nan")]),
        ("sapm_iam_f32", 30.0, memoryview(array("f", [1.0] * 7))),
    ]
    for name, *args in cases:
        same(native, name, *args)


def test_gil_is_released_around_pure_math(native: ModuleType) -> None:
    """Given a long call, when a second thread runs, then it makes progress during the call."""
    size = 4_000_000
    # Strictly increasing angles inside [0, 90], as table_iam requires.
    angles = array("d", (90.0 * i / (size - 1) for i in range(size)))
    values = array("d", [1.0]) * size
    counter, stop = [0], threading.Event()

    def spin() -> None:
        while not stop.is_set():
            counter[0] += 1
            time.sleep(0.0001)

    worker = threading.Thread(target=spin)
    worker.start()
    try:
        progress = 0
        for _ in range(3):
            before = counter[0]
            native.table_iam(45.0, angles, values)
            progress += counter[0] - before
    finally:
        stop.set()
        worker.join()
    assert progress >= 3


def test_import_switch(native: ModuleType) -> None:
    """Given pyo3 present or blocked, when pyrmathsolar is imported, then the source follows."""
    saved = {k: sys.modules[k] for k in ("pyrmathsolar", "pyrmathsolar._native_pyo3")}
    try:
        del sys.modules["pyrmathsolar"]
        package = importlib.import_module("pyrmathsolar")
        assert (
            package.erbs.__wrapped__ is native.erbs
        )  # the uncertain wrapper keeps the plain function
        assert package.SolarError is native.SolarError
        del sys.modules["pyrmathsolar"]
        sys.modules["pyrmathsolar._native_pyo3"] = None  # type: ignore[assignment]
        package = importlib.import_module("pyrmathsolar")
        assert package.erbs.__wrapped__ is _functions.erbs
        assert package.SolarError is _errors.SolarError
        assert sorted(package.__all__) == sorted(set(package.__all__))
    finally:
        sys.modules.update(saved)


def test_stubs_match(native: ModuleType) -> None:
    """Given the .pyi stubs, when compared with pyo3, then each name has a matching stub."""
    tree = ast.parse(STUBS.read_text(encoding="utf-8"))
    stubs = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    for name in FUNCTION_NAMES:
        assert name in stubs, name
        stub = stubs[name].args
        assert not stub.defaults, name
        assert not stub.kwonlyargs, name
        assert stub.vararg is None, name
        params = [p.name for p in inspect.signature(getattr(native, name)).parameters.values()]
        assert [a.arg for a in stub.args] == params, name
