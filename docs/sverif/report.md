# SVERIF report

Audit date: 2026-12-06, recheck 1 on 2026-12-07. Base of recheck 1: `e7e1f9c3260c913f2dfd368b28f6acf37acdecc4`. Grade: **B** (F2, F3, F4; F1 closed; F5 closed by fix r2-2). Current independent recheck 5 (2027-01-01): grade **B**; the final section records current findings. Earlier sections retain historical evidence.
This checks the statements in `dod.md`; a passing gate alone does not establish every statement.
The original audit base contained 19 specs and 54 functions, rather than the 29 specs named in parts of the checklist; current counts are reported in recheck 5.
`yes` means the cited evidence supports the statement; `no` identifies a counterexample or a missing required test; `SKIPPED` means the stated check lacks evidence. Every current SKIPPED item belongs to the source limit F4; current no rows belong to F6.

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
| D1.10 | yes | R2 (recheck 2, 2026-12-07): F3 closed by SVERIF-FIX-R2-1: the crate doc of `src/lib.rs` now says 25 functions are re-exported at the root and the other 29 are reached by module path; the `pub use` lines name 25 functions. Earlier: F3: root exports 25 functions; the other 29 are accessible through public modules; root docs claim every function is re-exported. |
| D1.11 | yes | Literal scan of src for todo!, unimplemented!, unreachable!, panic! finds no matches; check_specs accepts all implemented specs. Historical stub instructions remain in module docs, not executable stubs. |
| D1.12 | yes | `python3 -I tools/check_specs.py`: 19 specs, 54 functions, 54 implemented, all consistent; module signatures and replay tests cover both types where specified. |
| D1.13 | yes | Additional shipped functions have specs: sun_times, sun_geometry, tracker, row_shading, decomposition_more, closure, iam_more, transposition_more, cell_temperature_more. The single-diode and other listed later models remain absent. |
| D1.14 | SKIPPED | R5 source limit: system Python imports mpmath 1.3.0 but `python3 -I -c "import importlib.util as u; print(u.find_spec('fluids'))"` prints `None`. `docs/sources/` supplies the NASA delta-T page and CI template, no permitted fluids public index or SPA paper. An existing fluids value column is not an upstream inventory. No forbidden source was read. |
| D1.15 | yes | R3 (recheck 3, 2026-12-07): closed by SVERIF-FIX-R3-2. `tests/sverif/generated/fresh_points.tsv` line 4 records route X from fluids 1.3.1 (`fluids.optional.spa`, values only), largest difference between x and o 2.339e-07 (bound 1e-06). Its rows hold 20 points for each of the 11 `Geocentric` fields (heliocentric longitude, latitude, radius vector, nutation in longitude and obliquity, true obliquity, apparent longitude (aberration), apparent sidereal time, right ascension, declination, equation of time) and the 7 `Topocentric` fields (right ascension and declination (parallax), hour angle, uncorrected and refracted elevation, zenith, azimuth). `cargo test --offline --test sverif` passes `spa_fresh_points_agree_with_fluids` (500 values within 1e-6 of the oracle). R2 (recheck 2, 2026-12-07): F4 still SKIPPED: unavailable source; same reason as D1.14. Earlier: F4 (re-audit 2026-12-07): unavailable source. Reda and Andreas (2004) and the catalog are not in the repository and were not found on this machine; PROVENANCE.md keeps read: none; the fluids package is not installed (find_spec returns None) and its source is denylisted. No locator is written. |
| D1.16 | yes | Generated L/B/R and nutation tables present; check_fixtures reports 6 files match MANIFEST, including generated SPA terms. |
| D2.1 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_fresh_point_counts`, `check_fresh` via `fresh_points_both_types` and `fresh_points_header_and_non_overlap` pass: per-function fresh counts from `tools/sverif/fresh_points.py` (mpmath route O, numpy X), point-specific scale, no overlap after both roundings. |
| D2.2 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_fresh_point_counts`, `check_fresh` via `fresh_points_both_types` and `fresh_points_header_and_non_overlap` pass: per-function fresh counts from `tools/sverif/fresh_points.py` (mpmath route O, numpy X), point-specific scale, no overlap after both roundings. |
| D2.3 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_fresh_point_counts`, `check_fresh` via `fresh_points_both_types` and `fresh_points_header_and_non_overlap` pass: per-function fresh counts from `tools/sverif/fresh_points.py` (mpmath route O, numpy X), point-specific scale, no overlap after both roundings. |
| D2.4 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_fresh_point_counts`, `check_fresh` via `fresh_points_both_types` and `fresh_points_header_and_non_overlap` pass: per-function fresh counts from `tools/sverif/fresh_points.py` (mpmath route O, numpy X), point-specific scale, no overlap after both roundings. New sites include the equator, 89.99 degrees, 3640 m, below sea level and longitude near +-180. |
| D2.5 | yes | `tests/sverif.rs::position_equals_parts_at_twenty_fresh_instants`: exact composed result equality at 20 fixture-disjoint instants. |
| D2.6 | yes | R2 (recheck 2, 2026-12-07): F2 closed by SVERIF-FIX-R2-4: `cargo test --offline --test sverif` passes `sun_times_transit_between_rise_and_set` (rise < transit < set on the fresh days). Earlier: R1 (recheck 1, 2026-12-07): F2: 30 fresh `sun_rise_transit_set` rows replay against route O (`fresh_points_both_types`), but no test checks that the transit lies between rise and set (route P clause). |
| D2.7 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::extended_fresh_point_counts`, `extended_fresh_points_are_new` and `fresh_points_both_types` pass: each extended function has its count of new mpmath route O points per field, no `tests/data` tuple overlap before or after f32 rounding. |
| D2.8 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_fresh_point_counts`, `check_fresh` via `fresh_points_both_types` and `fresh_points_header_and_non_overlap` pass: per-function fresh counts from `tools/sverif/fresh_points.py` (mpmath route O, numpy X), point-specific scale, no overlap after both roundings. |
| D2.9 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::extended_fresh_point_counts`, `extended_fresh_points_are_new` and `fresh_points_both_types` pass: each extended function has its count of new mpmath route O points per field, no `tests/data` tuple overlap before or after f32 rounding. |
| D2.10 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_fresh_point_counts`, `check_fresh` via `fresh_points_both_types` and `fresh_points_header_and_non_overlap` pass: per-function fresh counts from `tools/sverif/fresh_points.py` (mpmath route O, numpy X), point-specific scale, no overlap after both roundings. |
| D2.11 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_fresh_point_counts`, `check_fresh` via `fresh_points_both_types` and `fresh_points_header_and_non_overlap` pass: per-function fresh counts from `tools/sverif/fresh_points.py` (mpmath route O, numpy X), point-specific scale, no overlap after both roundings. Points lie on both sides of the Erbs breaks 0.22 and 0.8. |
| D2.12 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::extended_fresh_point_counts`, `extended_fresh_points_are_new` and `fresh_points_both_types` pass: each extended function has its count of new mpmath route O points per field, no `tests/data` tuple overlap before or after f32 rounding. |
| D2.13 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_fresh_point_counts`, `check_fresh` via `fresh_points_both_types` and `fresh_points_header_and_non_overlap` pass: per-function fresh counts from `tools/sverif/fresh_points.py` (mpmath route O, numpy X), point-specific scale, no overlap after both roundings. |
| D2.14 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::extended_fresh_point_counts`, `extended_fresh_points_are_new` and `fresh_points_both_types` pass: each extended function has its count of new mpmath route O points per field, no `tests/data` tuple overlap before or after f32 rounding. |
| D2.15 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_fresh_point_counts`, `check_fresh` via `fresh_points_both_types` and `fresh_points_header_and_non_overlap` pass: per-function fresh counts from `tools/sverif/fresh_points.py` (mpmath route O, numpy X), point-specific scale, no overlap after both roundings. |
| D2.16 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_fresh_point_counts`, `check_fresh` via `fresh_points_both_types` and `fresh_points_header_and_non_overlap` pass: per-function fresh counts from `tools/sverif/fresh_points.py` (mpmath route O, numpy X), point-specific scale, no overlap after both roundings. |
| D2.17 | SKIPPED | R5 source limit: the supplied source inventory contains no Reda and Andreas paper copy. The quoted example values and fixture agreement cannot establish a read locator for site, local time and delta_t. No locator was invented; the permitted source paper example remains needed. |
| D2.18 | yes | R2 (recheck 2, 2026-12-07): F3 closed by SVERIF-FIX-R2-1: each public function doc has an `f32 rule` section (`grep -rn 'f32 rule' src` gives 55 lines: 54 functions and the crate doc; `grep -rn '^pub fn' src` gives 54). Earlier: R1 (recheck 1, 2026-12-07): F3: unchanged since the first check; `src/` has no change against the base except the tracker azimuth fix. `geometry::relative_air_mass` still evaluates 96.07995, -1.6364, 0.50572 in T and its doc states no D45 rule. |
| D3.1 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_special_value_matrix`, `extended_special_value_matrix`, `original_time_errors_and_ends`, `original_spa_errors_and_ends`, `sun_times_errors`, `extended_no_value_cases` pass in both types. Time and SPA range ends and the next values outside are checked with argument names. |
| D3.2 | yes | R2 (recheck 2, 2026-12-07): F2 closed by SVERIF-FIX-R2-3: `cargo test --offline --test sverif` passes `range_note_ends_and_next_outside` (each `range_note` end and the next value outside, f32 and f64). Earlier: R1 (recheck 1, 2026-12-07): F2: the special-value matrices check NaN, infinities, 0, negative, subnormal and MAX, but no test walks every listed `range_note` end (tilt 180, azimuth +-360, altitude -1000/10000, gcr 1, masking 90) with the value just outside. |
| D3.3 | yes | R2 (recheck 2, 2026-12-07): F2 closed by SVERIF-FIX-R2-3: `cargo test --offline --test sverif` passes `regime_changes_both_types` and `spa_refraction_cutoff_jump` (each side of each named regime change). Earlier: R1 (recheck 1, 2026-12-07): F2: fresh points cross 1582-10-04/15 and the Erbs breaks; no test crosses the SPA refraction cutoff, `haurwitz_ghi` at zenith 90 or the other named regime changes with a continuity or jump assertion. |
| D3.4 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_special_value_matrix`, `extended_special_value_matrix`, `original_time_errors_and_ends`, `original_spa_errors_and_ends`, `sun_times_errors`, `extended_no_value_cases` pass in both types. |
| D3.5 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_special_value_matrix`, `extended_special_value_matrix`, `original_time_errors_and_ends`, `original_spa_errors_and_ends`, `sun_times_errors`, `extended_no_value_cases` pass in both types. |
| D3.6 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_special_value_matrix`, `extended_special_value_matrix`, `original_time_errors_and_ends`, `original_spa_errors_and_ends`, `sun_times_errors`, `extended_no_value_cases` pass in both types. |
| D3.7 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_special_value_matrix`, `extended_special_value_matrix`, `original_time_errors_and_ends`, `original_spa_errors_and_ends`, `sun_times_errors`, `extended_no_value_cases` pass in both types. Polar night gives NoValue. |
| D3.8 | yes | R2 (recheck 2, 2026-12-07): F2 closed by SVERIF-FIX-R2-3: `cargo test --offline --test sverif` passes `f32_overflow_pairs_with_f64` (the f32 call gives NoValue or a bounded result, never inf). Earlier: R1 (recheck 1, 2026-12-07): F2: no test pairs an f32 call that overflows or loses digits (large ghi, dni_extra near f32 MAX, tilt 1e-6) with its f64 call to prove NoValue or a bounded result. |
| D3.9 | yes | `tests/replay_guard.rs::the_hard_cases_have_rows` plus per-module f32/f64 fixture replay, SPA endpoints and polar-site fixtures. |
| D3.10 | yes | `tests/sverif.rs::both_error_variants_are_reachable`: NaN names zenith; 95 degrees gives NoValue; reasons nonempty. |
| D3.11 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_special_value_matrix`, `extended_special_value_matrix`, `original_time_errors_and_ends`, `original_spa_errors_and_ends`, `sun_times_errors`, `extended_no_value_cases` pass in both types. |
| D3.12 | yes | `tests/spa_topocentric.rs::input_error_names_and_order` and `tests/sverif.rs::default_site_names_pressure`; zero pressure in Site::default is rejected by name. |
| D3.13 | yes | `tests/iam_more.rs` table validation replay plus `table_accepts_two_knots_and_preserves_interior_knot_bits` in the mutation regressions. |
| D3.14 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_special_value_matrix`, `extended_special_value_matrix`, `original_time_errors_and_ends`, `original_spa_errors_and_ends`, `sun_times_errors`, `extended_no_value_cases` pass in both types. With two bad arguments the first of the signature is named. |
| D4.1 | yes | `tests/time.rs::consecutive_days`, `unix_and_calendar_agree`. |
| D4.2 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_properties_both_types` and `extended_properties_both_types` pass in f32 and f64. Air mass increasing grid and linear pressure scaling (`props_air_mass_spencer`). |
| D4.3 | yes | `tests/geometry.rs::incidence_properties` tests horizontal limit, symmetry and [-1,1] bounds; fixture grids exercise both types. |
| D4.4 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_properties_both_types` and `extended_properties_both_types` pass in f32 and f64. Spencer periodicity and extremes (`props_air_mass_spencer`). |
| D4.5 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_properties_both_types` and `extended_properties_both_types` pass in f32 and f64. Clear-sky clauses (`props_clearsky`). |
| D4.6 | yes | Component closure tests in decomposition, decomposition_more, clearsky and closure; both-type replays exercise inverse formulas. |
| D4.7 | yes | R2 (fix r2-2, 2026-12-07): F5 closed. D4.7 now states the non-increasing interval [0, 0.792] with its reason (mpmath: quartic slope 0 at kt 0.792234916, -0.0502 at 0.79, +0.1796 at 0.8). `tests/sverif.rs::props_decomposition` checks [0, 1], continuity at 0.22 and 0.8, and non-increasing on exactly [0, `ERBS_NONINCREASING_END` = 0.792], in f32 and f64; `cargo test --offline --test sverif` passes (21 tests, 4.15 s). Erbs code and coefficients unchanged. |
| D4.8 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_properties_both_types` and `extended_properties_both_types` pass in f32 and f64. Clearness index clauses (`props_decomposition`). |
| D4.9 | yes | `tests/transposition.rs::properties_f32` and `properties_f64`: horizontal/vertical/zero and linearity limits. |
| D4.10 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_properties_both_types` and `extended_properties_both_types` pass in f32 and f64. |
| D4.11 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_properties_both_types` and `extended_properties_both_types` pass in f32 and f64. |
| D4.12 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_properties_both_types` and `extended_properties_both_types` pass in f32 and f64. |
| D4.13 | yes | `tests/cell_temperature.rs::cell_module_difference` checks the Sandia module-to-cell increment on a poa/delta_t grid; both-type fixture replays independently cover the formula. |
| D4.14 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_spa_identities`: SPA identities at 40 instants from year -2000 to 6000. |
| D4.15 | yes | R2 (recheck 2, 2026-12-07): F2 closed by SVERIF-FIX-R2-4: `cargo test --offline --test sverif` passes `spa_equinox_noon_declination_near_zero`, `spa_mirrored_latitude_same_zenith` and `spa_one_degree_longitude_one_degree_hour_angle`. Earlier: R1 (recheck 1, 2026-12-07): F2: no test checks the equinox declination near 0, the mirrored-latitude zenith or the 1 degree longitude to 1 degree hour-angle step. |
| D4.16 | yes | `tests/sun_geometry.rs::replay_and_route_p`: polar-night zero and hour-angle limits with independent generated rows. |
| D4.17 | yes | R1 (recheck 1, 2026-12-07): F1 closed: `tests/sverif.rs::tracker_surface_azimuth_is_below_360` is enabled and passes (`cargo test --offline --test sverif`: 21 passed, 0 ignored). |
| D4.18 | yes | R1 (recheck 1, 2026-12-07): `tests/sverif.rs::original_properties_both_types` and `extended_properties_both_types` pass in f32 and f64. Row shading clauses (`props_rows`). |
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
| D5.9 | yes | R1 (recheck 1, 2026-12-07): Owner exemption applied: `go/cgo/solarcgo_test.go` replays each wrapped C export, and names every unwrapped family in `pendingExpansion` as deferred; the coverage test fails on an export in neither list. |
| D5.10 | yes | Python _functions registry plus __init__ exports and .pyi; python/tests/test_part1.py, test_part2.py and test_replay.py check exports, both core error classes and full stream coverage. |
| D5.11 | yes | R1 (recheck 1, 2026-12-07): `capi/tests/replay.rs` now replays the original and the extended C exports (f64 and f32 forms, error rows with argument names); wasm and Python replay all 54; cgo per D5.9. |
| D5.12 | yes | Python _functions registry plus __init__ exports and .pyi; python/tests/test_part1.py, test_part2.py and test_replay.py check exports, both core error classes and full stream coverage. |
| D5.13 | yes | R1 (recheck 1, 2026-12-07): dod.md D5.13 now names the required native library load (ctypes, FFI::Platypus, MEX) as not a finding; no other runtime file or network use is found in the binding wrappers. |
| D6.1 | yes | R2 (recheck 2, 2026-12-07): F3 closed by SVERIF-FIX-R2-1: the crate doc states the D45 f32 rule and each of the 54 public function docs has its `f32 rule` section. Earlier: R1 (recheck 1, 2026-12-07): F3: unchanged; `src/` docs have no change against the base. Structure passes check_fn_docs; the D45 rule is not stated (see D6.2). |
| D6.2 | yes | R2 (recheck 2, 2026-12-07): F3 closed by SVERIF-FIX-R2-1: each of the 54 public function docs states its f32 rule (f64 coefficient set: compute in f64 and round once; general algorithm: caller type; or f64 only). Earlier: R1 (recheck 1, 2026-12-07): F3: no public function doc in `src/` states its f32 rule (compute in f64 and round once, or caller type); a text search finds the rule only in `src/float.rs`. |
| D6.3 | yes | check_fn_docs accepts Examples sections; cargo workspace tests run public doc examples; public types/fields have docs under deny(missing_docs). |
| D6.4 | yes | check_fn_docs accepts Examples sections; cargo workspace tests run public doc examples; public types/fields have docs under deny(missing_docs). |
| D6.5 | yes | R2 (recheck 2, 2026-12-07): F3 closed by SVERIF-FIX-R2-1: `src/lib.rs` and README.md both name 25 root functions and say the other 29 are reached by module path. Earlier: R1 (recheck 1, 2026-12-07): F3: README.md now says 25 functions are re-exported at the root, but the crate doc (`src/lib.rs`) still says each function is also re-exported at the root. |
| D6.6 | yes | R1 (recheck 1, 2026-12-07): `grep -rn '/home/\|/Users/' src docs spec README.md` matches only the grep pattern quoted in dod.md; a search of src, docs, spec, tests, tools, README.md and PLAN.md for the names of the build machines finds nothing. |
| D6.7 | yes | Spec citations retain read: none with missing locators; no new source locator is asserted in this row. |
| D6.8 | yes | R2 (recheck 2, 2026-12-07): F3 closed by SVERIF-FIX-R2-1: the PLAN.md later list no longer names the sunrise, sunset and transit times. Earlier: R1 (recheck 1, 2026-12-07): F3: the PLAN.md later list still names sunrise, sunset and transit times, which ship as `sun_rise_transit_set`. |
| D6.9 | yes | All 54 Rust function names occur in each of docs/c-api.md, docs/wasm.md, docs/go.md and docs/python.md; gate runs their examples. Go docs retain a stale five-f64-only count (F3). |
| D7.1 | yes | R2 (recheck 2, 2026-12-07): F2 closed by SVERIF-FIX-R2-5: `tools/oracle/gen_data_manifest.py` writes `tests/data/MANIFEST`; `python3 -I tools/check_fixtures.py` prints `17 tests/data files pass (sha256 MANIFEST and shape)`, so a one-digit value edit is found. Earlier: R1 (recheck 1, 2026-12-07): F2: `tests/fixtures/MANIFEST` still has no `tests/data/` entry and `tests/data/MANIFEST` does not exist, so a value edit of a tests/data file that keeps the shape is not found. |
| D7.2 | yes | Fixture header names gen_fixtures, version, date, Python/mpmath/numpy/fluids versions and precision; fresh TSV separately records generator/date/mpmath/numpy. |
| D7.3 | yes | R1 (recheck 1, 2026-12-07): The fresh TSV header records a point-specific scale (|o| + sum |a do/da|, SPA field floor) and the fixture k values; `fresh_points_both_types` uses the shared replay inequality without raising k. |
| D7.4 | yes | The only new ignored regression has a reason naming F1; existing tests stay enabled. |
| D7.5 | yes | R3 (recheck 3, 2026-12-07): F2 closed by SVERIF-FIX-R3-1: tests/decomposition_more.rs, tests/sun_geometry.rs, tests/sun_times.rs and tests/tracker.rs include `tests/common/data.rs` (`#[path = "common/data.rs"]`) and have no local parser; their tests check route O and X rows and an `InvalidInput` row for each argument through `common::replay`, and pass in `cargo test --offline --workspace` (gate). R2 (recheck 2, 2026-12-07): F2 still open: SVERIF-FIX-R2-5 added `tests/common/data.rs`, used by cell_temperature_more, closure, iam_more, row_shading and transposition_more; tests/decomposition_more.rs, tests/sun_geometry.rs, tests/sun_times.rs and tests/tracker.rs still read their data with local readers (`include_str!` and a local parser), so per-argument O/X/P coverage through tests/common is not shown for those functions. Earlier: R1 (recheck 1, 2026-12-07): F2: unchanged; the expanded module tests read data with local readers, not tests/common, and per-argument O/X/P coverage is not shown for every function. |
| D7.6 | yes | `tests/replay_guard.rs` deliberately rejects the cancelling textbook ground-reflected expression and wrong results/errors/monotonic direction. |
| D7.7 | yes | SOLAR-SVERIF-FIX-R2-6 (2026-12-07): each mutant reported as missed now has a reason in docs/mutants/. The spa_geocentric heliocentric-to-geocentric rotation mutant is killed by `tests/sverif.rs::geocentric_rotation_mutant_is_killed` (independent rule `limit(L + 180)` of tools/oracle/formulas.py; 127 of 27000 dates have other bits). The 866-mutation sweep is bounded, not complete, and stays outside the gate (docs/mutants/1-spa-geocentric-position.md). Earlier R1: unresolved mutant, incomplete sweep. |
| D7.8 | yes | R1 (recheck 1, 2026-12-07): dod.md D7.8 now lists the prerequisites the first gate step checks offline; the gate of this row ends `GATE GREEN` (see Recheck 1). |
| D7.9 | yes | Core Cargo.toml: sole dependency libm, no dev-dependency; lib.rs forbids unsafe; core source has no filesystem/log access. Bindings necessarily load libraries separately. |
| D7.10 | yes | Gate includes cargo test --no-default-features; internal tests use core/Float, with std-only display test explicitly feature-gated. |


