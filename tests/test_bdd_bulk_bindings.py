"""Scenarios of features/bulk_bindings.feature, one plain pytest test per scenario.

pytest-bdd is not installed in the gate, so each scenario is a plain test (as python/tests does);
test_feature_lists_every_scenario keeps the feature file and this module equal. The table of
functions is the Rust table: the names come from the C function that finds an id, never from a
second list. The C library comes from RICEMATH_SOLAR_LIB or target/release.
"""

import ctypes as ct
import importlib
import importlib.machinery
import importlib.util
import inspect
import itertools
import math
import os
import re
import shutil
import struct
import sys
import threading
from array import array
from collections.abc import Callable, Mapping
from pathlib import Path
from types import ModuleType

import pytest

ROOT = Path(__file__).resolve().parents[1]
os.environ.setdefault("RICEMATH_SOLAR_LIB", str(ROOT / "target/release/libricemath_solar_capi.so"))
sys.path[:0] = [str(ROOT / "python")]
solar = importlib.import_module("pyrmathsolar")
bulk = importlib.import_module("pyrmathsolar._bulk")
names_module = importlib.import_module("pyrmathsolar._names")
native_lib = importlib.import_module("pyrmathsolar._native")
FEATURE = Path(__file__).with_name("features") / "bulk_bindings.feature"
GRID = (0.0, 0.3, 1.0, 20.0, 45.0, 60.0, 90.0, 500.0, 1000.0, -5.0)
SCENARIOS = {
    "Every table function has the bits of the plain call in C and Python": "test_every_function",
    "One bad row does not stop the call in C and Python": "test_one_bad_row",
    "C finds the id from the name": "test_c_finds_the_id",
    "Python without NumPy": "test_python_without_numpy",
    "call_array takes lists, NumPy arrays and pandas columns": "test_call_array_forms",
    "The interpreter lock is released": "test_the_lock_is_released",
    "Four Python threads give the result of one call": "test_four_threads",
    "Edge cases": "test_edge_cases",
}


def bits(x: float) -> bytes:
    """Return the IEEE-754 bytes of x, so equality is bit-exact."""
    return struct.pack("<d", x)


