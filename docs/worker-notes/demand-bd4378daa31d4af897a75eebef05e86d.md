# demand-bd4378daa31d4af897a75eebef05e86d
Plan: tracker_surface can return 360.0 when atan2 gives a tiny negative angle (-x+360 rounds to 360).
Fix: in src/geometry.rs, map azimuth >= 360 to 0 after the wrap (task text names this file; packet scope lists only tests, forbidden none; DoD needs the src fix).
Enable tests/sverif.rs::tracker_surface_azimuth_is_below_360; add f32/f64 boundary tests in tests/tracker.rs.
Then run cargo test for tracker/sverif and tools/gate.sh.
Fix + tests written; focused tests pass (tracker 9, sverif 8). Running gate.
- 2026-12-07T06:40:16Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-bd4378daa31d4af897a75eebef05e86d.md, src/geometry.rs, tests/sverif.rs, tests/tracker.rs.
- 2026-12-07T06:41:17Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-bd4378daa31d4af897a75eebef05e86d.md, src/geometry.rs, tests/sverif.rs, tests/tracker.rs.
- 2026-12-07T06:42:17Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-bd4378daa31d4af897a75eebef05e86d.md, src/geometry.rs, tests/sverif.rs, tests/tracker.rs.
- 2026-12-07T06:43:18Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/worker-notes/demand-bd4378daa31d4af897a75eebef05e86d.md, src/geometry.rs, tests/sverif.rs, tests/tracker.rs.
- 2026-12-07T06:44:18Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/worker-notes/demand-bd4378daa31d4af897a75eebef05e86d.md, src/geometry.rs, tests/sverif.rs, tests/tracker.rs.
- 2026-12-07T06:45:18Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/worker-notes/demand-bd4378daa31d4af897a75eebef05e86d.md, src/geometry.rs, tests/sverif.rs, tests/tracker.rs.
Gate ends GATE GREEN. Done; spec/tracker.yaml unchanged (no range text there; doc already says [0, 360)).
