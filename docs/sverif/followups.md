KEY_TAIL: SVERIF-FIX-R3-1-COMMON-REPLAY-OF-FOUR-FAMILIES
TITLE: Replay the last four data families through tests/common
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2 (B): D7.5. No ignored tests to turn on. tests/decomposition_more.rs, tests/sun_geometry.rs, tests/sun_times.rs and tests/tracker.rs still read their tests/data files with local readers. Move their replay to `tests/common/data.rs` (routes O and X where the data has them) and show an input error row for every argument of each of their functions, as the other five extended families do. Never edit a generated file by hand; when a family lacks an input error row, add it through its generator under tools/oracle/ and regenerate the MANIFEST.
Files it may change: tests/decomposition_more.rs, tests/sun_geometry.rs, tests/sun_times.rs, tests/tracker.rs, tests/common/data.rs, tools/oracle/ generators of these families, the generated tests/data files and tests/data/MANIFEST through their generators.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/decomposition_more.rs, tests/sun_geometry.rs, tests/sun_times.rs and tests/tracker.rs, when they are read, then each replays its tests/data files through `tests/common/data.rs` and has no local file parser.
2. Given each function of these four families, when its module test runs, then it replays route O and route X where the data has them and finds an InvalidInput row for every argument, in f32 and f64 where the function has both, in under one minute.
3. Given `python3 -I tools/check_fixtures.py`, when it runs after the change, then every tests/data file matches tests/data/MANIFEST.
4. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, with no whole-board read and no Petri change.

KEY_TAIL: SVERIF-FIX-R3-2-SPA-PAPER-SOURCE-EVIDENCE
TITLE: Record direct source evidence for the SPA paper checks
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (B): D1.14, D1.15, D2.17. No ignored tests to turn on. These checks need the Reda and Andreas (2004) paper text and catalog, or a permitted install of the fluids package; none is in the repository or the oracle environment. With the owner-supplied source, record the direct evidence in the report rows and PROVENANCE.md; write only locators that were read. Without it, the rows stay SKIPPED with the unavailable-source reason and the row asks the owner.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, PROVENANCE.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the owner-supplied paper, catalog or fluids install, when D1.14, D1.15 and D2.17 are checked, then each report row is yes or no with a read locator or a command and its output.
2. Given no owner-supplied source, when the row runs, then it stops with an owner question and writes no locator it did not read.
3. Given a fluids install, when the fresh SPA points are compared with fluids, then the differences are within the spec bound, and each new test runs in under 5 seconds.
4. Given the change, when tools/gate.sh runs, then it ends GATE GREEN, with no whole-board read and no Petri change.
