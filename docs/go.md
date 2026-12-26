# Go library

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating-point types, errors and fixture reader | Done |
| 2 | Options and Runge-Kutta tableaux | Done |
| 3 | Results, error norm, initial step and Hermite interpolation | Done |
| 4 | Single steps, adaptive solves and dense output | Done |
| 5 | Fixed steps, Richardson estimates, events and integrals | Done |
| 6 | Dense and banded LU operations | Done |
| 7 | Rosenbrock 2(3), finite-difference Jacobians and API coverage | Done |
| 8 | This document, checked examples and README link | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/ode`; its package name is `ode`. There are no third-party modules, `require` directives or `go.sum`. Install from the module proxy:

```sh
go get ricemath.com/ode@latest
```

See [go/README.md](../go/README.md) for the page of the package and [go/INSTALL.md](../go/INSTALL.md) for more ways to install. The package page is https://pkg.go.dev/ricemath.com/ode.

Import as `ode "ricemath.com/ode"`.

## API

The type set `Float` is `~float32 | ~float64`, so named types with either underlying type also work. Generic functions infer the scalar type from their arguments; construct types explicitly, for example `Options[float64]`.

| Rust function | Go function | Purpose |
|---|---|---|
| `error_norm` | `ErrorNorm` | Dimensionless scaled RMS error |
| `initial_step` | `InitialStep` | Initial step magnitude |
| `hermite` | `Hermite` | Cubic interpolation of an accepted step |
| `work_len` | `WorkLen` | `(stages+2)*n` scalar entries |
| `step` | `Step` | One explicit Runge-Kutta step |
| `solve` | `Solve` | Adaptive integration |
| `solve_with` | `SolveWith` | Adaptive integration with an observer |
| `solve_fixed` | `SolveFixed` | A given number of fixed steps |
| `solve_dense` | `SolveDense` | States at requested times |
| `solve_event` | `SolveEvent` | First detected event crossing |
| `solve_event_dir` | `SolveEventDir` | Event crossing with a direction filter |
| `solve_integral` | `SolveIntegral` | Integrate the Hermite state over time |
| `richardson_work_len` | `RichardsonWorkLen` | `(stages+4)*n` scalar entries |
| `solve_fixed_richardson` | `SolveFixedRichardson` | Extrapolated state and error estimate |
| `lu_factor` | `LuFactor` | In-place dense LU with partial pivoting |
| `lu_solve` | `LuSolve` | Solve from dense LU factors |
| `lu_solve_transpose` | `LuSolveTranspose` | Solve the transposed system |
| `lu_det` | `LuDet` | Determinant from dense factors |
| `matrix_norm1` | `MatrixNorm1` | Maximum absolute column sum |
| `lu_rcond1` | `LuRcond1` | Reciprocal condition estimate in the 1-norm |
| `band_len` | `BandLen` | `(2*kl+ku+1)*n` scalar entries |
| `band_lu_factor` | `BandLuFactor` | In-place banded LU |
| `band_lu_solve` | `BandLuSolve` | Solve from banded factors |
| `band_lu_det` | `BandLuDet` | Determinant from banded factors |
| `rosenbrock23_work_len` | `Rosenbrock23WorkLen` | `n*n+9*n` scalar entries |
| `fd_jacobian` | `FdJacobian` | Forward-difference state and time derivatives |
| `rosenbrock23_step` | `Rosenbrock23Step` | One stiff step with a supplied Jacobian |
| `rosenbrock23` | `Rosenbrock23` | Adaptive stiff integration with a supplied Jacobian |
| `rosenbrock23_fd_work_len` | `Rosenbrock23FdWorkLen` | `n*n+12*n` scalar entries |
| `rosenbrock23_fd` | `Rosenbrock23Fd` | Adaptive stiff integration with finite differences |
| `radau5_work_len` | `Radau5WorkLen` | `6*n*n+16*n` scalar entries; pivots need `3*n` |
| `radau5_fd_work_len` | `Radau5FdWorkLen` | `6*n*n+19*n` scalar entries |
| `radau5_tableau` | `Radau5Tableau` | Nodes and matrix of the method |
| `radau5_interp` | `Radau5Interp` | State inside a step from the stage increments |
| `radau5` | `Radau5` | Adaptive stiff integration with a supplied Jacobian |
| `radau5_observe` | `Radau5Observe` | `Radau5` with a call for each accepted step |
| `radau5_mass` | `Radau5Mass` | `Radau5` for `M y' = f` |
| `radau5_fd` | `Radau5Fd` | `Radau5` with finite differences |
| `radau5_mass_fd` | `Radau5MassFd` | `Radau5Mass` with finite differences |
| `bdf_work_len` | `BdfWorkLen` | `2*n*n+23*n` scalar entries; pivots need `n` |
| `bdf_fd_work_len` | `BdfFdWorkLen` | `2*n*n+26*n` scalar entries |
| `bdf_band_work_len` | `BdfBandWorkLen` | `2*BandLen+23*n` scalar entries |
| `bdf_interp` | `BdfInterp` | State inside a step from the differences |
| `bdf` | `Bdf` | Adaptive stiff integration of variable order 1 to 5 |
| `bdf_observe` | `BdfObserve` | `Bdf` with a call for each accepted step |
| `bdf_fd` | `BdfFd` | `Bdf` with finite differences |
| `bdf_band` | `BdfBand` | `Bdf` with a banded Jacobian |
| `bdf_fixed` | `BdfFixed` | Fixed steps of fixed order, to measure the order |
| `dae_work_len` | `DaeWorkLen` | `n*n+24*n` scalar entries |
| `dae_fd_work_len` | `DaeFdWorkLen` | `DaeWorkLen+4*n` scalar entries |
| `dae_band_work_len` | `DaeBandWorkLen` | `BandLen+24*n` scalar entries |
| `dae_consistent_start_work_len` | `DaeConsistentStartWorkLen` | `2*n*n+6*n` scalar entries |
| `dae_consistent_start_fd_work_len` | `DaeConsistentStartFdWorkLen` | `DaeConsistentStartWorkLen+4*n` scalar entries |
| `dae` | `Dae` | Implicit equations `F(t, y, y') = 0` of index 1 |
| `dae_observe` | `DaeObserve` | `Dae` with a call for each accepted step |
| `dae_differential` | `DaeDifferential` | `Dae` that leaves the algebraic variables out of the error test |
| `dae_fd` | `DaeFd` | `Dae` with finite differences |
| `dae_band` | `DaeBand` | `Dae` with a banded Jacobian |
| `dae_consistent_start` | `DaeConsistentStart` | Repairs start values so that `F(t0, y, yp)` is small |
| `dae_consistent_start_fd` | `DaeConsistentStartFd` | `DaeConsistentStart` with finite differences |
| `dop853_work_len` | `Dop853WorkLen` | `26*n` scalar entries |
| `dop853_step` | `Dop853Step` | One step of order 8 with two error vectors |
| `dop853_error_norm` | `Dop853ErrorNorm` | Scaled size of the two error vectors |
| `dop853_dense_prepare` | `Dop853DensePrepare` | Dense output of order 7 for the last step |
| `dop853_dense_eval` | `Dop853DenseEval` | State inside the last step |
| `dop853_solve` | `Dop853Solve` | Adaptive integration of order 8 |
| `dop853_solve_dense` | `Dop853SolveDense` | States at requested times, order 7 between steps |
| `dop853_solve_event` | `Dop853SolveEvent` | First sign change of `g`, order 7 between steps |

