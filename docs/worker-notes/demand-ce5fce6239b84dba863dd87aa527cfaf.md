Plan: fix clippy errors in capi/tests/propagate.rs (too many lines, unsafe block with 51 ops, unfulfilled lint expectation).
Run cargo clippy on the capi test target, split the function and the unsafe block, fix the expectation.
