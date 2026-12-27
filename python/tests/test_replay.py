"""Replay every Rust fixture record through the public Python package."""

import inspect
import os
import re
import struct
import zipfile
from collections.abc import Callable
from dataclasses import astuple, dataclass, is_dataclass, replace
from pathlib import Path

import pyrmathsolar as solar
import pytest
from pyrmathsolar import _errors, _functions
from pyrmathsolar._names import FUNCTION_NAMES

# Each entry identifies the public function and its integer argument positions.
FUNCTIONS = {
    "delta_t": (solar.delta_t, ()),
    "julian_day": (solar.julian_day, (0, 1)),
    "unix_to_julian_day": (solar.unix_to_julian_day, ()),
    "spa_geocentric": (solar.spa_geocentric, ()),
    "spa_topocentric": (solar.spa_topocentric, ()),
    "solar_position": (solar.solar_position, ()),
    "cos_angle_of_incidence": (solar.cos_angle_of_incidence, ()),
    "relative_air_mass": (solar.relative_air_mass, ()),
    "absolute_air_mass": (solar.absolute_air_mass, ()),
    "extraterrestrial_irradiance": (solar.extraterrestrial_irradiance, ()),
    "haurwitz_ghi": (solar.haurwitz_ghi, ()),
    "ineichen_perez": (solar.ineichen_perez, ()),
    "clearness_index": (solar.clearness_index, ()),
    "erbs_diffuse_fraction": (solar.erbs_diffuse_fraction, ()),
    "erbs": (solar.erbs, ()),
    "isotropic_sky_diffuse": (solar.isotropic_sky_diffuse, ()),
    "ground_diffuse": (solar.ground_diffuse, ()),
    "beam_component": (solar.beam_component, ()),
    "hay_davies_sky_diffuse": (solar.hay_davies_sky_diffuse, ()),
    "ashrae_iam": (solar.ashrae_iam, ()),
    "martin_ruiz_iam": (solar.martin_ruiz_iam, ()),
    "physical_iam": (solar.physical_iam, ()),
    "sandia_module_temperature": (solar.sandia_module_temperature, ()),
    "sandia_cell_temperature": (solar.sandia_cell_temperature, ()),
    "faiman_temperature": (solar.faiman_temperature, ()),
    "pvsyst_temperature": (solar.pvsyst_temperature, ()),
    "ross_temperature": (solar.ross_temperature, ()),
    "noct_simple_temperature": (solar.noct_simple_temperature, ()),
    "generic_linear_temperature": (solar.generic_linear_temperature, ()),
    "boland_diffuse_fraction": (solar.boland_diffuse_fraction, ()),
    "boland": (solar.boland, ()),
    "orgill_hollands_diffuse_fraction": (solar.orgill_hollands_diffuse_fraction, ()),
    "orgill_hollands": (solar.orgill_hollands, ()),
    "closure_dni": (solar.closure_dni, ()),
    "closure_ghi": (solar.closure_ghi, ()),
    "closure_dhi": (solar.closure_dhi, ()),
    "clearsky_index": (solar.clearsky_index, ()),
    "tracker_ideal_rotation": (solar.tracker_ideal_rotation, ()),
    "tracker_rotation": (solar.tracker_rotation, (6,)),
    "tracker_surface": (solar.tracker_surface, ()),
    "profile_angle": (solar.profile_angle, ()),
    "masking_angle": (solar.masking_angle, ()),
    "row_shaded_fraction": (solar.row_shaded_fraction, ()),
    "masked_sky_view_factor": (solar.masked_sky_view_factor, ()),
    "schlick_iam": (solar.schlick_iam, ()),
    "sapm_iam": (solar.sapm_iam, ()),
    "table_iam": (solar.table_iam, ()),
    "sun_rise_transit_set": (solar.sun_rise_transit_set, ()),
    "hour_angle": (solar.hour_angle, ()),
    "analytic_sun_position": (solar.analytic_sun_position, ()),
    "sunset_hour_angle": (solar.sunset_hour_angle, ()),
    "daily_extraterrestrial_horizontal": (solar.daily_extraterrestrial_horizontal, ()),
    "reindl_sky_diffuse": (solar.reindl_sky_diffuse, ()),
    "klucher_sky_diffuse": (solar.klucher_sky_diffuse, ()),
    "king_sky_diffuse": (solar.king_sky_diffuse, ()),
    "desoto_parameters": (solar.desoto_parameters, ()),
    "current_at_voltage": (solar.current_at_voltage, ()),
    "voltage_at_current": (solar.voltage_at_current, ()),
    "open_circuit_voltage": (solar.open_circuit_voltage, ()),
    "short_circuit_current": (solar.short_circuit_current, ()),
    "max_power_point": (solar.max_power_point, ()),
}
ROOT = Path(__file__).resolve().parents[2]
# The index is the function number of the stream, so the list keeps every name.
# The Perez functions have their own replay files (test_perez.py), not the shared fixture rows.
# The DISC functions have their own replay file (test_disc.py), not the shared fixture rows.
OWN_REPLAY = {"airmass_kasten1966", "disc_kn", "disc", "panel_energy_day"}
_LIB = (ROOT / "wasm/src/lib.rs").read_text().split("];", 1)[0]
NAMES = re.findall(r'c"(\w+)"', _LIB)


