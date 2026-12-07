# demand-ef7780fd890b4ddfac8f186ce892cf88

Goal: cut the task diff under the 400-line bloat budget (536 now) without losing coverage.
Plan: compact capi/tests/replay.rs (table-driven dispatch) and go/cgo/solarcgo_test.go, then run tools/gate.sh.
- 2026-12-07T08:17:14Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ef7780fd890b4ddfac8f186ce892cf88.md, go/cgo/solarcgo_test.go, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- trimmed to ~390 task lines; replay tests pass; running gate
- 2026-12-07T08:19:14Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-ef7780fd890b4ddfac8f186ce892cf88.md, go/cgo/solarcgo_test.go, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T08:20:15Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-ef7780fd890b4ddfac8f186ce892cf88.md, go/cgo/solarcgo_test.go, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- tools/gate.sh ended GATE GREEN; task diff 294+97=391 lines (budget 400). Done.
