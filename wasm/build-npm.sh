#!/usr/bin/env bash
# Build the WebAssembly module and copy it, with the licence files, into the npm package folder wasm/js/.
# The copied files are git-ignored. This script publishes nothing.
# Extra cargo flags (for example --offline --locked) may be given in CARGO_FLAGS.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
# shellcheck disable=SC2086 # CARGO_FLAGS is a word list on purpose.
cargo build ${CARGO_FLAGS:-} --release --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/ricemath_solar_wasm.wasm wasm/js/solar.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/build-npm.sh: wasm/js/solar.wasm and the licence files are in place"