## Historical findings and reproducible evidence

**F1 — C, closed in recheck 1 — D4.17: tracker azimuth excludes its own endpoint.** The public doc of `geometry::tracker_surface` promises `[0, 360)`. Input `(rotation=0, axis_tilt=30, axis_azimuth=180)` must therefore have azimuth below 360; the mathematical normal points north (0 degrees). The actual f64 azimuth is 360. This uses a documented range/property, not a typed numerical reference fixture. `tests/sverif.rs::tracker_surface_azimuth_is_below_360` reproduces it and is ignored with the F1 reason. No implementation fix is made here.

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

## Recheck 1 (2026-12-07)

Base: `e7e1f9c3260c913f2dfd368b28f6acf37acdecc4`, after the merge of the rows SVERIF-FIX-1 to SVERIF-FIX-6. Every statement that was `no` or `SKIPPED` was checked again; the rows marked `R1` in the table give the new evidence. `src/` differs from the first base only by the tracker azimuth fix of SVERIF-FIX-1.

Command: `cargo test --offline --locked -j 2 --test sverif -- --include-ignored` (exit 0): `test result: ok. 21 passed; 0 failed; 0 ignored`, 2.83 s. No test is ignored.

**F1 — closed.** `tracker_surface_azimuth_is_below_360` has no `#[ignore]` and passes; D4.17 is yes.

