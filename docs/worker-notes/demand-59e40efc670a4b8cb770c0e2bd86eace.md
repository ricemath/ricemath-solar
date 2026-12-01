Will fix the reported generator import and type-check findings within the authorized file set.
Read PLAN.md and AGENTS.md first; preserve the existing solar algorithm and generated reference coverage.
Will inspect generator annotations, run focused Rust tests, and run tools/gate.sh before handoff.
Reproduced all four findings. Static Backend annotations exposed its object scalar alias, so added a structural protocol for runtime-selected numeric operations instead; pyright and ruff pass, as do all three focused Rust tests.
Completed: pyright reports zero errors, Ruff passes, focused sun_times tests pass, and tools/gate.sh ends GATE GREEN. Running the generator with the oracle interpreter into a temporary directory reproduced the reference data byte for byte. Existing route S residual warning remains unchanged; this attempt fixes the reported import/type findings only.
