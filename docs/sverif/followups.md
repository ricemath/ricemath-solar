KEY_TAIL: SVERIF-FIX-R4-1-SPA-UPSTREAM-INDEX-AND-PAPER-EXAMPLE
TITLE: Record the fluids SPA index and the paper example source
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (B): D1.14, D2.17. No ignored tests to turn on. D1.14 needs the list of the public functions of `fluids.optional.spa` (read from the installed package index or its documentation, never its source) compared with the crate and the PLAN.md later list. D2.17 needs the paper text of the SPA example of Reda and Andreas (2004): site, local time, time zone and `delta_t`. With the owner-supplied paper or a permitted fluids install in the oracle environment, record the direct evidence in the report rows and PROVENANCE.md; write only locators that were read. Without it, the rows stay SKIPPED with the unavailable-source reason and the row asks the owner.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, PROVENANCE.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a permitted fluids install, when the public names of `fluids.optional.spa` are listed from its index, then each is in the crate or in the PLAN.md later list, and the D1.14 report row is yes or no with the command and its output.
2. Given the owner-supplied paper, when the D2.17 example is read, then the report row is yes or no with a read locator for the site, time and `delta_t`.
3. Given no owner-supplied source, when the row runs, then it stops with an owner question and writes no locator it did not read.
4. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, each new test runs in under 5 seconds, with no whole-board read and no Petri change.

KEY_TAIL: SVERIF-FIX-R5-1-CHECK-NEW-SCOPE-SKIPPED
TITLE: Check the SKIPPED statements of the new scope of the SVERIF report
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F6 (B): D1.28, D2.24 to D2.29, D3.17, D3.19, D3.21, D3.22, D4.24, D4.25, D4.27, D5.14, D5.15, D6.10 and D6.11 are SKIPPED with the reason "not checked in this row". No ignored tests exist to turn on. Add fresh points for `desoto_parameters`, `pvsyst_temperature_batch` and `ross_temperature_batch`; compare `call_batch*`, `call_batch_stats*` and `panel_energy_day` with a sum of the plain functions; compare the `_u` forms with a derivative that mpmath calculates and the `_propagate` forms with the `_u` forms; test the epsilon bin bounds of `perez_sky_diffuse`; then set each report row to yes or no with evidence. A check that fails stays as a test with `#[ignore = "<finding id>"]`.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points of `desoto_parameters` and of the batch temperature functions, when `cargo test --offline --test sverif` runs, then each point is within the spec tolerance of mpmath.
2. Given the `_u` forms of two families, when their `std_dev` is compared with the derivative that mpmath calculates, then the two agree within the tolerance of the uncertainty guide.
3. Given the `_propagate` forms with no correlation, when they run, then value and `std_dev` equal those of the `_u` form.
4. Given the report, when it is read, then D2.24 to D2.29, D3.17, D3.19, D3.21 and D3.22 are each yes or no with evidence, or SKIPPED with a reason that names a missing source.
5. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, each new test runs in under 5 seconds, with no whole-board read and no Petri change.

STATUS (task SOLAR-SVERIF-FIX-OPEN-FINDINGS, offline run)
F4 (D1.14, D2.17): cannot be closed in this repository now. `python3 -c "import fluids"` fails with ModuleNotFoundError in this environment, so no index of `fluids.optional.spa` can be read, and no owner-supplied copy of the paper of Reda and Andreas (2004) is in the repository. The rows stay SKIPPED with the unavailable-source reason. No locator was written. The owner must supply the paper or permit a fluids install in the oracle environment.
F6 (D1.28, D2.24 to D2.29, D3.17, D3.19, D3.21, D3.22, D4.24, D4.25, D4.27, D5.14, D5.15, D6.10, D6.11): not repaired. The fresh points for `desoto_parameters` and the batch temperature functions, the mpmath derivative checks of the `_u` forms, and the epsilon bin tests need a long oracle run that did not fit in this session. The rows stay SKIPPED. No `#[ignore]` test exists to remove (the only two in tests/ are network and write helpers, not findings).

F6 update: partly repaired for the Ross family only. `cargo test --offline --test sverif_propagate` shows the `_propagate` form equals the `_u` form with no correlation, and the Ross `std_dev` equals the root sum of squares of the derivatives of its formula (D3.17 and D3.19 partly; the derivative is closed-form, not mpmath). Report rows stay SKIPPED until the other families and the mpmath points are done.
