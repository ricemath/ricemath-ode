# Changelog

All notable changes to the Go module `ricemath.com/ode` are in this file. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`, for example `go/v0.1.1`.

## [0.1.1]

First Go release.

- Error norm, initial step, Hermite interpolation and work length: `ErrorNorm`, `InitialStep`, `Hermite`, `WorkLen`.
- Adaptive solvers: `Step`, `Solve`, `SolveWith`, `SolveDense`, `SolveIntegral`.
- Events: `SolveEvent`, `SolveEventDir`.
- Fixed steps: `SolveFixed`, `SolveFixedRichardson`, `RichardsonWorkLen`.
- Stiff solvers: `Rosenbrock23`, `Rosenbrock23Fd`, `Rosenbrock23Step`, `Rosenbrock23WorkLen`, `Rosenbrock23FdWorkLen`, `FdJacobian`.
- Dense LU: `LuFactor`, `LuSolve`, `LuSolveTranspose`, `LuDet`, `MatrixNorm1`, `LuRcond1`.
- Banded LU: `BandLen`, `BandLuFactor`, `BandLuSolve`, `BandLuDet`.
- Types and errors: `Float`, `Tableau`, `Options`, `Stats`, `Accepted`, `Event`, `EventOptions` and five error kinds.
- Optional package `ricemath.com/ode/cgo`, which calls the Rust code.
