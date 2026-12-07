# Worker notes demand-cd772452dd9a4cbaafd7ea1bd5b07339

Plan: fix the gate failure from the last review (clippy float_cmp and doc_markdown errors in tests/sverif.rs).
Then run tools/gate.sh until it ends GATE GREEN. Only tests/sverif.rs is changed.

- start: run clippy on the sverif test to list the errors.
- fixed 4 float_cmp (tolerance 1e-9 for site/year checks, to_bits for the overlap day) and 1 doc backtick; committed.
- gate then failed on cargo fmt; ran cargo fmt, run gate again.
- 2026-12-07T08:35:38Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-cd772452dd9a4cbaafd7ea1bd5b07339.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T08:36:38Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/worker-notes/demand-cd772452dd9a4cbaafd7ea1bd5b07339.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
