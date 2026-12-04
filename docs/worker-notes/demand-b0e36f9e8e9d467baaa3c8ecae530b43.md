I will inspect the plan and current MATLAB gateway before changing the named binding files.
I will write shape and missing-export tests first, following the owner decision to bind only existing C exports.
I will keep generated output reproducible and run focused checks followed by the repository gate.
The merged base already has both slice adapters and test_shapes.m; --list-skipped still reports struct functions and gateway helpers. I am checking existing tests before correcting coverage/reporting.
The inherited slice tests pass. A new assertion for an empty --list-skipped fails: three existing struct exports remain unbound and status/version helpers are misreported as skips. I will bind those existing exports without changing C API files.
Generated adapters now include the three existing struct-input functions using fixed-length field vectors. Shared vector length checks use generated metadata; --list-skipped emits zero bytes. Added exact export coverage and native Rust field-bit comparisons.
The first build exposed an unused scalar-array parameter for an all-struct adapter; the generator now marks it unused. The early test process used the old MEX after that failed build; a fresh rebuilt run is underway. Native-result tests filter relevant rows to stay fast.
The rebuilt MATLAB suite passed, including exact Rust result bits for all new struct adapters. MISS_HIT style/lint/metrics passed; a generator complexity finding was resolved by extracting aligned struct copies into a helper. The full gate continues.
All nine shape tests now pass in 3.272 seconds. The generator check and Python lint pass; the full gate has reached Go lint. Only the authorized MATLAB/generator paths plus this required worker note changed.
Focused gcc, clang-tidy, cppcheck and MISS_HIT checks passed. The full gate stopped at staticcheck because its default cache is read-only; I will rerun with XDG and golangci caches directed into target/ without changing project configuration.
The cache-adjusted gate has passed the repeated Rust and C checks and is running Go lint. Final review confirmed 242 added lines across the task's nongenerated binding/test files relative to the MATLAB part 1 dependency, below the 400-line limit.
The writable cache resolved the gate failure: Go lint now reports zero issues. The gate is running race tests; generator reproducibility, empty skip output and whitespace checks remain clean.
Go race tests and benchmarks passed. The gate is performing Go cross builds before the remaining language checks; no further source changes are planned.
Go cross builds, 427 Python tests and 606 Perl checks passed. The full gate has reached MATLAB; generated-file and MISS_HIT checks passed there as well.
