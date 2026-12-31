"""Scenarios of features/pyo3_package.feature: the package python/pyo3 and its errors.

pytest-bdd is not installed in the gate, so each scenario is one plain pytest test with the
scenario name; test_feature_lists_every_scenario keeps the feature file and this module equal.
"""

import asyncio
import importlib
import importlib.machinery
import importlib.util
import json
import re
import shutil
import sys
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathsolar import _errors
from pyrmathsolar._native import ErrorDetail

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
FEATURE = Path(__file__).with_name("features") / "pyo3_package.feature"
NAME = "pyrmathsolar._native_pyo3"
CLASSES = (
    "SolarError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
SCENARIOS = {
    "native module imports": "test_native_module_imports",
    "workspace excludes python/pyo3": "test_workspace_excludes_python_pyo3",
    "crate manifest is correct": "test_crate_manifest_is_correct",
    "error classes match the ctypes layer": "test_error_classes_match_the_ctypes_layer",
    "status maps to the same class": "test_status_maps_to_the_same_class",
    "no unsafe code": "test_no_unsafe_code",
}


def cargo() -> str:
    """Return the path of cargo (PATH first, then the rustup default)."""
    found = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
    assert Path(found).is_file(), "cargo is not installed"
    return found


async def _run(args: tuple[str, ...]) -> tuple[int | None, bytes, bytes]:
    """Run a command in the repository root; return its exit code, output and errors."""
    process = await asyncio.create_subprocess_exec(
        *args, cwd=ROOT, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE
    )
    out, err = await process.communicate()
    return process.returncode, out, err


def run(*args: str) -> str:
    """Run a fixed tool command (cargo or git) offline and return its output."""
    code, out, err = asyncio.run(_run(args))
    assert code == 0, err.decode()
    return out.decode()


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Build python/pyo3 with cargo and import it as pyrmathsolar._native_pyo3."""
    target = ROOT / "target" / "pyo3"
    manifest = str(PACKAGE / "Cargo.toml")
    # The committed Cargo.lock pins every crate; a first build without it writes it.
    locked = ("--locked",) if (PACKAGE / "Cargo.lock").is_file() else ()
    build = ("build", "--offline", *locked, "-j", "2", "--manifest-path", manifest)
    run(cargo(), *build, "--target-dir", str(target))
    library = target / "debug" / "lib_native_pyo3.so"
    assert library.is_file(), library
    loader = importlib.machinery.ExtensionFileLoader(NAME, str(library))
    spec = importlib.util.spec_from_file_location(NAME, library, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[NAME] = module
    loader.exec_module(module)
    return module


def ctypes_error(status: int) -> _errors.SolarError:
    """Return the exception that the ctypes layer raises for a status."""
    with pytest.raises(_errors.SolarError) as caught:
        _errors.check(status, ErrorDetail())
    return caught.value


def test_feature_lists_every_scenario() -> None:
    """Given the feature file, when it is read, then each scenario has its test here."""
    text = FEATURE.read_text(encoding="utf-8")
    names = re.findall(r"^\s*Scenario: (.+?)\s*$", text, re.MULTILINE)
    assert sorted(names) == sorted(SCENARIOS)
    for test in SCENARIOS.values():
        assert callable(globals()[test])


def test_native_module_imports(native: ModuleType) -> None:
    """Given the built package, when the module is imported, then it is a compiled extension."""
    imported = importlib.import_module(NAME)
    assert imported is native
    assert imported.__name__ == NAME
    assert isinstance(imported.__loader__, importlib.machinery.ExtensionFileLoader)
    assert Path(imported.__file__).suffix == ".so"


PACKAGE_LEFT_OUT = ('+    "!/', "+    # Tests that read a file", "+    # compiler stay")


def test_workspace_excludes_python_pyo3() -> None:
    """Given the root Cargo.toml, when compared with the base, then only the exclude is new."""
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["workspace"]["exclude"] == ["python/pyo3"]
    assert manifest["dependencies"]["libm"] == "=0.2.16"
    git = shutil.which("git")
    assert git is not None
    # The base: the parent of the commit that added the exclude line (a local branch name can be
    # stale, so no branch is named).
    added = run(git, "log", "-1", "--format=%H", "-S", "python/pyo3", "--", "Cargo.toml").strip()
    base = f"{added}^" if added else "HEAD"
    diff = run(git, "diff", "--unified=0", base, "--", "Cargo.toml")
    changed = [
        line
        for line in diff.splitlines()
        if line[:1] in "+-"
        # the headers and the version row (which bumps it) are not changes
        and not line.startswith(("+++", "---", '-version = "', '+version = "'))
    ]
    # The repository line moved to the renamed GitHub repository (D60); nothing else may change.
    # The release removes the publish guard (the two lines below) for the first publish of the
    # name. The guard stays in Cargo.toml on this branch: it stops a factory run from publishing.
    allowed = {
        '+exclude = ["python/pyo3"]',
        '-repository = "https://github.com/ricemath/ricemath-solar-rust"',
        '+repository = "https://github.com/ricemath/ricemath-solar"',
        "+simd = []",
        # the include list gains benches/ so the source package holds the bench target
        '-    "/src/**", "/tests/**", "/examples/**", "/README.md", "/LICENSE-MIT",',
        '+    "/src/**", "/tests/**", "/examples/**", "/benches/**", "/README.md", "/LICENSE-MIT",',
        # the benchmark target of benches/batch.rs (no harness, no dependency)
        "+",
        "+# The benchmark prints a table and has its own main (no harness, no dependency).",
        "+[[bench]]",
        '+name = "batch"',
        "+harness = false",
        # the bulk-call benchmark target (same shape)
        '+name = "bulk_rows"',
        # the publish guard that a release removes
        (
            "-# Guard: refuses `cargo publish`. "
            "The owner removes it for the first publish of the name."
        ),
        "-publish = false",
        # the shared number crate and its patch until version 0.1.3 is published
        '+num_core = { package = "ricemath-core", version = "0.1.3" }',
        "+[patch.crates-io]",
        '+ricemath-core = { path = "vendor/generated/num-core" }',
        # The exact libm pin preserves the result bits across builds.
        '-libm = "0.2"',
        '+libm = "=0.2.16"',
    }
    # the package include list leaves out the repository tests ("!" lines and their comment)
    changed = [line for line in changed if not line.startswith(PACKAGE_LEFT_OUT)]
    assert set(changed) <= allowed, changed
    assert manifest["features"] == {"default": ["std"], "std": [], "simd": []}
    metadata = json.loads(
        run(cargo(), "metadata", "--offline", "--locked", "--no-deps", "--format-version", "1")
    )
    for package in metadata["packages"]:
        assert not Path(package["manifest_path"]).is_relative_to(PACKAGE), package["name"]


def test_crate_manifest_is_correct() -> None:
    """Given python/pyo3/Cargo.toml, when read, then the lib, pyo3 pin and lock are right."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["lib"]["name"] == "_native_pyo3"
    dependencies = manifest["dependencies"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", dependencies["pyo3"]["version"])
    assert set(dependencies["pyo3"]["features"]) == {"extension-module"}
    assert manifest["features"]["default"] == ["abi3"]
    assert manifest["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert manifest["features"]["free-threaded"] == []
    assert (PACKAGE / dependencies["ricemath-solar"]["path"]).resolve() == ROOT
    assert "numpy" not in dependencies
    lock = (PACKAGE / "Cargo.lock").read_text(encoding="utf-8")
    assert 'name = "pyo3"' in lock
    assert 'name = "numpy"' not in lock
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]


def test_source_package_links_root_notice_for_maturin() -> None:
    """Given the source build script, when it stages licences, then NOTICE has one source."""
    script = (ROOT / "tools" / "python" / "build_sdist.sh").read_text(encoding="utf-8")
    assert "for f in LICENSE-MIT LICENSE-APACHE NOTICE; do" in script
    assert 'ln -s "../$f" "python/$f"' in script
    assert 'if [ -f "$saved/$f" ]; then mv -f "$saved/$f" "python/$f"; fi' in script


def test_error_classes_match_the_ctypes_layer(native: ModuleType) -> None:
    """Given the ctypes classes, when compared with the native ones, then they are equal."""
    for name in CLASSES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__
        assert [c.__name__ for c in ours.__mro__] == [c.__name__ for c in theirs.__mro__]
    for status in (1, 2, 3, 4, 5, 257, 1027, 1793):
        expected = ctypes_error(status)
        actual = native.BY_STATUS[status & 255](status)
        assert type(actual).__name__ == type(expected).__name__
        assert vars(actual) == vars(expected)
        assert str(actual) == str(expected)
    assert {k: v.__name__ for k, v in native.BY_STATUS.items()} == {
        status: type(ctypes_error(status)).__name__ for status in range(1, 6)
    }
    assert [(k.name, k.value) for k in native.ErrorKind] == [
        (k.name, k.value) for k in _errors.ErrorKind
    ]


def test_status_maps_to_the_same_class(native: ModuleType) -> None:
    """Given each C status, when the module raises it, then the ctypes class name is raised."""
    for status in (1, 2, 3, 4, 5, 513):
        expected = ctypes_error(status)
        with pytest.raises(native.SolarError) as caught:
            vars(native)["_raise_status"](status, "latitude", "test")
        assert type(caught.value).__name__ == type(expected).__name__
        assert caught.value.status == status
        assert (caught.value.name, caught.value.reason) == ("latitude", "test")
    for kind, status, base in (("invalid_input", 1, ValueError), ("no_value", 2, ArithmeticError)):
        with pytest.raises(base) as caught:
            vars(native)["_raise_core_error"](kind)
        assert type(caught.value) is native.BY_STATUS[status]
        assert type(caught.value).__name__ == type(ctypes_error(status)).__name__
        assert caught.value.status == status


def test_no_unsafe_code() -> None:
    """Given python/pyo3/src, when searched for the keyword, then no match is found."""
    sources = sorted((PACKAGE / "src").rglob("*.rs"))
    assert sources
    for source in sources:
        assert not re.search(r"\bunsafe\b", source.read_text(encoding="utf-8")), source
