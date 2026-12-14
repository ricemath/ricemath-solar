# Contribute to solar

The Go code ports the Rust crate. That crate and `spec/` define its behaviour.
Read the repository rules first. Start behaviour changes in Rust, then update Go.

## Test

From the repository root, run the Go tests and then all checks:

```sh
(cd go && go test ./...)
nice -n 10 tools/gate.sh
```

The gate formats with `gofumpt` and `goimports`. It runs `go vet`, `staticcheck`
and `golangci-lint`, with settings in [`.golangci.yml`](.golangci.yml).
It runs race tests, benchmarks once and cross builds. It builds the C library
before testing the optional cgo package with `-tags ricemath_capi`.

Use only the standard library, with no module dependencies or `go.sum` file.
Write `T(x*y) + z` where a product feeds a sum to prevent fused multiply-add rounding.

## Reference values

Files in `go/testdata/fixtures` are copies of `tests/fixtures` in the repository.
The gate checks that each copy equals the original. Never edit these values by hand.
The generators in `tools/oracle` make them. Module-local tests need only `go/`;
repository-only tests need a clone.

## Report a problem

Use the [issues page](https://github.com/ricemath/ricemath-solar/issues).
Give the Go version, package version, inputs, expected result and actual result.
Read [README.md](README.md) for the API and [INSTALL.md](INSTALL.md) for setup.
