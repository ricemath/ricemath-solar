# Worker notes: SOLAR-SVERIF-4-RECHECK-3

Plan: read docs/sverif/report.md and followups.md, find open findings (graded below A) and SKIPPED/no statements,
un-ignore their tests in tests/sverif.rs, run `cargo test --offline --test sverif`, record results.
Then update the report (closed/open, new SVERIF last line) and rewrite followups.md (R4 rows or grade A line).
Finish with the gate run.

- start: reading report and followups.
- open before: F2 (D7.5), F4 (D1.14, D1.15, D2.17). No #[ignore] in tests/sverif.rs.
- F2 closed (four families use tests/common/data.rs); D1.15 yes (fluids agrees on 18 SPA fields).
- D1.14, D2.17 stay SKIPPED: the oracle venv call needed approval and was not run; paper text absent.
- report + followups (one R4 row) written; sverif test now counts R4 blocks. Next: gate.