| Rust type or associated item | Go name | Meaning |
|---|---|---|
| `Float`, `f32`, `f64` | `Float`, `float32`, `float64` | State and time scalar types |
| `Tableau<S>`, `Tableau::new` | `Tableau[T]`, `NewTableau` | Coefficients stored as float64 slices |
| `Tableau::stages`, `Tableau::step_order` | `Tableau.Stages`, `Tableau.StepOrder` | Stage count and smaller embedded order |
| `Options<T>`, `Options::validate` | `Options[T]`, `Options.Validate` | Tolerances and step limits |
| `Stats` | `Stats` | Steps, Accepted, Rejected, Evaluations, Jacobians |
| `Accepted<T>` | `Accepted[T]` | T0, T1 and borrowed Y0, Y1, F0, F1 slices |
| `Event<T>`, `Event::new` | `Event[T]`, `NewEvent` | Found, T and Stats |
| `EventOptions<T>`, `EventOptions::new` | `EventOptions[T]`, `NewEventOptions` | Solve options and crossing direction |
| `EventOptions::with_direction` | `EventOptions.WithDirection` | -1 falling, 0 either, 1 rising, in integration order |
| `Error<T>` | `error` and the five concrete types below | Fallible functions return an error |

`Options` has fields `Rtol`, `Atol`, `FirstStep`, `MaxStep` and `MaxSteps`. There is no Go default constructor: set them explicitly. To match Rust defaults, use `1e-3`, `1e-6`, `0`, positive infinity and `100000`, respectively. `NewTableau` stores coefficients without validation. Rust constants `BS23`, `DOPRI5`, `RKF45`, `CASH_KARP` and `RK4` have no exported Go constants; construct a `Tableau` with `NewTableau`. The example supplies the BS23 coefficients.

