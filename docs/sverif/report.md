# SVERIF report

Audit date: 2026-12-06. Base: `981513e701959ccc30f2e691c4a18d5c8549adc0`. Grade: **C** (F1).
This checks the statements in `dod.md`; a passing gate alone does not establish every statement.
The base contains 19 specs and 54 functions, rather than the 29 specs named in parts of the checklist.
`yes` means the cited evidence supports the statement; `no` identifies a counterexample or a missing required test; `SKIPPED` means the stated check lacks evidence. Every SKIPPED item belongs to F4.

Evidence commands use offline, locked cargo with `nice -n 10` and `-j 2`. Protected implementation paths are unchanged.

| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | `python3 -I tools/check_specs.py`: 19 specs, 54 functions, 54 implemented, all consistent; module signatures and replay tests cover both types where specified. |
| D1.2 | yes | `python3 -I tools/check_specs.py`: 19 specs, 54 functions, 54 implemented, all consistent; module signatures and replay tests cover both types where specified. |
| D1.3 | yes | `python3 -I tools/check_specs.py`: 19 specs, 54 functions, 54 implemented, all consistent; module signatures and replay tests cover both types where specified. |
| D1.4 | yes | `python3 -I tools/check_specs.py`: 19 specs, 54 functions, 54 implemented, all consistent; module signatures and replay tests cover both types where specified. |
| D1.5 | yes | `python3 -I tools/check_specs.py`: 19 specs, 54 functions, 54 implemented, all consistent; module signatures and replay tests cover both types where specified. |
| D1.6 | yes | `python3 -I tools/check_specs.py`: 19 specs, 54 functions, 54 implemented, all consistent; module signatures and replay tests cover both types where specified. |
| D1.7 | yes | `src/types.rs`, `src/float.rs`, `src/error.rs`, `position::SunTimes`, root VERSION; `both_error_variants_are_reachable` exercises both displays. |
| D1.8 | yes | `src/types.rs`, `src/float.rs`, `src/error.rs`, `position::SunTimes`, root VERSION; `both_error_variants_are_reachable` exercises both displays. |
| D1.9 | yes | `src/types.rs`, `src/float.rs`, `src/error.rs`, `position::SunTimes`, root VERSION; `both_error_variants_are_reachable` exercises both displays. |
| D1.10 | no | F3: root exports 25 functions; the other 29 are accessible through public modules; root docs claim every function is re-exported. |
| D1.11 | yes | Literal scan of src for todo!, unimplemented!, unreachable!, panic! finds no matches; check_specs accepts all implemented specs. Historical stub instructions remain in module docs, not executable stubs. |
| D1.12 | yes | `python3 -I tools/check_specs.py`: 19 specs, 54 functions, 54 implemented, all consistent; module signatures and replay tests cover both types where specified. |
| D1.13 | yes | Additional shipped functions have specs: sun_times, sun_geometry, tracker, row_shading, decomposition_more, closure, iam_more, transposition_more, cell_temperature_more. The single-diode and other listed later models remain absent. |
| D1.14 | SKIPPED | F4 (re-audit 2026-12-07): unavailable source. Reda and Andreas (2004) and the catalog are not in the repository and were not found on this machine; PROVENANCE.md keeps read: none; the fluids package is not installed (find_spec returns None) and its source is denylisted. No locator is written. |
| D1.15 | SKIPPED | F4 (re-audit 2026-12-07): unavailable source. Reda and Andreas (2004) and the catalog are not in the repository and were not found on this machine; PROVENANCE.md keeps read: none; the fluids package is not installed (find_spec returns None) and its source is denylisted. No locator is written. |
| D1.16 | yes | Generated L/B/R and nutation tables present; check_fixtures reports 6 files match MANIFEST, including generated SPA terms. |
| D2.1 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.2 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.3 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.4 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.5 | yes | `tests/sverif.rs::position_equals_parts_at_twenty_fresh_instants`: exact composed result equality at 20 fixture-disjoint instants. |
| D2.6 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.7 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.8 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.9 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.10 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.11 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.12 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.13 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.14 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.15 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.16 | no | F2: retained fresh sampler has 74 points for 13 functions (at most six each), below this statement’s required count and function coverage. Existing module replays pass; they do not replace fresh points. |
| D2.17 | SKIPPED | F4 (re-audit 2026-12-07): unavailable source. The paper example is checked only by values (PROVENANCE.md: 2003-10-17 12:30:30 local time, 'as widely quoted'); the paper text was not read, so the site/time text is not verified directly. No locator is written. |
| D2.18 | no | F3: `geometry::relative_air_mass<T>` uses caller-type arithmetic with published decimal coefficients; its doc does not specify D45 widening/rounding. Existing f32-vs-f64 grid is narrower than the universal claim. |
| D3.1 | no | F2: existing module error/boundary tests pass, but no exhaustive all-54-function argument/endpoint/special-value matrix or ten-function two-bad-input matrix proves this universal statement. |
| D3.2 | no | F2: existing module error/boundary tests pass, but no exhaustive all-54-function argument/endpoint/special-value matrix or ten-function two-bad-input matrix proves this universal statement. |
| D3.3 | no | F2: existing module error/boundary tests pass, but no exhaustive all-54-function argument/endpoint/special-value matrix or ten-function two-bad-input matrix proves this universal statement. |
| D3.4 | no | F2: existing module error/boundary tests pass, but no exhaustive all-54-function argument/endpoint/special-value matrix or ten-function two-bad-input matrix proves this universal statement. |
| D3.5 | no | F2: existing module error/boundary tests pass, but no exhaustive all-54-function argument/endpoint/special-value matrix or ten-function two-bad-input matrix proves this universal statement. |
| D3.6 | no | F2: existing module error/boundary tests pass, but no exhaustive all-54-function argument/endpoint/special-value matrix or ten-function two-bad-input matrix proves this universal statement. |
| D3.7 | no | F2: existing module error/boundary tests pass, but no exhaustive all-54-function argument/endpoint/special-value matrix or ten-function two-bad-input matrix proves this universal statement. |
| D3.8 | no | F2: existing module error/boundary tests pass, but no exhaustive all-54-function argument/endpoint/special-value matrix or ten-function two-bad-input matrix proves this universal statement. |
| D3.9 | yes | `tests/replay_guard.rs::the_hard_cases_have_rows` plus per-module f32/f64 fixture replay, SPA endpoints and polar-site fixtures. |
| D3.10 | yes | `tests/sverif.rs::both_error_variants_are_reachable`: NaN names zenith; 95 degrees gives NoValue; reasons nonempty. |
| D3.11 | no | F2: existing module error/boundary tests pass, but no exhaustive all-54-function argument/endpoint/special-value matrix or ten-function two-bad-input matrix proves this universal statement. |
| D3.12 | yes | `tests/spa_topocentric.rs::input_error_names_and_order` and `tests/sverif.rs::default_site_names_pressure`; zero pressure in Site::default is rejected by name. |
| D3.13 | yes | `tests/iam_more.rs` table validation replay plus `table_accepts_two_knots_and_preserves_interior_knot_bits` in the mutation regressions. |
| D3.14 | no | F2: existing module error/boundary tests pass, but no exhaustive all-54-function argument/endpoint/special-value matrix or ten-function two-bad-input matrix proves this universal statement. |
| D4.1 | yes | `tests/time.rs::consecutive_days`, `unix_and_calendar_agree`. |
| D4.2 | no | F2: geometry properties check zenith, 60 degrees and pressure scaling; full increasing grid and linearity in both arguments are not established by those tests. |
| D4.3 | yes | `tests/geometry.rs::incidence_properties` tests horizontal limit, symmetry and [-1,1] bounds; fixture grids exercise both types. |
| D4.4 | no | F2: related module property tests and fixtures pass, but not every clause of this stronger universal property has a dedicated proof. No numerical defect is inferred from missing coverage. |
| D4.5 | no | F2: related module property tests and fixtures pass, but not every clause of this stronger universal property has a dedicated proof. No numerical defect is inferred from missing coverage. |
| D4.6 | yes | Component closure tests in decomposition, decomposition_more, clearsky and closure; both-type replays exercise inverse formulas. |
| D4.7 | no | F2: related module property tests and fixtures pass, but not every clause of this stronger universal property has a dedicated proof. No numerical defect is inferred from missing coverage. |
| D4.8 | no | F2: related module property tests and fixtures pass, but not every clause of this stronger universal property has a dedicated proof. No numerical defect is inferred from missing coverage. |
| D4.9 | yes | `tests/transposition.rs::properties_f32` and `properties_f64`: horizontal/vertical/zero and linearity limits. |
| D4.10 | no | F2: related module property tests and fixtures pass, but not every clause of this stronger universal property has a dedicated proof. No numerical defect is inferred from missing coverage. |
| D4.11 | no | F2: related module property tests and fixtures pass, but not every clause of this stronger universal property has a dedicated proof. No numerical defect is inferred from missing coverage. |
| D4.12 | no | F2: related module property tests and fixtures pass, but not every clause of this stronger universal property has a dedicated proof. No numerical defect is inferred from missing coverage. |
| D4.13 | yes | `tests/cell_temperature.rs::cell_module_difference` checks the Sandia module-to-cell increment on a poa/delta_t grid; both-type fixture replays independently cover the formula. |
| D4.14 | no | F2: related module property tests and fixtures pass, but not every clause of this stronger universal property has a dedicated proof. No numerical defect is inferred from missing coverage. |
| D4.15 | no | F2: related module property tests and fixtures pass, but not every clause of this stronger universal property has a dedicated proof. No numerical defect is inferred from missing coverage. |
| D4.16 | yes | `tests/sun_geometry.rs::replay_and_route_p`: polar-night zero and hour-angle limits with independent generated rows. |
| D4.17 | no | F1: `tracker_surface(0.0_f64, 30.0, 180.0)` returns azimuth 360; ignored regression requires [0,360). |
| D4.18 | no | F2: related module property tests and fixtures pass, but not every clause of this stronger universal property has a dedicated proof. No numerical defect is inferred from missing coverage. |
| D4.19 | yes | `position_is_repeatable_across_threads` compares all fields across repeat/two threads; src scan finds no static mut or thread_local; Float delegates transcendentals to libm; no allocator in core. |
| D4.20 | yes | Original fixture replays call tests/common::replay, including mono_row; all existing monotonic groups pass. |
| D5.1 | yes | C header lists all 54 core names and f32 forms; fallible exports end in detail; tools/gen_capi.py --check is in the gate. C null/detail checks cover original exports. |
| D5.2 | yes | C header lists all 54 core names and f32 forms; fallible exports end in detail; tools/gen_capi.py --check is in the gate. C null/detail checks cover original exports. |
| D5.3 | yes | C error kind/status declarations and capi/tests/checks.rs check indexing, null details, field/reason, caller-owned output; code variants are distinct. |
| D5.4 | yes | C header lists all 54 core names and f32 forms; fallible exports end in detail; tools/gen_capi.py --check is in the gate. C null/detail checks cover original exports. |
| D5.5 | yes | wasm/js/solar.js and solar.d.ts list 54 functions; wasm/tests/replay.mjs checks status, input field and bit equality, and requires every function number to appear. |
| D5.6 | yes | wasm/js/solar.js and solar.d.ts list 54 functions; wasm/tests/replay.mjs checks status, input field and bit equality, and requires every function number to appear. |
| D5.7 | yes | Go has 54 public functions in the source inventory; go/transposition_test.go::TestEveryRustFunctionHasAGoFunction checks the complete Rust name set, and go/types.go includes SunTimes. |
| D5.8 | yes | go/go.mod has no require; go/go.sum absent; gate checks both and builds with GOPROXY=off. |
| D5.9 | SKIPPED | F4: Go cgo exposes the original 25-function scope. Expansion-row status is unavailable without prohibited task-service access; owner exemption applies, so no missing-function finding is assigned. |
| D5.10 | yes | Python _functions registry plus __init__ exports and .pyi; python/tests/test_part1.py, test_part2.py and test_replay.py check exports, both core error classes and full stream coverage. |
| D5.11 | no | F2: capi/tests/replay.rs covers original fixtures; mutants_1_from adds tracker_surface and analytic_sun_position success conversions. Go pure covers extended data; cgo only original 25. wasm/Python replay all 54; see inventory below. |
| D5.12 | yes | Python _functions registry plus __init__ exports and .pyi; python/tests/test_part1.py, test_part2.py and test_replay.py check exports, both core error classes and full stream coverage. |
| D5.13 | no | F3: Python _native.py opens a shared library at runtime; the literal no-file clause conflicts with the required ctypes loader. No network use found in runtime wrappers. |
| D6.1 | no | F3: check_fn_docs passes structure, not semantic completeness or D45. Public docs such as relative_air_mass lack an explicit compute-in-f64/round-once rule. |
| D6.2 | no | F3: check_fn_docs passes structure, not semantic completeness or D45. Public docs such as relative_air_mass lack an explicit compute-in-f64/round-once rule. |
| D6.3 | yes | check_fn_docs accepts Examples sections; cargo workspace tests run public doc examples; public types/fields have docs under deny(missing_docs). |
| D6.4 | yes | check_fn_docs accepts Examples sections; cargo workspace tests run public doc examples; public types/fields have docs under deny(missing_docs). |
| D6.5 | no | F3: root/README describe original 25-function scope; PLAN later list still calls shipped sunrise and bindings later; expansion is not reflected consistently. |
| D6.6 | SKIPPED | F4 (re-audit 2026-12-07): unavailable evidence. A complete semantic classification of every name and path in the documentation needs a reviewer decision per hit; a string scan alone does not give it, so no yes is claimed. |
| D6.7 | yes | Spec citations retain read: none with missing locators; no new source locator is asserted in this row. |
| D6.8 | no | F3: root/README describe original 25-function scope; PLAN later list still calls shipped sunrise and bindings later; expansion is not reflected consistently. |
| D6.9 | yes | All 54 Rust function names occur in each of docs/c-api.md, docs/wasm.md, docs/go.md and docs/python.md; gate runs their examples. Go docs retain a stale five-f64-only count (F3). |
| D7.1 | no | F2 (re-audit 2026-12-07): `check_fixtures.py` now checks all 17 tests/data files (named generator exists, same generator and row keys in f64/f32 pairs, uniform columns, no blank or empty field) and `--self-test` proves 9 hand edits are found; a value edit that keeps the shape is still not found until a generator writes tests/data/MANIFEST. Fresh sampler never calls the crate. |
| D7.2 | yes | Fixture header names gen_fixtures, version, date, Python/mpmath/numpy/fluids versions and precision; fresh TSV separately records generator/date/mpmath/numpy. |
| D7.3 | no | F2: retained fresh generator uses max k and a 1% global fixture-scale floor, not a point-specific spec scale; passing this supplementary replay is not a strict spec-bound proof. |
| D7.4 | yes | The only new ignored regression has a reason naming F1; existing tests stay enabled. |
| D7.5 | no | F2: expanded Rust tests use local data readers instead of tests/common; universal per-argument O/X/P coverage is not demonstrated. IAM replay does include a route X column; no missing column is alleged. |
| D7.6 | yes | `tests/replay_guard.rs` deliberately rejects the cancelling textbook ground-reflected expression and wrong results/errors/monotonic direction. |
| D7.7 | no | F2 (re-audit 2026-12-07): survivors are classified in docs/mutants (2 equivalent tracker comparisons, 1 unresolved geocentric rotation, copy_text timeout = hang detected by tests); the 866-mutation sweep stays incomplete; no independent re-run in this row. See follow-up evidence below. |
| D7.8 | no | F3: gate now requires additional installed tools/modules (including pytest, Node, Go and language linters), beyond cargo and Python standard library; it has offline prerequisite checks. Gate execution is blocked at Wine as recorded below (F4); no green result is claimed. |
| D7.9 | yes | Core Cargo.toml: sole dependency libm, no dev-dependency; lib.rs forbids unsafe; core source has no filesystem/log access. Bindings necessarily load libraries separately. |
| D7.10 | yes | Gate includes cargo test --no-default-features; internal tests use core/Float, with std-only display test explicitly feature-gated. |


