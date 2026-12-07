# demand-bbed27b98caf4daba03ff8a7cf90b33b
Plan: move tests/data replay of decomposition_more, sun_geometry, sun_times, tracker to tests/common/data.rs.
Check InvalidInput rows per argument; add via generators if missing.
Run focused tests then tools/gate.sh.
- sun_geometry lacks InvalidInput rows (sunset_hour_angle declination; daily_extraterrestrial_horizontal latitude, declination); fluids not installed, generator only uses it for header version -> drop that header field and regenerate with ~/.venvs/sverif. Azimuth modulo 360 needed in common/data.rs.
- focused tests green (4 files); running tools/gate.sh
- 2026-12-07T11:51:01Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-bbed27b98caf4daba03ff8a7cf90b33b.md, tests/common/data.rs, tests/data/MANIFEST, tests/data/sun_geometry.tsv, tests/data/sun_geometry_f32.tsv, tests/decomposition_more.rs, tests/sun_geometry.rs, tests/sun_times.rs, tests/tracker.rs, tools/oracle/gen_sun_geometry.py.
- 2026-12-07T11:52:01Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-bbed27b98caf4daba03ff8a7cf90b33b.md, tests/common/data.rs, tests/data/MANIFEST, tests/data/sun_geometry.tsv, tests/data/sun_geometry_f32.tsv, tests/decomposition_more.rs, tests/sun_geometry.rs, tests/sun_times.rs, tests/tracker.rs, tools/oracle/gen_sun_geometry.py.
- 2026-12-07T11:53:03Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: docs/worker-notes/demand-bbed27b98caf4daba03ff8a7cf90b33b.md, tests/common/data.rs, tests/data/MANIFEST, tests/data/sun_geometry.tsv, tests/data/sun_geometry_f32.tsv, tests/decomposition_more.rs, tests/sun_geometry.rs, tests/sun_times.rs, tests/tracker.rs, tools/oracle/gen_sun_geometry.py.
- gate failed: go/position_test.go pins sun_geometry rows at 25; updated to 28 (consequence of the 3 new error rows). Kept test name replay_and_route_p (cited in docs/sverif/report.md). Rerunning gate.