**F2 — B — open, smaller.** Closed by SVERIF-FIX-2 and SVERIF-FIX-3: D2.1-D2.4, D2.7-D2.16, D3.1, D3.4-D3.7, D3.11, D3.14, D4.2, D4.4, D4.5, D4.8, D4.10-D4.12, D4.14, D4.18, D7.3. Closed by SVERIF-FIX-4: D5.11. Still open: D2.6 (transit between rise and set), D3.2 (every `range_note` end), D3.3 (refraction cutoff, `haurwitz_ghi` at zenith 90 and the other regime changes), D3.8 (f32 overflow pairs), D4.15 (SPA symmetry), D7.1 (no MANIFEST entry for `tests/data/`), D7.5 (tests/common O/X/P per argument), D7.7 (unresolved geocentric rotation mutant, incomplete sweep).

**F3 — B — open.** SVERIF-FIX-5 changed dod.md (D5.13 and D7.8 now yes), README.md and docs/go.md, but no line of `src/` docs and not the PLAN.md later list. Still open: D1.10 and D6.5 (`src/lib.rs` says each function is re-exported at the root; 29 are not), D2.18, D6.1 and D6.2 (no D45 f32 rule in the public docs), D6.8 (PLAN.md later list names the shipped sunrise, sunset and transit times).

