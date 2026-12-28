Task: clear the listed lint findings while preserving behavior and public APIs.
Read PLAN.md, AGENTS.md and provenance before editing; inspect the scoped sites.
Fix the code rather than weaken lint configuration; shrink only matching baselines.
Run focused language checks and gate steps; the full gate is reserved for the factory.
Initial checks: Ruff reproduces 171 findings; tsc passes on the base. Rust baseline has no targeted entries. Starting source edits and checking generated text preservation.
