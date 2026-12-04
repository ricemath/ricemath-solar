#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "every public function has Usage, Examples and See also (and Errors) sections"
python3 -I tools/lint/check_fn_docs.py
python3 -I tools/lint/check_fn_docs.py --self-test

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files (gcc, clang-tidy and cppcheck steps)"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
elif have node; then
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -z "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then
  echo "SKIPPED: no wasm/js JavaScript files for TypeScript checking"
elif have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "validation report equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-solar-capi
mkdir -p target/capi
step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_solar_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi
step "C library: no_std static library for thumbv7em-none-eabihf"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo rustc --offline --locked $J --release -p ricemath-solar-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
  test -s target/thumbv7em-none-eabihf/release/libricemath_solar_capi.a
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host; no_std C library"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_solar_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_solar_capi -lm -o target/capi/example-shared
  awk 'f==1 && $0=="```" {exit} f==1 {print} f==0 && m==1 && $0=="```text" {f=1} /^<!-- expected output of capi\/examples\/example.c -->$/ {m=1}' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.out
  diff -u target/capi/example.expected target/capi/example.out
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.out
  diff -u target/capi/example.expected target/capi/example-shared.out
else
  echo "SKIPPED: cc is not installed; C library example"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }; }

step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only (go/)"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || exit 1
  (cd go && go build ./... && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt -l and goimports -l print nothing"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "tests with the race detector, benchmarks once"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    cargo build --offline --locked $J --release -p ricemath-solar-wasm --target wasm32-unknown-unknown
    mkdir -p target/wasm
    cp target/wasm32-unknown-unknown/release/ricemath_solar_wasm.wasm target/wasm/solar.wasm
    node wasm/tests/check-types.mjs target/wasm/solar.wasm
    cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/wasm/fixture_results.tsv
    node wasm/tests/replay.mjs target/wasm/solar.wasm target/wasm/fixture_results.tsv
  else
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly checks"
  fi
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    node wasm/js/example.mjs target/wasm/solar.wasm > target/wasm/example.out
    awk 'f==1 && $0=="```" {exit} f==1 {print} f==0 && m==1 && $0=="```text" {f=1} /^<!-- expected output of wasm\/js\/example.mjs -->$/ {m=1}' docs/wasm.md > target/wasm/example.expected
    test -s target/wasm/example.expected
    diff -u target/wasm/example.expected target/wasm/example.out
  else
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly example"
  fi
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml python
  ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' >/dev/null 2>&1; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" RICEMATH_SOLAR_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi

PATH="$PATH:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

step "Perl: perl -c and podchecker (perl/)"
while IFS= read -r -d '' f; do
  if out=$(perl -Iperl/lib -c "$f" 2>&1); then
    printf '%s\n' "$out"
  else
    case "$out" in
      *"Can't locate FFI/Platypus.pm in @INC"*)
        echo "SKIPPED: FFI::Platypus is not installed; syntax check of $f" ;;
      *"Can't locate Test2/V0.pm in @INC"*)
        echo "SKIPPED: Test2::V0 is not installed; syntax check of $f" ;;
      *) printf '%s\n' "$out"; exit 1 ;;
    esac
  fi
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0)
while IFS= read -r -d '' f; do
  if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
    printf '%s\n' "$out"; exit 1
  fi
  printf '%s\n' "$out"
  if printf '%s\n' "$out" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
done < <(find perl -type f -name '*.pm' -print0)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Check suppression syntax even when perlcritic is unavailable.
perl -e '
  use strict; use warnings;
  my $bad = 0;
  while (<>) {
    if (/\#\#\s*no\s+critic\b/x
        && !/\#\#\s*no\s+critic\s*\(\s*[A-Za-z]\w*(?:::\w+)+(?:\s*,\s*[A-Za-z]\w*(?:::\w+)+)*\s*\)\s+--\s+\S/x) {
      print STDERR "$ARGV:$.: lint exception needs a named policy and -- reason\n";
      $bad = 1;
    }
    close ARGV if eof;
  }
  exit $bad;
' $(find perl -type f | sort)
if have perlcritic; then perlcritic --profile perl/.perlcriticrc perl; fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  while IFS= read -r -d '' f; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0)
fi

