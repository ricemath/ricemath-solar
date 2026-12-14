# Install solar

## Requirements

Use Go 1.24 or newer. Only the standard library is needed, with no C compiler or cgo.

## Add the module

In your Go project, select the latest release or a fixed version:

```sh
go get ricemath.com/solar@latest
# Or select a fixed version:
go get ricemath.com/solar@v0.1.1
```

Use `@v<version>` for another release. Import the package:

```go
import "ricemath.com/solar"
```

Save this check program as `main.go` in your project:

```go
package main

import (
	"fmt"
	"ricemath.com/solar"
)
func main() {
	t, err := solar.SandiaModuleTemperature(0.0, -20.0, 0.0, -3.47, -0.0594)
	fmt.Println(t, err)
}
```

Run `go run .` to print `-20 <nil>`. See [README.md](README.md) for more examples.

## Direct downloads

With `GOPROXY=direct`, use Go 1.25 or newer to read the `go/` folder field
in the ricemath.com go-import page. The default proxy needs Go 1.24 or newer.

## Offline builds

On a connected machine, run `go mod vendor` in your application.
Copy the application and its `vendor/` folder to the offline machine.
Run `go build -mod=vendor ./...` there.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-solar
cd ricemath-solar/go
go test ./...
```

Repository-only tests need this clone. Module-local tests also run from the module cache.

## Maintainers: cgo

The optional `ricemath.com/solar/cgo` package needs a C compiler, cgo and the
`ricemath_capi` tag. Build the Rust C library from the repository root first:

```sh
cargo build --release -p ricemath-solar-capi
cd go
go test -tags ricemath_capi -race ./cgo/...
```

It links the clone's `target/release/libricemath_solar_capi.a`, so it needs a clone.
