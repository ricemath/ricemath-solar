Implement the twenty remaining generic C wrappers in f64 and f32 using the existing error-detail helpers.
Read the repository plan, provenance rules, core signatures and C boundary before editing.
Add bit-equality, exact-example, status-code, null-output and detail-overwrite tests first.
Run the focused C library tests and tools/gate.sh; keep edits within the requested C file and this required record.
- 2026-12-02T10:07:47Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-371334b4df6d40dbada5a8ddb9a93e74.md.
Added the shared test table first; the focused test failed with missing symbols for all forty exports as intended. Added the two wrapper macros and twenty export lines; checking the focused tests next.
The gate now passes formatting, clippy and all lint checks; workspace tests are running. New error-detail cases seed nonzero numerical fields to verify stale data is overwritten.
