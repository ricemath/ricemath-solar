# Worker notes: SOLAR-FUNCTIONS-IN-XLL

- Goal: add the missing Excel XLL function `perez_components` (C name, prefix rm_solar_ removed).
- Plan: read AGENTS.md and excel-xll/src list files; check how a finished same-kind function is done; add a replay test; add folder coverage test if missing; update docs/pages and CHANGELOG.
- Limit: do not run the whole gate (too slow). Run only focused tests for changed files.
