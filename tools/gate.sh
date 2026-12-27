#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  case "$installed_targets" in
    *"
$1
"*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}
list_installed_targets() {
  local extra=()
  if [ "$#" -ne 0 ]; then extra=(--toolchain "$1"); fi
  rustup target list --installed "${extra[@]}"
}
targets_cover() {
  local list="$1" target
  for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
    case "$list" in
      *"
$target
"*) ;;
      *) return 1 ;;
    esac
  done
}

for tool in aarch64-linux-gnu-gcc qemu-aarch64 c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker \
  prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
installed_targets=$(list_installed_targets) || fail "cannot list installed Rust targets"
installed_targets="
$installed_targets
"
if ! targets_cover "$installed_targets"; then
  # The toolchain file can select a channel install that omits a target the
  # same compiler already has under its versioned toolchain name.
  chosen=""
  while IFS= read -r row; do
    name=${row%% *}
    case "$name" in
      stable-*|beta-*|nightly-*|[0-9]*) ;;
      *) continue ;;
    esac
    alt=$(list_installed_targets "$name" 2>/dev/null) || continue
    alt="
$alt
"
    targets_cover "$alt" || continue
    comps=$(rustup component list --installed --toolchain "$name" 2>/dev/null) || continue
    case "$comps" in *rustfmt*) ;; *) continue ;; esac
    case "$comps" in *clippy*) ;; *) continue ;; esac
    chosen=$name
    installed_targets=$alt
    break
  done < <(rustup toolchain list 2>/dev/null || true)
  if [ -n "$chosen" ]; then export RUSTUP_TOOLCHAIN=$chosen; fi
fi
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step "checked copy of the shared number crate matches vendor/generated/num-core/SNAPSHOT"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test
export RICEMATH_REPO_TESTS=1
require_tool eslint
require_tool prettier
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required JavaScript package @types/node is not installed"
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required JavaScript package typescript-eslint is not installed"

step "third-party NOTICE: the licence texts of the compiled-in crates are current"
python3 -I tools/third_party_notices.py --check

step "NOTICE copies: go/ and python/ equal the root NOTICE"
# python3 instead of cmp: the gate runs with only its declared tools on PATH
python3 -I -c '
import pathlib, sys
root = pathlib.Path("NOTICE").read_bytes()
for copy in ("go/NOTICE", "python/NOTICE"):
    if pathlib.Path(copy).read_bytes() != root:
        sys.exit(f"gate: ERROR: {copy} differs from NOTICE")
'

step "user pages: shared text and public function coverage"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "npm workflow: publish only on tag npm-v*, manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'WORKFLOW_PINS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
if (existsSync(folder)) {
  for (const name of readdirSync(folder).filter(name => name.endsWith('.yml'))) {
    const lines = readFileSync(`${folder}/${name}`, 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (!/^\s*(?:-\s*)?uses\s*:/.test(line)) continue;
      if (!/^\s*(?:-\s*)?uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
        console.error(`${folder}/${name}:${index + 1}: action must use a full commit hash and tag comment`);
        process.exitCode = 1;
      }
    }
  }
}
WORKFLOW_PINS

step "workflows: no retired macOS runner (macos-13, macos-14)"
node --input-type=module <<'RETIRED_RUNNERS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
const retired = /\bmacos-1[34]\b/;
if (existsSync(folder)) {
  for (const name of readdirSync(folder).filter(name => name.endsWith('.yml'))) {
    const lines = readFileSync(`${folder}/${name}`, 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (retired.test(line)) {
        console.error(`${folder}/${name}:${index + 1}: retired runner macos-13 or macos-14; use macos-15-intel or macos-15`);
        process.exitCode = 1;
      }
    }
  }
}
RETIRED_RUNNERS

