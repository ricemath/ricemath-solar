I will inspect the existing batch implementation and its tests against the 400-line task budget.
I will reduce duplication while preserving the batch API, scalar bit equality, and length checks.
I will run focused Rust tests and tools/gate.sh, then record the result.
Inspection found 576 net added lines; repetitive API docs and batch test dispatch are the main reduction targets. Existing documentation-test scope blocker remains.
Centralized length checks and scalar lane setup in the kernel; page/spec checks passed before this refactor. Focused Rust tests are running.
Reduced the full change to 389 net lines; focused batch tests pass. Restored required rustdoc sections after the gate identified missing headings; rerunning checks.
The no_std batch tests and Clippy with warnings denied pass; all four batch doctests are being checked. The full gate is running.
