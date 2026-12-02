Review the existing transposition work and its generator bloat finding.
Reuse the established oracle helper without changing protected files.
Run focused Rust tests and the project gate; preserve generated data correctness.
Focused transposition replay passed before editing. Merged generator case construction into main to reduce added functions to eight; retained functools.partial for derivatives.
Merging case construction into main exceeded Python branch limits. Kept inputs separate and moved script execution into the standard __main__ guard; Ruff now passes with eight task functions.
Final verification: eight task functions; generator regenerated both datasets byte-identically; Ruff and focused replay passed. Full tools/gate.sh passed through GATE GREEN, including no_std and microcontroller checks. Protected paths unchanged.