## Findings and reproducible evidence

**F1 — C — D4.17: tracker azimuth excludes its own endpoint.** The public doc of `geometry::tracker_surface` promises `[0, 360)`. Input `(rotation=0, axis_tilt=30, axis_azimuth=180)` must therefore have azimuth below 360; the mathematical normal points north (0 degrees). The actual f64 azimuth is 360. This uses a documented range/property, not a typed numerical reference fixture. `tests/sverif.rs::tracker_surface_azimuth_is_below_360` reproduces it and is ignored with the F1 reason. No implementation fix is made here.

Command: `nice -n 10 cargo test --offline --locked -j 2 --test sverif -- --ignored` (exit 101):

```text
running 1 test
test tracker_surface_azimuth_is_below_360 ... FAILED
azimuth=360
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.00s
```

**F2 — B — test evidence gaps.** Applies to all matrix rows marked `no` with F2. The retained sampler draws only the functions below. It does not import the additional model generators, draw fresh SPA/time points, or reach every range end. This is a missing-test finding, not proof that those functions compute wrong values. `python3 tools/sverif/fresh_points.py` prints `74 rows`; `fresh_points_both_types` passes all those rows with O/X inequalities from `tests/common/mod.rs`. Its k is the per-function fixture maximum; its scale is `max(abs(o), 0.01 * largest_fixture_scale)`, which cannot certify the stricter point-specific scale of D7.3. Existing fixture tests still enforce their original row bounds without modification.

