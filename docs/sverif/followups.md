KEY_TAIL: SVERIF-FIX-1-TRACKER-AZIMUTH
TITLE: Keep tracker surface azimuth below 360 degrees
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (C). Fix normalization in src/geometry.rs under spec/tracker.yaml and enable tests/sverif.rs::tracker_surface_azimuth_is_below_360; add both-precision boundary cases in tests/tracker.rs. Allowed changes: those four files only. Preserve the documented range and fixture bounds; no shared helpers, generated fixtures, dependency or Petri changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given rotation 0, axis tilt 30 and axis azimuth 180, when tracker_surface runs, then azimuth is in [0,360); tests/sverif.rs::tracker_surface_azimuth_is_below_360 is enabled and passes.
2. Given nearby rotations and axis azimuths in f32 and f64, when tests/tracker.rs runs, then all returned azimuths stay in [0,360) and existing oracle bounds pass; each new test finishes under one minute.
3. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, no whole-board read occurs and no Petri structure changes.

KEY_TAIL: SVERIF-FIX-2-ORIGINAL-ORACLES
TITLE: Complete original model fresh oracle and edge tests
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2 (B), original 25 functions: D2.1-4, D2.6, D2.8, D2.10-11, D2.13, D2.15-16 and original-function D3/D4 coverage. No ignored tests to enable. May change tools/sverif/fresh_points.py, tests/sverif.rs and its generated TSV only. Limits: tests only. Reuse independent oracle definitions; meet the checklist counts, use point-specific spec scales, reject overlap after both float roundings and state unavailable fluids calls explicitly. Do not alter protected oracle/fixture/shared-helper files or widen bounds.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the original model functions, when fresh points are generated and replayed in tests/sverif.rs, then all applicable D2 counts and fields are covered independently with spec-bound O/X checks and no rounded fixture overlap.
2. Given each original-function argument/end/regime, when the new tests in tests/sverif.rs run, then D3 error name/order/finite-result requirements and missing D4 clauses are checked in both supported types in under one minute per test.
3. Given the change, when tools/gate.sh runs, then it ends GATE GREEN without whole-board reads or Petri changes.

KEY_TAIL: SVERIF-FIX-3-EXTENDED-ORACLES
TITLE: Complete extended model independent verification
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2 (B), the 29 additional functions enumerated in report.md: D2.7, D2.9, D2.12, D2.14 and extended-function D3/D4 gaps. No ignored tests to enable. May change tools/sverif/fresh_points.py, tests/sverif.rs and its generated TSV only. Limits: tests only. Import existing independent extended oracle definitions read-only; cover tuples, Components, SunTimes and table inputs with strict scales. Never use crate output as reference or alter generated repository fixtures.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all 29 extended functions, when tests/sverif.rs replays new independent points, then each applicable D2 count, field and supported number type is checked without overlap after rounding.
2. Given extended range ends, regimes and invalid inputs, when tests/sverif.rs runs, then each missing D3/D4 requirement has an observable error or property assertion and each test runs under one minute.
3. Given the change, when tools/gate.sh runs, then it ends GATE GREEN without whole-board reads or Petri changes.

KEY_TAIL: SVERIF-FIX-4-BINDING-TESTS
TITLE: Complete present C and cgo binding replay coverage
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F2 and F4: D5.9, D5.11. No ignored tests to enable. May change capi/tests/ and go/cgo/ tests only; implementation, dependencies and fixtures stay unchanged. Limits: tests only. Cover the C families lacking full replay; apply the owner exemption to functions that are still absent from cgo pending expansion. Name deferred functions explicitly rather than treating them as defects. Use Rust fixtures for numerical correctness and core comparisons only for ABI transport.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all present C exports, when capi/tests/replay.rs and checks.rs run, then both float forms, result fields and available InvalidInput/NoValue cases agree with the core and independent fixtures.
2. Given present cgo exports, when go/cgo/solarcgo_test.go runs, then each has replay/error coverage or an explicit pending-expansion exclusion; each new test runs under one minute.
3. Given the change, when tools/gate.sh runs, then it ends GATE GREEN without whole-board reads or Petri changes.

KEY_TAIL: SVERIF-FIX-5-DOCS-AND-FLOAT-RULE
TITLE: Align scope documentation and D45 arithmetic contracts
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (B): D1.10, D2.18, D5.13, D6.1-2, D6.5, D6.8, D7.8. No ignored tests to enable. May change src public docs/arithmetic, matching spec files/tests, README.md, PLAN.md, docs/go.md and docs/sverif/dod.md. Obey D45 for published coefficients and caller-type general algorithms; preserve fixture tolerances and dependency rules. Explain ctypes library loading and actual gate prerequisites; do not weaken the gate or change Petri structure. Make no new root exports unless authorized by the module's row rules.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function, when its docs and implementation are inspected, then units, ranges, provenance and its D45 computation rule agree; add f32 rounding checks in the matching Rust module test files, each under one minute.
2. Given scope/API documentation, when tests/doc_examples.rs and Go docs tests run, then shipped functions, module/root reachability and six f64-only functions are described consistently.
3. Given the change, when tools/gate.sh runs, then it ends GATE GREEN without whole-board reads or Petri changes, and checklist wording describes required ctypes loading and actual prerequisites.

KEY_TAIL: SVERIF-FIX-6-VERIFICATION-EVIDENCE
TITLE: Close provenance and mutation evidence gaps
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F2 and F4: D1.14-15, D2.17, D6.6, D7.1, D7.7, the masked MATLAB packaging-test failure and skipped fresh fluids comparison. No ignored tests to enable. May change docs/sverif/, docs/mutants/, PROVENANCE.md, tools/check_fixtures.py, tools/gate.sh, matlab/tests/, tools/oracle generators and generated manifests only through their generators. Check licences before adding sources; read no denylisted or fluids source. Record independent mutation evidence and remaining equivalent/unresolved cases; keep expensive mutation campaigns outside the normal test gate. No fixture hand edits or implementation fixes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given permitted paper/catalog and fluids value access, when the audit is repeated, then docs/sverif/report.md has direct evidence or explicit unavailable-source reasons for every F4 statement without inventing citation locators.
2. Given all generated fixture families, when python3 -I tools/check_fixtures.py runs, then manifest coverage includes tests/data and detects edits through standard-library checks; new regression tests finish under one minute.
3. Given the remaining mutation sites, when focused mutation verification is recorded in docs/mutants/, then every survivor/timeout has a reproducible classification without deriving numerical references from crate output; the MATLAB runner propagates failing packaging tests and uses temporary output outside the checkout.
4. Given the change, when tools/gate.sh runs, then it ends GATE GREEN without whole-board reads or Petri changes.
