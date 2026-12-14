# Install solar

## Requirements

Use Go 1.24 or newer. The pure Go package needs only the standard library.
It needs no C compiler and no cgo.

## Add the module

Run this command in your Go project:

```sh
go get ricemath.com/solar@latest
```

To select version 0.1.1, use this command:

```sh
go get ricemath.com/solar@v0.1.1
```

Use `@v<version>` to select another release. Import the package with this line:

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

Run `go run .`. The program prints `-20 <nil>`.
Read [README.md](README.md) for more examples.

## Direct downloads

Use Go 1.25 or newer with `GOPROXY=direct`.
The ricemath.com go-import page names the `go/` folder of the repository.
Go reads this folder field from version 1.25.
The default module proxy install needs Go 1.24 or newer.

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

The repository-only tests run only in this clone.
The module-local tests also run from a module copy or the module cache.

## Maintainers: cgo

The optional `ricemath.com/solar/cgo` package calls the Rust C library.
It needs a C compiler, cgo and the `ricemath_capi` build tag.
Build the C library from the repository root first:

```sh
cargo build --release -p ricemath-solar-capi
cd go
go test -tags ricemath_capi -race ./cgo/...
```

This package links the clone's `target/release/libricemath_solar_capi.a`.
It does not work from the module cache.
