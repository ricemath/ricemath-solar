#!/usr/bin/env bash
# Online prerequisite installation for the GitHub runner; the gate stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
export GOMAXPROCS=2 GOFLAGS=-p=2
sudo apt-get update
sudo apt-get install -y gcc-aarch64-linux-gnu qemu-user build-essential clang-tidy cppcheck gcc-mingw-w64-x86-64 \
  libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl \
  octave r-base r-cran-testthat perltidy python3-venv wine wine64 gfortran gnucobol
mkdir -p "$HOME/.local/bin"
curl -fsSL -o "$HOME/.local/bin/fpm" https://github.com/fortran-lang/fpm/releases/download/v0.10.1/fpm-0.10.1-linux-x86_64
chmod +x "$HOME/.local/bin/fpm"
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 maturin==1.9.4 miss_hit==0.9.44
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund --package-lock=false \
  eslint@9 prettier@3 typescript@5.9.3 typescript-eslint@8 @types/node@22
nice -n 10 go install mvdan.cc/gofumpt@v0.8.0
nice -n 10 go install golang.org/x/tools/cmd/goimports@v0.31.0
nice -n 10 go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
nice -n 10 go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
# The gate runs offline, so each other Cargo.lock of the repository is fetched here.
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