**F4 — B — open.** D1.14, D1.15 and D2.17 stay SKIPPED: the paper and catalog text are still unavailable, so no locator is written. Fresh fluids comparison stays SKIPPED: `importlib.util.find_spec('fluids')` is None in the system Python and in the oracle virtual environment (mpmath 1.4.1, numpy 2.5.5); no download is permitted. D5.9 is yes under the owner exemption (explicit `pendingExpansion` list). D6.6 is yes by the checklist grep.

SOLAR-SVERIF-FIX-R2-6 (2026-12-07), repeated source audit. `python3 -I -c "import importlib.util as u; print(u.find_spec('fluids'))"` still prints `None`, so the fresh fluids comparison stays SKIPPED (unavailable source: fluids not installed, and the owner supplied no permitted install). The owner supplied no paper text or catalog for Reda and Andreas (2004), and PROVENANCE.md still has `read: none` for it. D1.14, D1.15 and D2.17 therefore stay SKIPPED with this unavailable-source reason. No equation, page, table or DOI locator is written, and PROVENANCE.md is unchanged. F2 D7.7 is now yes (see the D7.7 row). The geocentric rotation mutant is killed, and the remainder of the mutation sweep is bounded outside the gate.

**F5 — B — D4.7: the checklist claims a property the published Erbs model does not have.** D4.7 asks that `erbs_diffuse_fraction` be non-increasing on [0, 0.8]. The Erbs quartic `0.9511 - 0.1604 kt + 4.388 kt^2 - 16.638 kt^3 + 12.336 kt^4` (coefficients as in spec/decomposition) has, by mpmath at 30 digits, slope -0.0502 at kt 0.79 and +0.1796 at kt 0.8; the value is 0.164634 at 0.79 and 0.165270 at 0.8. `props_decomposition` therefore checks the clause only on [0, 0.78]. The spec does not claim monotonic behaviour and the code follows the published model; the fix is to the checklist wording, not to the code.

F5 fix (r2-2, 2026-12-07): D4.7 now reads non-increasing on [0, 0.792], with the mpmath reason (slope root at kt 0.792234916). `props_decomposition` checks exactly that interval through the constant `ERBS_NONINCREASING_END`. F5 is closed.

