# demand-ef7780fd890b4ddfac8f186ce892cf88

Goal: cut the task diff under the 400-line bloat budget (536 now) without losing coverage.
Plan: compact capi/tests/replay.rs (table-driven dispatch) and go/cgo/solarcgo_test.go, then run tools/gate.sh.
