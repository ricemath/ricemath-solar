Start: read AGENTS.md, inspect failing python/tests/test_replay.py and test_threads*.py, find cause (likely function-name table / DISC rows mapping after merge).
Fix: test_replay.py indexed NAMES without perez gaps -> DISC numbers 57-59 shifted. Use ALL_NAMES for index. Next: run tests (needs RICEMATH_SOLAR_RESULTS).
- 2026-12-25T22:06:26Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-86eb3e186f504cbeb949993a4d8a1abf.md, python/tests/test_replay.py, tools/check_ada_uncertainty_coverage.py, tools/gate.sh.
Done: python/tests all pass (509 passed), ruff clean. Committing.