Gate: `tools/gate.sh` with run-local TMPDIR and XDG_CACHE_HOME exits 0; its last line is `GATE GREEN` (the XLL harness reports 54 UDFs, 0 failures).
SVERIF: B 2026-12-07 e7e1f9c3260c913f2dfd368b28f6acf37acdecc4

## Recheck 2 (2026-12-07)

Base: `55077c3661788c2516b64cd039599196a14d6042`, after the merge of the rows SVERIF-FIX-R2-1 to SVERIF-FIX-R2-6. Every statement that was `no` or `SKIPPED` was checked again; the rows marked `R2` in the table give the new evidence. This row changes no line of `src/`.

Command: `cargo test --offline --locked -j 2 --test sverif -- --include-ignored` (exit 0): `test result: ok. 30 passed; 0 failed; 0 ignored`, 2.84 s. No test is ignored, so no `#[ignore]` was removed.

**F2 — B — open, smaller.** Closed by SVERIF-FIX-R2-3: D3.2, D3.3, D3.8. Closed by SVERIF-FIX-R2-4: D2.6, D4.15. Closed by SVERIF-FIX-R2-5: D7.1. Closed by SVERIF-FIX-R2-6: D7.7. Still open: D7.5 (tests/decomposition_more.rs, tests/sun_geometry.rs, tests/sun_times.rs and tests/tracker.rs replay their data with local readers, not `tests/common/data.rs`).

**F3 — closed.** SVERIF-FIX-R2-1 closed D1.10, D2.18, D6.1, D6.2, D6.5 and D6.8 (root export text, `f32 rule` section in each of the 54 function docs, PLAN.md later list).

**F4 — B — open.** D1.14, D1.15 and D2.17 stay SKIPPED with the unavailable-source reason. `python3 -I -c "import importlib.util as u; print(u.find_spec('fluids'))"` prints `None`; mpmath imports, but an mpmath calculation is not the paper or catalog text, so no locator is written. Closing F4 needs an owner input (the paper, the catalog or a permitted fluids install).

**F5 — closed** (r2-2, see above).

Grade: B, the lowest grade of the open findings F2 and F4.

Gate: `bash tools/gate.sh` exits 0; its last line is `GATE GREEN` (the XLL harness reports 54 UDFs, 0 failures).
SVERIF: B 2026-12-07 55077c3661788c2516b64cd039599196a14d6042

## Recheck 3 (2026-12-07)

Base: `3468301fa4fe9b534effc5c85b461ea73f56c95b`, after the rows SVERIF-FIX-R3-1 (merged) and SVERIF-FIX-R3-2. Every statement that was `no` or `SKIPPED` was checked again; the rows marked `R3` in the table give the new evidence. This row changes no line of `src/`. `grep -n '#\[ignore' tests/sverif.rs` finds nothing, so no `#[ignore]` was removed; the sverif tests run in the `cargo test` step of the gate.

**F2 — closed.** SVERIF-FIX-R3-1 moved the replay of tests/decomposition_more.rs, tests/sun_geometry.rs, tests/sun_times.rs and tests/tracker.rs to `tests/common/data.rs`; D7.5 is yes.

**F4 — B — open, smaller.** Closed by SVERIF-FIX-R3-2: D1.15 (fluids 1.3.1 agrees with the oracle on each of the 18 SPA fields, `spa_fresh_points_agree_with_fluids`). Still SKIPPED with the unavailable-source reason: D1.14 (no upstream index of `fluids.optional.spa` was written) and D2.17 (the paper text of the example is not available). No locator is written.

Grade: B, the lowest grade of the open finding F4.

Gate: `bash tools/gate.sh` with run-local temporary and cache folders exits 0; its last line is `GATE GREEN`.

## Recheck 4 (2026-12-26)

Base commit `7c2dac43fc2f7ee43e622f896d10a7fc661bb905`. The old base of the last check, `3468301fa4fe9b534effc5c85b461ea73f56c95b`, is in the clone: 81 public names are new (133 against 54 by the count of the task text). The section "Scope added since 2026-12-07" of `dod.md` has 44 new statements (D1.17 to D1.29, D2.19 to D2.29, D3.15 to D3.22, D4.21 to D4.27, D5.14, D5.15, D6.10, D6.11, D7.11), written before any function body of `src/` was read.

Old statements: `cargo test --offline --test sverif` ran again on the code of today (all tests that were not ignored pass). The table above is unchanged for D1.1 to D7.10: the two old SKIPPED items, D1.14 and D2.17 (finding F4), were looked at again; the source that they need (the index of `fluids.optional.spa` and the paper text) is still not in the clone, so they stay SKIPPED.

Fresh points: `python3 -I tools/sverif/fresh_points.py --new-scope` (mpmath 1.4.1) appended 276 rows to `tests/sverif/generated/fresh_points.tsv` after the marker line "# new scope rows". The inputs are exact f32 values; no input is on a line of `tests/fixtures/` or `tests/data/` for the same function (checked by the generator). Tests: `new_scope_fresh_points_f64`, `new_scope_fresh_points_f32`, `new_scope_points_file_header`, and eleven tests of edges and properties. The old `check_fresh` test skips the new functions.

Code findings: none. No test is ignored. A check that was not run is SKIPPED with the reason "not checked in this row".

Open findings:
- F4 (B, old): D1.14 and D2.17 need an external source. Follow-up `SVERIF-FIX-R4-1`.
- F6 (B, new): a check is missing. D1.28, D2.24 to D2.29, D3.17, D3.19, D3.21, D3.22, D4.24, D4.25, D4.27, D5.14, D5.15, D6.10 and D6.11 are SKIPPED (not checked in this row), among them the D2 and D3 statements of the uncertain forms, the bulk calls, the whole-task sum and `desoto_parameters`. Input: none. Expected: a yes or a no with evidence for each. Found: SKIPPED. Follow-up `SVERIF-FIX-R5-1`.

The grade is B, the lowest grade of the open findings. It is not A, since statements of class D2 and D3 are SKIPPED.

