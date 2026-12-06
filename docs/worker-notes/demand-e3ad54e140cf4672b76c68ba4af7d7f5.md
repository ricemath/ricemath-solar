I will inspect the validation report lint exceptions and repository rules.
I will clear the two exceptions while preserving report behavior and arithmetic.
I will reduce only the matching lint baseline and run focused checks plus tools/gate.sh.
Baseline workspace Clippy passed; removing the two exceptions exposes 19 sites in the imported tests/common helper. I will keep that protected helper unchanged and use checked replay in the example, preserving its arithmetic and report bytes.
