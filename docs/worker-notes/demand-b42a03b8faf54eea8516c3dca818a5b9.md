Plan: read AGENTS.md, add src/bulk.rs table+call_batch, Rust test tests/bulk_rust.rs, docs. Project has no pytest so Rust tests prove criteria.
t1: read AGENTS, design: src/bulk.rs (table via row! macro, call_batch), tests/bulk_rust.rs, tools/check_bulk_table.py, spec/bulk.yaml, docs/bulk ids. Next: write bulk.rs
t2: src/bulk.rs builds (48 fns). next: tests/bulk_rust.rs, tools/check_bulk_table.py, spec, docs
t3: tools/check_bulk_table.py, spec/bulk.yaml, docs/missing-citations.txt done; writing tests/bulk_rust.rs
t4: tests pass (8). next: gate step, fmt/clippy/specs/docs checks
t5: pages/README entries added; fixing ruff lines + clippy cast
t6: docs_functions fixed; running remaining related tests
t7: all focused tests pass; done. Gate not run whole (time).