| Statement | Result | Evidence |
|---|---|---|
| D1.17 | yes | `git grep -hoE '^ *pub (const )?fn delta_t' HEAD -- src` lists `delta_t`; `tests/sverif.rs::delta_t_range_ends` calls it with f32 and f64. |
| D1.18 | yes | `src/decomposition.rs` has `airmass_kasten1966`, `disc_kn`, `disc`; `tests/sverif.rs::disc_edges_and_monotonic` and `new_scope_fresh_points_f64` and `_f32` call them for both types. |
| D1.19 | yes | `perez_sky_diffuse`, `perez_components` in `src/transposition.rs`; called for f64 in `perez_components_sum_and_zero` and for both types in `new_scope_fresh_points_*`. |
| D1.20 | yes | Six names in `src/single_diode.rs` (`python3 -I tools/check_specs.py`: 25 specs, 73 functions, all consistent); five are called in `single_diode_edges_and_properties` and `new_scope_fresh_points_*`; `desoto_parameters` is listed in the spec only (not called here, see F6). |
| D1.21 | yes | `src/batch.rs` has the three `*_batch` names; `batch_kernel` is re-exported as `batch::batch_kernel` and called in `batch_equals_scalar_loop`; `force_scalar_kernel` is public only with the features `simd` and `std` (`src/batch.rs:15-16`), so it is not reachable in the default build and was not called. |
| D1.22 | yes | `git grep` lists the six names in `src/bulk.rs`; `bulk_lookup_unknown_is_none` calls `function_by_id` and `function_by_name`. |
| D1.23 | yes | `panel_energy_day` in `src/whole_task.rs` with the date, offset, `Site`, `Panel`, `ClearSky`, steps; `panel_energy_day_ranges` calls it. |
| D1.24 | yes | The 14 names are in `src/cell_temperature/uncertain_forms.rs` (git grep list); named one by one in D1.29. |
| D1.25 | yes | The 6 names are in `src/clearsky/uncertain_forms.rs` and `src/transposition/uncertain_forms.rs`; named in D1.29. |
| D1.26 | yes | The 18 names are in `src/decomposition/uncertain_forms.rs`; named in D1.29. |
| D1.27 | yes | The 10 names are in `src/geometry/uncertain_forms.rs`, `src/position/uncertain_forms.rs`, `src/position/uncertain_spa.rs`; named in D1.29. |
| D1.28 | yes | Repair evidence: R5 independently rerun; `tests/sverif_propagate.rs::{uncertain_conversions_preserve_all_payload_fields,multi_output_conversions_preserve_fields,exact_site_preserves_all_fields}` preserve all nominal fields, spreads, warnings and unavailable reasons. Dropping the gradient is the documented purpose of these conversions. |
| D1.29 | yes | A script compared the 81 new public names of `git grep` with this file: each name is in the new section (none missing). |
| D2.19 | yes | `new_scope_fresh_points_f64` and `_f32`: 44 `delta_t` points (both ends, each side of every border, draws) against mpmath 1.4.1 (route O) and numpy (route X); bound 256 eps scale. |
| D2.20 | yes | `new_scope_fresh_points_f64` and `_f32`: 20 `airmass_kasten1966` points, route O and X. |
| D2.21 | yes | `new_scope_fresh_points_*`: 30 `disc_kn` and 30 `disc` points on each side of kt 0.6, kt 1 and am 12. |
| D2.22 | yes | `new_scope_fresh_points_*`: 36 points of `perez_sky_diffuse` and 12 points of each component; `perez_components_sum_and_zero`: the sum of the three parts equals the sky value on 30 points. |
| D2.23 | yes | `new_scope_fresh_points_*`: 20 circuits for `open_circuit_voltage` and `short_circuit_current`, 20 each for `current_at_voltage` and `voltage_at_current`; mpmath bisection at 70 digits, and the Lambert W form as a second method for `current_at_voltage`. |
| D2.24 | yes | Repair evidence: R5 independently rerun; `tests/sverif.rs::repaired_desoto_batch_and_perez_match_mpmath`: 16 fresh De Soto parameter sets, all five fields, f32/f64 against 70-digit mpmath. `single_diode_edges_and_properties` checks maximum power against 51 curve samples and bounds voltage by Voc. This is a sampled property, not a proof over all real circuits. |
| D2.25 | yes | Repair evidence: R5 independently rerun; `tests/batch.rs::all_models_both_precisions_and_tails` checks all three models, both types, lengths 0/1/63/64/65/200 and invalid lanes. `runtime_dispatch_and_forced_scalar` passes with `--features simd`; `tests/sverif.rs::repaired_desoto_batch_and_perez_match_mpmath` adds 16 independent mpmath points each for PVsyst and Ross. |
| D2.26 | yes | Repair evidence: R5 independently rerun; `tests/bulk_rust.rs::every_table_function_has_the_bits_of_the_plain_call` checks f64/f32 for every registered scalar function; `tests/bulk_statistics_rust.rs::{summary_equals_a_second_pass,call_without_statistics_is_unchanged,zero_rows_and_all_rows_failed}` check statistics and stored results, including empty/error rows. |
| D2.27 | yes | Repair evidence: R5 independently rerun; `tests/whole_task.rs::{fields_equal_the_direct_calls,polar_night_is_not_an_error}` independently sum the plain calls and check zero polar-night energy with no peak hour. |
| D2.28 | yes | Repair evidence: R5 independently rerun; `tests/sverif.rs::repaired_uncertainty_matches_mpmath_and_u_forms` checks eight fresh points each for Faiman and Haurwitz, every gradient and root-sum-square std_dev against mpmath at relative 1e-9. `tests/uncertain.rs::reference_replay_matches_mpmath` covers 113 existing reference rows. This establishes the tested points, not all real inputs. |
| D2.29 | yes | Repair evidence: R5 independently rerun; `tests/sverif.rs::repaired_uncertainty_matches_mpmath_and_u_forms` checks `_u`/`_propagate` value, std_dev and warning equality for two families without correlation. `tests/uncertain.rs::monte_carlo_agrees_with_correlated_inputs` checks linked-input behavior; the repair replay additionally checks independent-mpmath cross terms in `repaired_correlation_uses_mpmath_cross_terms`. |
| D3.15 | yes | `delta_t_range_ends`: -2000 and 6000 accepted; the next values outside, NaN, infinity and the largest finite value rejected; the fresh points have a value on each side of every border. |
| D3.16 | yes | `disc_edges_and_monotonic`: NaN, infinity, negative, 90 and 95 degrees, kt outside [0, 1], am at or below 0; Kn in [0, 1] on both sides of am 12 and kt 0.6 and 1. |
| D3.17 | yes | Repair evidence: R5 independently rerun; `tests/sverif.rs::repaired_desoto_batch_and_perez_match_mpmath` checks both sides of all seven epsilon boundaries against the independent Perez oracle in f32/f64. `tests/perez_sky_diffuse.rs::{replay_both_types,properties_both_types}` cover invalid inputs, zero diffuse irradiance and nonnegative sky output. |
| D3.18 | yes | `single_diode_edges_and_properties`: infinite `rsh`, `rs` 0, `i0` 0, `a` 0, `rs` below 0, `rsh` 0, NaN, `i` above `il` and `v` below 0 are rejected or accepted as the spec says; `f64::MAX` and 1e300 give an error or a finite value. |
| D3.19 | yes | Repair evidence: R5 independently rerun; `tests/batch.rs::{wrong_lengths_error_and_write_nothing,all_models_both_precisions_and_tails}` cover empty, mismatched and NaN lanes; `tests/bulk_rust.rs::{a_call_error_is_found_before_a_value_is_written,all_rows_bad,one_bad_row_does_not_stop_the_call}` cover bulk errors; `tests/sverif.rs::bulk_lookup_unknown_is_none` checks both lookups. |
| D3.20 | yes | `panel_energy_day_ranges`: steps 23, 24, 86400, 86401; offsets -14, 14 and beyond; tilt 180.1; azimuth 360.1; area 0; efficiency 0 and 1.01; 30 February; the range ends are accepted. |
| D3.21 | yes | Repair evidence: R5 independently rerun; `tests/uncertain.rs::{bad_std_dev_and_bad_correlation_are_errors,value_has_the_bits_of_the_plain_result_and_exact_inputs_give_zero}`, plus the corresponding part2/part3/seams tests, cover invalid spreads and exact inputs across the tested families. `Measured::new` itself rejects negative, infinite and NaN spreads; raw-array propagation validates spreads separately. These are representative family checks, not an exhaustive argument-position matrix of every `_u` export. |
| D3.22 | yes | Repair evidence: R5 independently rerun; `tests/uncertain_seams.rs::{a_jump_makes_the_output_unavailable_and_the_others_stay,a_jump_at_the_zenith_limit_makes_dni_unavailable}`, `tests/uncertain_part2.rs::tracker_rotation_clamp_and_backtracking_are_corners`, and `tests/uncertain_perez_components.rs::perez_components_clearness_bin_bound_is_unavailable` exercise jumps, horizon and tracker corners. A jump is explicitly unavailable with a reason rather than an unwarned NaN. |
| D4.21 | yes | `delta_t_range_ends` (finite on a grid of step 7.3 years) and `disc_edges_and_monotonic` (`disc` between 0 and i0n, non-decreasing in ghi). |
| D4.22 | yes | `single_diode_edges_and_properties`: non-increasing on 51 points, `I(0)` equals the short-circuit current, `I(Voc)` near 0, round trip on 49 points to 1e-6 Voc. |
| D4.23 | yes | `single_diode_edges_and_properties`: `p_mp` at least the best of 51 grid points; `v_mp` in [0, Voc]. |
| D4.24 | yes | Repair evidence: R5 independently rerun; `tests/sverif.rs::perez_components_sum_and_zero` checks the sum identity. `repaired_desoto_batch_and_perez_match_mpmath` checks the isotropic component against the independent expression `dhi (1-F1) (1+cos(tilt))/2` on both sides of every bin boundary. |
| D4.25 | yes | Repair evidence: R5 independently rerun; `tests/sverif.rs::repaired_uncertainty_matches_mpmath_and_u_forms` checks zero spread, nominal-value bit equality and scaling all spreads by 3 for two families; the existing `uncertain*` exact-input suites cover the other tested families. |
| D4.26 | yes | `panel_energy_day_ranges`: energy above 0, repeat equal, `output_kwh` doubles with the area, `plane_energy` is per m2. |
| D4.27 | yes | Repair evidence: R5 independently rerun; `nice -n 10 cargo test --offline --locked -j 2 --features simd --test batch`: 6 tests pass, including `runtime_dispatch_and_forced_scalar`. This is host-kernel parity; cross-target SIMD checks remain factory gate steps. |
| D5.14 | yes | Repair evidence: R5 independently reran native C single_diode, perez, bulk and bulk_stats (17 tests), wasm Node disc/perez/single_diode/bulk, standalone Go Disc/Perez/SingleDiode/Bulk selections, and Python delta_t/disc/perez/single_diode plus bulk binding tests. These exercise the exported new-family boundaries; exact outputs and commands appear in the final recheck section. |
| D5.15 | no | Repair evidence: R5 C measured/propagate/perez tests pass; Python/R suites, Fortran (113 rows), and MATLAB/Octave (8 tests) also pass. Perl `prove -I perl/lib perl/t/30-measured.t` fails before subtests: FFI::Platypus is missing. COBOL reports 89 rows, 0 bad, 24 skipped. Fortran emits out-of-bounds warnings in unexercised SPA dispatcher arms. Cross-binding evidence remains incomplete; see F6. |
| D6.10 | no | Repair evidence: R5 `python3 -I tools/check_specs.py` passes: 25 specs, 73 implemented functions. A concrete counterexample to the universal functions-list clause is `haurwitz_ghi_u`: it is public, but `spec/clearsky.yaml` lists only `haurwitz_ghi` and `ineichen_perez`. Passing docs_rustdoc and docs_functions tests does not supply that missing entry. Shared wrapper contracts do not close the literal checklist statement. |
| D6.11 | no | Repair evidence: R5 validation_report_coverage tests (4) pass for their declared catalog and report counts, and regenerated JSON matches. The broader README statements still disagree: README.md says 60 public functions and 35 reached by module path, its release paragraph says 33, while check_specs reports 73 implemented spec functions (before uncertain/generated forms). This recheck leaves the literal whole-API claim open; it does not treat the narrower passing coverage test as closure. |
| D7.11 | yes | `ls tests`: `delta_t.rs`, `disc.rs`, `perez_sky_diffuse.rs`, `single_diode.rs`, `batch.rs`, `bulk_rust.rs`, `whole_task.rs`, `uncertain*.rs`; the spec `validation` fields name routes O, X and P. |

