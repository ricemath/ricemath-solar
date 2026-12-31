#!/usr/bin/env bash
# Gate wheel step: build the pyrmathsolar wheel with maturin (pyo3, abi3), install it into a fresh
# virtual environment, check that `import pyrmathsolar` uses pyrmathsolar._native_pyo3, check the file
# list (pyo3 module and ctypes layer) and replay the Rust fixture results through the pyo3 module.
# The step does not skip: a missing tool fails it.
set -euo pipefail
cd "$(dirname "$0")/../.."

fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }
command -v maturin >/dev/null 2>&1 || { echo "MISSING TOOL: maturin" >&2; exit 1; }
for module in venv pytest pip; do
  python3 -c "import $module" >/dev/null 2>&1 || { echo "MISSING TOOL: Python module $module" >&2; exit 1; }
done

rm -rf target/wheels target/wheel-venv
mkdir -p target/python target/wheels
if [ ! -s target/python/fixture_results.tsv ]; then
  cargo run --offline --locked --quiet -p ricemath-solar-wasm --example fixture_results > target/python/fixture_results.tsv
fi

# The ctypes layer of the wheel loads the C library named by RICEMATH_SOLAR_LIB.
cargo build --offline --locked --release --quiet -p ricemath-solar-capi
lib="$PWD/target/release/libricemath_solar_capi.so"
[ -f "$lib" ] || fail "cargo did not produce $lib"

(
  cd python
  CARGO_TARGET_DIR="$PWD/../target/pyo3-wheel" maturin build --quiet --release --offline --locked \
    --out ../target/wheels
)
shopt -s nullglob
wheels=(target/wheels/pyrmathsolar-0.1.2-cp311-abi3-*.whl)
shopt -u nullglob
[ "${#wheels[@]}" -eq 1 ] || fail "expected one pyrmathsolar-0.1.2-cp311-abi3-*.whl, found ${#wheels[@]}"
wheel="$PWD/${wheels[0]}"
# The wheel carries the licence files and NOTICE, each equal to the root file.
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  unzip -p "$wheel" "pyrmathsolar-0.1.2.dist-info/licenses/$name" | cmp -s - "$name" \
    || fail "wheel file $name is missing or differs from the root $name"
done

python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$wheel"
(
  cd target
  env -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_SOLAR_LIB="$lib" \
    RICEMATH_SOLAR_RESULTS="$PWD/python/fixture_results.tsv" \
    RICEMATH_SOLAR_WHEEL="$wheel" RICEMATH_SOLAR_REQUIRE_PYO3=1 \
    wheel-venv/bin/python -m pytest -q -p no:cacheprovider \
    ../python/tests/test_replay.py
  wheel-venv/bin/python -I -c '
import sys
import pyrmathsolar
backend = pyrmathsolar._backend
assert backend is not None, "pyrmathsolar fell back to the ctypes layer"
assert backend.__name__ == "pyrmathsolar._native_pyo3", backend.__name__
assert "wheel-venv" in backend.__file__, backend.__file__
print("import pyrmathsolar uses", backend.__name__, "from", backend.__file__)
'
)
echo "wheel step: $(basename "$wheel") built, installed and replayed through pyrmathsolar._native_pyo3"
