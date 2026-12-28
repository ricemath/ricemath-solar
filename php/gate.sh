#!/usr/bin/env bash
# PHP gate: generator check, build of the C library, syntax check, tests and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
fail() { echo "php/gate.sh: $*" >&2; exit 1; }
php -r 'exit(version_compare(PHP_VERSION, "8.2.0", ">=") ? 0 : 1);' || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-solar-capi
LIB="$PWD/target/release/libricemath_solar_capi.so"
[ -f "$LIB" ] || fail "the C library was not built: $LIB"

OUT=target/php
mkdir -p "$OUT"
# The replay data: the command that the Java step of tools/gate.sh runs, with its output here.
cargo run --offline --locked --quiet -p ricemath-solar-wasm --example fixture_results > "$OUT/fixture_results.tsv"

for file in php/src/*.php php/tests/*.php; do
  php -l "$file" >/dev/null || fail "syntax error in $file"
done

for name in coverage replay errors loader page; do
  echo "PHP test: $name"
  RICEMATH_SOLAR_LIB="$LIB" RICEMATH_SOLAR_RESULTS="$PWD/$OUT/fixture_results.tsv" \
    php -d ffi.enable=1 "php/tests/$name.php"
done
echo "PHP gate ok"
