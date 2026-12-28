#!/usr/bin/env bash
# Visual Basic gate: build the example and the tests over the C# assembly, run both, check the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "vb/gate.sh: $*" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

cargo build --release --offline --locked -p ricemath-solar-capi
LIB="$PWD/target/release/libricemath_solar_capi.so"
[ -f "$LIB" ] || fail "the C library was not built: $LIB"

OUT="$PWD/target/vb"
mkdir -p "$OUT"
# The replay data: the command that the Java and C# steps of tools/gate.sh run, with its output here.
cargo run --offline --locked --quiet -p ricemath-solar-wasm --example fixture_results > "$OUT/fixture_results.tsv"

# An empty package source: a restore that needs the network is an error.
rm -rf "$OUT/nosrc"
mkdir -p "$OUT/nosrc"
for project in vb/example/Example.vbproj vb/tests/RiceMath.Solar.Vb.Tests.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$OUT/nosrc"
  dotnet build "$project" --no-restore -c Release -warnaserror -o "$OUT/out/$(basename "$project" .vbproj)"
done

echo "Visual Basic example"
RICEMATH_SOLAR_LIB="$LIB" dotnet "$OUT/out/Example/Example.dll" > "$OUT/page_output.txt"
cat "$OUT/page_output.txt"

echo "Visual Basic tests"
RICEMATH_SOLAR_LIB="$LIB" RICEMATH_SOLAR_RESULTS="$OUT/fixture_results.tsv" RICEMATH_SOLAR_PAGE_OUTPUT="$OUT/page_output.txt" \
  dotnet "$OUT/out/RiceMath.Solar.Vb.Tests/RiceMath.Solar.Vb.Tests.dll"
echo "Visual Basic gate ok"