def spawn(argv: tuple[str, ...], env: Mapping[str, str]) -> int:
    """Run argv in the repository root, wait for it and return its exit code."""
    chdir = getattr(os, "POSIX_SPAWN_CHDIR", None)
    actions = [(chdir, str(ROOT))] if chdir is not None else []
    pid = os.posix_spawn(argv[0], list(argv), dict(env), file_actions=actions)
    return os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1])


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Build python/pyo3 with cargo (offline) and import it as the compiled module."""
    cargo = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
    target = ROOT / "target" / "pyo3"
    manifest = str(ROOT / "python" / "pyo3" / "Cargo.toml")
    locked = ("--locked",) if (ROOT / "python/pyo3/Cargo.lock").is_file() else ()
    command = (cargo, "build", "--offline", *locked, "-j", "2", "--manifest-path", manifest)
    assert spawn((*command, "--target-dir", str(target)), os.environ) == 0
    library = target / "debug" / "lib_native_pyo3.so"
    name = "pyrmathsolar._native_pyo3"
    loader = importlib.machinery.ExtensionFileLoader(name, str(library))
    spec = importlib.util.spec_from_file_location(name, library, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    loader.exec_module(module)
    return module


def table() -> list[tuple[str, int, int]]:
    """Return (name, id, number of inputs) of each function of the Rust table."""
    out = []
    for name in names_module.FUNCTION_NAMES:
        if name.endswith("_f32"):
            continue
        try:
            number = bulk.bulk_function_id(name)
        except ValueError:
            continue
        inputs = len(inspect.signature(getattr(solar, name)).parameters)
        out.append((name, number, inputs))
    return out


def column(k: int, rows: int) -> list[float]:
    """Return a column of `rows` numbers for input k, from a fixed pattern."""
    return [GRID[(r * 3 + k * 7 + r // 10) % len(GRID)] for r in range(rows)]


def c_call(number: int, rows: int, cols: list, out: array, status: array) -> int:
    """Call the C export directly: the arrays are the C arrays."""
    lib = native_lib.LIB
    code = ct.c_double
    call = lib.rm_solar_bulk_call
    call.argtypes = [ct.c_uint32, ct.c_uint64] + [ct.c_void_p] * 5
    call.restype = ct.c_int32
    held = [(code * len(c)).from_buffer(c) for c in cols]
    pointers = (ct.c_void_p * len(held))(*(ct.addressof(h) for h in held))
    lengths = (ct.c_uint64 * len(held))(*(len(c) for c in cols))
    results = (ct.c_void_p * 1)(ct.addressof((code * len(out)).from_buffer(out)) if rows else None)
    codes = (ct.c_int32 * rows).from_buffer(status) if rows else None
    return call(number, rows, pointers, lengths, results, codes, None)


def forms(native: ModuleType) -> dict:
    """Return the three forms of a bulk call: call(number, rows, columns, out, status)."""

    def c_form(number: int, rows: int, cols: list, out: array, status: array) -> None:
        assert c_call(number, rows, cols, out, status) == 0

    def py_form(batch: Callable[..., None]) -> Callable[..., None]:
        return lambda number, _rows, cols, out, status: batch(number, cols, [out], status)

    return {"c": c_form, "ctypes": py_form(bulk.call_batch), "compiled": py_form(native.call_batch)}


def plain(name: str, row: list[float]) -> tuple[float, int]:
    """Return the plain call of the Python layer: (value, status code of Rust)."""
    try:
        value = getattr(solar, name)(*row)
    except solar.InvalidInputError:
        return math.nan, 1
    except solar.NoValueError:
        return math.nan, 2
    return value, 0


def test_feature_lists_every_scenario() -> None:
    """Given the feature file, when it is read, then each scenario has its test here."""
    text = FEATURE.read_text(encoding="utf-8")
    names = re.findall(r"^\s*Scenario: (.+?)\s*$", text, re.MULTILINE)
    assert sorted(names) == sorted(SCENARIOS)
    for test in SCENARIOS.values():
        assert callable(globals()[test])


def test_every_function(native: ModuleType) -> None:
    """Given every function of the table, when it runs in bulk, then each row has the plain bits."""
    functions = table()
    assert len(functions) >= 10
    for name, number, n_in in functions:
        cols = [column(k, 37) for k in range(n_in)]
        for form, call in forms(native).items():
            out, status = array("d", [0.0] * 37), array("i", [-1] * 37)
            call(number, 37, [array("d", c) for c in cols], out, status)
            for r in range(37):
                value, code = plain(name, [c[r] for c in cols])
                assert status[r] == code, (name, form, r)
                assert bits(out[r]) == bits(value) or (math.isnan(value) and math.isnan(out[r]))


def test_one_bad_row(native: ModuleType) -> None:
    """Given one bad row, then it has NaN and the Rust code, and the other rows are unchanged."""
    number = bulk.bulk_function_id("ross_temperature")
    ghi = [800.0, -1.0, 400.0]
    for form, call in forms(native).items():
        out, status = array("d", [0.0] * 3), array("i", [9] * 3)
        call(number, 3, [array("d", ghi), array("d", [20.0]), array("d", [45.0])], out, status)
        assert list(status) == [0, 1, 0], form
        assert math.isnan(out[1])
        for r in (0, 2):
            assert bits(out[r]) == bits(solar.ross_temperature(ghi[r], 20.0, 45.0)), form


def test_c_finds_the_id(native: ModuleType) -> None:
    """Given each name and one unknown name, then the C function gives the id or the error."""
    lib = native_lib.LIB
    find = lib.rm_solar_bulk_function_id
    find.argtypes = [ct.c_char_p, ct.POINTER(ct.c_uint32), ct.c_void_p]
    find.restype = ct.c_int32
    ids = []
    for name, number, _ in table():
        found = ct.c_uint32(0)
        assert find(name.encode(), ct.byref(found), None) == 0
        assert found.value == number == native.bulk_function_id(name)
        ids.append(number)
    assert len(set(ids)) == len(ids)
    found = ct.c_uint32(77)
    assert find(b"no_such_function", ct.byref(found), None) == 1
    assert found.value == 77
    assert find(None, ct.byref(found), None) == 3


NO_NUMPY = """
import sys
sys.modules["numpy"] = None
sys.modules["pandas"] = None
from array import array
import pyrmathsolar as p
out, status = array("d", [0.0]), array("i", [0])
cols = [array("d", [800.0]), array("d", [20.0]), array("d", [45.0])]
p.call_batch("ross_temperature", cols, [out], status)
assert status[0] == 0 and out[0] == p.ross_temperature(800.0, 20.0, 45.0)
try:
    p.call_array("ross_temperature", [[800.0], [20.0], [45.0]])
except ImportError as error:
    assert "pyrmathsolar[numpy]" in str(error), error
else:
    raise SystemExit("no ImportError")