step "Perl: tests under prove"
perl_tests_ready=true
for module in FFI::Platypus=2.00 Test2::V0; do
  if ! perl -M"$module" -e1 >/dev/null 2>&1; then
    echo "SKIPPED: $module is not installed; Perl tests"
    perl_tests_ready=false
  fi
done
if "$perl_tests_ready"; then
  cargo build --offline --locked $J --release -p ricemath-solar-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" RICEMATH_SOLAR_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
# Validate justification syntax even when MISS_HIT is unavailable.
python3 -I - <<'MATLAB_LINT'
import pathlib
import re
for path in pathlib.Path("matlab").rglob("*.m"):
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if ("mh:ignore_style" in line and not re.search(r"mh:ignore_style\s+--\s+\S", line)
                or "pragma Justify" in line and not re.search(
                    r'Justify\(mh_metric,\s*"[^" ]+",\s*"[^" ]+[^"\n]*"\);', line)):
            raise SystemExit(f"{path}:{number}: lint exception requires a reason")
MATLAB_LINT
for tool in mh_style mh_lint mh_metric; do
  if have "$tool"; then
    # Only mh_metric supports --ci in released MISS_HIT versions.
    if "$tool" --help | grep -q -- --ci; then "$tool" --ci matlab/
    else "$tool" --brief matlab/; fi
  fi
done
step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  octave_inc=$(mkoctfile -p OCTINCLUDEDIR)
  mex_flags=(-std=c99 -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$octave_inc")
  if have gcc; then
    gcc "${mex_flags[@]}" -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -c matlab/src/mex_core.c -o /dev/null
  fi
  if have clang-tidy; then
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- "${mex_flags[@]}"
  fi
  if have cppcheck; then
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I"$octave_inc" -i"$octave_inc" matlab/src/mex_core.c
  fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-solar-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_solar_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_solar_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_SOLAR_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if have node; then node excel/tools/addin.mjs functions-json --check; fi
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi
step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else echo "SKIPPED: @types/node is not installed; Excel test types"; fi
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'EXCEL_LINT'
import pathlib
import re
for path in pathlib.Path("excel").rglob("*"):
    if path.suffix not in (".ts", ".js", ".mjs"):
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not re.search(
                r"// eslint-disable-next-line\s+[\w@/.-]+(?:\s*,\s*[\w@/.-]+)*\s+--\s+\S", line):
            raise SystemExit(f"{path}:{number}: eslint-disable requires a rule and -- reason")
EXCEL_LINT
if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  if have eslint; then eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests; fi
else echo "SKIPPED: typescript-eslint is not installed"; fi
if have prettier; then prettier --config excel/package.json --check excel; fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  if have node; then node excel/tools/addin.mjs check-manifest; fi
else echo "SKIPPED: excel/manifest.xml is not present"; fi
step "Excel: custom functions under Node over the wasm module"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    RICEMATH_SOLAR_WASM="$PWD/target/wasm/solar.wasm" RICEMATH_SOLAR_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
  else echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; Excel tests"; fi
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  if have node && have tsc; then node excel/tools/addin.mjs build target/excel/dist; fi
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  have "$XLL_CC" || return 1
  if ! rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET"; then
    echo "SKIPPED: Rust target $XLL_TARGET is not installed"; return 1
  fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-solar-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-solar-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
  NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_solar_capi.a"
  "$XLL_CC" $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_solar.xll
  "$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_INCLUDE=$("$XLL_CC" -print-file-name=include)
  XLL_SYS_INCLUDE=$("$XLL_CC" -print-sysroot)/include
  # Debian's cross compiler has no sysroot; its public headers sit by the tools.
  if [ ! -d "$XLL_SYS_INCLUDE" ]; then XLL_SYS_INCLUDE="$(dirname "$(command -v "$XLL_CC")")/../x86_64-w64-mingw32/include"; fi
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE" -isystem "$XLL_SYS_INCLUDE"
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
step "XLL: UDF harness under wine"
if xll_ready && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_solar.xll target/xll/fixture_results.tsv tests/fixtures
fi

printf '\nGATE GREEN\n'