Fresh functions: relative_air_mass, absolute_air_mass, extraterrestrial_irradiance, cos_angle_of_incidence, haurwitz_ghi, clearness_index, erbs_diffuse_fraction, isotropic_sky_diffuse, ground_diffuse, ashrae_iam, martin_ruiz_iam, faiman_temperature, sandia_module_temperature. Values are generated by mpmath at 70 digits with 17 significant digits in the TSV; available X values are numpy textbook forms, never crate output. `--upstream-src` in the retained script only labels the header and does not validate or call an upstream installation; it was not passed. The generated header truthfully says upstream none. No upstream source was read.

The missing all-function NaN/infinity/subnormal/MAX/argument-order matrix and untested property clauses are listed individually above. For concrete existing coverage, `tests/clearsky.rs::ghi_falls_with_turbidity` checks GHI only (not the DHI/DNI and altitude clauses of D4.5); `tests/geometry.rs::air_mass_and_extraterrestrial_properties` checks representative limits but not periodicity. These finite tests cannot establish all the checklist's stronger claims. `tests/iam_more.rs` covers table validation, knots and X values, but does not substitute for all-argument special-value tests.

`tests/fixtures/MANIFEST` has exactly six entries: the original TSV pair, three oracle sources and the generated Rust table. There are no `tests/data/` entries, contrary to D7.1. `docs/mutants/1-spa-geocentric-position.md` explicitly reports one unresolved rotation mutant and an incomplete exhaustive sweep; `docs/mutants/capi-1-from.md` reports a timeout. These remain evidence limitations, without asserting that a surviving mutation is a demonstrated numerical defect.