Use consistent caller-defined units. Times and step sizes have time units, states and absolute tolerances have state units, and RHS derivatives have state/time units. Relative tolerances, tableau coefficients, error norms and reciprocal condition estimates are dimensionless. State integrals have state*time units. Jacobian entries have state_i/(time*state_j) units; partial time derivatives have state/time squared units. Matrix norms and U have matrix units, L is dimensionless, determinants have matrix units to power n, and a solved x has b/A units. Lengths and counters count entries or calls, never bytes.

## Errors

A nil error means success. Use `errors.Is(err, ode.ErrInvalidInput)` to test a kind, including through wrapping. Use `errors.As` with a pointer to the concrete error pointer to read its fields. For generic error types, use the scalar type of the call, such as `*ode.StepSizeTooSmallError[float64]`.

| Rust variant | Go sentinel | Go concrete pointer type and fields | Rust Display text / Go Error text |
|---|---|---|---|
| `InvalidInput` | `ErrInvalidInput` | `*InvalidInputError`: Name, Reason | `invalid input {name}: {reason}` |
| `StepSizeTooSmall` | `ErrStepSizeTooSmall` | `*StepSizeTooSmallError[T]`: T, H | `step size {h} too small at t = {t}` |
| `TooManySteps` | `ErrTooManySteps` | `*TooManyStepsError[T]`: T | `too many steps, stopped at t = {t}` |
| `NonFiniteValue` | `ErrNonFiniteValue` | `*NonFiniteValueError[T]`: T | `non-finite value of f at t = {t}` |
| `SingularMatrix` | `ErrSingularMatrix` | `*SingularMatrixError`: Column | `singular matrix at column {column}` |

## Results and bits

The Go functions take the arithmetic steps of the Rust code. Go's `math` transcendental functions use different algorithms from Rust's `libm`, and Go computes the `float32` transcendental functions in `float64` before rounding. Go results can therefore differ from Rust results in the last bits; they are not bit-identical. Go tests hold every replayed result within each fixture row's tolerance, using the same bounds as Rust tests. Those bounds apply to the tested rows, rather than providing a global error guarantee for arbitrary problems.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion forces rounding of the product, so no architecture fuses the operations into an FMA (fused multiply-add). Preserve that conversion when changing arithmetic.

## Tests