def numbers(text: str) -> list[float]:
    """Decode the stream's f64 bits, including promoted f32 values."""
    if text == "-":
        return []
    values = text.split(",")
    assert all(re.fullmatch(r"[0-9a-f]{16}", value) for value in values), text
    return [struct.unpack(">d", bytes.fromhex(value))[0] for value in values]


@dataclass(frozen=True)
class Record:
    """One independent Rust result, reusable by concurrent replay tests."""

    kind: str
    name: str
    case: str
    args: str
    expected: str
    status: int
    field: str


def read_records() -> tuple[list[Record], int]:
    """Require a complete result stream and reject malformed or trailing records."""
    path = os.environ.get("RICEMATH_SOLAR_RESULTS")
    assert path, "RICEMATH_SOLAR_RESULTS must name the Rust fixture_results.tsv"
    records = []
    end = None
    skipped = 0
    for line in Path(path).read_text().splitlines():
        assert end is None, "data after END"
        if line.startswith("END "):
            end = int(line.removeprefix("END "))
            continue
        columns = line.split("\t")
        assert len(columns) == 8, f"expected eight record columns: {line}"
        tag, kind, number, case, args, expected, status, field = columns
        assert tag == "R", tag
        assert kind in {"f32", "f64"}, kind
        index = int(number)
        assert 0 <= index < len(NAMES), f"unknown function number: {number}"
        if NAMES[index].startswith("perez_") or NAMES[index] in OWN_REPLAY:
            skipped += 1  # The Perez functions have their own tests.
            continue
        records.append(Record(kind, NAMES[index], case, args, expected, int(status), field))
    assert end is not None, "missing END record"
    end -= skipped
    assert records, "empty fixture stream"
    return records, end


def arguments(record: Record) -> tuple[Callable, list]:
    """Adapt the flat Rust arguments to the public Python signature."""
    function, integers = FUNCTIONS[record.name]
    args = numbers(record.args)
    for index in integers:
        args[index] = int(args[index])
    if record.name == "tracker_rotation":
        args[-1] = bool(args[-1])
    if record.name == "spa_topocentric":
        args = [solar.Geocentric(*args[:11]), solar.Site(*args[11:])]
    elif record.name in {"solar_position", "sun_rise_transit_set"}:
        args = [*args[:2], solar.Site(*args[2:])]
    elif record.name == "sapm_iam":
        args = [args[0], args[1:]]
    elif record.name == "table_iam":
        middle = 1 + (len(args) - 1) // 2
        args = [args[0], args[1:middle], args[middle:]]
    if record.kind == "f32":
        function = getattr(solar, function.__name__ + "_f32")
    return function, args


