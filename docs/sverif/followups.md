KEY_TAIL: SVERIF-FIX-R2-1-ROOT-DOCS-AND-D45-RULE
TITLE: State the root exports and the D45 rule in the public docs
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (B): D1.10, D2.18, D6.1, D6.2, D6.5, D6.8. No ignored tests to turn on. Correct the crate doc claim that every function is re-exported at the root, state in each public function doc its f32 rule (published f64 coefficient set: compute in f64 and round once; general algorithm: caller type; or f64 only), make `geometry::relative_air_mass` and the other published-coefficient functions follow D45, and remove shipped sunrise, sunset and transit times from the PLAN.md later list. Keep fixture tolerances; add no dependency.
Files it may change: src/lib.rs, src/*.rs (docs and D45 arithmetic), the matching spec/*.yaml and tests/<module>.rs, README.md, PLAN.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given src/lib.rs and README.md, when their function lists are compared with the `pub use` lines, then both name the same 25 root functions and say the other 29 are reached by module path.
2. Given each of the 54 public functions, when its doc comment is read, then it states its f32 rule or that it is f64 only.
3. Given `relative_air_mass` in f32 at 200 points, when tests/geometry.rs runs, then each result equals the f64 result rounded once to f32, in under one minute.
4. Given the PLAN.md later list, when it is compared with the shipped functions, then it names no shipped function.
5. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, with no whole-board read and no Petri change.

KEY_TAIL: SVERIF-FIX-R2-2-ERBS-MONOTONIC-CLAUSE
TITLE: Correct the Erbs monotonic clause of the checklist
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F5 (B): D4.7. No ignored tests to turn on. The published Erbs quartic rises on about (0.79, 0.8] (mpmath slope +0.1796 at kt 0.8); the code follows the spec. Narrow the D4.7 non-increasing clause to the interval where the published model is non-increasing, with the reason, and make `props_decomposition` in tests/sverif.rs check exactly that interval. Do not change the Erbs code or its coefficients.
Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/dod.md, when D4.7 is read, then its non-increasing interval ends where an mpmath check shows the quartic slope becomes positive, and the reason is stated.
2. Given `props_decomposition` in f32 and f64, when `cargo test --offline --test sverif` runs, then it checks the D4.7 interval of dod.md and passes in under 5 seconds.
3. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, with no whole-board read and no Petri change.

KEY_TAIL: SVERIF-FIX-R2-3-RANGE-ENDS-AND-F32-LIMITS
TITLE: Test range ends, regime changes and f32 overflow pairs
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2 (B): D3.2, D3.3, D3.8. No ignored tests to turn on. Add tests that walk every listed `range_note` end and the value just outside, cross the SPA refraction cutoff, `haurwitz_ghi` at zenith 90 and the other named regime changes with a continuity or jump assertion, and pair f32 calls that overflow or lose digits with their f64 calls. Read valid points from generated data; type no reference value.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each `range_note` end of D3.2, when tests/sverif.rs runs, then the end gives a finite value or NoValue and the next value outside gives InvalidInput with the argument name, in f32 and f64.
2. Given each regime change of D3.3, when a point on each side is evaluated, then the result is continuous or has the jump the spec states.
3. Given the f32 overflow inputs of D3.8, when the f32 and f64 calls are compared, then the f32 call gives NoValue or a result within the spec bound, never inf; each new test runs in under 5 seconds.
4. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, with no whole-board read and no Petri change.

KEY_TAIL: SVERIF-FIX-R2-4-SUN-TIMES-AND-SPA-SYMMETRY
TITLE: Test sun times order and SPA symmetry properties
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2 (B): D2.6, D4.15. No ignored tests to turn on. Add a route P check that the transit lies between rise and set for the fresh `sun_rise_transit_set` days, and the D4.15 SPA symmetry checks: equinox noon declination near 0 at the equator, the same zenith at mirrored latitude and declination, and 1 degree of longitude giving 1 degree of hour angle modulo 360.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh mid-latitude days of `sun_rise_transit_set`, when tests/sverif.rs runs, then rise < transit < set for each day.
2. Given SPA inputs at the equator on an equinox and at mirrored latitudes, when `solar_position` runs, then the declination is near 0 and the mirrored zeniths agree within the spec bound.
3. Given two sites 1 degree of longitude apart, when `spa_topocentric` runs, then the hour angles differ by 1 degree modulo 360; each new test runs in under 5 seconds.
4. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, with no whole-board read and no Petri change.

KEY_TAIL: SVERIF-FIX-R2-5-DATA-MANIFEST-AND-ROUTES
TITLE: Hash the extended data files and route them through common
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2 (B): D7.1, D7.5. No ignored tests to turn on. Make the generators write sha256 entries for every `tests/data/` file into a MANIFEST that `tools/check_fixtures.py` checks, and show O/X/P replay through tests/common with an input error row for every argument of each function. Never edit a generated file by hand.
Files it may change: tools/oracle/ generators, generated manifests through their generators, tools/check_fixtures.py, tests/common/, tests/<module>.rs of the extended modules.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each tests/data file, when `python3 -I tools/check_fixtures.py` runs, then its sha256 is checked against a generated MANIFEST and a one-digit value edit is found.
2. Given each of the 54 functions, when the module tests run, then they use tests/common for routes O, X and P where the spec has them, with an input error row for every argument, in under one minute.
3. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, with no whole-board read and no Petri change.

KEY_TAIL: SVERIF-FIX-R2-6-SOURCES-AND-MUTANT-EVIDENCE
TITLE: Settle the source checks and the open mutant
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F4 (B): D1.14, D1.15, D2.17 and the fresh fluids comparison; F2 (B): D7.7. No ignored tests to turn on. When the owner supplies the paper, the catalog or a permitted fluids install, record direct evidence without inventing locators; settle the spa_geocentric heliocentric-to-geocentric rotation mutant with an independent reference and complete or bound the mutation sweep outside the normal gate.
Files it may change: docs/sverif/, docs/mutants/, PROVENANCE.md, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the available paper, catalog and fluids access, when the audit is repeated, then D1.14, D1.15 and D2.17 have direct evidence or a stated unavailable-source reason, with no unread locator.
2. Given the unresolved geocentric rotation mutant, when an independent reference check runs, then docs/mutants/ classifies it as killed or equivalent with a reproducible command.
3. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, with no whole-board read and no Petri change.
