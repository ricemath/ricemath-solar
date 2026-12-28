Task: clear the listed lint findings while preserving behavior and public APIs.
Read PLAN.md, AGENTS.md and provenance before editing; inspect the scoped sites.
Fix the code rather than weaken lint configuration; shrink only matching baselines.
Run focused language checks and gate steps; the full gate is reserved for the factory.
Initial checks: Ruff reproduces 171 findings; tsc passes on the base. Rust baseline has no targeted entries. Starting source edits and checking generated text preservation.
Added C forward declarations and matched the COBOL generator; annotated the Fortran generator and formatted Python. Ruff is down to 56 findings, mostly long generated strings and subprocess paths. Next: Go error checks and JSDoc.
Both targeted C files compile with every v1 warning flag and -fanalyzer. Go tests are running from go/. Long Python strings are split with an AST equality check to preserve their values.
C checks pass. Python 3.14 tokenization required adjusting the string-splitting approach; no invalid source was written. Continuing focused Go and generator checks.
Go tests pass; Go lint exposed two enlarged tests, now split at existing assertions. Python commands now use asyncio's explicit argument-vector API; validating its capture, errors and timeout behavior next. Added types at all listed JS statistics sites.
All eight Python files pass Ruff without their six baseline rows. Fixture integrity passes; baseline.txt is unchanged because it contained no listed sites. Running workspace Clippy, Go lint and tests, then checking generator and command behavior.
Workspace Clippy and all focused Go checks pass (golangci-lint: 0 issues). Checking the COBOL --check and Fortran Rust tests and minimizing formatting churn while preserving all string values.
All four Python command helpers pass direct capture, cwd/env, nonzero-exit and timeout checks. Reflowed generated string constants with AST equality checks. No fixture, public header, declaration file or Rust API changed.
COBOL and Fortran integration tests pass; Fortran module and test-call generation are byte-identical in memory. Direct JS checking exposed one callback mismatch hidden by the paired .d.ts; fixed the internal annotation and rerunning strict checks.
Direct strict checking of the JavaScript implementation now passes, in addition to the declared tsc project. Final C analyzer checks and COBOL generator consistency checks pass. Building local C and wasm artifacts for runtime replays.
The C release library builds successfully. Rechecked that fixtures, Rust exports, C headers, .d.ts files and Rust exception counts are unchanged. Go race tests and the wasm build are the remaining focused runtime checks.
Final audit preserves Go arithmetic and only changes private helper parameter passing and error checks. All lint checks remain green; source-level tsc verifies solar.js directly. Waiting for the wasm build and Go race run before runtime replays.
C and wasm release builds pass. Node type checks, uncertainty replay and Perez replay pass. Final validation is running the remaining Node fixtures and COBOL replay; the full tools/gate.sh remains intentionally reserved for the factory.
Go race tests pass (22 seconds). Node replay passes all 13,020 rows with equal bits; COBOL replay reports 13,020 rows and zero differences. All seven Node suites pass. No unresolved implementation work; factory full-gate verification remains.
