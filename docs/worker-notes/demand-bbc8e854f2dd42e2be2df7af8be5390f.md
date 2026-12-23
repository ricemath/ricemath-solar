Continue the delta-T language implementation at the current source head.
Read the repository plan and rules, then correct the reported Python test typing errors.
Run focused Python replay, coverage, threading, and delta-T tests, followed by the declared project gate.
Preserve the existing task scope, reference data, and Rust implementation.
Changed the delta-T test helper and native fixture annotations from object to ModuleType, matching adjacent pyo3 tests; focused tests and static checks are running.
Focused delta-T, replay, and thread tests passed: 15 passed and 4 existing skips in 10.95 seconds. Pyright reports zero errors or warnings; Ruff check and format check pass. The full project gate is running.
The full gate passed fixture integrity, page coverage, lint checks, core Rust tests, and the previously failing C invalid-input/null-pointer test; it continues through binding checks.
