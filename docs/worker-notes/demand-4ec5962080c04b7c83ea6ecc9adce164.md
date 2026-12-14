Continue the existing Go standalone module change and resolve the retained gate failure.
Read the repository plan and rules before editing implementation files.
Check the Go tests first, then run the declared project gate offline.
Preserve the module path, copied fixtures, and repository-only test behavior.
Removed the unused os import from geometry_test.go; offline Go tests pass with CGO_ENABLED=0 and RICEMATH_REPO_TESTS=1. The full gate is running next.