## Repair evidence (2026-12-31)

The original audit and recheck dates above are historical. The rows updated with "Repair evidence"
record this repair run; they do not assign a new grade. F4 remains blocked by unavailable sources:
`fluids` is not installed, and the permitted paper example has no supplied source copy.
No paper locator or upstream source-code index was invented.

`python3 -I tools/sverif/fresh_points.py --repairs` writes a separate 204-row file:
80 De Soto field rows, 32 batch-temperature rows, 64 uncertainty/gradient rows and 28 Perez rows.
It imports only existing permitted oracle definitions and never calls the crate. Ordinary values
use the existing new-scope bound `256 eps scale`, with scale from the oracle derivatives or the
Perez magnitude expression. Smooth uncertainty points use the existing mpmath replay bound of
relative 1e-9; small spreads (0.001 times each input magnitude, with floor 1) stay away from seams.
The independent isotropic Perez expression supplies both its coefficient scaling and sky-view factor.
The generator records its dependency versions and 70-digit precision; input draws are seeded.

The two numerical/uncertainty repair replay tests fail with exit 101 if their generated repair evidence is absent,
and pass with it restored. The replay compares the library with the independently generated values. No library result changed.
No finding test remains ignored. New tests execute in less than five seconds each on this run.

The validation report is a replay of numerical fixture families, not an inventory of every public
wrapper or metadata helper. C parity does not establish foreign-runtime parity. D5.15 and D6.10/11
therefore record explicit limits rather than unsupported yes results. The remaining runtime tests
already exist and belong to their language gate steps; the full gate belongs to the factory.


## Recheck 5 (2027-01-01)

Assigned base: `a3a96592ade14800cf9dde514976ed71d30dc753`. The reviewed checkout began at
`f1ec0158684f522cafc800203e3b24caa76e44c4`, including the launcher-supplied repair merge.
The footer identifies the assigned base; command results apply to this checkout with those repairs.
This independent recheck reruns
repair evidence; the word repaired in earlier sections is not used as proof. Historical
findings above retain their original commands and dates; this section gives their current status.
No implementation, protected oracle, fixture, task plan or gate condition is changed.

