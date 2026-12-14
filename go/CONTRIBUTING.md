# Contribute to solar

The Go code is a port of the Rust crate in this repository.
The Rust crate and `spec/` define its behaviour.
Start a behaviour change there. Then update the Go port.
Read the repository rules before you change code.

## Test

Run the Go tests from the module folder:

```sh
cd go
go test ./...
```

Run all checks from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The gate uses `gofumpt` and `goimports` for formatting.
It runs `go vet`, `staticcheck` and `golangci-lint`.
The lint settings are in [`.golangci.yml`](.golangci.yml).
The gate also runs tests with the race detector, benchmarks once and cross builds.
It builds the C library before it tests the optional cgo package with
`-tags ricemath_capi`.

Keep the pure Go package on the standard library only.
Do not add module dependencies or a `go.sum` file.
Write `T(x*y) + z` where a product feeds a sum.
This prevents a fused multiply-add from changing the rounding.

## Reference values

Files in `go/testdata/fixtures` are copies of `tests/fixtures` in the repository.
The gate checks that each copy is equal to the original.
Do not edit a reference value by hand.
The generators in `tools/oracle` make the reference values.
The module-local tests run without the rest of the repository.
Repository-only tests need a clone.

## Report a problem

Use the [issues page](https://github.com/ricemath/ricemath-solar/issues).
Give the Go version, package version, inputs, expected result and actual result.
Read [README.md](README.md) for the API and [INSTALL.md](INSTALL.md) for setup.
