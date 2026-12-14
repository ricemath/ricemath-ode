// Package ode solves ordinary differential equations. It is a port of the Rust
// crate ricemath-ode of the same repository, and it gives the same functions.
//
// Time t and state y use the units of the caller. The package does not know
// units. The function that you give calculates the rate of change of the
// state at a time.
//
// # What it calculates
//
// [Solve] and [SolveWith] integrate with an adaptive Runge-Kutta method.
// [SolveFixed] and [SolveFixedRichardson] use fixed steps. [SolveDense] gives
// the state at the times that you ask for. [SolveEvent] and [SolveEventDir]
// find the time at which a function crosses zero. [SolveIntegral] integrates
// the state over time. [Rosenbrock23] and [Rosenbrock23Fd] solve stiff
// problems. The dense and banded LU functions, for example [LuFactor] and
// [BandLuFactor], solve linear equations.
//
// # Pure Go
//
// The package uses only the Go standard library. It has no cgo and no other
// module. The optional package ricemath.com/ode/cgo calls the Rust code, and
// needs cgo.
//
// # Types
//
// The type set [Float] is ~float32 | ~float64. Every function works with both
// types. The main types are [Tableau], [Options], [Stats], [Accepted], [Event]
// and [EventOptions].
//
// # Errors
//
// A function that can fail returns an error. A nil value means success. There
// are five kinds: [ErrInvalidInput], [ErrStepSizeTooSmall], [ErrTooManySteps],
// [ErrNonFiniteValue] and [ErrSingularMatrix]. Test a kind with errors.Is. Read
// the fields with errors.As and the types [InvalidInputError],
// [StepSizeTooSmallError], [TooManyStepsError], [NonFiniteValueError] and
// [SingularMatrixError].
//
// # Examples
//
// The examples of this package are in the file example_test.go. They run in
// the tests, and pkg.go.dev shows them. The README of the module has an
// example for each function.
package ode
