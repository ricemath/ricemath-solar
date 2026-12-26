Continue the existing panel_energy_day bindings without changing Rust results.
Resolve retained Excel coverage failures and check affected consumers.
Run focused gate steps only; the full gate is reserved for the factory.
The index contains no code symbols, so code lookup uses repository files. Excel needs the record wrapper and dedicated replay coverage.
Added tests first for native Rust bit parity, polar night, invalid numbers, and malformed ranges. Building wasm to reproduce the missing Excel export.
The new Excel tests pass against four native Rust records. Added the worksheet documentation and corrected the integration-count bounds from Rust validation.
Excel suite reached 66/67 passing; the only remaining failure was its fixed function count. Updated count to 67 and explicitly checked that panel energy has no measured form.
All 67 Excel tests now pass. The shared-page checker requires the canonical plain-words paragraph; aligning that wording before final checks.
Excel checks and shared-page checks pass. XLL coverage has no exception form and also requires the new C export; adding its worksheet binding and focused harness checks.
Added the XLL export, registration, documentation, and native-bit/error harness checks. Cross-compiling under the gate warning flags before Wine execution.
The XLL compiles with all gate warning flags; shared page coverage passes for both Excel add-ins. Running the full XLL harness under Wine and both C analyzers.
