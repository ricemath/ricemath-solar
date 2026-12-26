Fix 3 Go lint findings (funlen BulkCallStats, gosec G115 in bulk_test.go:152, revive var n at :112).
Refactored BulkCallStats (parts, bulkTables helpers), fixed test lint; golangci-lint+staticcheck clean; cgo tests not linkable (no capi lib).
