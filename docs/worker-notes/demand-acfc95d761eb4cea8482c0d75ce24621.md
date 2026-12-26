Plan: port airmass_kasten1966, disc_kn, disc to go, ada, wasm, excel; tests, docs, changelog. Check existing state first.
Applied prior-branch (fx10) go/ada/wasm/docs patch cleanly. Next: verify tests, add excel, CHANGELOG, note in disc doc.
excel src+tests written; next build wasm, run excel tests, regenerate functions.json, docs/excel.md, disc note, CHANGELOG, catalog
excel done + docs/excel.md; tests pass. next: check_pages, go test, ada, catalog languages line, disc note, CHANGELOG
- 2026-12-26T07:04:18Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: ada/src/ricemath_solar-decomposition.adb, ada/src/ricemath_solar-decomposition.ads, ada/tests/src/disc_tests.adb, ada/tests/src/disc_tests.ads, ada/tests/src/test_runner.adb, docs/ada.md, docs/excel.md, docs/go.md, docs/wasm.md, docs/worker-notes/demand-acfc95d761eb4cea8482c0d75ce24621.md, excel/examples/example.ts, excel/generated/functions.json.
final: changelog, note, catalog done; go/ada/wasm/excel tests pass; whole gate not run.