The tests replay `tests/fixtures/cases.tsv` and `cases_f32.tsv`, including oracle values, coarse independent comparisons, step counts and input errors. Additional paired float64/float32 tables in `tests/data/` cover `band_lu`, `lu_extras`, `lu_rcond`, `event_dir`, `fixed_richardson`, `solve_integral`, `fd_jacobian` and `rosenbrock23_fd` and `fixed_tableaus` (the float32 files have suffix `_f32.tsv`). Fixtures come from the repository generators; never edit their values manually.

Run the full gate from the repository root with `tools/gate.sh`.

The Go steps run these commands from the repository root unless a subshell says otherwise. Optional formatters and analyzers print SKIPPED when not installed. `golangci-lint` discovers `go/.golangci.yml` from its working directory.

```sh
(cd go && go build ./... && go vet ./...)
gofumpt -l go
goimports -l go
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

The gate checks that `go/go.sum` is absent and `go/go.mod` has no `require`. It sets `GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off`. Without a C compiler, it skips the race detector and runs ordinary tests with `CGO_ENABLED=0`.

## Example

[go/example_test.go](../go/example_test.go) contains five checked examples: `ExampleErrorNorm`, `ExampleStep`, `ExampleSolveEvent`, `ExampleLuFactor` and `Example_errors`. They use the first successful fixture arguments for their functions. Since `cases.tsv` has no separate `lu_factor` row, that example uses the matrix of its first successful `lu_solve` row. The errors example uses the first failing `solve` row, `InvalidInput:rtol`. Numeric output uses 10 significant digits. Run the examples and documentation checks with:

`(cd go && go test -race -run 'Example|Docs' -v ./...)`

The checked snippets use `errors`, `fmt`, `math` and the `ode` import above. Copy `exampleBS23` (the BS23 tableau) and `exampleDecay` from [go/example_test.go](../go/example_test.go) to run the solve snippet.

Compute the scaled error norm:

```go
norm := ode.ErrorNorm(
	[]float64{1e-7, -3e-8}, []float64{1, 2}, []float64{1.1, 1.9}, 1e-6, 1e-3)
fmt.Printf("error norm: %.10g\n", norm)
```

Inspect a failed solve by kind and by concrete fields:

```go
tab := exampleBS23()
o := ode.Options[float64]{Rtol: -1, Atol: 1e-9, MaxStep: math.Inf(1), MaxSteps: 100000}
_, err := ode.Solve(&tab, exampleDecay, 0, 1, []float64{1}, &o,
	make([]float64, ode.WorkLen(tab.Stages(), 1)))
