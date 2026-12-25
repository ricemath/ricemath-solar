Plan: port single_diode (6 fns) to Go first, then Ada, wasm, excel; docs+changelog. Commit per language.
Ada lib src/ricemath_solar-single_diode.ad[sb] written; writing ada test
Ada done: tests pass (bad_rows error is from custom obj dir, unrelated). Next wasm, excel, docs.
wasm wired (lib.rs, solar.js, d.ts, fixture_results, tests/single_diode.mjs, gate line). building wasm + running node tests
excel done (functions.ts, json, tests pass but docs/excel.md table needed). Now docs: excel.md go.md ada.md wasm.md functions.md note CHANGELOG