def expected_status(record: Record) -> int:
    """Translate the stream's logical argument position to the documented C parameter position.

    The Rust stream reports the invalid `values` array of `table_iam` at logical position 2;
    the C function reports it at position 3, after the length parameter of the `angles` array.
    """
    if record.name == "table_iam" and record.status == 0x301 and record.field == "values":
        return 0x401
    return record.status


def compare_call(record: Record) -> str | None:
    """Compare one call's bits, status and detail field; return a diagnostic on mismatch."""
    function, args = arguments(record)
    actual, status, field = "-", 0, "-"
    try:
        result = function(*args)
        values = (
            astuple(result) if is_dataclass(result) and not isinstance(result, type) else (result,)
        )
        actual = ",".join(struct.pack(">d", value).hex() for value in values) or "-"
    except solar.SolarError as error:
        status, field = error.status, error.name or "-"
    if (actual, status, field) != (
        record.expected,
        expected_status(record),
        record.field,
    ):
        return (
            f"{record.kind} {record.name} {record.case}: "
            f"{actual}/{status}/{field} != {record.expected}/{record.status}/{record.field}"
        )
    return None


def test_fixture_rows_replay() -> None:
    """Given Rust records, when replayed, then every result bit, status and field agrees."""
    records, _ = read_records()
    differences = 0
    examples = []
    for record in records:
        difference = compare_call(record)
        if difference is not None:
            differences += 1
            if len(examples) < 10:
                examples.append(difference)
    translated = sum(expected_status(record) != record.status for record in records)
    print(f"translated rows: {translated}")
    assert differences == 0, f"{differences} replay differences:\n" + "\n".join(examples)


def test_replay_backend() -> None:
    """Given RICEMATH_SOLAR_REQUIRE_PYO3=1, when replaying, then the calls go through pyo3."""
    backend = vars(solar)["_backend"]
    if os.environ.get("RICEMATH_SOLAR_REQUIRE_PYO3") != "1":
        assert backend is None or backend.__name__ == "pyrmathsolar._native_pyo3"
        return
    assert backend is not None, "pyrmathsolar fell back to the ctypes layer"
    assert backend.__name__ == "pyrmathsolar._native_pyo3", backend.__name__
    for name, (function, _) in FUNCTIONS.items():
        assert getattr(function, "__wrapped__", function) is getattr(backend, name), name


def test_every_function_covered() -> None:
    """Given the stream, when counted, then every function is mapped and END agrees."""
    records, end = read_records()
    assert len(records) == end, f"{len(records)} R records != END {end}"
    shared = {n for n in NAMES if not n.startswith("perez_") and n not in OWN_REPLAY}
    assert shared == set(FUNCTIONS)
    assert {record.name for record in records} == set(FUNCTIONS)


