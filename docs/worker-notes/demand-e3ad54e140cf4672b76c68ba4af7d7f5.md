I will inspect the validation report lint exceptions and repository rules.
I will clear the two exceptions while preserving report behavior and arithmetic.
I will reduce only the matching lint baseline and run focused checks plus tools/gate.sh.
Baseline workspace Clippy passed; removing the two exceptions exposes 19 sites in the imported tests/common helper. I will keep that protected helper unchanged and use checked replay in the example, preserving its arithmetic and report bytes.
Added checked replay and negative tests for malformed rows, missing columns, wrong results, and absent functions; removed the two-count baseline entry. Initial compile found a macro propagation typo and redundant io qualification; both are corrected and focused checks are running.
Checked replay passes Clippy and lint standard v1 with zero baseline exceptions; generated report compares byte-identically to docs/validation-report.json. Gate passed fixture hashes, docs, formatting, Clippy, lint checks, and C lint; remaining language replay checks are running.