**F3 — B — documentation and D45 contract gaps.** Applies to D1.10, D2.18, D5.13, D6.1, D6.2, D6.5, D6.8, D7.8. `src/lib.rs` re-exports 25 functions but claims every function is available at the root; 29 additional functions require module paths. `geometry::relative_air_mass<T>` evaluates the published 96.07995, -1.6364 and 0.50572 coefficients in T; its public doc gives units/range/citation but no D45 widening-and-rounding rule. D45 compliance therefore cannot be claimed from passing f32 tolerances. No measured wrong main-range result is assigned to this finding.

The PLAN later list still names shipped sunrise and bindings as later. `docs/go.md` lists all 54 names but says five functions are f64-only although sunrise makes six. `tools/gate.sh` requires many tools and pytest, contrary to the older cargo-plus-standard-library-only statement; this row does not weaken that gate. The literal no-runtime-file clause of D5.13 also conflicts with Python's required `ctypes.CDLL` loader in `_native.py`; this is a checklist/documentation conflict, not a request to remove the loader.

**F4 — B — all SKIPPED checks.** D1.14 and D1.15 require unavailable catalog/paper text; D2.17 has only indirect paper-example provenance; D5.9 cannot distinguish pending cgo expansion from a gap without task-service access; D6.6 lacks a complete semantic name/path audit. Fresh fluids comparison is SKIPPED: `importlib.util.find_spec('fluids')` returns None. mpmath and numpy are locally installed and were used. No download was attempted because this session permits no network except tests. The final XLL harness run is also SKIPPED because Wine cannot create its server directory on this environment; both gate attempts exit 1. Provenance permits fluids values only and forbids reading its source, so `--upstream-src` cannot authorize source inspection. These limitations must not be read as successful numerical checks.

