# Go library

`go/` is a pure Go port of every public Rust function, using only the standard library. It supports caller-owned state and work slices with `float32` and `float64`. The module is not published.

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
| 9 | cgo package | Planned |

## Use

Use Go 1.24 or newer. The module path is `github.com/ricemath/ricemath-ode-rust/go`; its package name is `ode`. There are no third-party modules, `require` directives or `go.sum`. Until publication, clone this repository and add a local replacement to your application's `go.mod`, with the path pointing to the clone's `go/` directory:

```mod
require github.com/ricemath/ricemath-ode-rust/go v0.0.0

replace github.com/ricemath/ricemath-ode-rust/go => /path/to/clone/go
```

Import the package with:

```go
import ode "github.com/ricemath/ricemath-ode-rust/go"
```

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

Solvers overwrite `y`. `Step` needs `stages*n` entries in `k`, with its first `n` entries already holding `f(t,y)`, plus `n` entries each for state and error. `InitialStep` needs `2*n` work entries and supplied `f0=f(t0,y)`. `Solve`, `SolveWith`, `SolveFixed`, `SolveDense` and `SolveIntegral` use `WorkLen`; event solves need `WorkLen+n`. Richardson and stiff solves use their named length helpers; stiff solves additionally need `n` integer pivots. `Rosenbrock23Step` writes state then error into `2*n` entries. Length helpers saturate on overflow; choose representable dimensions before allocating slices.

Callbacks fill every requested derivative or Jacobian entry. An observer returns true to stop after an accepted step; its endpoint slices are borrowed for that call. Supply valid tableau shapes and disjoint writable buffers. Dense output uses monotone times, permits repeats and groups states by time in `yOut`. Events bisect cubic Hermite output; a zero at the start does not count. Dense matrices are row-major. Banded storage places A[i,j] at `ab[j*(2*kl+ku+1)+kl+ku+i-j]`, with the first `kl` slots per column reserved for fill. LU overwrites the matrix, and solves overwrite the right-hand side.

## Errors

A nil error means success. Use `errors.Is(err, ode.ErrInvalidInput)` to test a kind, including through wrapping. Use `errors.As` with a pointer to the concrete error pointer to read its fields. For generic error types, use the scalar type of the call, such as `*ode.StepSizeTooSmallError[float64]`.

| Rust variant | Go sentinel | Go concrete pointer type and fields | Rust Display text / Go Error text |
|---|---|---|---|
| `InvalidInput` | `ErrInvalidInput` | `*InvalidInputError`: Name, Reason | `invalid input {name}: {reason}` |
| `StepSizeTooSmall` | `ErrStepSizeTooSmall` | `*StepSizeTooSmallError[T]`: T, H | `step size {h} too small at t = {t}` |
| `TooManySteps` | `ErrTooManySteps` | `*TooManyStepsError[T]`: T | `too many steps, stopped at t = {t}` |
| `NonFiniteValue` | `ErrNonFiniteValue` | `*NonFiniteValueError[T]`: T | `non-finite value of f at t = {t}` |
| `SingularMatrix` | `ErrSingularMatrix` | `*SingularMatrixError`: Column | `singular matrix at column {column}` |

The text patterns match Rust's `Display`; input field names remain Rust names, for example `rtol`. Singular columns count from zero. A failed call can leave state or work buffers modified; errors do not imply rollback.

## Results and bits

The Go functions take the arithmetic steps of the Rust code. Go's `math` transcendental functions use different algorithms from Rust's `libm`, and Go computes the `float32` transcendental functions in `float64` before rounding. Go results can therefore differ from Rust results in the last bits; they are not bit-identical. Go tests hold every replayed result within each fixture row's tolerance, using the same bounds as Rust tests. Those bounds apply to the tested rows, rather than providing a global error guarantee for arbitrary problems.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion forces rounding of the product, so no architecture fuses the operations into an FMA (fused multiply-add). Preserve that conversion when changing arithmetic.

## Tests

The tests replay `tests/fixtures/cases.tsv` and `cases_f32.tsv`, including oracle values, coarse independent comparisons, step counts and input errors. Additional paired float64/float32 tables in `tests/data/` cover `band_lu`, `lu_extras`, `lu_rcond`, `event_dir`, `fixed_richardson`, `solve_integral`, `fd_jacobian` and `rosenbrock23_fd` and `fixed_tableaus` (the float32 files have suffix `_f32.tsv`). Fixtures come from the repository generators; never edit their values manually.

Run the full gate from the repository root:

```sh
tools/gate.sh
```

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

```sh
(cd go && go test -race -run 'Example|Docs' -v ./...)
```

The following marked bodies are checked against the test source. They use these imports and helper functions from the example file:

```go
import (
	"errors"
	"fmt"
	"math"

	ode "github.com/ricemath/ricemath-ode-rust/go"
)

func exampleBS23() ode.Tableau[float64] {
	return ode.NewTableau[float64]("bs23",
		[][]float64{{0, 0, 0, 0}, {0.5, 0, 0, 0}, {0, 0.75, 0, 0}, {2. / 9, 1. / 3, 4. / 9, 0}},
		[]float64{2. / 9, 1. / 3, 4. / 9, 0},
		[]float64{-5. / 72, 1. / 12, 1. / 9, -1. / 8},
		[]float64{0, 0.5, 0.75, 1}, 3, 2, true)
}

func exampleDecay(_ float64, y, dy []float64) { dy[0] = -y[0] }
```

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