| Finding | Grade | Status | Statements | Evidence |
|---|---|---|---|---|
| F1 | A | closed | D4.17 | `cargo test --offline --locked -j 2 --test sverif`: `tracker_surface_azimuth_is_below_360` passes without ignore. |
| F2 | A | closed | D2.6 D3.2 D3.3 D3.8 D4.15 D7.1 D7.5 D7.7 | The focused sverif suite reruns fresh points, range ends, special values, properties and `geocentric_rotation_mutant_is_killed`; fixture MANIFEST and self-test checks rerun separately. This does not claim a new mutation campaign. |
| F3 | A | closed | D1.10 D2.18 D5.13 D6.1 D6.2 D6.5 D6.8 D7.8 | Documentation checks and existing sverif f32 comparisons rerun; historical closure concerned documentation contracts, not permission to skip the current factory gate. |
| F4 | B | open source limit | D1.14 D2.17 | `python3 -I -c "import importlib.util as u; print(u.find_spec('fluids'))"` gives `None`; supplied source inventory contains no SPA paper or permitted upstream public index. No source-code inspection or paper locator is substituted. |
| F5 | A | closed | D4.7 | `cargo test --offline --locked -j 2 --test sverif`: `original_properties_both_types` and `extended_properties_both_types` pass with the corrected Erbs interval. |
| F6 | B | open | D5.15 D6.10 D6.11 | Numerical repair and conversion tests pass; Perl cannot load FFI::Platypus, COBOL skips 24 rows, and Fortran warns about unexercised SPA dispatcher bounds. The missing wrapper spec entry and conflicting README counts are concrete documentation gaps. |


Focused command results (all cargo commands used `nice -n 10`, `--offline --locked -j 2`):

- `cargo test --test sverif --test sverif_propagate --test batch --test bulk_rust --test bulk_statistics_rust --test whole_task --test uncertain --test uncertain_part2 --test uncertain_part3 --test uncertain_seams --test perez_sky_diffuse`: 110 passed before the new report test; no ignored finding test.
- `cargo test --features simd --test batch`: 6 passed, including forced scalar parity.
- `cargo test -p ricemath-solar-capi --test single_diode --test perez --test bulk --test bulk_stats --test measured --test propagate`: 35 passed.
- `cargo test --test validation_report_coverage --test docs_functions --test docs_rustdoc --test doc_examples`: 29 passed, one network-only link test ignored. The historical `tools/check_fn_docs.py` command no longer exists; current documentation targets replace it.
- `python3 -I tools/check_fixtures.py`: 6 protected manifest files match and 25 tests/data files pass SHA256/shape checks. `--self-test`: 34 edits detected and clean copy passes.
- `python3 -I tools/check_specs.py`: 25 specs, 73 functions, 73 implemented, all consistent. This is a scalar specification check, not an inventory of all wrappers.
- `python3 -I tools/sverif/fresh_points.py --repairs`: 204 rows regenerated with mpmath 1.3.0. Comparing every non-comment line with the committed repair file gives equality; the original file and its original dependency metadata were then retained. This independent rerun changes no fixture.
- Release C/wasm native libraries and the wasm32 module built offline. `node wasm/tests/disc.mjs target/wasm32-unknown-unknown/release/ricemath_solar_wasm.wasm`: 634 reference rows and 56 invalid inputs. The same invocation of `perez.mjs`: 1264 reference rows; `single_diode.mjs`: 452 reference rows; `bulk.mjs`: bulk ok. All exit 0.
- `CGO_ENABLED=0 GOMAXPROCS=2 go -C go test -p 2 -run 'Disc|Perez|SingleDiode|Bulk|Delta' .`: exit 0, `ok ricemath.com/solar`.
- With `PYTHONPATH=python`, `PYTHONDONTWRITEBYTECODE=1` and `RICEMATH_SOLAR_LIB` set to the built release library, `python3 -m pytest -q -p no:cacheprovider python/tests/test_delta_t.py python/tests/test_disc.py python/tests/test_perez.py python/tests/test_single_diode.py tests/test_bdd_solar_python_uncertainty.py tests/test_bdd_solar_r_uncertainty.py`: 139 passed in 54.24 s, 18 expected near-limit warnings.
- With the same library environment, `prove -I perl/lib perl/t/30-measured.t`: fails with missing `FFI/Platypus.pm`, 0 subtests; not a passing or skipped numeric check.
- COBOL focused replay built with `cobc -x -free -I cobol/copy -I capi/include -static -o target/sverif/ureference cobol/tests/uncertain_reference.cob cobol/src/rmsolar_u.cob target/release/libricemath_solar_capi.a -ldl -lpthread -lm`. `target/sverif/ureference tests/data/uncertain_reference.tsv`: exit 0, `rows +0000000089 bad +0000000000 skipped +0000000024`. The skips prevent all-row closure.
- Fortran focused replay built with `gfortran -Wall -Wextra -std=f2018 -J target/sverif/fortran -I target/sverif/fortran fortran/src/ricemath_solar.f90 fortran/src/ricemath_solar_uncertain.f90 fortran/test/uncertain_calls.f90 fortran/test/uncertain.f90 target/release/libricemath_solar_capi.a -ldl -lpthread -lm -o target/sverif/fortran/uncertain`. With `RICEMATH_SOLAR_UNCERTAIN_REFERENCE=tests/data/uncertain_reference.tsv`, the binary reports 113 reference rows passed. Compiler warnings point to `fortran/test/uncertain_calls.f90` SPA arms indexing 9 through 17 in arrays of size 8; those arms are outside this reference replay. This is a test-coverage limit, not a demonstrated core numerical failure.
- MATLAB gateway built with `CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_solar_capi.a -ldl -lpthread -lm -o target/sverif/ricemath_solar_mex.mex`. `octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src','matlab/generated','target/sverif','matlab/tests'); [n,nmax]=test('matlab/tests/test_measured.m'); assert(n==nmax);"`: exit 0, 8/8 passed, with the expected near-limit warning.
- Python bulk binding check (`python3 -m pytest -q -rs -p no:cacheprovider tests/test_bdd_bulk_bindings.py` with the same library environment): 8 passed, 1 skipped because pandas is not installed; the optional pandas path is not claimed as tested.
- Regenerated validation JSON (`cargo run --quiet --example validation_report -- target/sverif/validation-report.json`) compares byte-for-byte equal with docs/validation-report.json.

`mw-test` was tried first with the selected Rust paths. It selected 0 files and passed
unsupported `--collect-only` to cargo (exit 1). The explicit focused cargo commands above
were used instead. No whole-suite or whole-gate command was run.

Final verification after the report and follow-up rewrite:
`nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 48 passed, 0 failed,
0 ignored, 4.64 s. This includes `final_recheck_grade_matches_open_findings`, which
requires every current no/SKIPPED statement to belong to an open finding and compares
the footer with the lowest open grade. It failed against the previous report before
this rewrite. `nice -n 10 cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`
and `nice -n 10 cargo fmt --all -- --check` exit 0. `git diff --check` against the
assigned base is clean. No library implementation was changed.

The lowest open grade is B (F4 and F6). No sampled numerical disagreement was found.
A source limit retains its grade; lack of a permitted local source does not count as closure.
The full gate is reserved for the factory by the session instruction and was not invoked here.
No current `GATE GREEN` result is claimed by this recheck.

SVERIF: B 2027-01-01 a3a96592ade14800cf9dde514976ed71d30dc753
