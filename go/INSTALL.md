# Install ricemath.com/ode

## Requirements

- Go 1.24 or newer. This is the `go` line of `go.mod`.
- No C compiler. The package is pure Go and uses only the standard library.

## Install

Run this command in your module:

```sh
go get ricemath.com/ode@latest
```

To fix the version, use the version number:

```sh
go get ricemath.com/ode@v0.1.1
```

Import the package with this line. The package name is `ode`:

```go
import "ricemath.com/ode"
```

## Check the install

Put this program in `main.go` and run `go run .`:

```go
package main

import (
	"fmt"

	"ricemath.com/ode"
)

func main() {
	fmt.Println(ode.Version)
}
```

The program prints the version of the package, for example `0.1.1`.

## Use GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The go-import page of ricemath.com names the `go/` folder of the repository. Go reads that form from version 1.25.

## Build offline

Run `go mod vendor` while you have a network. Then build with the `vendor/` folder and no network.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-ode
cd ricemath-ode/go
go test ./...
```

Some tests read files of the repository outside `go/`. They run only in a clone.

## For maintainers: the cgo package

The folder `cgo/` holds the optional package `ricemath.com/ode/cgo`. It calls the Rust code through the C library. It needs cgo, a C compiler and the static library of the crate `ricemath-ode-capi`. Build it with the build tag `ricemath_capi`. See the section "cgo package" in [README.md](README.md).