## Binding test inventory

C: `capi/tests/replay.rs` and `checks.rs` replay/check the original 25 functions and both core error variants, including named arguments, null pointers and detail records. `threads.rs` exercises independent caller state. `mutants_1_from.rs` adds successful f64/f32 pair conversion checks for tracker_surface and analytic_sun_position; it does not provide their full error matrix. The other 27 functions outside the original 25 have no all-case coverage in those C-specific test files. The wasm native stream supplies extra integration coverage, but is not silently counted as a dedicated C error-matrix test.

Go pure: 54 function declarations are present. Module test files replay original and extended data, check InvalidInput/NoValue and compare Rust names; `types_test.go` checks the input types. Go cgo: `agreements` in `solarcgo_test.go` has 25 original-function entries; `errorMatches` tests both InvalidInput and NoValue. The remaining 29 function/error families are not tested through that cgo replay. Per owner exemption, pending binding expansion is not assigned grade C here.

The 29 functions outside the original scope are: ross_temperature, noct_simple_temperature, generic_linear_temperature; boland_diffuse_fraction, boland, orgill_hollands_diffuse_fraction, orgill_hollands, closure_dni, closure_ghi, closure_dhi, clearsky_index; tracker_ideal_rotation, tracker_rotation, tracker_surface, profile_angle, masking_angle, row_shaded_fraction, masked_sky_view_factor; schlick_iam, sapm_iam, table_iam; sun_rise_transit_set, hour_angle, analytic_sun_position, sunset_hour_angle, daily_extraterrestrial_horizontal; reindl_sky_diffuse, klucher_sky_diffuse, king_sky_diffuse. Subtract tracker_surface and analytic_sun_position for the C conversion-test additions above.

