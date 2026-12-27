#!/usr/bin/env bash
# Kotlin gate: generator check, compile with kotlinc, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "kotlin/gate.sh: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
KOTLINC=$(readlink -f "$(command -v kotlinc)")
KOTLIN_STDLIB="$(dirname "$KOTLINC")/../lib/kotlin-stdlib.jar"
[ -f "$KOTLIN_STDLIB" ] || fail "kotlin-stdlib.jar is not in the lib folder beside $KOTLINC"
KOTLIN_STDLIB=$(readlink -f "$KOTLIN_STDLIB")
export KOTLINC KOTLIN_STDLIB

python3 tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-solar-capi
LIB="$PWD/target/release/libricemath_solar_capi.so"
[ -f "$LIB" ] || fail "the C library was not built: $LIB"

OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes"
# The replay data: the command that the Java step of tools/gate.sh runs, with its output here.
cargo run --offline --locked --quiet -p ricemath-solar-wasm --example fixture_results > "$OUT/fixture_results.tsv"
javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/solar/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  kotlin/src/main/kotlin/com/ricemath/solar/kotlin/*.kt kotlin/src/test/kotlin/*.kt

CP="$OUT/java:$OUT/classes:$KOTLIN_STDLIB"
for name in coverage replay errors page; do
  echo "Kotlin test: $name"
  RICEMATH_SOLAR_RESULTS="$PWD/$OUT/fixture_results.tsv" \
    java --enable-native-access=ALL-UNNAMED -Dricemath.solar.lib="$LIB" -cp "$CP" TestMainKt "$name"
done
echo "Kotlin gate ok"
