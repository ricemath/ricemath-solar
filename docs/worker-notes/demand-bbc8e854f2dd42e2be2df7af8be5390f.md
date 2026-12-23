Continue the existing delta-T language implementation and resolve retained review failures.
Read the repository plan, source rules, and gate before changing implementation.
Reproduce Python replay and thread failures, then update the affected integration paths.
Run focused checks and the declared project gate; preserve Rust and reference data.
Located missing Python delta-T bindings and replay mapping; building C library and Rust replay stream for reproduction.
- 2026-12-23T02:51:10Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-bbc8e854f2dd42e2be2df7af8be5390f.md, python/pyo3/src/functions.rs, python/pyrmathsolar/__init__.pyi, python/pyrmathsolar/_functions.py, python/pyrmathsolar/_names.py, python/tests/test_part2.py, python/tests/test_replay.py.
Python replay and threads pass (12 passed, 4 wheel-only skips); added ctypes/pyo3 exports, type stubs, reference tests and checked plain-call documentation. Full Python suite running next.
Full Python suite reached its final tests with one failure; inspecting the exact assertion while the gate runs its Rust checks. Page coverage and Python lint pass.
Focused Python checks now pass: 21 passed, 4 installed-wheel-only skips; ctypes/pyo3 reference checks and README output pass. The gate passed C invalid-values/null-pointer coverage and continues through workspace checks.
Gate is still running; no further source edits while validating the Python completion.
Gate is still running; no further source edits while validating the Python completion.
Gate passed Rust/C/Java, then staticcheck failed because its external cache is read-only. Rerunning with XDG_CACHE_HOME inside target; this changes no tracked configuration or test requirement.
Gate rerun continues with a writable local cache; monitoring language checks without changing sources.
Gate rerun continues with a writable local cache; monitoring language checks without changing sources.
Gate rerun passed Go, Ada, Fortran and WebAssembly, then stopped in Python lint/format checks. Reproducing those checks directly to retain the complete diagnostic.
Applied required README example formatting and adjusted its output check; Python lint/format now pass. Rechecking focused tests before another complete gate run.
Complete gate validation continues after the README formatting fix; no additional source changes.
Complete gate validation continues after the README formatting fix; no additional source changes.
- 2026-12-23T03:01:45Z launcher: no commit for 60 s; 786 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/x23-delta-t-model-linke-turbidit.md, docs/python.md, docs/worker-notes/demand-bbc8e854f2dd42e2be2df7af8be5390f.md, python/README.md, python/pyo3/src/functions.rs, python/pyrmathsolar/__init__.pyi, python/pyrmathsolar/_functions.py, python/pyrmathsolar/_names.py, python/pyrmathsolar/_native.py, python/tests/test_delta_t.py, python/tests/test_replay.py.
Perl binding and replay changes are written. Documentation insertion encountered a different README structure; completing that page while the Perl suite runs.
Perl reference/replay tests pass; initial lint requested argument unpacking and immediate input closure. Moved the new tests into the existing test module to preserve distribution contents, and applied the lint fixes.
Perl suite passes all 1270 checks, including the full stream and both delta-T precisions. Corrected the last argument-unpacking lint issue and started a complete gate rerun with local caches.
Gate validation continues after completing Perl delta-T and correcting its lint findings.
Gate validation continues after completing Perl delta-T and correcting its lint findings.
The next gate failure was MATLAB generated-header drift. Regenerated its MEX table and delta_t wrapper from the current C header; adding direct reference/error tests and documentation before resuming the gate.
MATLAB wrapper/MEX table are regenerated. Added double reference O/X checks, single-precision agreement/errors and a checked plain-call example; MISS_HIT checks and the Octave suite are running.
Gate rerun continues with Python, Perl and generated MATLAB delta-T changes in place.
Gate rerun continues with Python, Perl and generated MATLAB delta-T changes in place.
Gate rerun continues with Python, Perl and generated MATLAB delta-T changes in place.
MATLAB checks pass; gate next found missing Excel delta-T dispatch. Added JavaScript/TypeScript named calls, Excel custom function and generated metadata, with invalid-year/precision checks and user pages.
JavaScript type/README checks and all 48 Excel Node checks pass, including delta-T replay and invalid inputs. A full gate run is underway again; checking the final XLL replay integration in case it also needs function 54.
The final XLL consumer also needed delta-T in its UDF and replay tables. Added the scalar UDF and a checked worksheet example; the full gate will cross-build, lint, and replay it under Wine.
XLL replay bounds now derive from its function table instead of the old fixed 54 entries. Excel lint and page coverage are checked directly while the complete gate advances toward the XLL build.
Final gate rerun continues with all replay consumers updated through Excel and the XLL.
Final gate rerun continues with all replay consumers updated through Excel and the XLL.
Final gate rerun continues with all replay consumers updated through Excel and the XLL.
XLL cross-build/lint and all 6321 f64 replay rows pass with zero differences. Its page checker required the exact standalone function id in addition to the example call; added that id and reran the harness before the last full gate.
Final full gate is running; focused XLL harness now reports 55 UDFs and zero failures.
Final full gate is running; focused XLL harness now reports 55 UDFs and zero failures.
Final full gate is running; focused XLL harness now reports 55 UDFs and zero failures.
Final validation: XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh exited 0 and ended GATE GREEN. Python: 471 passed/4 wheel-only skips; installed pyo3 wheel passed; Perl: 1270 checks; Octave: 11304 records/55 functions/zero differences; Excel: 48 Node tests; XLL: 6321 f64 records/55 UDFs/zero failures.
Useful completion boundary: Python, Perl, MATLAB/Octave, named JavaScript/TypeScript calls, Office.js Excel and the Excel XLL now expose delta-T. Retained review criteria 1-4 pass. Rust, specs, reference data and the task plan were not changed.
Continuation required for the original cross-language scope: add delta-T to R, Fortran and COBOL over the C ABI and native Go/Ada ports, both precisions where supported; validate against tests/data/delta_t.tsv at Rust tolerances, include invalid-year checks, and document checked plain calls before rerunning the full gate. Existing C/Java and completed bindings must retain their results.
Stopped after the green full gate; original language rollout is partial only because R, Fortran, COBOL, Go and Ada delta-T remain pending.