wasm: `wasm/tests/replay.mjs` checks every function number, status, error input field and exact native result bits; `check-types.mjs` checks runtime/declaration agreement. Python: `python/tests/test_part1.py`, `test_part2.py`, `test_replay.py`, `test_threads.py`, `test_example.py` test export registries, ctypes error mapping, every stream function, concurrent replay and documented usage. Both surfaces replay 11,101 native records across all 54 functions. Neither replay is an independent mathematical oracle; Rust fixture O/X tests supply that evidence. No uncovered core error variant was found in either replay's dispatch, but this is not an exhaustive each-argument/path proof.

## Validation

Focused tests: eight passed, one ignored; runtime 0.09 s. The added report test checks all 100 statement verdicts, evidence and the grade footer, plus six follow-up blocks. The ignored test alone fails in 0.00 s as above. Fresh-header/non-overlap test checks both float roundings against both original fixture files; sampled functions have no additional tests/data rows. No reference value was typed by hand. check_fixtures accepts all six manifest entries; check_specs accepts 19 specs and 54 implemented functions; check_fn_docs exits 0. A literal src scan finds no todo!, unimplemented!, unreachable!, panic!, static mut or thread_local. cargo public-api is absent; API inventory uses source signatures and root pub use declarations instead.

`nice -n 10 cargo llvm-cov --offline --locked -j 2 --summary-only` exited 0: 2,311 regions, 70 missed (96.97%); 103 functions, none missed (100%); 1,292 lines, 12 missed (99.07%). Branch coverage was not collected. Coverage is supplementary, not correctness evidence.

The first requested gate invocation used TMPDIR=target/sverif-tmp and XDG_CACHE_HOME=target/sverif-cache. It reached XLL, then exited 1 because wineserver could not create its runtime directory on a read-only filesystem. A rerun uses an isolated writable XDG_RUNTIME_DIR; no protected source was modified. Rust std/no_std, 56 doctests, C checks, Go race tests, wasm 11,101-row bit replay, Python 427 tests, Perl 606 tests and Excel 46 tests had already passed.

F2 also includes the MATLAB packaging-test evidence: with the requested in-checkout TMPDIR, test_pkg reports `expected error <MEX file must exist> but got <package output must be outside the checkout>`. The Octave runner continues to the remaining tests rather than propagating this failure. Therefore a final GATE GREEN alone does not prove that packaging check. Octave's numerical replay still reports 11,101 rows, 54 functions, zero differences. This is a test/environment limitation, not a new core numerical finding.