step "wheels.yml: py-v* trigger, publish job to PyPI, pinned actions, id-token only in publish"
node --input-type=module <<'WHEELS_PUBLISH'
import { readFileSync } from 'node:fs';
const text = readFileSync('.github/workflows/wheels.yml', 'utf8');
const lines = text.split('\n');
const fail = msg => { console.error(`.github/workflows/wheels.yml: ${msg}`); process.exitCode = 1; };
// Top-level "on:" block: the tags list must be py-v* only, and no v* tag trigger.
const tagLine = lines.find(l => /^\s+tags:/.test(l)) || '';
if (!/tags:\s*\["py-v\*"\]/.test(tagLine)) fail('the tag trigger must be exactly py-v*');
if (!/^\s+workflow_dispatch:/m.test(text)) fail('workflow_dispatch trigger is missing');
// Split jobs at two-space "name:" keys under "jobs:".
const jobsStart = lines.indexOf('jobs:');
const jobs = {};
let current = null;
for (const line of lines.slice(jobsStart + 1)) {
  const m = /^  ([A-Za-z0-9_-]+):\s*$/.exec(line);
  if (m) { current = m[1]; jobs[current] = []; continue; }
  if (current) jobs[current].push(line);
}
if (!jobs.publish) fail('job publish is missing');
else {
  const body = jobs.publish.join('\n');
  if (!/needs:\s*wheels\s*$/m.test(body)) fail('publish must need the build job wheels');
  if (!/runs-on:\s*ubuntu-24\.04\s*$/m.test(body)) fail('publish must run on ubuntu-24.04');
  if (!/startsWith\(github\.ref, 'refs\/tags\/py-v'\)/.test(body)) fail('publish must run only on refs/tags/py-v*');
  if (!/name:\s*pypi\s*$/m.test(body) || !/url:\s*https:\/\/pypi\.org\/p\/pyrmathsolar\s*$/m.test(body)) fail('publish environment must be pypi with url https://pypi.org/p/pyrmathsolar');
  if (!/pypa\/gh-action-pypi-publish@/.test(body)) fail('publish must use pypa/gh-action-pypi-publish');
  if (!/packages-dir:\s*dist/.test(body)) fail('publish must set packages-dir: dist');
  if (!/pattern:\s*wheels-\*/.test(body) || !/merge-multiple:\s*true/.test(body)) fail('publish must download wheels-* with merge-multiple');
  if (!/pyproject\.toml/.test(body)) fail('publish must check the version in python/pyproject.toml');
  if (!/pyrmathsolar-\*/.test(body)) fail('publish must check that dist files start with pyrmathsolar-');
}
// id-token: write only in publish.
for (const [name, body] of Object.entries(jobs)) {
  const has = body.some(l => /id-token:\s*write/.test(l));
  if (has !== (name === 'publish')) fail(`job ${name}: id-token: write must appear only in publish`);
}
WHEELS_PUBLISH
step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'RELEASE_FILES'
import json
from pathlib import Path
import re
import sys


def require(condition, message):
    if not condition:
        raise ValueError(message)


def scalar(value):
    value = value.strip()
    if value.startswith('"'):
        return json.loads(value)
    if value.startswith("'") and value.endswith("'"):
        return value[1:-1].replace("''", "'")
    return value


try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    fields = {}
    for line in citation.splitlines():
        match = re.fullmatch(r"([a-z-]+):\s*(.*)", line)
        if match:
            key, value = match.groups()
            require(key not in fields, f"duplicate CFF field {key}")
            fields[key] = scalar(value)
        owner = re.fullmatch(r'\s*(?:-\s*)?(orcid|doi|date-released):\s*(.*)', line)
        if owner:
            require(owner[2].strip() == '""', f"CFF {owner[1]} must be absent or empty")
    require(fields.get("cff-version") == "1.2.0", "CFF version must be 1.2.0")
    require(bool(fields.get("title")), "CFF title is required")
    require(fields.get("license") == "MIT OR Apache-2.0", "CFF license differs")
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    require(zenodo["title"] == fields["title"], "titles differ")
    require(zenodo["license"] == "MIT OR Apache-2.0", "Zenodo license differs")
    for key in ("doi", "publication_date"):
        require(zenodo[key] == "", f"Zenodo {key} must be empty")
    require(isinstance(zenodo["creators"], list) and zenodo["creators"], "creators required")
    for creator in zenodo["creators"]:
        require(creator["orcid"] == "", "creator orcid must be empty")
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f"release files: {error}")
RELEASE_FILES