fmt.Printf("invalid input: %t\n", errors.Is(err, ode.ErrInvalidInput))
var input *ode.InvalidInputError
if errors.As(err, &input) {
	fmt.Printf("field: %s; reason: %s\n", input.Name, input.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
error norm: 6.509313385e-05
invalid input: true
field: rtol; reason: must be finite and at least 0
```

## Order 8 with DOP853

The `Dop853` functions use a Runge-Kutta method of order 8 with a dense output of order 7. Use them for smooth problems at strict tolerances (relative `1e-8` to `1e-13`). They need no tableau: the coefficients are built in. Each takes the same `Options` as `Solve`, and a work slice of at least `Dop853WorkLen(len(y))` values (`Dop853WorkLen(len(y)+1)` for `Dop853SolveEvent`).

- `Dop853Solve(f, t0, t1, y, &o, work)` replaces `y` by the state at `t1` and returns `Stats`.
- `Dop853SolveDense(f, t0, y, tOut, yOut, &o, work)` writes the state at each time of `tOut` into `yOut`.
- `Dop853SolveEvent(f, g, t0, t1, y, &o, work)` stops at the first sign change of `g(t, y)` and returns an `Event` (`Found`, `T`, `Stats`); `y` holds the state there.
- `Dop853Step`, `Dop853ErrorNorm`, `Dop853DensePrepare` and `Dop853DenseEval` are the parts for a loop of your own.

An invalid input gives an `InvalidInputError` that names the first wrong input (`t0`, `t1`, `y`, `rtol`, `work`, `t_out`, `y_out`, ...). A start value of `f` that is not finite gives `NonFiniteValueError`; too many steps give `TooManyStepsError`; a step size that is too small gives `StepSizeTooSmallError`. All Rust functions of DOP853 exist in Go; none is left out.

```go
y := []float64{1}
o := ode.Options[float64]{Rtol: 1e-12, Atol: 1e-14, MaxStep: math.Inf(1), MaxSteps: 100000}
work := make([]float64, ode.Dop853WorkLen(len(y)))
f := func(_ float64, y, dy []float64) { dy[0] = -y[0] }
_, err := ode.Dop853Solve(f, 0, 1, y, &o, work)
fmt.Printf("y(1) = %.10f, error: %v\n", y[0], err)
```

<!-- expected output of ExampleDop853Solve -->
```output
y(1) = 0.3678794412, error: <nil>
```

## Stiff problems with Radau IIA and BDF

`Radau5` is Radau IIA of order 5 for stiff problems. It also solves `M y' = f(t, y)` with a mass matrix (`Radau5Mass`); a singular `M` gives equations of index 1. `Bdf` is a backward differentiation method of variable order 1 to 5; use it for large systems and moderate accuracy. Both take a function `jac(t, y, j)` that writes the row-major matrix `df/dy` into `j`. `Radau5Fd` and `BdfFd` find the matrix by finite differences. `BdfBand` takes a band Jacobian. Size `work` with `Radau5WorkLen` or `BdfWorkLen`; `pivots` needs `3*n` (`Radau5`) or `n` (`Bdf`) values.

An invalid input gives an `InvalidInputError` that names the first wrong input (`t0`, `t1`, `y`, `rtol`, `work`, `pivots`, ...). A start value of `f` that is not finite gives `NonFiniteValueError`; too many steps give `TooManyStepsError`; a step size that is too small gives `StepSizeTooSmallError`. Your function `f` and `jac` must not panic.

```go
y := []float64{1}
o := ode.Options[float64]{Rtol: 1e-10, Atol: 1e-12, MaxStep: math.Inf(1), MaxSteps: 100000}
work := make([]float64, ode.Radau5WorkLen(len(y)))
pivots := make([]int, 3*len(y))
f := func(_ float64, y, dy []float64) { dy[0] = -y[0] }
jac := func(_ float64, _, j []float64) { j[0] = -1 }
_, err := ode.Radau5(f, jac, 0, 1, y, &o, work, pivots)
fmt.Printf("y(1) = %.8f, error: %v\n", y[0], err)
```

<!-- expected output of ExampleRadau5 -->
```output
y(1) = 0.36787944, error: <nil>
```

```go
y := []float64{1}
o := ode.Options[float64]{Rtol: 1e-9, Atol: 1e-12, MaxStep: math.Inf(1), MaxSteps: 100000}
work := make([]float64, ode.BdfWorkLen(len(y)))
pivots := make([]int, len(y))
f := func(_ float64, y, dy []float64) { dy[0] = -y[0] }
jac := func(_ float64, _, j []float64) { j[0] = -1 }
_, err := ode.Bdf(f, jac, 0, 1, y, &o, work, pivots)
fmt.Printf("y(1) = %.6f, error: %v\n", y[0], err)
```

<!-- expected output of ExampleBdf -->
```output
y(1) = 0.367879, error: <nil>
```

## Implicit equations with constraints (index 1)

`Dae` solves `F(t, y, y') = 0` of index 1, where some lines can have no `y'` (algebraic constraints). It uses BDF of order 1 to 5, as `Bdf` does. Give `residual(t, y, yp, out)` and `jac(t, y, yp, c, out)`, which writes `dF/dy + c*dF/dy'` row-major (the band layout of `BandLuFactor` for `DaeBand`). `y` and `yp` hold the start values and become the values at `t1`. At the start `F(t0, y, yp)` must be small; if it is not, `Dae` gives an `InvalidInputError` for `y` that names `DaeConsistentStart`, which repairs the start values. `work` needs `DaeWorkLen(n)` values and `pivots` `n` values. Time and state are in the units of your problem. The result is `Stats` and an error. Errors are those of `Bdf`; a problem of index above 1 ends in `StepSizeTooSmallError` or `TooManyStepsError`, not in a wrong result. A panic in a callback is not caught by the package.

```go
y, yp := []float64{1, 2}, []float64{-1, -2}
o := ode.Options[float64]{Rtol: 1e-9, Atol: 1e-12, MaxStep: math.Inf(1), MaxSteps: 100000}
res := func(_ float64, y, yp, f []float64) { f[0], f[1] = yp[0]+y[0], y[1]-2*y[0] }
jac := func(_ float64, _, _ []float64, c float64, j []float64) { copy(j, []float64{1 + c, 0, -2, 1}) }
_, err := ode.Dae(res, jac, 0, 1, y, yp, &o, make([]float64, ode.DaeWorkLen(2)), make([]int, 2))
fmt.Printf("y(1) = %.6f %.6f, error: %v\n", y[0], y[1], err)
```

<!-- expected output of ExampleDae -->
```output
y(1) = 0.367879 0.735759, error: <nil>
```

## cgo package

The optional package `ricemath.com/ode/cgo` (package name `odecgo`) calls the Rust implementation through the C library. Build the static library from the repository root before building or testing Go:

```sh
cargo build --release -p ricemath-ode-capi
cd go
go test -race ./cgo
go test -run '^$' -bench . -benchtime 1x ./cgo/
```

It needs cgo, a C compiler and the static library at `target/release/libricemath_ode_capi.a`. It uses only the Go standard library. The package accepts the types of `ode`; unsuffixed numeric functions infer the float precision, and the `F32` entry points fix `float32`. The C ABI selects the built-in `bs23`, `dopri5`, `rkf45`, `cash_karp` or `rk4` method by tableau name; supply the corresponding built-in coefficients. All C numerical operations have cgo wrappers, including integrals, directional events, Richardson estimates, banded LU, condition estimates and finite-difference stiff solves. Custom tableaux, constructors and tableau methods stay in pure Go. With `CGO_ENABLED=0`, the package builds its documentation alone, so the pure Go package remains available on all five cross targets.

Each call owns its error record and callback handle, including nested and concurrent calls. C errors map to the error types of `ode`. The C record omits the step size for `StepSizeTooSmallError`, so its `H` field is zero. Callbacks borrow state slices only during the callback; they must not retain or concurrently modify them. A callback panic is recovered at the boundary, stops the C computation, and resumes with its original payload after the C call returns. Returned scalar, statistics and event outputs are zero on error, following the C ABI. Work and state buffers can be changed before an error or panic.

One run of the command above on an Intel Xeon E5-2650 v4 produced:

| Benchmark | ns/op |
|---|---:|
| Rosenbrock23WorkLenGo | 1034 |
| Rosenbrock23WorkLenCgo | 11220 |
| ErrorNormGo | 2589 |
| ErrorNormCgo | 31637 |

These are single-iteration measurements, including the first-call overhead; they do not estimate steady-state throughput. Both benchmarks use the first good corresponding fixture row. The agreement test replays both precision tables, checks each implementation against the generated oracle bound and compares their results within twice that bound; it reports the number of rows with equal bits.

Choose pure Go by default for easy builds, cross compilation and small calls. Choose `odecgo` when you need the Rust numerical implementation through the C library and can provide its build dependencies. Identical callback values and inputs produce the Rust results; Go callback math still determines the derivative and event values supplied to Rust.