Independent packaging check: with an isolated temporary TMPDIR outside the checkout, `octave --no-gui --quiet --eval "addpath('matlab/tests'); test_pkg();"` exits 0. This confirms the in-checkout temporary-directory conflict; warnings about the MEX help text are nonfatal.

Final gate result: **blocked, exit 1; no GATE GREEN**. Both full invocations stop at the XLL UDF harness: `wineserver: mkdir ...: Read-only file system`. Setting an isolated writable XDG_RUNTIME_DIR did not redirect Wine's server storage. This environment limitation belongs to F4 (B); XLL execution is SKIPPED, not passed. The requested gate therefore needs a writable Wine runtime environment before acceptance. No runtime service, protected file or gate condition was changed to bypass the failure. All report/follow-up/test artifacts are written; remaining source and evidence gaps are the follow-up work, not silently resolved findings.

## Follow-up evidence (SOLAR-SVERIF-FIX-6, 2026-12-07)

This section adds evidence; it does not change a verdict, the grade or any fixture.

F4 sources. Commands: `python3 -I -c "import importlib.util as u; print(u.find_spec('fluids'))"` prints `None`, so the fresh fluids comparison stays SKIPPED (unavailable source: fluids not installed; no network download is permitted in this row). No paper or catalog text for Reda and Andreas (2004) is in the repository or was found on this machine; D1.14, D1.15 and D2.17 therefore keep SKIPPED with this reason, and no equation, page, table or DOI locator is written. D5.9 still needs task-service access, which is forbidden. D6.6 needs a per-hit reviewer decision. No source was added to PROVENANCE.md, so no licence check was needed.

F2 fixtures (D7.1). `python3 -I tools/check_fixtures.py` (standard library only, in the gate) now covers tests/data as well as tests/fixtures: each of the 17 tests/data files must name an existing `tools/oracle/gen_<name>.py` on its first line; the f64 and f32 files of one family must name the same generator and have the same function column row by row; every data row must have the column count of the first data row and no blank line, empty field or space at a field end. When a generator writes `tests/data/MANIFEST` (same format as `tests/fixtures/MANIFEST`), its sha256 and row counts are checked and every file must be listed. `python3 -I tools/check_fixtures.py --self-test` (gate, about 0.5 s) copies the checked trees to a temporary directory and requires that 9 hand edits are found (a fixture value, a dropped fixture row, the generated SPA table, a generator source, an added column, a replaced header, a dropped tests/data row, blank lines) and that an unlisted fixture file is found. Remaining gap: no generator writes `tests/data/MANIFEST` yet, so a value edit in tests/data that keeps the table shape is not found. Writing that manifest belongs in the tools/oracle generators (a generator change and a generator run with mpmath, numpy and fluids); a hand-written manifest is not allowed. D7.1 stays `no`.

F2 mutation evidence (D7.7). The remaining cases and their reproducible classifications are in `docs/mutants/`: `geometry.rs` tracker_rotation `<` to `<=` (two sites) are equivalent by the stated acos(1) and gcr <= 1 arguments; `spa_geocentric.rs` heliocentric-to-geocentric `+` to `-` is unresolved (antipodal 180-degree shift that may change bits; settling it needs an independent reference from the oracle generators, never from crate output); the `capi` `copy_text` timeout is an infinite loop that the existing tests see as a hang, so it counts as detected. The 866-mutation sweep is incomplete. No independent mutation campaign was run in this row: campaigns are expensive and stay outside the normal gate (`cargo mutants` is not a gate step). D7.7 stays `no`.

MATLAB packaging (F2). `tools/gate.sh` now runs Octave with TMPDIR set to a new `mktemp -d` directory outside the checkout (the gate stops if it would be inside), with absolute addpath entries, and runs `test_pkg()` once more on its own inside `try`/`catch` so that a packaging failure exits 1 and fails the gate. A failing packaging test no longer hides behind the runner's numerical replay. `matlab/tests/run_tests.m` itself is unchanged in this row.

SVERIF: C 2026-12-06 981513e701959ccc30f2e691c4a18d5c8549adc0
