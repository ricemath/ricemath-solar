Start: read AGENTS.md, inspect failing python/tests/test_replay.py and test_threads*.py, find cause (likely function-name table / DISC rows mapping after merge).
Fix: test_replay.py indexed NAMES without perez gaps -> DISC numbers 57-59 shifted. Use ALL_NAMES for index. Next: run tests (needs RICEMATH_SOLAR_RESULTS).
