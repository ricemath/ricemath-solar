I will inspect the plan and current MATLAB gateway before changing the named binding files.
I will write shape and missing-export tests first, following the owner decision to bind only existing C exports.
I will keep generated output reproducible and run focused checks followed by the repository gate.
The merged base already has both slice adapters and test_shapes.m; --list-skipped still reports struct functions and gateway helpers. I am checking existing tests before correcting coverage/reporting.
The inherited slice tests pass. A new assertion for an empty --list-skipped fails: three existing struct exports remain unbound and status/version helpers are misreported as skips. I will bind those existing exports without changing C API files.
Generated adapters now include the three existing struct-input functions using fixed-length field vectors. Shared vector length checks use generated metadata; --list-skipped emits zero bytes. Added exact export coverage and native Rust field-bit comparisons.
