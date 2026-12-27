#!/usr/bin/env bash
# Build the pyrmathsolar source package with maturin into the folder given as the first argument.
# maturin adds the licence files of the root crate and the licence files of python/ under one name and
# refuses the duplicate. For this build only, python/LICENSE-* are links to the root files (one file
# for maturin). The trap puts the real files back, also when the build fails.
set -euo pipefail
cd "$(dirname "$0")/../.."
out="${1:?usage: build_sdist.sh <output folder>}"
mkdir -p "$out"
out_abs="$(cd "$out" && pwd)"
saved="$(mktemp -d)"
restore() {
  for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [ -f "$saved/$f" ]; then mv -f "$saved/$f" "python/$f"; fi
  done
  rmdir "$saved" 2>/dev/null || true
}
trap restore EXIT
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  mv "python/$f" "$saved/$f"
  ln -s "../$f" "python/$f"
done
if python3 -c 'import maturin' >/dev/null 2>&1; then
  (cd python && python3 -m maturin sdist --out "$out_abs")
else
  (cd python && maturin sdist --out "$out_abs")
fi

# The root Cargo.toml patches ricemath-core to the checked copy in vendor/generated/num-core until
# version 0.1.3 is published. The crates.io package keeps vendor/ out, so the source package gets
# the copy added here; without it the patch path does not resolve after unpacking.
for archive in "$out_abs"/pyrmathsolar-*.tar.gz; do
  name="$(basename "$archive" .tar.gz)"
  tmp="$(mktemp -d)"
  gzip -dc "$archive" > "$tmp/pkg.tar"
  tar -rf "$tmp/pkg.tar" --transform "s,^,$name/," vendor/generated/num-core
  gzip -nc "$tmp/pkg.tar" > "$archive"
  rm -rf "$tmp"
done
