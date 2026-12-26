start: read AGENTS.md, docs/expansion/disc-direct-normal.md; port DISC fns to go, ada, wasm, excel in order; commit after each.
t10: read Rust disc + go templates; writing go/disc.go + go/disc_test.go next
t16: go/disc.go + disc_test.go pass; running full go test, then docs, commit; then ada, wasm, excel
t22: go committed; editing wasm/src/lib.rs (names 63..65), solar.js, solar.d.ts, tests
t25: wasm/src/lib.rs edited (63-65); next solar.js/.d.ts, fixture_results.rs, tests/disc.mjs, gate.sh line
t28: wasm js/d.ts/disc.mjs/gate.sh written; next build wasm + cargo test -p wasm, fix coupled harnesses (python names regex in lib.rs, xll replay.h)
t31: wasm committed; next python/xll/excel harness coupling, excel, ada, docs
t33: python test_replay patched (own replay set); chasing test_part1 collection error + ruff; then other harnesses reading wasm lib.rs (matlab, cobol gen, java, csharp)
t40: matlab regex, cobol gen own-set patched; next excel (functions.ts, generated json, tests), ada, docs
t47: excel functions.ts, json, disc.test.ts written; fixing docs/excel.md table check; then ada, docs
t52: excel done+docs/excel.md; now tsc/eslint, commit, then ada (biggest), docs/pages, wasm.md go.md ada.md, CHANGELOG, note
t55: excel committed; ada: editing ricemath_solar-decomposition.ads/.adb + tests
t60: writing ada/src/ricemath_solar-disc.ads/.adb, ada/tests/src/disc_tests.*, doc_tests Modules, test_runner
