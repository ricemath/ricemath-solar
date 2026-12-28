#!/usr/bin/env bash
# Swift gate: generator check, build with warnings as errors, XCTest tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "swift/gate.sh: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-solar-capi
LIB="$PWD/target/release/libricemath_solar_capi.so"
[ -f "$LIB" ] || fail "the C library was not built: $LIB"

# The replay data is the committed table that the Java ReferenceTest replays; no earlier step writes it.
[ -f tests/data/uncertain_reference.tsv ] || fail "the replay data tests/data/uncertain_reference.tsv is missing"

OUT="$PWD/target/swift"
mkdir -p "$OUT"
FLAGS=(--package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")

swift test "${FLAGS[@]}" 2>&1 | tee "$OUT/test.log"
grep -Eq "^[[:space:]]*Executed [1-9][0-9]* tests?, with 0 failures" "$OUT/test.log" \
  || fail "no executed XCTest test, or a test failed"
if grep -Eq "skipped|error:" "$OUT/test.log"; then fail "a test was skipped or gave an error"; fi

# The example and its output come from the page; the example file must be the same text.
python3 -I - "$OUT" <<'PY'
import pathlib
import re
import sys

out = pathlib.Path(sys.argv[1])
page = pathlib.Path("swift/README.md").read_text(encoding="utf-8")
code = re.search(r"## Complete example.*?```swift\n(.*?)```", page, re.DOTALL)
text = re.search(r"The output is:\n\n```text\n(.*?)```", page, re.DOTALL)
if not code or not text:
    sys.exit("swift/gate.sh: the page has no example or no output block")
source = pathlib.Path("swift/Sources/RiceMathSolarExample/main.swift").read_text(encoding="utf-8")
if source != code[1]:
    sys.exit("swift/gate.sh: the example of the page differs from the example program")
(out / "expected.txt").write_text(text[1], encoding="utf-8")
PY
swift run "${FLAGS[@]}" RiceMathSolarExample > "$OUT/actual.txt"
diff "$OUT/expected.txt" "$OUT/actual.txt" || fail "the output of the example differs from the page"
echo "Swift gate ok"