"""


def test_python_without_numpy() -> None:
    """Given Python without NumPy, then call_batch works and call_array names the extra."""
    env = {**os.environ, "PYTHONPATH": str(ROOT / "python")}
    assert spawn((sys.executable, "-c", NO_NUMPY), env) == 0


def optional(module: str, missing: list[str], label: str) -> ModuleType | None:
    """Import an optional module, or note in `missing` that its part is skipped."""
    try:
        return importlib.import_module(module)
    except ImportError:
        missing.append(label)
        return None


def counting(batch: Callable[..., None], calls: list[int]) -> Callable[..., None]:
    """Return a bulk call that counts each call into the library."""

    def run(*args: object) -> None:
        calls.append(1)
        batch(*args)

    return run


def test_call_array_forms(native: ModuleType) -> None:
    """Given the same rows in three forms, then call_array gives equal bits in one library call."""
    missing = []
    rows = [[800.0, -1.0, 400.0, 0.0], [20.0], [45.0]]
    np = optional("numpy", missing, "NumPy")
    pd = optional("pandas", missing, "pandas")
    if np is None:
        pytest.skip("skipped the NumPy and pandas parts: NumPy is not installed")
    for batch in (bulk.call_batch, native.call_batch):
        calls: list[int] = []
        call_array = bulk.make_call_array(counting(batch, calls))
        inputs = {"list": rows, "numpy": [np.array(c) for c in rows]}
        if pd is not None:
            inputs["pandas"] = [pd.Series(c) for c in rows]
        results = []
        for kind, value in inputs.items():
            calls.clear()
            (out,), status = call_array("ross_temperature", value)
            assert calls == [1], kind
            results.append((out.tobytes(), status.tobytes()))
        assert len(set(results)) == 1
        assert list(status)[:3] == [0, 1, 0]
    if missing:
        pytest.skip(f"skipped the {' and '.join(missing)} part: not installed")


def test_the_lock_is_released(native: ModuleType) -> None:
    """Given a long call on one thread, then a counting thread advances before the call ends."""
    number = bulk.bulk_function_id("disc")
    rows = 1_500_000
    cols = [array("d", column(k, rows)) for k in range(4)]
    for form, batch in (("ctypes", bulk.call_batch), ("compiled", native.call_batch)):
        out, status = array("d", bytes(8 * rows)), array("i", bytes(4 * rows))
        counter, stop, seen = [0], threading.Event(), {}

        def count(counter: list[int] = counter, stop: threading.Event = stop) -> None:
            while not stop.is_set():
                counter[0] += 1

        thread = threading.Thread(target=count)
        thread.start()
        while counter[0] == 0:
            pass
        original = sys.getswitchinterval()
        sys.setswitchinterval(0.05)  # the main thread keeps the lock for long if it never leaves
        try:
            before = counter[0]
            batch(number, cols, [out], status)
            seen["during"] = counter[0] - before
        finally:
            sys.setswitchinterval(original)
            stop.set()
            thread.join()
        assert seen["during"] > 0, form


def test_four_threads(native: ModuleType) -> None:
    """Given the rows cut in four parts on four threads, then the join equals one call."""
    number = bulk.bulk_function_id("disc")
    rows = 4001
    cols = [array("d", column(k, rows)) for k in range(4)]
    for batch in (bulk.call_batch, native.call_batch):
        whole, whole_status = array("d", bytes(8 * rows)), array("i", bytes(4 * rows))
        batch(number, cols, [whole], whole_status)
        out, status = array("d", bytes(8 * rows)), array("i", bytes(4 * rows))
        cuts = [0, 1000, 2000, 3000, rows]

        def part(a: int, b: int, batch: Callable[..., None] = batch, out: array = out,
                 status: array = status) -> None:
            views = [memoryview(c)[a:b] for c in cols]
            batch(number, views, [memoryview(out)[a:b]], memoryview(status)[a:b])

        threads = [threading.Thread(target=part, args=ab) for ab in itertools.pairwise(cuts)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        assert out.tobytes() == whole.tobytes()
        assert status.tobytes() == whole_status.tobytes()


def test_edge_cases(native: ModuleType) -> None:
    """Given the edge cases, then nothing is written and the documented error is raised."""
    number = bulk.bulk_function_id("ross_temperature")
    for batch in (bulk.call_batch, native.call_batch):
        batch(number, [array("d"), array("d"), array("d")], [array("d")], array("i"))  # zero rows
        good = [array("d", [1.0, 2.0]), array("d", [20.0]), array("d", [45.0])]
        with pytest.raises(ValueError, match="unknown"):
            batch("no_such_function", good, [array("d", [0.0, 0.0])], array("i", [0, 0]))
        out, status = array("d", [7.0, 7.0]), array("i", [7, 7])
        with pytest.raises(TypeError):
            batch(number, [array("i", [1, 2]), *good[1:]], [out], status)
        with pytest.raises(TypeError, match="read-only"):
            batch(number, good, [memoryview(bytes(16)).cast("d")], status)
        with pytest.raises(ValueError, match=r"bulk call failed|input|length|arrays"):
            batch(number, good[:2], [out], status)
        assert list(out) == [7.0, 7.0]
        assert list(status) == [7, 7]
    assert c_call(99999, 0, [], array("d"), array("i")) == 1