step "crates.io package: file list and size"
python3 -I - <<'CRATE_PACKAGE'
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
ALLOWED_FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Extra paths of the Cargo.toml include list; each is read by a test or an example (a folder ends in /).
EXTRA = (
    "docs/guide/", "docs/go.md", "docs/validation-report.json",
    "docs/sverif/report.md", "docs/sverif/dod.md", "docs/sverif/followups.md",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def allowed(path):
    if path in ALLOWED or path.startswith(ALLOWED_FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    result = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    sys.exit(f"crates.io package: cargo package --list failed: {error}")
if result.returncode != 0:
    sys.exit(f"crates.io package: cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        sys.exit(f"crates.io package: path {path} is not allowed in the package")
for path in REQUIRED:
    if path not in paths:
        sys.exit(f"crates.io package: required file {path} is not in the package")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    sys.exit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
CRATE_PACKAGE

step "crates.io package: unpack it in a new folder and run its tests there (no python3, node or git)"
"$BASH" tools/ci/package_test.sh

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py
# The checker must find hand edits made in a temporary copy (under 1 s).
python3 -I tools/check_fixtures.py --self-test
# tests/data/MANIFEST is the output of its generator, not a hand-written file.
python3 -I tools/oracle/gen_data_manifest.py --check

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each public function that fits the bulk table is in it, and each has a citation or a listed gap"
python3 -I tools/check_bulk_table.py --self-test
python3 -I tools/check_bulk_table.py

step "each public function shows its sources and method, or is a listed gap (standard-library check)"
python3 -I tools/bibliography.py --check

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
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -z "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then
  echo "SKIPPED: no wasm/js JavaScript files for TypeScript checking"
else
  tsc -p tools/lint/tsconfig.lint.json
fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo test and clippy with simd"
cargo test --offline --locked $J --features simd
cargo test --offline --locked $J --no-default-features --features simd --test batch
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo clippy --offline --locked $J --no-default-features --features simd -- -D warnings

step "ARM64 NEON clippy and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "validation report equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: each in-scope function of docs/uncertainty-scope.md has a _u or _propagate form"
python3 -I tools/check_uncertain_scope.py
step "C library: the Rust form check fails when a C call is removed"
mkdir -p target
grep -v "rm_solar_airmass_kasten1966" capi/include/ricemath_solar_uncertain.h > target/header_without_call.h || true
if python3 -I tools/check_uncertain_scope.py target/header_without_call.h 2>/dev/null; then
  echo "the Rust form check passed with a C call removed" >&2
  exit 1
fi
step "every C uncertainty function has an Ada Measured form or a reasoned exception"
python3 -I tools/check_ada_uncertainty_coverage.py
python3 -I tools/check_ada_uncertainty_coverage.py --self-test
python3 -I tools/gen_ada_uncertain_docs.py --check
step "user text: no plan rows, task names or Row/task before a task name in user pages"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-solar-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_solar_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-solar-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_solar_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_solar_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_solar_capi -lm -o target/capi/example-shared
  awk 'f==1 && $0=="```" {exit} f==1 {print} f==0 && m==1 && $0=="```text" {f=1} /^<!-- expected output of capi\/examples\/example.c -->$/ {m=1}' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.out
  diff -u target/capi/example.expected target/capi/example.out
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.out
  diff -u target/capi/example.expected target/capi/example-shared.out

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
# The tag ricemath_capi builds go/cgo, which links the C library of this clone.
GO_TAGS="ricemath_capi"
GO_LINT_TAGS="ricemath_capi"

require_tool java
require_tool javac
require_tool javadoc
require_tool jar

step "Java: Java 22 FFM binding, header coverage, replay, errors and threads"
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/solar/*.java java/src/test/java/com/ricemath/solar/*.java
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/javadoc java/src/main/java/com/ricemath/solar/*.java
cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/java/fixture_results.tsv
RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" RICEMATH_SOLAR_RESULTS="$PWD/target/java/fixture_results.tsv" java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.solar.BindingTest

RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.solar.UncertainTest
RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.solar.OverloadTest
RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.solar.ReferenceTest
RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.solar.SingleDiodeTest
RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.solar.PerezTest
RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.solar.BulkTest
java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.solar.LoaderTest
java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.solar.UserPageTest

step "Java: jar with the C library for this platform, replay from the jar, pom.xml and maven.yml"
java_arch=$(uname -m); [ "$java_arch" = arm64 ] && java_arch=aarch64
java_platform="linux-$java_arch"
rm -rf target/java/jar-root
mkdir -p "target/java/jar-root/native/$java_platform"
cp -R target/java/classes/. target/java/jar-root/
cp target/release/libricemath_solar_capi.so "target/java/jar-root/native/$java_platform/"
jar --create --file target/java/ricemath-solar-gate.jar -C target/java/jar-root .
(
  unset RICEMATH_SOLAR_LIB
  RICEMATH_SOLAR_RESULTS="$PWD/target/java/fixture_results.tsv" java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp target/java/ricemath-solar-gate.jar com.ricemath.solar.BindingTest
)
python3 -I - <<'JAVA_POM'
import re, sys, pathlib, xml.etree.ElementTree as ET
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
pom = ET.parse("java/pom.xml").getroot()
text = lambda path: (pom.findtext(path, namespaces=ns) or "").strip()
cargo = re.search(r'^version = "([^"]+)"', pathlib.Path("Cargo.toml").read_text(), re.M).group(1)
errors = []
for field in ("groupId", "artifactId", "version", "name", "description", "url", "scm/url", "scm/connection",
              "developers/developer/name"):
    if not text("m:" + field.replace("/", "/m:")): errors.append("pom.xml lacks " + field)
if text("m:groupId") != "com.ricemath": errors.append("groupId")
if text("m:artifactId") != "ricemath-solar": errors.append("artifactId")
if text("m:version") != cargo: errors.append(f"pom.xml version {text('m:version')} differs from Cargo.toml {cargo}")
if text("m:url") != "https://ricemath.com": errors.append("url")
names = [e.text for e in pom.findall("m:licenses/m:license/m:name", ns)]
if len(names) != 2 or not any("MIT" in n for n in names) or not any("Apache" in n for n in names): errors.append("licences")
if pom.find("m:dependencies", ns) is not None: errors.append("pom.xml lists a dependency")
plugins = {e.text for e in pom.findall("m:build/m:plugins/m:plugin/m:artifactId", ns)}
if not {"maven-source-plugin", "maven-javadoc-plugin"} <= plugins: errors.append("source and javadoc jars")
flow = pathlib.Path(".github/workflows/maven.yml").read_text()
if "environment: maven-central" not in flow: errors.append("maven.yml environment")
if re.search(r"uses:\s*ricemath/", flow): errors.append("maven.yml uses a workflow of another repository")
if len(re.findall(r"startsWith\(github\.ref, 'refs/tags/v'\)", flow)) != 1: errors.append("maven.yml publish condition")
if errors: sys.exit("java pom or workflow: " + "; ".join(errors))
JAVA_POM

require_tool dotnet

step "C#: build, format, header coverage, replay, errors and threads (csharp/)"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
mkdir -p target/csharp
dotnet restore csharp/tests/RiceMath.Solar.Tests.csproj --configfile csharp/NuGet.Config
dotnet build csharp/tests/RiceMath.Solar.Tests.csproj --no-restore -c Release -o target/csharp/out
dotnet format csharp/tests/RiceMath.Solar.Tests.csproj --verify-no-changes --no-restore
RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" RICEMATH_SOLAR_RESULTS="$PWD/target/java/fixture_results.tsv" dotnet target/csharp/out/RiceMath.Solar.Tests.dll
env -u RICEMATH_SOLAR_LIB dotnet target/csharp/out/RiceMath.Solar.Tests.dll loader

step "C#: nuget.yml rules"
python3 -I - <<'CS_FLOW'
import pathlib, re, sys
flow = pathlib.Path(".github/workflows/nuget.yml").read_text()
errors = []
if "environment: nuget" not in flow: errors.append("environment")
if re.search(r"uses:\s*ricemath/", flow): errors.append("uses a workflow of another repository")
for m in re.finditer(r"^\s*-?\s*uses:\s*(\S+)", flow, re.M):
    if not re.search(r"@[0-9a-f]{40}$", m.group(1)): errors.append("action without a full commit id: " + m.group(1))
if len(re.findall(r"startsWith\(github\.ref, 'refs/tags/v'\)", flow)) != 1: errors.append("publish condition")
if "NUGET_API_KEY is not set" not in flow: errors.append("missing-secret message")
if errors: sys.exit("nuget.yml: " + "; ".join(errors))
CS_FLOW

step "C#: NuGet package for this platform, replay against the package (csharp/)"
cs_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$cs_version" ] || fail "no version in Cargo.toml"
grep -q "<Version>$cs_version</Version>" csharp/src/RiceMath.Solar.csproj || fail "csharp/src/RiceMath.Solar.csproj version is not $cs_version of Cargo.toml"
case "$(uname -m)" in aarch64|arm64) cs_rid=linux-arm64 ;; *) cs_rid=linux-x64 ;; esac
cs_stage="$PWD/target/csharp/stage"
cs_pkg="$PWD/target/csharp/pkg"
cs_run="$PWD/target/csharp/package-out"
cs_cache="$PWD/target/csharp/nuget-cache"
rm -rf "$cs_stage" "$cs_pkg" "$cs_run" "$cs_cache" csharp/package-tests/obj csharp/package-tests/bin
mkdir -p "$cs_stage/runtimes/$cs_rid/native" "$cs_pkg"
cp target/release/libricemath_solar_capi.so "$cs_stage/runtimes/$cs_rid/native/"
dotnet pack csharp/src/RiceMath.Solar.csproj -c Release -o "$cs_pkg" -p:NativeStage="$cs_stage"
cs_nupkg="$cs_pkg/RiceMath.Solar.$cs_version.nupkg"
test -s "$cs_nupkg" || fail "package $cs_nupkg was not made"
python3 - "$cs_nupkg" "$cs_version" "$cs_rid" <<'CS_NUPKG'
import re, sys, zipfile
path, version, rid = sys.argv[1:4]
z = zipfile.ZipFile(path)
names = z.namelist()
spec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
errors = []
for tag, want in (("id", "RiceMath.Solar"), ("version", version), ("license", "MIT OR Apache-2.0"), ("readme", "README.md")):
    if not re.search(r"<%s[^>]*>%s</%s>" % (tag, re.escape(want), tag), spec): errors.append("nuspec " + tag)
if not re.search(r"<repository[^>]*url=\"[^\"]+\"", spec): errors.append("nuspec repository")
if "<dependency " in spec: errors.append("nuspec has a dependency")
if "runtimes/%s/native/libricemath_solar_capi.so" % rid not in names: errors.append("native library missing")
if "README.md" not in names: errors.append("README.md missing")
if not any(n.endswith(".xml") and n.startswith("lib/") for n in names): errors.append("XML documentation missing")
if errors: sys.exit("nupkg: " + "; ".join(errors))
CS_NUPKG
export NUGET_PACKAGES="$cs_cache"
dotnet restore csharp/package-tests/RiceMath.Solar.PackageTests.csproj --configfile csharp/package-tests/NuGet.Config -p:PackageVersion="$cs_version"
dotnet build csharp/package-tests/RiceMath.Solar.PackageTests.csproj --no-restore -c Release -p:PackageVersion="$cs_version" -o "$cs_run"
env -u RICEMATH_SOLAR_LIB RICEMATH_SOLAR_RESULTS="$PWD/target/java/fixture_results.tsv" dotnet "$cs_run/RiceMath.Solar.PackageTests.dll"
unset NUGET_PACKAGES

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet ${GO_TAGS:+-tags $GO_TAGS} ./...)
for fixture in go/testdata/fixtures/*; do
  original="tests/fixtures/$(basename "$fixture")"
  cmp -s "$fixture" "$original" || fail "Go fixture copy differs: $fixture and $original"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ${GO_TAGS:+-tags $GO_TAGS} ./...)
# Wait for the lock when another worktree runs golangci-lint; every check still runs.
(cd go && golangci-lint run --allow-serial-runners ${GO_LINT_TAGS:+--build-tags $GO_LINT_TAGS} ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test ${GO_TAGS:+-tags $GO_TAGS} -race -count=1 ./... && CGO_ENABLED=1 go test ${GO_TAGS:+-tags $GO_TAGS} -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 &&
  test "$(go list -m)" = ricemath.com/solar && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

# Ada (ada/): the build writes only under target/ada. A missing tool prints one SKIPPED line.
export ADA_OBJ_DIR="$PWD/target/ada"
# The gnatcheck wrapper folder is not on the default PATH; put it first when it exists.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; fi
# AUnit is installed as /usr/share/gpr/aunit.gpr.
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
ada_have() { command -v "$1" >/dev/null 2>&1; }
ada_aunit() {
  mkdir -p target/ada/probe
  printf 'with "aunit"; project Probe is for Source_Dirs use (); for Object_Dir use "."; end Probe;\n' > target/ada/probe/probe.gpr
  gprls -P target/ada/probe/probe.gpr >/dev/null 2>&1
}
step "Ada: build with warnings as errors (ada/)"
if ada_have gprbuild; then
  gprbuild -j2 -P ada/ricemath_solar.gpr -p -q
else echo "SKIPPED: gprbuild"; fi
step "Ada: gnatformat --check"
if ada_have gnatformat; then
  gnatformat --check --no-project ada/src/*.ads ada/src/*.adb ada/tests/src/*.ads ada/tests/src/*.adb
else echo "SKIPPED: gnatformat"; fi
step "Ada: gnatcheck"
if ada_have gnatcheck; then
  # gnatcheck resolves -from relative to the project folder, so pass the absolute path.
  gnatcheck -P ada/ricemath_solar.gpr -rules -from="$PWD/ada/gnatcheck.rules" || { echo "gnatcheck failed; findings:"; cat target/ada/lib/gnatcheck.out 2>/dev/null; exit 1; }
else echo "SKIPPED: gnatcheck"; fi
step "Ada: gnatprove level 2, silver, on the SPARK units"
# Bounded strings put the initial units outside SPARK; later rows add SPARK units.
if ada_have gnatprove &&
  grep -Eq 'SPARK_Mode[[:space:]]*(=>[[:space:]]*On|\([[:space:]]*On[[:space:]]*\))' ada/src/*.ad[bs]; then
  gnatprove -P ada/ricemath_solar.gpr --level=2 --mode=silver --warnings=error -j2 --subdirs=prove
else echo "SKIPPED: gnatprove"; fi
step "Ada: AUnit tests (Float and Long_Float)"
if ada_have gprbuild; then
  if ! ada_aunit; then echo "ERROR: AUnit not found (aunit.gpr) for the Ada tests"; exit 1; fi
  gprbuild -j2 -P ada/tests/ricemath_solar_tests.gpr -p -q
  (cd ada && "$ADA_OBJ_DIR/bin/test_runner")
else echo "SKIPPED: aunit"; fi
step "Ada: the build left no file under ada/"
test -z "$(git ls-files --others --exclude-standard -- ada)"

step "Fortran: fpm build and tests, fixture replay and error cases (fortran/)"
cargo build --offline --locked $J --release -p ricemath-solar-capi
mkdir -p target/fortran
cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/fortran/fixture_results.tsv
(
  cd fortran
  RICEMATH_SOLAR_FIXTURES="$PWD/../tests/fixtures/values.tsv" RICEMATH_SOLAR_RESULTS="$PWD/../target/fortran/fixture_results.tsv" fpm test --flag "-Wall -Wextra -std=f2018" \
    --link-flag "-Wl,--whole-archive $PWD/../target/release/libricemath_solar_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm"
)
step "Fortran: the build left no file under fortran/ outside the ignore list"
test -z "$(git ls-files --others --exclude-standard -- fortran)"

step "COBOL: generated files are current; replay, error cases and examples with cobc (cobol/)"
python3 -I cobol/tools/gen_cobol.py --check
cobc_version=$(cobc --version | sed -n 's/^cobc (GnuCOBOL) \([0-9][0-9]*\)\..*/\1/p')
test "${cobc_version:-0}" -ge 3 || fail "cobc must be GnuCOBOL 3 or later"
cargo build --offline --locked $J --release -p ricemath-solar-capi
mkdir -p target/cobol
cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/cobol/fixture_results.tsv
sh cobol/tests/run_tests.sh target/release/libricemath_solar_capi.a target/cobol/fixture_results.tsv target/cobol/out
step "COBOL: the build left no file under cobol/ outside the ignore list"
test -z "$(git ls-files --others --exclude-standard -- cobol)"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-solar-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_solar_wasm.wasm target/wasm/solar.wasm
node wasm/tests/check-types.mjs target/wasm/solar.wasm
node wasm/tests/uncertain.mjs target/wasm/solar.wasm
node wasm/tests/perez.mjs target/wasm/solar.wasm
node wasm/tests/single_diode.mjs target/wasm/solar.wasm
node wasm/tests/whole_task.mjs target/wasm/solar.wasm
node wasm/tests/disc.mjs target/wasm/solar.wasm
node wasm/tests/bulk.mjs target/wasm/solar.wasm
cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/solar.wasm target/wasm/fixture_results.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/solar.wasm > target/wasm/example.out
awk 'f==1 && $0=="```" {exit} f==1 {print} f==0 && m==1 && $0=="```text" {f=1} /^<!-- expected output of wasm\/js\/example.mjs -->$/ {m=1}' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.out

step "WebAssembly: npm page wasm/js/README.md, example output and links"
node --test wasm/tests/readme.mjs

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" RICEMATH_SOLAR_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" python3 -m pytest -q -p no:cacheprovider tests/test_bdd_solar_python_uncertainty.py
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" python3 -m pytest -q -p no:cacheprovider tests/test_bdd_bulk_bindings.py
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" python3 -m pytest -q -p no:cacheprovider tests/test_bdd_bulk_docs.py
python3 -I tools/gen_python_uncertain_stubs.py --check
step "Python: public types are complete (pyright)"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathsolar --ignoreexternal

step "Python version equals the crate version"
bash tools/python/version_check.sh

step "Python: pyo3 module and wheel (maturin, abi3): build, install in a fresh venv, replay through pyo3"
# Not skipped: a missing maturin, venv or pytest fails the step.
bash tools/python/wheel_step.sh

step "Python: source package (no built C library), keep.rs current, free-threaded feature check"
python3 -I tools/gen_keep.py --check
(cd python/pyo3 && CARGO_TARGET_DIR="$PWD/../../target/pyo3-free-threaded" cargo check --offline --locked --quiet --no-default-features --features free-threaded)
rm -rf target/sdist-out
bash tools/python/build_sdist.sh target/sdist-out
python3 -I - target/sdist-out <<'SDIST_FILES'
import glob
import sys
import tarfile

(archive,) = glob.glob(sys.argv[1] + "/pyrmathsolar-*.tar.gz")
with tarfile.open(archive) as tar:
    names = [n.split("/", 1)[1] for n in tar.getnames() if "/" in n]
for need in ("Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "capi/Cargo.toml",
             "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/keep.rs"):
    assert need in names, f"source package lacks {need}"
for folder in ("src/", "capi/src/", "python/pyo3/src/"):
    assert any(n.startswith(folder) and n.endswith(".rs") for n in names), f"no Rust source in {folder}"
bad = [n for n in names if n.lower().endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
assert not bad, f"built files in the source package: {bad}"
print(f"source package: {len(names)} files, Rust sources and licences present, no built library")
SDIST_FILES
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv

step "Perl: perl -c and podchecker (perl/)"
while IFS= read -r -d '' f; do
  perl -Iperl/lib -c "$f"
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0)
while IFS= read -r -d '' f; do
  if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
    printf '%s\n' "$out"; exit 1
  fi
  printf '%s\n' "$out"
  if printf '%s\n' "$out" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
done < <(find perl -type f -name '*.pm' -print0)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Check suppression syntax.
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
perlcritic --profile perl/.perlcriticrc perl

step "Perl: perltidy -st shows no change"
while IFS= read -r -d '' f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0)

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-solar-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so" RICEMATH_SOLAR_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball smoke check"
perl_lib="$PWD/target/release/libricemath_solar_capi.so"
perl_copy="$(mktemp -d)"
perl_unpack="$(mktemp -d)"
cp -R perl/. "$perl_copy/"
(cd "$perl_copy" && perl Makefile.PL && nice -n 10 make -j 2 distcheck && nice -n 10 make -j 2 dist)
tar -xzf "$perl_copy/Math-RiceMath-Solar-v0.1.2.tar.gz" -C "$perl_unpack"
(
  unset RICEMATH_SOLAR_RESULTS
  cd "$perl_unpack/Math-RiceMath-Solar-v0.1.2"
  perl Makefile.PL
  RICEMATH_SOLAR_LIB="$perl_lib" nice -n 10 make -j 2 test
)

step "R: build and test the package in r/ against the C library"
r_lib="$PWD/target/r-lib"
rm -rf "$r_lib" r/src/*.o r/src/*.so
mkdir -p "$r_lib"
# Run the shell blocks of the Install section of r/README.md exactly as written
# (without git clone and cd), with neither variable set by the gate, into $r_lib.
r_cmds="$(mktemp)"
awk '/^## Install/{s=1} /^## Quick start/{s=0} s && /^```sh$/{f=1; next} f && /^```$/{f=0; next} f' r/README.md \
  | grep -Ev '^(git clone|cd )' > "$r_cmds"
(env -u RICEMATH_SOLAR_INCLUDE -u RICEMATH_SOLAR_LIB_DIR R_LIBS="$r_lib" bash -e "$r_cmds")
rm -f "$r_cmds" r/src/*.o r/src/*.so
(cd r/tests && R_LIBS="$r_lib" RICEMATH_SOLAR_FIXTURES="$PWD/../../tests/fixtures/values.tsv" \
  Rscript -e 'library(testthat); library(ricemathsolar); res <- as.data.frame(test_dir("testthat", reporter = "summary", stop_on_failure = TRUE))')

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
# Validate justification syntax.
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
  # Only mh_metric supports --ci in released MISS_HIT versions.
  if "$tool" --help | grep -q -- --ci; then "$tool" --ci matlab/
  else "$tool" --brief matlab/; fi
done
step "MATLAB: MEX gateway C lint"
octave_inc=$(mkoctfile -p OCTINCLUDEDIR)
mex_flags=(-std=c99 -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$octave_inc")
gcc "${mex_flags[@]}" -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- "${mex_flags[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I"$octave_inc" -i"$octave_inc" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-solar-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_solar_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_solar_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/matlab/fixture_results.tsv
cargo run --offline --locked $J --quiet --example panel_energy_day_records > target/matlab/panel_energy_day_results.tsv
# Octave writes test output under a temporary directory outside the checkout (test_pkg refuses
# an output path inside the checkout), and a failing packaging test fails the gate on its own.
matlab_tmp=$(mktemp -d "${RUNNER_TEMP:-/tmp}/ricemath-solar-matlab.XXXXXX")
case "$matlab_tmp" in "$PWD"/*) echo "MATLAB temporary directory is inside the checkout" >&2; exit 1;; esac
octave_path="addpath('$PWD/matlab/src', '$PWD/matlab/generated', '$PWD/target/matlab', '$PWD/matlab/tests')"
TMPDIR="$matlab_tmp" RICEMATH_SOLAR_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "$octave_path; exit(run_tests())"
TMPDIR="$matlab_tmp" octave --no-gui --no-window-system --norc --quiet --eval "$octave_path; try, test_pkg(); catch err, disp(err.message); exit(1); end; exit(0)"
rm -rf -- "$matlab_tmp"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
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
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: excel/manifest.xml is not present"; fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_SOLAR_WASM="$PWD/target/wasm/solar.wasm" RICEMATH_SOLAR_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-solar-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-solar-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_solar_capi.a"
# -static-libgcc: -shared otherwise imports libgcc_s_seh-1.dll, and wine's LoadLibrary returns 126.
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_solar.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
cp -f "$("$XLL_CC" -print-file-name=libgcc_s_seh-1.dll)" "$("$XLL_CC" -print-file-name=libwinpthread-1.dll)" target/xll/
# Wine's API set schema has no api-ms-win-core-synch-l1-2-0, so LoadLibrary of the
# XLL returns 126. KERNELBASE exports the three functions; forward them.
cat > target/xll/synch.def <<'EOF'
LIBRARY "api-ms-win-core-synch-l1-2-0"
EXPORTS
    WaitOnAddress=KERNELBASE.WaitOnAddress
    WakeByAddressAll=KERNELBASE.WakeByAddressAll
    WakeByAddressSingle=KERNELBASE.WakeByAddressSingle
EOF
printf '%s\n' 'void xll_synch_anchor(void) {}' > target/xll/synch.c
"$XLL_CC" -shared -o target/xll/api-ms-win-core-synch-l1-2-0.dll target/xll/synch.c target/xll/synch.def
step "XLL: clang-tidy and cppcheck"
XLL_SYS_INCLUDE=$("$XLL_CC" -print-sysroot)/include
# Debian's cross compiler has no sysroot; its public headers sit by the tools.
if [ ! -d "$XLL_SYS_INCLUDE" ]; then XLL_SYS_INCLUDE="$(dirname "$(command -v "$XLL_CC")")/../x86_64-w64-mingw32/include"; fi
# Keep Clang's standard headers ahead of MinGW's, including the size_t provider.
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -idirafter "$XLL_SYS_INCLUDE"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-solar-wasm --example fixture_results > target/xll/fixture_results.tsv
# Load by file name from the executable directory. A relative path is resolved
# from the Windows working directory, which a new wine prefix does not keep,
# and LoadLibrary then returns 126.
(
  cd target/xll
  WINEPREFIX="$PWD/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
    wine harness.exe ricemath_solar.xll fixture_results.tsv ../../tests/fixtures
)

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
