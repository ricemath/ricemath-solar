# Worker notes demand-003cdc0b479e4feb9dfcf4da2492f736 (SOLAR-SVERIF-FIX-2-ORIGINAL-ORACLES)
Plan: read AGENTS.md, tools/sverif/fresh_points.py, tests/sverif.rs and docs/sverif/report.md D2 section.
Add route O/X fresh oracle points (15-30 per original function) to the generator, regenerate the TSV,
add count + overlap checks to tests/sverif.rs, mark D2 statements in the report. Keep tools/gate.sh green.
- 08:09 read generator/tests; plan: 15+ pts for SPECS + new ORIGINAL table (julian, unix, SPA, ineichen, erbs, beam, hay_davies, physical_iam, sandia_cell, pvsyst)
- 2026-12-07T08:11:55Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: docs/worker-notes/demand-003cdc0b479e4feb9dfcf4da2492f736.md, tools/sverif/fresh_points.py.
- 08:12 generator extended (ORIGINAL table, 16 pts SPECS, point scales, f32+f64 overlap reject); running it
- 08:13 rust replay/count/overlap added; running cargo test --test sverif
- 08:15 sverif: 20/21 pass; added kt break points 0.2193/0.2207/0.7993/0.8007; regenerating