def test_missing_results(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no result path, when reading, then fail with the variable's name."""
    monkeypatch.delenv("RICEMATH_SOLAR_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_SOLAR_RESULTS"):
        read_records()


@pytest.mark.parametrize("kind", ["f32", "f64"])
def test_comparison_rejects_differences(kind: str) -> None:
    """Given changed expectations, when compared, then bits, status and field fail."""
    records, _ = read_records()
    success = next(record for record in records if record.kind == kind and record.status == 0)
    failure = next(record for record in records if record.kind == kind and record.status != 0)
    # Flip one bit of an actual result; the reference values remain generator-owned.
    changed = f"{int(success.expected[:16], 16) ^ 1:016x}" + success.expected[16:]
    assert compare_call(replace(success, expected=changed)) is not None
    assert compare_call(replace(success, status=failure.status)) is not None
    assert compare_call(replace(failure, status=0)) is not None
    assert compare_call(replace(failure, field="different_field")) is not None


@pytest.mark.parametrize("damage", ["missing_end", "trailing", "unknown", "columns", "kind"])
def test_malformed_stream(damage: str, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given a damaged stream, when decoded, then reject incomplete or unknown records."""
    path = os.environ.get("RICEMATH_SOLAR_RESULTS")
    assert path, "RICEMATH_SOLAR_RESULTS must name the Rust fixture_results.tsv"
    lines = Path(path).read_text().splitlines()
    if damage == "missing_end":
        lines.pop()
    elif damage == "trailing":
        lines.append(lines[0])
    else:
        columns = lines[0].split("\t")
        if damage == "unknown":
            columns[2] = str(len(NAMES))
        elif damage == "kind":
            columns[1] = "unsupported"
        else:
            columns.pop()
        lines[0] = "\t".join(columns)
    monkeypatch.setattr(Path, "read_text", lambda _: "\n".join(lines))
    with pytest.raises(AssertionError):
        read_records()


# Installed-wheel checks also run in the gate wheel step and platform workflows.
WHEEL = os.environ.get("RICEMATH_SOLAR_WHEEL", "")
NAME = "pyrmathsolar._native_pyo3"
installed = pytest.mark.skipif(not WHEEL, reason="RICEMATH_SOLAR_WHEEL names no installed wheel")


@installed
def test_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmathsolar is imported, then _native_pyo3 is in use."""
    backend = vars(solar)["_backend"]
    assert backend is not None, "pyrmathsolar fell back to the ctypes layer"
    assert backend.__name__ == NAME
    assert Path(backend.__file__).suffix in {".so", ".pyd"}, backend.__file__
    assert not Path(backend.__file__).is_relative_to(ROOT / "python"), backend.__file__
    assert vars(solar.julian_day)["__wrapped__"] is backend.julian_day


@installed
def test_replay_through_pyo3_has_equal_bits() -> None:
    """Given the installed wheel, when replayed, then every record has equal bits (f64, f32)."""
    records, end = read_records()
    assert len(records) == end
    assert {record.kind for record in records} == {"f32", "f64"}
    backend = vars(solar)["_backend"]
    assert backend is not None, "pyrmathsolar fell back to the ctypes layer"
    for name, (function, _) in FUNCTIONS.items():
        assert getattr(function, "__wrapped__", function) is getattr(backend, name), name
    differences = [d for d in map(compare_call, records) if d is not None]
    assert not differences, differences[:10]


@installed
def test_wheel_holds_both_layers() -> None:
    """Given the wheel, when its file list is read, then it holds the pyo3 and ctypes layers."""
    names = set(zipfile.ZipFile(WHEEL).namelist())
    native = [n for n in names if re.fullmatch(r"pyrmathsolar/_native_pyo3\.(abi3\.so|pyd)", n)]
    assert native, sorted(names)
    for layer in (
        "_native.py",
        "_functions.py",
        "_errors.py",
        "_names.py",
        "__init__.py",
    ):
        assert f"pyrmathsolar/{layer}" in names, layer
    assert "pyrmathsolar/py.typed" in names
    assert "pyrmathsolar/__init__.pyi" in names
    assert re.search(r"-cp311-abi3-", Path(WHEEL).name), WHEEL


@installed
def test_installed_layers_have_the_same_public_names() -> None:
    """Given both installed layers, when compared, then names, signatures and errors match."""
    native = vars(solar)["_backend"]
    assert native is not None, "pyrmathsolar fell back to the ctypes layer"

    def shape(function: object) -> list[tuple]:
        parameters = inspect.signature(function).parameters.values()  # type: ignore[arg-type]
        return [(p.name, p.kind, p.default) for p in parameters]

    for name in FUNCTION_NAMES:
        assert shape(getattr(_functions, name)) == shape(getattr(native, name)), name
    for name in ("SolarError", "InvalidInputError", "NoValueError", "NullPointerError"):
        ctypes_mro = [c.__name__ for c in getattr(_errors, name).__mro__]
        assert [c.__name__ for c in getattr(native, name).__mro__] == ctypes_mro, name
    with pytest.raises(native.InvalidInputError):
        native.relative_air_mass(float("nan"))
