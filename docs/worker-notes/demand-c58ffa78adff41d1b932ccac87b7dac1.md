Continue the retained XLL documentation implementation and resolve the reported cppcheck finding.
Inspect the repository rules and existing documentation harness before making a minimal change.
Run focused XLL validation and tools/gate.sh, preserving the documentation acceptance checks.
Keep changes within the assigned files and record validation results here.
Changed the scanner to accept one const expected line, addressing cppcheck without array qualifier casts; found the retained document example still contains PLACEHOLDER and will populate it from exported UDF output.
Focused XLL cppcheck passed with exit 0. The full gate has passed prerequisites, fixture/spec validation and initial lint checks and is compiling tests; README already contains the required single XLL bullet.
Full gate passed Rust tests, doctests, no_std builds, C smoke tests and C documentation examples; language binding checks are running before the XLL stage.
The gate stopped at Go staticcheck because its default cache is outside writable roots. Rerun with XDG_CACHE_HOME under target; no gate or project configuration changes are needed.
Rerun passed staticcheck and golangci-lint with zero issues using the writable cache; Go race tests and benchmarks are now running.
