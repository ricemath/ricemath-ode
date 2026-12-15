# ricemath-ode, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/ode.svg)](https://pkg.go.dev/ricemath.com/ode)

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A drug spreads in the body. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. It is a set of tools for a program that must predict such a path. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter. You give the library that rule and the first temperature. The library tells you the temperature of the tea after ten minutes. The library works on small devices too, because it does not use extra memory by itself.

This package is a pure Go port of the Rust crate in this repository. It solves initial value problems for ordinary differential equations.

## Install

Get the package with this command:

```sh
go get ricemath.com/ode@latest
```

- Go version: 1.24 or newer (the `go` line of `go.mod`).
- No cgo, no C compiler and no other module is needed.
- Platforms: the gate builds the package for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- The package uses only the Go standard library.
- To work from a clone, see [INSTALL.md](INSTALL.md).

Import line (the package name is `ode`):

```go
import ode "ricemath.com/ode"
```

Check the install with this complete program. It computes the scaled error norm:

```go
package main

import (
	"fmt"

	ode "ricemath.com/ode"
)

func main() {
	norm := ode.ErrorNorm(
		[]float64{1e-7, -3e-8}, []float64{1, 2}, []float64{1.1, 1.9}, 1e-6, 1e-3)
	fmt.Printf("error norm: %.10g\n", norm)
}
```

```text
error norm: 6.509313385e-05
```

## Quick start

This program solves `y' = -y` from `t = 0` to `t = 1` with the start value 1. The function examples below use the helpers `bs23`, `decay` and `opts` of this program.

```go
package main

import (
	"fmt"
	"math"

	ode "ricemath.com/ode"
)

// bs23 returns the Bogacki-Shampine method table: order 3, 4 stages.
func bs23() ode.Tableau[float64] {
	return ode.NewTableau[float64]("bs23",
		[][]float64{{0, 0, 0, 0}, {0.5, 0, 0, 0}, {0, 0.75, 0, 0}, {2. / 9, 1. / 3, 4. / 9, 0}},
		[]float64{2. / 9, 1. / 3, 4. / 9, 0},
		[]float64{-5. / 72, 1. / 12, 1. / 9, -1. / 8},
		[]float64{0, 0.5, 0.75, 1}, 3, 2, true)
}

// decay is the rule y' = -y. It writes the rate of change into dy.
func decay(_ float64, y, dy []float64) { dy[0] = -y[0] }

var opts = ode.Options[float64]{Rtol: 1e-8, Atol: 1e-10, MaxStep: math.Inf(1), MaxSteps: 100000}

func main() {
	tab := bs23()
	y := []float64{1}
	work := make([]float64, ode.WorkLen(tab.Stages(), len(y)))
	stats, err := ode.Solve(&tab, decay, 0, 1, y, &opts, work)
	if err != nil {
		fmt.Println("solve failed:", err)
		return
	}
	fmt.Printf("y(1) = %.6f after %d accepted steps\n", y[0], stats.Accepted)
}
```

```text
y(1) = 0.367879 after 143 accepted steps
```

This program shows an error. The tolerance `Rtol` is below 0, so the call fails with an invalid input error:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	ode "ricemath.com/ode"
)

func bs23() ode.Tableau[float64] {
	return ode.NewTableau[float64]("bs23",
		[][]float64{{0, 0, 0, 0}, {0.5, 0, 0, 0}, {0, 0.75, 0, 0}, {2. / 9, 1. / 3, 4. / 9, 0}},
		[]float64{2. / 9, 1. / 3, 4. / 9, 0},
		[]float64{-5. / 72, 1. / 12, 1. / 9, -1. / 8},
		[]float64{0, 0.5, 0.75, 1}, 3, 2, true)
}

func decay(_ float64, y, dy []float64) { dy[0] = -y[0] }

