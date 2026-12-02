Implement the three closed-form diffuse transposition models within the assigned file set.
Start with Rust replay and property tests that fail before implementation.
Generate independent mpmath and numpy data; preserve all existing fixtures and tools.
Run the focused tests and project gate, then record the outcome.
Read the repository rules and existing replay/generator conventions; CodeGraph has zero indexed nodes. Writing tests first.
Initial focused test fails on missing APIs. Oracle differentiation at zero DNI crossed the square-root domain; skip zero-weight derivatives. Horizontal-limit tests follow the equations: Klucher requires F=0 and Reindl requires an inactive horizon floor.
Both replay types and route P pass. Gate stopped on generator complexity; extract domain cases, add negative-clamp rows, and reduce the file-set line count.
Added negative-clamp rows for all models. Correcting the C8 exact-zero scale convention to avoid large k from numerical derivative residuals.
Gate reached GATE GREEN. Final data has 210 rows per type, k=16 throughout, and the file set is below 400 lines; rerun the gate after the final data and documentation edits.
Complete: final focused replay and property tests pass, git diff --check passes, and final tools/gate.sh ends GATE GREEN, including no_std and microcontroller builds.
