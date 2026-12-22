"""Scenarios of features/pyo3_wheel.feature: the maturin wheel and its pyo3 module.

pytest-bdd is not installed in the gate, so each scenario is one plain pytest test with the
scenario name; test_feature_lists_every_scenario keeps the feature file and this module equal.
The installed-wheel scenarios need RICEMATH_SOLAR_WHEEL (the wheel path), which the gate's wheel
step (tools/python/wheel_step.sh) sets; elsewhere they are skipped.
"""

import inspect
import os
import re
import tomllib
import zipfile
from pathlib import Path

import pyrmathsolar
import pytest
import test_replay
from pyrmathsolar import _errors, _functions
from pyrmathsolar._names import FUNCTION_NAMES

ROOT = Path(__file__).resolve().parents[2]
FEATURE = Path(__file__).with_name("features") / "pyo3_wheel.feature"
WHEEL = os.environ.get("RICEMATH_SOLAR_WHEEL", "")
NAME = "pyrmathsolar._native_pyo3"
SCENARIOS = {
    "wheel uses the pyo3 module": "test_wheel_uses_the_pyo3_module",
    "replay through pyo3 has equal bits": "test_replay_through_pyo3_has_equal_bits",
    "wheel holds both layers": "test_wheel_holds_both_layers",
    "installed layers have the same public names": (
        "test_installed_layers_have_the_same_public_names"
    ),
    "pyproject uses maturin": "test_pyproject_uses_maturin",
    "workflow builds and publishes only on a py-v tag": (
        "test_workflow_builds_and_publishes_only_on_py_tag"
    ),
    "docs describe the compiled module": "test_docs_describe_the_compiled_module",
}
# The platforms of wheels.yml (from the platform template: manylinux, musllinux, macOS, Windows).
PLATFORMS = {
    "linux-x86_64",
    "linux-aarch64",
    "linux-i686",
    "musllinux-x86_64",
    "musllinux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
    "windows-arm64",
}
installed = pytest.mark.skipif(not WHEEL, reason="RICEMATH_SOLAR_WHEEL names no installed wheel")


def test_feature_lists_every_scenario() -> None:
    """Given the feature file, when it is read, then each scenario has its test here."""
    text = FEATURE.read_text(encoding="utf-8")
    names = re.findall(r"^\s*Scenario: (.+?)\s*$", text, re.MULTILINE)
    assert sorted(names) == sorted(SCENARIOS)
    for test in SCENARIOS.values():
        assert callable(globals()[test])


@installed
def test_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmathsolar is imported, then _native_pyo3 is in use."""
    backend = vars(pyrmathsolar)["_backend"]
    assert backend is not None, "pyrmathsolar fell back to the ctypes layer"
    assert backend.__name__ == NAME
    assert Path(backend.__file__).suffix in {".so", ".pyd"}, backend.__file__
    assert not Path(backend.__file__).is_relative_to(ROOT / "python"), backend.__file__
    assert pyrmathsolar.julian_day is backend.julian_day


@installed
def test_replay_through_pyo3_has_equal_bits() -> None:
    """Given the installed wheel, when replayed, then every record has equal bits (f64, f32)."""
    records, end = test_replay.read_records()
    assert len(records) == end
    assert {record.kind for record in records} == {"f32", "f64"}
    backend = vars(test_replay.solar)["_backend"]
    assert backend is not None, "pyrmathsolar fell back to the ctypes layer"
    for name, (function, _) in test_replay.FUNCTIONS.items():
        assert function is getattr(backend, name), name
    differences = [d for d in map(test_replay.compare_call, records) if d is not None]
    assert not differences, differences[:10]


@installed
def test_wheel_holds_both_layers() -> None:
    """Given the wheel, when its file list is read, then it holds the pyo3 and ctypes layers."""
    names = set(zipfile.ZipFile(WHEEL).namelist())
    native = [n for n in names if re.fullmatch(r"pyrmathsolar/_native_pyo3\.(abi3\.so|pyd)", n)]
    assert native, sorted(names)
    for layer in ("_native.py", "_functions.py", "_errors.py", "_names.py", "__init__.py"):
        assert f"pyrmathsolar/{layer}" in names, layer
    assert "pyrmathsolar/py.typed" in names
    assert "pyrmathsolar/__init__.pyi" in names
    assert re.search(r"-cp311-abi3-", Path(WHEEL).name), WHEEL


@installed
def test_installed_layers_have_the_same_public_names() -> None:
    """Given both installed layers, when compared, then names, signatures and errors match."""
    native = vars(pyrmathsolar)["_backend"]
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


def test_pyproject_uses_maturin() -> None:
    """Given python/pyproject.toml, when read, then maturin builds the pyo3 module with abi3."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    assert project["build-system"]["build-backend"] == "maturin"
    assert any(r.startswith("maturin") for r in project["build-system"]["requires"])
    maturin = project["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == NAME
    assert maturin["manifest-path"] == "pyo3/Cargo.toml"
    assert "pyo3/abi3-py311" in maturin["features"]
    assert "setuptools" not in project.get("tool", {})
    assert not (ROOT / "python" / "setup.py").exists()


def test_workflow_builds_and_publishes_only_on_py_tag() -> None:
    """Given wheels.yml, when read, then maturin builds every platform and publish is tag-gated."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    assert "maturin build --release --locked" in text
    assert "cibuildwheel" not in text
    assert set(re.findall(r"name: ([a-z0-9_-]+), os:", text)) == PLATFORMS
    assert "--release --locked" in text
    # Publishing is allowed only through the tag-gated publish job with PyPI trusted publishing.
    assert 'tags: ["py-v*"]' in text
    assert "startsWith(github.ref, 'refs/tags/py-v')" in text
    assert "https://pypi.org/p/pyrmathsolar" in text
    assert "secrets." not in text
    assert text.count("id-token: write") == 1
    assert text.index("id-token: write") > text.index("  publish:")


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the compiled module and the overhead."""
    text = " ".join((ROOT / "docs" / "python.md").read_text(encoding="utf-8").split())
    assert "The wheel uses the compiled module" in text
    assert "`pyrmathsolar._native_pyo3`" in text
    assert "Call overhead:" in text
    assert "ctypes" in text
    assert "pyo3" in text
