// Package odecgo calls the Rust ODE library through its C ABI. The pure Go
// package ode is the default; this optional package needs cgo and the static
// library built by cargo build --release -p ricemath-ode-capi.
// It accepts ode.Options, ode.Tableau, ode.Accepted, ode.Stats and ode.Event.
// Only the built-in bs23, dopri5, rkf45, cash_karp and rk4 tableaux are supported.
// Unsuffixed functions support both precisions; F32 entry points fix float32.
// Callbacks borrow their slices for the duration of the call and must not retain
// them. Callback panics resume in Go after C returns. Errors use ode error types;
// the C ABI does not expose the H field of StepSizeTooSmallError (it is zero).
// Pure Go only: RichardsonWorkLen, SolveFixedRichardson, SolveEventDir,
// SolveIntegral, BandLen, BandLuFactor, BandLuSolve, LuDet, LuSolveTranspose,
// BandLuDet, MatrixNorm1, LuRcond1, FdJacobian, Rosenbrock23FdWorkLen and
// Rosenbrock23Fd. Constructors and tableau methods remain in package ode.
// With CGO_ENABLED=0 only this documentation is built.
package odecgo