func main() {
	tab := bs23()
	bad := ode.Options[float64]{Rtol: -1, Atol: 1e-9, MaxStep: math.Inf(1), MaxSteps: 100000}
	y := []float64{1}
	_, err := ode.Solve(&tab, decay, 0, 1, y, &bad, make([]float64, ode.WorkLen(tab.Stages(), 1)))
	fmt.Printf("invalid input: %t\n", errors.Is(err, ode.ErrInvalidInput))
	var input *ode.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("field: %s; reason: %s\n", input.Name, input.Reason)
	}
}
```

```text
invalid input: true
field: rtol; reason: must be finite and at least 0
```

## Functions

Every function has a section below. In the examples, `bs23`, `decay` and `opts` come from the first quick start program. A solver needs a method table. The package has no ready table, so `NewTableau` builds one (see `bs23` in the quick start). Each solver needs a work space slice. The functions `WorkLen`, `RichardsonWorkLen`, `Rosenbrock23WorkLen` and `Rosenbrock23FdWorkLen` give its size.

| Function | What it does |
|---|---|
| [`Solve`](#solve) | Gives you the state of your system at a later time, when you know the rule of change and the start state. |
| [`SolveWith`](#solvewith) | Does the same work as `solve`, and also shows you each accepted step while it runs. |
| [`WorkLen`](#worklen) | Tells you how big the work space must be for `solve` and `solve_fixed`. |
| [`Step`](#step) | Makes one single step of a Runge-Kutta method. |
| [`ErrorNorm`](#errornorm) | Tells you how big the error of a step is, compared with what you accept. |
| [`InitialStep`](#initialstep) | Suggests the size of the first step. |
| [`SolveDense`](#solvedense) | Gives you the state at the times that you choose, for example every second. |
| [`Hermite`](#hermite) | Gives you the state at a time inside a step that the solver accepted. |
| [`SolveIntegral`](#solveintegral) | Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. |
| [`SolveEvent`](#solveevent) | Follows the system until your value `g` changes sign, for example until a ball hits the floor. |
| [`SolveEventDir`](#solveeventdir) | Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. |
| [`SolveFixed`](#solvefixed) | Follows the system with a number of equal steps that you choose. |
| [`SolveFixedRichardson`](#solvefixedrichardson) | Follows the system with fixed steps, and also tells you how large the error is. |
| [`RichardsonWorkLen`](#richardsonworklen) | Tells you how big the work space must be for `solve_fixed_richardson`. |
| [`Rosenbrock23`](#rosenbrock23) | Follows a stiff system, one with very fast and very slow changes together. |
| [`Rosenbrock23Fd`](#rosenbrock23fd) | Does the same as `rosenbrock23`, but you do not give the Jacobian. |
| [`Rosenbrock23Step`](#rosenbrock23step) | Makes one step of the stiff method. |
| [`Rosenbrock23WorkLen`](#rosenbrock23worklen) | Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`. |
| [`Rosenbrock23FdWorkLen`](#rosenbrock23fdworklen) | Tells you how big the work space must be for `rosenbrock23_fd`. |
| [`FdJacobian`](#fdjacobian) | Estimates the Jacobian of your function by small changes of each value. |
| [`LuFactor`](#lufactor) | Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. |
| [`LuSolve`](#lusolve) | Finds the unknown values `x` of the equations `A x = b`. |
| [`LuSolveTranspose`](#lusolvetranspose) | Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). |
| [`LuDet`](#ludet) | Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. |
| [`MatrixNorm1`](#matrixnorm1) | Gives the size of a matrix as the largest sum of the absolute values of one column. |
| [`LuRcond1`](#lurcond1) | Tells you how safe it is to solve with a matrix. |
| [`BandLen`](#bandlen) | Tells you how much storage a band matrix needs. |
| [`BandLuFactor`](#bandlufactor) | Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage. |
| [`BandLuSolve`](#bandlusolve) | Finds the unknown values `x` of `A x = b` for a band matrix. |
| [`BandLuDet`](#bandludet) | Gives the determinant of a band matrix. |


The package also exports these types, constructors and methods:

| Type, function or method | What it does |
|---|---|
| `Float` | Permits `~float32` and `~float64`. |
| `Tableau[T]` | Holds the Runge-Kutta coefficients and orders. |
| `NewTableau` | Stores a tableau without checks. |
| `Tableau.Stages` | Gives the number of stages. |
| `Tableau.StepOrder` | Gives the smaller embedded order. |
| `Options[T]` | Holds tolerances and step limits. |
| `Options.Validate` | Checks tolerances and step limits. |
| `Stats` | Counts steps, function calls and Jacobian calls. |
| `Accepted[T]` | Holds the endpoints and derivatives of an accepted step. |
| `Event[T]` | Holds the event status, time and statistics. |
| `NewEvent` | Stores an event result. |
| `EventOptions[T]` | Holds solve options and the crossing direction. |
| `NewEventOptions` | Stores event options with either crossing direction. |
| `EventOptions.WithDirection` | Sets falling, either or rising crossings in integration order. |
| `InvalidInputError` | Names an invalid argument and its reason. |
| `StepSizeTooSmallError[T]` | Holds the time and step size when a step is too small. |
| `TooManyStepsError[T]` | Holds the time when the step limit is reached. |
| `NonFiniteValueError[T]` | Holds the time of a non-finite derivative. |
| `SingularMatrixError` | Holds the column of a zero pivot. |

The error types have `Error` and `Is` methods. See the error table below.

### `Solve`

- **In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

- **Call:** `Solve[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *Options[T], work []T) (Stats, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tab` | `*Tableau[T]` | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
| `f` | `func(T, []T, []T)` | none | your function. | It writes the rate of change of the state into its last argument. |
| `t0` | `T` | time | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `t1` | `T` | time | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `y` | `[]T` | state | the state. | It holds the start state when you call, and the end state when the function returns. At least one value, all finite. |
| `o` | `*Options[T]` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
| `work` | `[]T) (Stats` | none | work space. | At least `WorkLen(S, len(y))` values, where `S` is the number of stages of the tableau. |

- **Result:** `no value`. The statistics of the run (`Stats`: accepted steps, rejected steps, calls of `f`). The state `y` holds the value at `t1`.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`ode.ErrNonFiniteValue`). The solver makes `max_steps` steps before the end (`ode.ErrTooManySteps`). The step size gets too small (`ode.ErrStepSizeTooSmall`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
tab := bs23()
y := []float64{1}
stats, err := ode.Solve(&tab, decay, 0, 1, y, &opts, make([]float64, ode.WorkLen(tab.Stages(), 1)))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("y=%.6f accepted=%d\n", y[0], stats.Accepted)
```

```text
y=0.367879 accepted=143
```

- **Method:** It makes adaptive Runge-Kutta steps with an embedded pair and checks the error of each step against the tolerance.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `SolveWith`

- **In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

- **Call:** `SolveWith[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, y []T, o *Options[T], work []T, observe func(*Accepted[T]) bool) (Stats, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tab` | `*Tableau[T]` | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
| `f` | `func(T, []T, []T)` | none | your function. | It writes the rate of change of the state into its last argument. |
| `t0` | `T` | time | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `t1` | `T` | time | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `y` | `[]T` | state | the state. | It holds the start state when you call, and the end state when the function returns. At least one value, all finite. |
| `o` | `*Options[T]` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
| `work` | `[]T` | none | work space. | At least `WorkLen(S, len(y))` values, where `S` is the number of stages of the tableau. |
| `observe` | `func(*Accepted[T]) bool) (Stats` | none | your function. | It gets each accepted step. When it returns true, the run stops. |

- **Result:** `no value`. The statistics of the run. `y` holds the state at the end of the last accepted step.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`ode.ErrNonFiniteValue`). The solver makes `max_steps` steps before the end (`ode.ErrTooManySteps`). The step size gets too small (`ode.ErrStepSizeTooSmall`). The tableau has no error estimate (`ode.ErrInvalidInput`, name `tableau`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
tab := bs23()
y := []float64{1}
seen := 0
observe := func(*ode.Accepted[float64]) bool { seen++; return false }
stats, err := ode.SolveWith(&tab, decay, 0, 1, y, &opts, make([]float64, ode.WorkLen(tab.Stages(), 1)), observe)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("seen=%d accepted=%d\n", seen, stats.Accepted)
```

```text
seen=143 accepted=143
```

- **Method:** It makes the same steps as `Solve` and calls `observe` after each accepted step.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `WorkLen`

- **In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

- **Call:** `WorkLen(stages, n int) int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stages` | `int` | none | the number of stages of the tableau. | A whole number. |
| `n` | `int` | none | the number of values in the state. | A whole number. |

- **Result:** `int`. The number of values that the work space must hold.
- **Errors:** It does not fail. Very large inputs can overflow the whole number. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
fmt.Println(ode.WorkLen(4, 3))
```

```text
18
```

- **Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `Step`

- **In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

- **Call:** `Step[T Float](tab *Tableau[T], f func(T, []T, []T), t, h T, y, k, yNew, estimate []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tab` | `*Tableau[T]` | none | the method table. | none |
| `f` | `func(T, []T, []T)` | none | your function for the rate of change. | none |
| `t` | `T` | time | the time at the start of the step. | Finite. |
| `h` | `T` | time | the step size, in your unit of time. | Finite. A negative value steps back in time. |
| `y` | `[]T` | state | the state at `t`. | At least one value. |
| `k` | `[]T` | none | work space for the stages. | It holds `S * n` values. The first `n` values must hold `f(t, y)` when you call. |
| `yNew` | `[]T` | state | the new state. | At least `n` values. |
| `estimate` | `[]T` | state | the error estimate. | At least `n` values. |

- **Result:** `error`. The new state in `y_new` and the error estimate in `err`.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`): `t` or `h` is not finite, `y` is empty, or `k`, `y_new` or `err` is too short. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
tab := bs23()
y, next, estimate := []float64{1}, make([]float64, 1), make([]float64, 1)
k := make([]float64, tab.Stages())
decay(0, y, k[:1])
if err := ode.Step(&tab, decay, 0, 0.001, y, k, next, estimate); err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("y=%.10g error=%.10g\n", next[0], estimate[0])
```

```text
y=0.9990004998 error=2.081250002e-11
```

- **Method:** It computes each stage of the tableau, then adds the weighted stages to the state.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `ErrorNorm`

- **In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

- **Call:** `ErrorNorm[T Float](err, y0, y1 []T, atol, rtol T) T`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `err` | `[]T` | state | the error estimate of the step. | none |
| `y0` | `[]T` | state | the state at the start of the step. | none |
| `y1` | `[]T` | state | the state at the end of the step. | none |
| `atol` | `T` | state | the absolute tolerance, in the unit of the state. | At least 0. |
| `rtol` | `T` | none | the relative tolerance. | At least 0. |

- **Result:** `T`. One number: the root mean square of the scaled error.
- **Errors:** It does not return an error. The result is not a number when a tolerance makes the scale zero. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
norm := ode.ErrorNorm(
	[]float64{1e-7, -3e-8}, []float64{1, 2}, []float64{1.1, 1.9}, 1e-6, 1e-3)
fmt.Printf("error norm: %.10g\n", norm)
```

```text
error norm: 6.509313385e-05
```

- **Method:** It divides each error by `atol + rtol * max(|y0|, |y1|)` and takes the root mean square.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `InitialStep`

- **In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

- **Call:** `InitialStep[T Float](f func(T, []T, []T), t0, t1 T, y0, f0 []T, q uint32, options *Options[T], work []T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T, []T, []T)` | none | your function for the rate of change. | none |
| `t0` | `T` | time | start time and end time. | Finite and not equal. |
| `t1` | `T` | time | start time and end time. | Finite and not equal. |
| `y0` | `[]T` | state | the start state. | At least one value, all finite. |
| `f0` | `[]T` | state per time | the rate of change at the start. | You must compute it first. At least as many values as `y0`. |
| `q` | `uint32` | none | the order of the step size rule of the tableau. | none |
| `options` | `*Options[T]` | none | the tolerances, as for `Solve`. | none |
| `work` | `[]T) (T` | none | work space of at least `2 * y0.len()` values. | none |

- **Result:** `no value`. A positive step size.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`): `t0` or `t1` is not finite, `t1` equals `t0`, `y0` is empty or not finite, `f0` is too short, an option is wrong or `work` is too short. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
h, err := ode.InitialStep(decay, 0, 1, []float64{1}, []float64{-1}, 3, &opts, make([]float64, 2))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("first step: %.6g\n", h)
```

```text
first step: 0.00317015
```

- **Method:** It uses the usual start step rule: it tries a small test step and scales the size from the size of `y0` and of the rates of change.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `SolveDense`

- **In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

- **Call:** `SolveDense[T Float](tab *Tableau[T], f func(T, []T, []T), t0 T, y, tOut, yOut []T, o *Options[T], work []T) (Stats, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tab` | `*Tableau[T]` | none | as for `Solve`. | none |
| `f` | `func(T, []T, []T)` | none | as for `Solve`. | none |
| `o` | `*Options[T]` | none | as for `Solve`. | none |
| `work` | `[]T) (Stats` | none | as for `Solve`. | none |
| `t0` | `T` | time | the start time. | Finite. |
| `y` | `[]T` | state | the start state. | It holds the state at the last output time at the end. |
| `tOut` | `[]T` | time | the output times. | Not empty, all finite, and in one direction from `t0`. A time may repeat. |
| `yOut` | `[]T` | state | room for the results. | At least `len(y) * t_out.len()` values, one group for each output time. |

- **Result:** `no value`. The statistics of the run. `y_out` holds the state at each output time.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`ode.ErrNonFiniteValue`). The solver makes `max_steps` steps before the end (`ode.ErrTooManySteps`). The step size gets too small (`ode.ErrStepSizeTooSmall`). `t_out` is empty or not in order (`ode.ErrInvalidInput`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
tab := bs23()
yOut := make([]float64, 2)
_, err := ode.SolveDense(&tab, decay, 0, []float64{1}, []float64{0.5, 1}, yOut, &opts, make([]float64, ode.WorkLen(tab.Stages(), 1)))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6f %.6f\n", yOut[0], yOut[1])
```

```text
0.606531 0.367879
```

- **Method:** It runs the adaptive solver and fills each output time with a cubic curve over the step that holds it.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `Hermite`

- **In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

- **Call:** `Hermite[T Float](step *Accepted[T], t T, out []T)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `step` | `*Accepted[T]` | none | the accepted step, from `SolveWith`. | It holds the times, the states and the rates of change at both ends. |
| `t` | `T` | time | the time to read, in your unit of time. | It should lie inside the step. |
| `out` | `[]T` | state | room for the state. | It gets the smaller of `out.len()` and the state size. |

- **Result:** `no value`. The state at `t` in `out`.
- **Errors:** It does not return an error. A time outside the step gives a guess that gets worse far from the step. A step of zero length gives values that are not numbers. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
step := ode.Accepted[float64]{T0: 0, T1: 1,
	Y0: []float64{1}, Y1: []float64{0.36788}, F0: []float64{-1}, F1: []float64{-0.36788}}
out := make([]float64, 1)
ode.Hermite(&step, 0.5, out)
fmt.Printf("y(0.5)=%.6f\n", out[0])
```

```text
y(0.5)=0.604925
```

- **Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `SolveIntegral`

- **In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

- **Call:** `SolveIntegral[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, y, integral []T, o *Options[T], work []T) (Stats, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tab` | `*Tableau[T]` | none | as for `Solve`. | none |
| `f` | `func(T, []T, []T)` | none | as for `Solve`. | none |
| `o` | `*Options[T]` | none | as for `Solve`. | none |
| `work` | `[]T) (Stats` | none | as for `Solve`. | none |
| `t0` | `T` | time | start time and end time. | Finite. |
| `t1` | `T` | time | start time and end time. | Finite. |
| `y` | `[]T` | state | the state. | At least one value, all finite. |
| `integral` | `[]T` | state times time | room for the areas. | At least `len(y)` values. The function sets them to 0 first. |

- **Result:** `no value`. The statistics of the run. `y` holds the state at `t1`. `integral` holds the areas.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`), including an `integral` that is too short. The other failures are those of `Solve`. When `t0` equals `t1`, the areas are 0 and `f` is not called. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
tab := bs23()
y, area := []float64{1}, []float64{0}
_, err := ode.SolveIntegral(&tab, decay, 0, 1, y, area, &opts, make([]float64, ode.WorkLen(tab.Stages(), 1)))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("y=%.6f area=%.6f\n", y[0], area[0])
```

```text
y=0.367879 area=0.632121
```

- **Method:** It adds the area of the cubic curve of each accepted step.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `SolveEvent`

- **In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

- **Call:** `SolveEvent[T Float](tab *Tableau[T], f func(T, []T, []T), g func(T, []T) T, t0, t1 T, y []T, o *Options[T], work []T) (Event[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tab` | `*Tableau[T]` | none | as for `Solve`. | none |
| `f` | `func(T, []T, []T)` | none | as for `Solve`. | none |
| `o` | `*Options[T]` | none | as for `Solve`. | none |
| `g` | `func(T, []T) T` | none | your event function. | It gives a number. The event is where the sign changes. |
| `t0` | `T` | time | start time and end time. | Finite. |
| `t1` | `T` | time | start time and end time. | Finite. |
| `y` | `[]T` | state | the state. | It holds the state at the event, or at `t1`, when you return. |
| `work` | `[]T) (Event[T]` | none | work space of at least `WorkLen(S, n) + n` values. | none |

- **Result:** `no value`. An `Event`: whether the event was found, the time of it, and the statistics. `y` holds the state at the event.
- **Errors:** As for `Solve`. A zero of `g` at `t0` is not an event. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
tab := bs23()
y := []float64{1}
g := func(_ float64, y []float64) float64 { return y[0] - 0.5 }
ev, err := ode.SolveEvent(&tab, decay, g, 0, 2, y, &opts, make([]float64, ode.WorkLen(tab.Stages(), 1)+1))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("found=%t t=%.6f\n", ev.Found, ev.T)
```

```text
found=true t=0.693147
```

- **Method:** It runs the adaptive solver, then finds the sign change inside the step with a bisection of the cubic curve.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `SolveEventDir`

- **In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

- **Call:** `SolveEventDir[T Float](tab *Tableau[T], f func(T, []T, []T), g func(T, []T) T, t0, t1 T, y []T, eo *EventOptions[T], work []T) (Event[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tab` | `*Tableau[T]` | none | as for `Solve`. | none |
| `f` | `func(T, []T, []T)` | none | as for `Solve`. | none |
| `g` | `func(T, []T) T` | none | your event function. | It gives a number. The event is where the sign changes. |
| `t0` | `T` | time | start time and end time. | Finite. |
| `t1` | `T` | time | start time and end time. | Finite. |
| `eo` | `*EventOptions[T]` | none | the tolerances and the direction, made with `NewEventOptions` and `WithDirection`. | The direction is 1 (rising), -1 (falling) or 0 (both). |
| `y` | `[]T` | state | the state. | It holds the state at the event, or at `t1`, when you return. |
| `work` | `[]T) (Event[T]` | none | work space of at least `WorkLen(S, n) + n` values. | none |

- **Result:** `no value`. An `Event`, as for `SolveEvent`.
- **Errors:** The direction is not 1, -1 or 0 (`ode.ErrInvalidInput`, name `direction`). The other failures are those of `SolveEvent`. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
tab := bs23()
y := []float64{1}
g := func(_ float64, y []float64) float64 { return y[0] - 0.5 }
eo := ode.NewEventOptions(&opts).WithDirection(1)
ev, err := ode.SolveEventDir(&tab, decay, g, 0, 2, y, &eo, make([]float64, ode.WorkLen(tab.Stages(), 1)+1))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("rising crossing found=%t\n", ev.Found)
```

```text
rising crossing found=false
```

- **Method:** It does the work of `SolveEvent`, and it accepts a sign change only in the direction that you ask for.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `SolveFixed`

- **In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

- **Call:** `SolveFixed[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, steps uint32, y, work []T) (Stats, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tab` | `*Tableau[T]` | none | the method table. | The error estimate is not used. |
| `f` | `func(T, []T, []T)` | none | your function for the rate of change. | none |
| `t0` | `T` | time | start time and end time. | Finite. |
| `t1` | `T` | time | start time and end time. | Finite. |
| `steps` | `uint32` | none | the number of steps. | At least 1. |
| `y` | `[]T) (Stats` | state | the state. | At least one value, all finite. |
| `work` | `[]T) (Stats` | none | work space of at least `WorkLen(S, len(y))` values. | none |

- **Result:** `no value`. The statistics of the run. `y` holds the state at `t1`.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
tab := bs23()
y := []float64{1}
if _, err := ode.SolveFixed(&tab, decay, 0, 1, 10, y, make([]float64, ode.WorkLen(tab.Stages(), 1))); err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("y=%.6f\n", y[0])
```

```text
y=0.367863
```

- **Method:** It takes `steps` steps of the size `(t1 - t0) / steps` with the table that you give.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `SolveFixedRichardson`

- **In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

- **Call:** `SolveFixedRichardson[T Float](tab *Tableau[T], f func(T, []T, []T), t0, t1 T, steps uint32, y, estimate, work []T) (Stats, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tab` | `*Tableau[T]` | none | the method table. | The error estimate is not used. |
| `f` | `func(T, []T, []T)` | none | your function for the rate of change. | none |
| `t0` | `T` | time | start time and end time. | Finite. |
| `t1` | `T` | time | start time and end time. | Finite. |
| `steps` | `uint32` | none | the number of steps. | At least 1. |
| `y` | `[]T) (Stats` | state | the state. | At least one value, all finite. |
| `estimate` | `[]T) (Stats` | state | room for the error estimate. | At least `len(y)` values. |
| `work` | `[]T) (Stats` | none | work space of at least `RichardsonWorkLen(S, len(y))` values. | none |

- **Result:** `no value`. The statistics of the run. `y` holds the improved state. `err` holds the estimate of the error.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`): as for `SolveFixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
tab := bs23()
y, estimate := []float64{1}, []float64{0}
work := make([]float64, ode.RichardsonWorkLen(tab.Stages(), 1))
if _, err := ode.SolveFixedRichardson(&tab, decay, 0, 1, 10, y, estimate, work); err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("y=%.8f error estimate=%.2e\n", y[0], math.Abs(estimate[0]))
```

```text
y=0.36787953 error estimate=2.09e-06
```

- **Method:** It runs with `steps` and with `2 * steps` steps and uses the difference of the two results to estimate and remove the error.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `RichardsonWorkLen`

- **In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

- **Call:** `RichardsonWorkLen(stages, n int) int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stages` | `int` | none | the number of stages of the tableau. | none |
| `n` | `int` | none | the number of values in the state. | none |

- **Result:** `int`. The number of values that the work space must hold.
- **Errors:** It does not fail. Very large inputs can overflow the whole number. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
fmt.Println(ode.RichardsonWorkLen(4, 3))
```

```text
24
```

- **Method:** It adds the work space of one run to the room for the extra results.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `Rosenbrock23`

- **In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

- **Call:** `Rosenbrock23[T Float](f func(T, []T, []T), jac func(T, []T, []T, []T), t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T, []T, []T)` | none | your function for the rate of change. | none |
| `jac` | `func(T, []T, []T, []T)` | none | your function for the Jacobian. | It writes the table of rates (row by row, `n * n` values) and the rate of change with time. |
| `t0` | `T` | time | start time and end time. | Finite. |
| `t1` | `T` | time | start time and end time. | Finite. |
| `y` | `[]T` | state | the state. | none |
| `options` | `*Options[T]` | none | the tolerances, as for `Solve`. | none |
| `work` | `[]T` | none | work space of at least `Rosenbrock23WorkLen(n)` values. | none |
| `pivots` | `[]int) (Stats` | none | room for `n` whole numbers. | none |

- **Result:** `no value`. The statistics of the run, with the count of Jacobians. `y` holds the state at `t1`.
- **Errors:** As for `Solve`. A matrix of a step is singular (`ode.ErrSingularMatrix`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
jac := func(_ float64, _, jy, jt []float64) { jy[0], jt[0] = -1, 0 }
y := []float64{1}
stats, err := ode.Rosenbrock23(decay, jac, 0, 1, y, &opts, make([]float64, ode.Rosenbrock23WorkLen(1)), make([]int, 1))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("y=%.5f jacobians>0=%t\n", y[0], stats.Jacobians > 0)
```

```text
y=0.36788 jacobians>0=true
```

- **Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `Rosenbrock23Fd`

- **In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

- **Call:** `Rosenbrock23Fd[T Float](f func(T, []T, []T), t0, t1 T, y []T, options *Options[T], work []T, pivots []int) (Stats, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T, []T, []T)` | none | your function for the rate of change. | none |
| `t0` | `T` | time | start time and end time. | Finite. |
| `t1` | `T` | time | start time and end time. | Finite. |
| `y` | `[]T` | state | the state. | none |
| `options` | `*Options[T]` | none | the tolerances, as for `Solve`. | none |
| `work` | `[]T` | none | work space of at least `Rosenbrock23FdWorkLen(n)` values. | none |
| `pivots` | `[]int) (Stats` | none | room for `n` whole numbers. | none |

- **Result:** `no value`. The statistics of the run. `y` holds the state at `t1`.
- **Errors:** As for `Rosenbrock23`. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
y := []float64{1}
stats, err := ode.Rosenbrock23Fd(decay, 0, 1, y, &opts, make([]float64, ode.Rosenbrock23FdWorkLen(1)), make([]int, 1))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("y=%.5f jacobians>0=%t\n", y[0], stats.Jacobians > 0)
```

```text
y=0.36788 jacobians>0=true
```

- **Method:** It builds the Jacobian with small changes of each value (`FdJacobian`) and then runs the same method as `Rosenbrock23`.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `Rosenbrock23Step`

- **In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

- **Call:** `Rosenbrock23Step[T Float](f func(T, []T, []T), jac func(T, []T, []T, []T), t, h T, y, out, work []T, pivots []int) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T, []T, []T)` | none | as for `Rosenbrock23`. | none |
| `jac` | `func(T, []T, []T, []T)` | none | as for `Rosenbrock23`. | none |
| `t` | `T` | time | the time at the start. | Finite. |
| `h` | `T` | time | the step size. | Finite and not 0. |
| `y` | `[]T` | state | the state at `t`. | none |
| `out` | `[]T` | state | room for the new state and then the error estimate. | `2 * n` values. |
| `work` | `[]T` | none | work space of at least `Rosenbrock23WorkLen(n)` values. | none |
| `pivots` | `[]int` | none | room for `n` whole numbers. | none |

- **Result:** `error`. The new state and the error estimate in `out`.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`). A matrix is singular (`ode.ErrSingularMatrix`). `f` is not finite (`ode.ErrNonFiniteValue`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
jac := func(_ float64, _, jy, jt []float64) { jy[0], jt[0] = -1, 0 }
out := make([]float64, 2)
err := ode.Rosenbrock23Step(decay, jac, 0, 0.01, []float64{1}, out, make([]float64, ode.Rosenbrock23WorkLen(1)), make([]int, 1))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("y=%.8f error=%.2e\n", out[0], math.Abs(out[1]))
```

```text
y=0.99004979 error=4.01e-08
```

- **Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `Rosenbrock23WorkLen`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

- **Call:** `Rosenbrock23WorkLen(n int) int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the number of values in the state. | none |

- **Result:** `int`. The number of values that the work space must hold.
- **Errors:** It does not fail. A very large `n` can overflow the whole number. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
fmt.Println(ode.Rosenbrock23WorkLen(3))
```

```text
36
```

- **Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `Rosenbrock23FdWorkLen`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

- **Call:** `Rosenbrock23FdWorkLen(n int) int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the number of values in the state. | none |

- **Result:** `int`. The number of values that the work space must hold.
- **Errors:** It does not fail. A very large `n` can overflow the whole number. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
fmt.Println(ode.Rosenbrock23FdWorkLen(3))
```

```text
45
```

- **Method:** It adds the room for the finite difference Jacobian to the work space of `Rosenbrock23`.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `FdJacobian`

- **In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

- **Call:** `FdJacobian[T Float](f func(T, []T, []T), t T, y, f0, jy, jt, work []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T, []T, []T)` | none | your function for the rate of change. | none |
| `t` | `T` | time | the time. | Finite. |
| `y` | `[]T` | state | the state at `t`. | At least one value, all finite. |
| `f0` | `[]T` | state per time | the value of `f(t, y)`. | You must compute it first. |
| `jy` | `[]T` | none | room for the Jacobian, row by row. | `n * n` values. |
| `jt` | `[]T` | none | room for the rate of change with time. | `n` values. |
| `work` | `[]T` | none | work space of `2 * n` values. | none |

- **Result:** `error`. The Jacobian in `jy` and the time derivative in `jt`.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`): `t` is not finite, `y` is empty or not finite, or `f0`, `jy`, `jt` or `work` is too short. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
jy, jt := make([]float64, 1), make([]float64, 1)
err := ode.FdJacobian(decay, 0, []float64{1}, []float64{-1}, jy, jt, make([]float64, 2))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("dfdy=%.4f dfdt=%.4f\n", jy[0], jt[0])
```

```text
dfdy=-1.0000 dfdt=0.0000
```

- **Method:** It makes one small change in each value and in time and divides the change of `f` by the size of the change.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `LuFactor`

- **In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

- **Call:** `LuFactor[T Float](a []T, n int, pivots []int) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | matrix units | the matrix. | It holds the two parts when the function returns, row by row, `n * n` values. |
| `n` | `int` | none | the size of the matrix. | It holds the two parts when the function returns. At least 1. |
| `pivots` | `[]int` | none | room for `n` whole numbers. | none |

- **Result:** `error`. `Ok`. The matrix `a` and the `pivots` hold the factors.
- **Errors:** `n` is 0, or `a` or `pivots` is too short (`ode.ErrInvalidInput`). A column has no usable number (`ode.ErrSingularMatrix`, with the column). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
a, pivots := []float64{2, 1, 1, 3}, make([]int, 2)
if err := ode.LuFactor(a, 2, pivots); err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("pivots=%v u11=%.4f\n", pivots, a[3])
```

```text
pivots=[0 1] u11=2.5000
```

- **Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `LuSolve`

- **In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

- **Call:** `LuSolve[T Float](a []T, n int, pivots []int, b []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | matrix units | the factors from `LuFactor`, row by row, `n * n` values. | none |
| `n` | `int` | none | the size of the factors from `LuFactor`. | At least 1. |
| `pivots` | `[]int` | none | the pivots from `LuFactor`. | Each less than `n`. |
| `b` | `[]T` | matrix units | the right-hand side. | At least `n` values. It holds the answer `x` when the function returns. |

- **Result:** `error`. The answer `x` in `b`.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`ode.ErrSingularMatrix`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
a, pivots := []float64{2, 1, 1, 3}, make([]int, 2)
if err := ode.LuFactor(a, 2, pivots); err != nil {
	fmt.Println(err)
	return
}
b := []float64{1, 2}
if err := ode.LuSolve(a, 2, pivots, b); err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f %.4f\n", b[0], b[1])
```

```text
0.2000 0.6000
```

- **Method:** It applies the row swaps, then solves forward and then backward.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `LuSolveTranspose`

- **In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

- **Call:** `LuSolveTranspose[T Float](a []T, n int, pivots []int, b []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|


- **Result:** `error`. The answer `x` in `b`.
- **Errors:** As for `LuSolve`. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
a, pivots := []float64{2, 1, 1, 3}, make([]int, 2)
if err := ode.LuFactor(a, 2, pivots); err != nil {
	fmt.Println(err)
	return
}
b := []float64{1, 2}
if err := ode.LuSolveTranspose(a, 2, pivots, b); err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f %.4f\n", b[0], b[1])
```

```text
0.2000 0.6000
```

- **Method:** It solves with the two parts in the reverse order and then undoes the row swaps.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `LuDet`

- **In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

- **Call:** `LuDet[T Float](a []T, n int, pivots []int) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | matrix units | the factors from `LuFactor`, row by row, `n * n` values. | none |
| `n` | `int` | none | the size of the factors from `LuFactor`. | At least 1. |
| `pivots` | `[]int) (T` | none | the pivots from `LuFactor`. | none |

- **Result:** `no value`. The determinant.
- **Errors:** `n` is 0, the factors are too short or a pivot is not less than `n` (`ode.ErrInvalidInput`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
a, pivots := []float64{2, 1, 1, 3}, make([]int, 2)
if err := ode.LuFactor(a, 2, pivots); err != nil {
	fmt.Println(err)
	return
}
det, err := ode.LuDet(a, 2, pivots)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("det=%.4f\n", det)
```

```text
det=5.0000
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `MatrixNorm1`

- **In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

- **Call:** `MatrixNorm1[T Float](a []T, n int) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | matrix units | the original matrix, before `LuFactor`, row by row, `n * n` values. | none |
| `n` | `int) (T` | none | the size of the original matrix, before `LuFactor`. | At least 1. |

- **Result:** `no value`. One number, the largest column sum.
- **Errors:** `n` is 0, or the storage is too short (`ode.ErrInvalidInput`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
norm, err := ode.MatrixNorm1([]float64{2, 1, 1, 3}, 2)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("norm1=%.4f\n", norm)
```

```text
norm1=4.0000
```

- **Method:** It adds the absolute values in each column and takes the largest sum.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `LuRcond1`

- **In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

- **Call:** `LuRcond1[T Float](a []T, n int, pivots []int, anorm T, work []T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | matrix units | the factors from `LuFactor`, row by row, `n * n` values. | none |
| `n` | `int` | none | the size of the factors from `LuFactor`. | At least 1. |
| `pivots` | `[]int` | none | the pivots from `LuFactor`. | none |
| `anorm` | `T` | matrix units | the result of `MatrixNorm1` for the original matrix. | Finite and at least 0. |
| `work` | `[]T) (T` | none | work space. | Read the rustdoc for the size. |

- **Result:** `no value`. An estimate of one divided by the condition number, between 0 and 1.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`), including `anorm` that is not finite or is negative. A diagonal number is 0 (`ode.ErrSingularMatrix`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
a, pivots := []float64{2, 1, 1, 3}, make([]int, 2)
anorm, err := ode.MatrixNorm1(a, 2)
if err == nil {
	err = ode.LuFactor(a, 2, pivots)
}
if err != nil {
	fmt.Println(err)
	return
}
rcond, err := ode.LuRcond1(a, 2, pivots, anorm, make([]float64, 4))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("rcond=%.4f\n", rcond)
```

```text
rcond=0.3125
```

- **Method:** It estimates the size of the inverse with at most five rounds of the Hager method.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `BandLen`

- **In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

- **Call:** `BandLen(n, kl, ku int) int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the size of the matrix. | none |
| `kl` | `int` | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | `int` | none | the number of diagonals below and above the main diagonal. | none |

- **Result:** `int`. The number of values of the storage.
- **Errors:** It does not fail. A very large input can overflow the whole number. Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
fmt.Println(ode.BandLen(3, 1, 1))
```

```text
12
```

- **Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `BandLuFactor`

- **In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

- **Call:** `BandLuFactor[T Float](ab []T, n, kl, ku int, pivots []int) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the size of the matrix. | At least 1. |
| `kl` | `int` | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | `int` | none | the number of diagonals below and above the main diagonal. | none |
| `ab` | `[]T` | matrix units | the matrix in band storage. | At least `BandLen(n, kl, ku)` values. It holds the factors when the function returns. |
| `pivots` | `[]int` | none | room for `n` whole numbers. | none |

- **Result:** `error`. `Ok`. `ab` and `pivots` hold the factors.
- **Errors:** `n` is 0 or a storage is too short (`ode.ErrInvalidInput`). A pivot is 0 (`ode.ErrSingularMatrix`, with the column). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
ab, pivots := []float64{0, 0, 2, 1, 0, 1, 2, 1, 0, 1, 2, 0}, make([]int, 3)
if err := ode.BandLuFactor(ab, 3, 1, 1, pivots); err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("pivots=%v\n", pivots)
```

```text
pivots=[0 1 2]
```

- **Method:** It does Gaussian elimination with row swaps, inside the band.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `BandLuSolve`

- **In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

- **Call:** `BandLuSolve[T Float](ab []T, n, kl, ku int, pivots []int, b []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the size of the matrix. | At least 1. |
| `kl` | `int` | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | `int` | none | the number of diagonals below and above the main diagonal. | none |
| `ab` | `[]T` | matrix units | the factors of `BandLuFactor`. | none |
| `pivots` | `[]int` | none | the pivots of `BandLuFactor`. | none |
| `b` | `[]T` | matrix units | the right-hand side, at least `n` values. | It holds `x` when the function returns. |

- **Result:** `error`. The answer `x` in `b`.
- **Errors:** An input is not valid (`ode.ErrInvalidInput`): `n` is 0, a storage is too short, a pivot is out of its band. A diagonal number is 0 (`ode.ErrSingularMatrix`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
ab, pivots := []float64{0, 0, 2, 1, 0, 1, 2, 1, 0, 1, 2, 0}, make([]int, 3)
if err := ode.BandLuFactor(ab, 3, 1, 1, pivots); err != nil {
	fmt.Println(err)
	return
}
b := []float64{1, 2, 3}
if err := ode.BandLuSolve(ab, 3, 1, 1, pivots, b); err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.4f %.4f %.4f\n", b[0], b[1], b[2])
```

```text
0.5000 0.0000 1.5000
```

- **Method:** It applies the row swaps and solves forward and then backward inside the band.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

### `BandLuDet`

- **In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

- **Call:** `BandLuDet[T Float](ab []T, n, kl, ku int, pivots []int) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | the size of the matrix. | At least 1. |
| `kl` | `int` | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | `int` | none | the number of diagonals below and above the main diagonal. | none |
| `ab` | `[]T` | matrix units | the factors of `BandLuFactor`. | none |
| `pivots` | `[]int) (T` | none | the pivots of `BandLuFactor`. | none |

- **Result:** `no value`. The determinant.
- **Errors:** `n` is 0, a storage is too short or a pivot is out of its band (`ode.ErrInvalidInput`). Test an error with `errors.Is` and read its fields with `errors.As` (see [Errors](#errors)).
- **Example:**

```go
ab, pivots := []float64{0, 0, 2, 1, 0, 1, 2, 1, 0, 1, 2, 0}, make([]int, 3)
if err := ode.BandLuFactor(ab, 3, 1, 1, pivots); err != nil {
	fmt.Println(err)
	return
}
det, err := ode.BandLuDet(ab, 3, 1, 1, pivots)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("det=%.4f\n", det)
```

```text
det=4.0000
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.
- **Single precision:** the same function works with `float32` values. Give `float32` slices and numbers, and `T` becomes `float32`.

## Errors

A function that can fail returns an `error`. A nil value means success. There are five kinds of error. Each kind has a sentinel value and a concrete type:

| Kind | Test value | Concrete type (pointer) and fields | Cause |
|---|---|---|---|
| Invalid input | `ode.ErrInvalidInput` | `*ode.InvalidInputError`: `Name`, `Reason` | An argument is wrong. `Name` names it. |
| Step too small | `ode.ErrStepSizeTooSmall` | `*ode.StepSizeTooSmallError[T]`: `T`, `H` | The step size fell below the resolution of the time. |
| Too many steps | `ode.ErrTooManySteps` | `*ode.TooManyStepsError[T]`: `T` | The solver used all `MaxSteps` before the end. |
| Not finite | `ode.ErrNonFiniteValue` | `*ode.NonFiniteValueError[T]`: `T` | Your function gave a value that is not finite. |
| Singular matrix | `ode.ErrSingularMatrix` | `*ode.SingularMatrixError`: `Column` | A pivot is zero. `Column` counts from 0. |

- Test the kind with `errors.Is(err, ode.ErrInvalidInput)`. It works through wrapped errors.
- Read the fields with `errors.As`. Give it a pointer to the concrete pointer type, for example `var e *ode.InvalidInputError`. For a generic type use the number type of the call, for example `*ode.TooManyStepsError[float64]`.
- `err.Error()` gives a readable text, for example `invalid input rtol: must be finite and at least 0`.

## Number types

- Every function works with `float32` and with `float64`. The type set `Float` is `~float32 | ~float64`, so a named type with one of these types also works. Go infers the type from the arguments.
- Use one type for a whole call. Time, state and tolerances share the type `T`.
- `Options[T]` has the fields `Rtol`, `Atol`, `FirstStep`, `MaxStep` and `MaxSteps`. There is no default constructor. The Rust defaults are `1e-3`, `1e-6`, `0`, positive infinity and `100000`.
- Units: use your own units, in the same way everywhere. Times and steps have time units. States and absolute tolerances have state units. Derivatives have state per time. Relative tolerances and error norms have no unit. Lengths and counts count values or calls, not bytes.

## Accuracy

The Go tests run the same cases as the Rust tests. Each result must stay inside the bound of its case. Go can differ from Rust in the last bits, so the results are not bit-identical.

- What was compared: the [validation report](https://github.com/ricemath/ricemath-ode/blob/main/docs/validation-report.json) has 44 records for `f32` and `f64`, with 3062 test cases. The Rust results were compared with reference values that mpmath computed with 70 digits, with independent formulas, and with scipy and numpy.
- The largest error: the `worst` value of a record is its largest normalised error. The largest `worst` value is 1.286e+03, for `rosenbrock23` in `f64`.
- This is not an absolute error. It is not a promise for every problem.

Not in this language: error_norm_batch, hermite_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. The full list for Go is in [CHANGELOG.md](CHANGELOG.md). The list for the Rust crate is in the [CHANGELOG.md of the repository](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md).

- **0.1.1.** The first Go release. It has the same functions as the Rust crate. Each release is the git tag `go/v0.1.1`, in the form `go/vX.Y.Z`. The version is the version of the Rust crate. A version 0 makes no promise that the API stays the same. The list of changes is in [CHANGELOG.md](CHANGELOG.md). An optional package `go/cgo` calls the Rust code through the C library.
- Other languages: the Rust crate `ricemath-ode` has the releases 0.1.0 and 0.1.1 (both 2026-12-08). The Python package and the JavaScript package have the release 0.1.1 (2026-12-11). They add nothing for the users of this page.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

- Documentation: [pkg.go.dev/ricemath.com/ode](https://pkg.go.dev/ricemath.com/ode) and [docs/go.md](https://github.com/ricemath/ricemath-ode/blob/HEAD/docs/go.md).
- Contribute: see [CONTRIBUTING.md](CONTRIBUTING.md).
- Licence: MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

## Technical notes

These notes are for people who maintain the package.

### Status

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

### Results and bits

The Go functions take the arithmetic steps of the Rust code. Go's `math` transcendental functions use different algorithms from Rust's `libm`, and Go computes the `float32` transcendental functions in `float64` before rounding. Go results can therefore differ from Rust results in the last bits; they are not bit-identical. Go tests hold every replayed result within each fixture row's tolerance, using the same bounds as Rust tests. Those bounds apply to the tested rows, rather than providing a global error guarantee for arbitrary problems.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion forces rounding of the product, so no architecture fuses the operations into an FMA (fused multiply-add). Preserve that conversion when changing arithmetic.

### Tests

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

### cgo package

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
