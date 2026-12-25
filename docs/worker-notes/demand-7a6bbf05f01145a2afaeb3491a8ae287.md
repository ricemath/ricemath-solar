# Worker notes: SOLAR-FUNCTIONS-IN-XLL

- Goal: add the missing Excel XLL function `perez_components` (C name, prefix rm_solar_ removed).
- Plan: read AGENTS.md and excel-xll/src list files; check how a finished same-kind function is done; add a replay test; add folder coverage test if missing; update docs/pages and CHANGELOG.
- Limit: do not run the whole gate (too slow). Run only focused tests for changed files.
- Found perez_components already in udf_list.h, xll.c, replay.h and docs from prior run. mingw syntax check of xll.c and harness.c passes. Next: build capi windows lib and run harness under wine.
- Harness check expected 59 rows; now 60 with perez_components. Fixed harness.c count to 60. Wine replay: 0 differences, 0 failures.
- Last line: committing harness.c fix; no other changes needed. Remaining: none in scope.
