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
| D1.14 | SKIPPED | F4: no readable upstream catalog or paper text available; provenance forbids reading fluids source. Existing SPA tests cannot certify completeness against an unread paper. |
| D1.15 | SKIPPED | F4: no readable upstream catalog or paper text available; provenance forbids reading fluids source. Existing SPA tests cannot certify completeness against an unread paper. |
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
| D2.17 | SKIPPED | F4: the paper example runs as a crate doc test, but original site/time text was not read; PROVENANCE marks it read: none. No claim of direct paper verification. |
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
| D4.13 | yes | `tests/cell_temperature.rs` checks Sandia module-to-cell increment and zero irradiance for both types. |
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
| D6.6 | SKIPPED | F4: machine-path literal scan is possible, but a complete semantic classification of every name/path in all documentation was not established; no blanket yes from a string scan. |
| D6.7 | yes | Spec citations retain read: none with missing locators; no new source locator is asserted in this row. |
| D6.8 | no | F3: root/README describe original 25-function scope; PLAN later list still calls shipped sunrise and bindings later; expansion is not reflected consistently. |
| D6.9 | yes | All 54 Rust function names occur in each of docs/c-api.md, docs/wasm.md, docs/go.md and docs/python.md; gate runs their examples. Go docs retain a stale five-f64-only count (F3). |
| D7.1 | no | F2: MANIFEST check accepts the original fixture pair and generated SPA tables; additional tests/data files are outside that six-file manifest. Fresh sampler never calls the crate. |
| D7.2 | yes | Fixture header names gen_fixtures, version, date, Python/mpmath/numpy/fluids versions and precision; fresh TSV separately records generator/date/mpmath/numpy. |
| D7.3 | no | F2: retained fresh generator uses max k and a 1% global fixture-scale floor, not a point-specific spec scale; passing this supplementary replay is not a strict spec-bound proof. |
| D7.4 | yes | The only new ignored regression has a reason naming F1; existing tests stay enabled. |
| D7.5 | no | F2: expanded Rust tests use local data readers instead of tests/common; universal per-argument O/X/P coverage is not demonstrated. IAM replay does include a route X column; no missing column is alleged. |
| D7.6 | yes | `tests/replay_guard.rs` deliberately rejects the cancelling textbook ground-reflected expression and wrong results/errors/monotonic direction. |
| D7.7 | no | F2: docs/mutants/1-spa-geocentric-position.md records an unresolved geocentric rotation mutant and an incomplete 866-mutation sweep; capi-1-from.md records a copy_text timeout. |
| D7.8 | no | F3: gate now requires additional installed tools/modules (including pytest, Node, Go and language linters), beyond cargo and Python standard library; it has offline prerequisite checks. Gate execution result recorded below. |
| D7.9 | yes | Core Cargo.toml: sole dependency libm, no dev-dependency; lib.rs forbids unsafe; core source has no filesystem/log access. Bindings necessarily load libraries separately. |
| D7.10 | yes | Gate includes cargo test --no-default-features; internal tests use core/Float, with std-only display test explicitly feature-gated. |

Validation and findings are recorded below.
