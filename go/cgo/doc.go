// Package odecgo calls the Rust ODE library through its C ABI. The pure Go
// package ode is the default; this optional package needs cgo and the static
// library built by cargo build --release -p ricemath-ode-capi.
// It accepts ode.Options, ode.Tableau, ode.Accepted, ode.Stats and ode.Event. Only the built-in bs23, dopri5, rkf45, cash_karp and rk4 tableaux are supported.
// Unsuffixed functions support both precisions; F32 entry points fix float32.
// Callbacks borrow slices only during the call; panics resume in Go after C returns. Errors use ode error types;
// the C ABI does not expose the H field of StepSizeTooSmallError (it is zero).
// All C numerical operations are exposed, including banded LU, Richardson estimates,
// directional events, integrals and finite-difference stiff solves. Constructors
// and tableau methods remain in the pure Go package.
// Without the ricemath_capi build tag, only this documentation is built.
//
// This package is for tests in a clone of this repository. Build the C library
// first with cargo build --release -p ricemath-ode-capi, as tools/gate.sh does.
// Then run go test -tags ricemath_capi ./cgo/... in go/.
// This package does not work from the module cache.
package odecgo
