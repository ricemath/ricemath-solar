#!/usr/bin/env bash
# Install the pyrmathsolar source package in a new virtual environment and replay the fixtures.
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# The environment is made in a temporary folder outside the repository. RICEMATH_SOLAR_LIB and
# PYTHONPATH are unset. The install must hold no _lib/ folder (no built C library), and the ctypes
# layer must load the C functions from the file of the pyo3 module.
# CARGO_NET_OFFLINE defaults to true here (the gate is offline); the workflow sets it to false.
set -euo pipefail
repo="$(cd "$(dirname "$0")/../.." && pwd)"

fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }
[ "$#" -eq 2 ] || fail "usage: sdist_install_check.sh <folder with the .tar.gz> <results file>"
folder="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
[ -s "$results" ] || fail "results file $results is missing or empty"
shopt -s nullglob
archives=("$folder"/pyrmathsolar-*.tar.gz)
shopt -u nullglob
[ "${#archives[@]}" -eq 1 ] || fail "expected one pyrmathsolar-*.tar.gz in $folder, found ${#archives[@]}"
archive="${archives[0]}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
unset RICEMATH_SOLAR_LIB PYTHONPATH
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"
export CARGO_TARGET_DIR="$work/target"

python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
if [ ! -x "$py" ]; then py="$work/venv/Scripts/python.exe"; fi

if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install -q --no-deps --no-build-isolation "$archive"
else
  command -v maturin >/dev/null 2>&1 || fail "neither the Python module maturin nor the program maturin exists"
  mkdir "$work/unpacked" "$work/wheels"
  tar -xzf "$archive" -C "$work/unpacked"
  (cd "$work/unpacked"/pyrmathsolar-* && maturin build --release --offline --out "$work/wheels" --interpreter "$py")
  "$py" -m pip install -q --no-deps --no-index "$work"/wheels/pyrmathsolar-*.whl
fi

# Checks run from the temporary folder, so the repository sources are not on the path.
cd "$work"
"$py" -I - <<'CHECK'
import importlib.util
import pathlib
import sys

spec = importlib.util.find_spec("pyrmathsolar")
assert spec and spec.origin, "pyrmathsolar is not installed"
package = pathlib.Path(spec.origin).parent
assert "venv" in str(package), package
if (package / "_lib").exists():
    sys.exit(f"FAIL: {package / '_lib'} exists: the source package must hold no built C library")
module = importlib.util.find_spec("pyrmathsolar._native_pyo3")
assert module and module.origin, "the pyo3 module is not installed"
from pyrmathsolar import _native

loaded = pathlib.Path(_native.LIB._name).resolve()
assert loaded == pathlib.Path(module.origin).resolve(), f"ctypes loaded {loaded}, not {module.origin}"
print("sdist install: the ctypes layer loaded", loaded)
CHECK
env -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_SOLAR_RESULTS="$results" RICEMATH_SOLAR_REQUIRE_PYO3=1 \
  "$py" -m pytest -q -p no:cacheprovider "$repo/python/tests/test_replay.py"
echo "sdist install check: $(basename "$archive") installed without _lib/ and replayed"
