#!/usr/bin/env bash
# Test the crate package as a user gets it: package, unpack in a new folder outside the repository,
# and run `cargo test` there with a PATH that has only the build tools.
# The core crate is copied into the unpacked folder only for this test: ricemath-core 0.1.3 is not on
# crates.io yet and cargo ignores [patch.crates-io] of a manifest inside a package.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
core=vendor/generated/num-core
patch="patch.crates-io.ricemath-core.path=\"$core\""
rm -f target/package/ricemath-solar-*.crate
cargo package --no-verify --allow-dirty --offline --config "$patch"
crates=(target/package/ricemath-solar-*.crate)
[ "${#crates[@]}" -eq 1 ] && [ -f "${crates[0]}" ] || { echo "package test: need exactly one .crate file" >&2; exit 1; }
work=$(mktemp -d)
bin=$(mktemp -d)
trap 'rm -rf "$work" "$bin"' EXIT
tar -xzf "${crates[0]}" -C "$work"
dirs=("$work"/ricemath-solar-*/)
pkg="${dirs[0]}"
mkdir -p "$pkg/$core"
cp -R "$core/." "$pkg/$core/"
for tool in cargo rustc cc gcc ld as ar; do
  found=$(command -v "$tool") || { echo "package test: $tool not found" >&2; exit 1; }
  ln -s "$found" "$bin/$tool"
done
cd "$pkg"
out=$(env -i HOME="$HOME" PATH="$bin" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" \
  CARGO_TARGET_DIR="$root/target/package-test" \
  RICEMATH_CORE_DIR="$pkg/$core" \
  cargo test --offline --config "$patch" 2>&1) || { printf '%s\n' "$out" | tail -60; echo "package test: failed" >&2; exit 1; }
printf '%s\n' "$out" | tail -5
passed=$(printf '%s\n' "$out" | awk '/^test result: ok\./ {n += $4} END {print n + 0}')
[ "$passed" -gt 0 ] || { echo "package test: no test ran" >&2; exit 1; }
echo "package test: $passed tests passed"
