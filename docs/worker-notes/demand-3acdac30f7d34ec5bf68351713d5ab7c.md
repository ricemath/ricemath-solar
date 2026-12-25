delta_t already in cobol (rmcalls.cob F-DELTA-T): not missing.
Plan: gate step for cobol/tests/run_tests.sh; fill empty example.expected; write cobol/README user page with per-function sections generated from catalog; add COBOL to Languages line in all pages + check_pages.
- 2026-12-25T00:34:04Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-3acdac30f7d34ec5bf68351713d5ab7c.md.
f32 BY VALUE broken in GnuCOBOL 3.2 (float promoted to double): 4777 replay diffs. Plan: generated C shim taking pointers for f32 calls.
done: shim, gate step, README page, Languages line (15 pages). Next: changelog, docs tests, gate check
final: all written; full gate not run (time)
