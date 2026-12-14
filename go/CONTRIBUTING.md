# Contributing to ricemath.com/ode

## The Go code is a port

The behaviour of the Go code comes from the Rust crate and from `spec/` in this repository. A change starts there. Change the Rust crate and the spec first. Then change the Go code to match.

## Test

Run the tests of the module in this folder:

```sh
go test ./...
```

Run all checks of the repository from the repository root:

```sh
tools/gate.sh
```

The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs these tools: `go build`, `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The file [.golangci.yml](.golangci.yml) holds the lint rules. Do not weaken them.

The package uses only the standard library. Do not add a `require` line to `go.mod`. Do not add `go.sum`.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root. The gate checks that they are the same. Never edit a fixture value by hand.

## Report a problem

Report problems at https://github.com/ricemath/ricemath-ode/issues.
