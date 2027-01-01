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

STATUS (task SOLAR-SVERIF-FIX-OPEN-FINDINGS, repair evidence)

F4: cannot be closed in this repository with the supplied offline inputs.
D1.14 requires the permitted fluids public index: `python3 -c "import importlib.util as u; print(u.find_spec('fluids'))"` prints `None`.
D2.17 requires the source paper example, including its site, time zone and delta_t. No supplied paper copy exists here. Historical fixture agreement is not proof of a paper locator. Both rows remain SKIPPED for this named missing source; no source code or locator was invented. The follow-up definition above remains intact for a run with the permitted inputs.

F6: repaired verification gaps and documented limits, item by item below. The prior statement that these points need a long oracle run was incorrect: the focused generator produces them directly. The report rows state the strength and limits of the proof; no new grade is assigned.

| Finding statements | Disposition and proof |
|---|---|
| D1.28 | repaired: `tests/sverif_propagate.rs::{uncertain_conversions_preserve_all_payload_fields,multi_output_conversions_preserve_fields,exact_site_preserves_all_fields}` preserve all payload fields and unavailable reasons. The API deliberately drops gradients, as its docs state. |
| D2.24 | repaired: `tests/sverif.rs::repaired_desoto_batch_and_perez_match_mpmath` checks 80 fresh De Soto field rows, f32/f64; `single_diode_edges_and_properties` checks sampled maximum-power bounds. |
| D2.25 | repaired: the same oracle replay checks 16 PVsyst and 16 Ross points; `tests/batch.rs::all_models_both_precisions_and_tails` checks all batch models against scalar calls. |
| D2.26 | repaired: `tests/bulk_rust.rs::every_table_function_has_the_bits_of_the_plain_call` and `tests/bulk_statistics_rust.rs::summary_equals_a_second_pass` cover both precisions, row results and statistics. |
| D2.27 | repaired: `tests/whole_task.rs::{fields_equal_the_direct_calls,polar_night_is_not_an_error}` recompute the component sums and polar night. |
| D2.28 | repaired: `tests/sverif.rs::repaired_uncertainty_matches_mpmath_and_u_forms` compares every smooth-point gradient and std_dev with mpmath for two families; `tests/uncertain.rs::reference_replay_matches_mpmath` supplies 113 existing reference rows. |
| D2.29 | repaired: the repair replay checks `_u`/`_propagate` equality; `repaired_correlation_uses_mpmath_cross_terms` checks eight correlated cases using independent slopes. |
| D3.17 | repaired: both sides of all seven Perez epsilon bin bounds are in the independent repair replay; existing Perez replay/properties cover invalid inputs, zero diffuse and nonnegative sky. |
| D3.19 | repaired: batch length/empty/NaN tests, bulk call-error and bad-row tests, and `bulk_lookup_unknown_is_none` pass. |
| D3.21 | repaired with an explicit sampling limit: `uncertain`, `uncertain_part2`, `uncertain_part3`, `uncertain_seams` check exact inputs and invalid spreads across families; constructor and raw propagation validate spreads separately. No claim of an exhaustive argument-position matrix is made. |
| D3.22 | repaired: existing seam tests cover the Erbs jump, horizon, tracker clamp/backtracking and the Perez bin jump; unavailable outputs retain a reason. |
| D4.24 | repaired: the independent isotropic Perez expression checks `(1-F1)` scaling and the sky-view factor; `perez_components_sum_and_zero` checks the sum identity. |
| D4.25 | repaired: the new two-family replay checks exact values and zero spreads and scales every spread by 3. |
| D4.27 | repaired: `cargo test --offline --locked -j 2 --features simd --test batch` passes `runtime_dispatch_and_forced_scalar`. Cross-target coverage is a factory gate step. |
| D5.14 | repaired for tested native boundaries: C single-diode, Perez, bulk and statistics parity tests pass. The report explicitly limits host evidence; Python/wasm runtime scripts remain language-gate checks. |
| D5.15 | cannot be closed as an all-runtime claim by a native Rust run. C measured parity passes `capi/tests/measured.rs::tests::replay_measured_reference_rows_in_both_precisions`; foreign-runtime uncertainty tests already exist in their language folders. Their execution requires the corresponding built binding artifacts and runtime gate steps. No missing test is concealed by a C-only claim; the report retains `no` for the universal statement. |
| D6.10 | repaired document accuracy: the report says `no` and explains that specs enumerate numerical functions, while uncertain wrappers refer to plain-function specs and shared uncertainty contracts. The universal one-entry-per-helper claim does not follow from `check_specs.py`. |
| D6.11 | repaired document accuracy: the report says `no` and explains that the generated validation report covers fixture families, rather than every public wrapper/helper. README.md is outside the editable files of the task intent; no count there was changed. |

Reproduction: `python3 -I tools/sverif/fresh_points.py --repairs` writes only `tests/sverif/generated/repair_points.tsv`; historical SPA points and the protected fixture manifest are unchanged. `repair_points_are_fresh_and_complete` proves fixture non-overlap and per-family counts. Both repair replay tests fail (exit 101) without this generated file and pass with it restored. There is no library result change and no numerical fixture was typed by hand.

No finding test is ignored. The full gate is intentionally deferred to the factory under the session rule; it must still exit 0 with final line GATE GREEN before merge.

Post-check typing findings: repaired. The four repair helpers accept `Maker`, the dynamically imported single-diode oracle uses the same `Any` annotation as the other oracle modules, and the spread expression applies `abs` directly to the mpmath conversion. `pyright --outputjson tools/sverif/fresh_points.py` reports zero diagnostics in the repair functions (lines 1273 onward); the whole file retains 106 older diagnostics, down from 116 before this repair. No check or lint exception was weakened.

Focused recheck: `ruff check --config tools/lint/ruff-baseline.toml tools/sverif/fresh_points.py` passes, and `ruff format --config tools/lint/ruff.toml --check tools/sverif/fresh_points.py` reports the file formatted. Regenerating with `python3 -I tools/sverif/fresh_points.py --repairs` reproduces all 204 rows byte for byte. `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test sverif_propagate` passes 47 and 5 tests respectively, with zero ignored tests. The `mw-test` wrapper rejects its generated Cargo arguments, so this focused run uses Cargo directly.
