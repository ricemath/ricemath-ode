# ricemath-ode

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A drug spreads in the body. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. It is a set of tools for a program that must predict such a path. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter. You give the library that rule and the first temperature. The library tells you the temperature of the tea after ten minutes. The library works on small devices too, because it does not use extra memory by itself.

- `no_std`: set `default-features = false` to use the crate without the standard library.
- No allocation: all work memory comes from slices that you supply.
- No unsafe code in the Rust crate.
- `f32` and `f64`.
- Transcendental operations use `libm` through `Float`.

## Install

Run this command in your project:

```sh
cargo add ricemath-ode
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-ode = "0.1"
```

For `no_std`, use `ricemath-ode = { version = "0.1", default-features = false }`.

- The crate needs Rust 1.85 or later (edition 2024).
- It works on every platform that Rust supports. With `no_std` it also works on devices with no operating system.
- Its only dependency is `libm`.

Import what you need from the crate root. Every function is at `ricemath_ode::<name>`:

```rust
use ricemath_ode::{DOPRI5, Options, solve, work_len};
```

## Quick start

### A result

This program solves exponential decay, `y' = -y`, from `y(0) = 1` to `t = 1` with Dormand-Prince 5(4).
Here `t` and `y` have no dimension. In a physical model, the derivative has units of state per time.
The solver writes the final state into `y`. `work` is scratch memory that you own.
The assertion checks this example only. It is not a global error guarantee.

```rust
use ricemath_ode::{DOPRI5, Options, solve, work_len};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut work = [0.0; work_len(7, 1)];
let options = Options::default();
let stats = solve(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
assert!(stats.accepted > 0);
assert_eq!(stats.steps, stats.accepted + stats.rejected);
let expected = (-1.0_f64).exp();
assert!((y[0] - expected).abs() < options.atol + options.rtol);
println!("y(1) = {:.4}", y[0]);
println!("exact = {expected:.4}");
```

Printed result:

```text
y(1) = 0.3681
exact = 0.3679
```

### An error

This program gives a time that is not finite. The call returns an error and does not change `y`.

```rust
use ricemath_ode::{DOPRI5, Error, Options, solve, work_len};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut work = [0.0; work_len(7, 1)];
let options = Options::default();
// The end time is not finite, so the call fails.
match solve(&DOPRI5, f, 0.0, f64::NAN, &mut y, &options, &mut work) {
    Ok(_) => println!("solved"),
    Err(Error::InvalidInput { name, reason }) => println!("bad input {name}: {reason}"),
    Err(other) => println!("other error: {other:?}"),
}
```

Printed result:

```text
bad input t1: must be finite
```

## Functions

Each function is available at `ricemath_ode::<name>`.
`U_t` is your time unit and `U_y` is the unit of each state component.
`n` is the number of components and `S` is the number of stages of the tableau.
Counts, orders, coefficients and relative tolerances have no dimension. `atol` has state units.
`T` is `f32` or `f64`. A function that returns `Result` gives `Error<T>` as its error.

These guides help you choose a task:

- [Integrate an initial value problem with adaptive Runge-Kutta](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/initial-value-problems-with-runge-kutta.md): Bogacki-Shampine 3(2), Dormand-Prince 5(4), Fehlberg 4(5) and Cash-Karp 5(4).
- [Integrate with fixed-step Runge-Kutta and classical RK4](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/fixed-step-runge-kutta.md).
- [Sample an ODE solution at output times](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/sample-ode-solutions-with-dense-output.md): cubic Hermite dense output.
- [Locate an ODE event](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/locate-ode-events.md): sign changes and bisection on the Hermite interpolant.
- [Solve a stiff ODE with Rosenbrock 2(3)](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/solve-stiff-odes-with-rosenbrock23.md): the Shampine-Reichelt method used by MATLAB ode23s, with a Jacobian that you supply or a finite-difference Jacobian.
- [Factor and solve a linear system with LU](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/solve-linear-systems-with-lu.md): Doolittle elimination with partial pivoting.
- [Control ODE error and choose a starting step](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/control-ode-error-and-step-size.md): scaled RMS error and the initial-step rule.

The [guide index and "Which function do I need?" map](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/index.md) helps you choose a task page.

Use `BS23`, `DOPRI5`, `RKF45` or `CASH_KARP` for adaptive explicit solves.
`RK4` has no embedded error estimate. Use it for fixed steps.
`Float` is sealed for `f32` and `f64`. `VERSION` is the package version.

| Function | What it does |
|---|---|
| [`solve`](#solve) | Gives you the state of your system at a later time, when you know the rule of change and the start state. |
| [`solve_with`](#solve_with) | Does the same work as `solve`, and also shows you each accepted step while it runs. |
| [`work_len`](#work_len) | Tells you how big the work space must be for `solve` and `solve_fixed`. |
| [`step`](#step) | Makes one single step of a Runge-Kutta method. |
| [`error_norm`](#error_norm) | Tells you how big the error of a step is, compared with what you accept. |
| [`initial_step`](#initial_step) | Suggests the size of the first step. |
| [`solve_dense`](#solve_dense) | Gives you the state at the times that you choose, for example every second. |
| [`hermite`](#hermite) | Gives you the state at a time inside a step that the solver accepted. |
| [`solve_integral`](#solve_integral) | Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. |
| [`solve_event`](#solve_event) | Follows the system until your value `g` changes sign, for example until a ball hits the floor. |
| [`solve_event_dir`](#solve_event_dir) | Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. |
| [`solve_fixed`](#solve_fixed) | Follows the system with a number of equal steps that you choose. |
| [`solve_fixed_richardson`](#solve_fixed_richardson) | Follows the system with fixed steps, and also tells you how large the error is. |
| [`richardson_work_len`](#richardson_work_len) | Tells you how big the work space must be for `solve_fixed_richardson`. |
| [`rosenbrock23`](#rosenbrock23) | Follows a stiff system, one with very fast and very slow changes together. |
| [`rosenbrock23_fd`](#rosenbrock23_fd) | Does the same as `rosenbrock23`, but you do not give the Jacobian. |
| [`rosenbrock23_step`](#rosenbrock23_step) | Makes one step of the stiff method. |
| [`rosenbrock23_work_len`](#rosenbrock23_work_len) | Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`. |
| [`rosenbrock23_fd_work_len`](#rosenbrock23_fd_work_len) | Tells you how big the work space must be for `rosenbrock23_fd`. |
| [`fd_jacobian`](#fd_jacobian) | Estimates the Jacobian of your function by small changes of each value. |
| [`lu_factor`](#lu_factor) | Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. |
| [`lu_solve`](#lu_solve) | Finds the unknown values `x` of the equations `A x = b`. |
| [`lu_solve_transpose`](#lu_solve_transpose) | Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). |
| [`lu_det`](#lu_det) | Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. |
| [`matrix_norm1`](#matrix_norm1) | Gives the size of a matrix as the largest sum of the absolute values of one column. |
| [`lu_rcond1`](#lu_rcond1) | Tells you how safe it is to solve with a matrix. |
| [`band_len`](#band_len) | Tells you how much storage a band matrix needs. |
| [`band_lu_factor`](#band_lu_factor) | Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage. |
| [`band_lu_solve`](#band_lu_solve) | Finds the unknown values `x` of `A x = b` for a band matrix. |
| [`band_lu_det`](#band_lu_det) | Gives the determinant of a band matrix. |

### `solve`

- **In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

- **Call:**

```rust
pub fn solve<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Stats, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | `&Tableau<S>` | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
| `f` | `impl FnMut(T, &[T], &mut [T])` | U_y/U_t | your function. | It writes the rate of change of the state into its last argument. |
| `t0` | `T` | U_t | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `t1` | `T` | U_t | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `y` | `&mut [T]` | U_y | the state. | It holds the start state when you call, and the end state when the function returns. At least one value, all finite. |
| `options` | `&Options<T>` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
| `work` | `&mut [T]` | none | work space. | At least `work_len(S, y.len())` values, where `S` is the number of stages of the tableau. |

- **Result:** type `Result<Stats, Error<T>>`. Unit: U_y for the state, no unit for counts. The statistics of the run (`Stats`: accepted steps, rejected steps, calls of `f`). The state `y` holds the value at `t1`.

- **Errors:**

  - An input is not valid (`InvalidInput`, with the name of the first wrong input). Correct the input that the error names.
  - `f` is not finite at the start (`NonFiniteValue`). Make `f` give finite values at the start state.
  - The solver makes `max_steps` steps before the end (`TooManySteps`). Raise `max_steps`, loosen the tolerance, or use `rosenbrock23` for a stiff problem.
  - The step size gets too small (`StepSizeTooSmall`). Loosen the tolerance, check `f` for a jump, or use `rosenbrock23` for a stiff problem.

- **Example:**

```rust
use ricemath_ode::{DOPRI5, Options, solve, work_len};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut work = [0.0; work_len(7, 1)];
let stats = solve(&DOPRI5, f, 0.0, 1.0, &mut y, &Options::default(), &mut work).unwrap();
println!("y(1) = {:.4}", y[0]);
println!("accepted steps: {}", stats.accepted);
println!("rejected steps: {}", stats.rejected);
```

Printed result:

```text
y(1) = 0.3681
accepted steps: 2
rejected steps: 0
```

- **Method:** It makes adaptive Runge-Kutta steps with an embedded pair and checks the error of each step against the tolerance.

- **Notes:** `S` is the number of stages of the tableau, and `n` is `y.len()`. The work length is `(S + 2) * n`. Use `BS23`, `DOPRI5`, `RKF45` or `CASH_KARP`. A step is accepted when the scaled RMS error is at most 1. `t1` may be less than `t0`. Equal ends leave `y` unchanged.

**Types that this function uses:**

- `Tableau<S>`: the coefficients of one Runge-Kutta method. `S` is the number of stages. Use the ready tables `BS23`, `DOPRI5`, `RKF45`, `CASH_KARP` (adaptive) and `RK4`, `EULER`, `HEUN`, `MIDPOINT`, `RALSTON`, `RK38`, `SSPRK3` (fixed step).
- `Options<T>`: the tolerances and limits. Fields:

  | Field | Type | Unit | Meaning | Default |
  |---|---|---|---|---|
  | `rtol` | `T` | none | relative tolerance, finite and at least 0 | `1e-3` |
  | `atol` | `T` | U_y | absolute tolerance, finite and at least 0 (`rtol + atol` must be above 0) | `1e-6` |
  | `first_step` | `T` | U_t | first step size, finite and at least 0; 0 means automatic | `0` |
  | `max_step` | `T` | U_t | largest step size, above 0 (infinity is allowed) | unlimited |
  | `max_steps` | `u32` | none | most attempted steps, at least 1 | `100000` |

- `Stats`: the counts of a run. Fields, all `u32` with no unit: `steps` (accepted and rejected), `accepted`, `rejected`, `evaluations` (calls of `f`) and `jacobians` (calls of the Jacobian).

### `solve_with`

- **In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

- **Call:**

```rust
pub fn solve_with<T, F, O, const S: usize>(
    tableau: &Tableau<S>,
    mut f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    mut observe: O,
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    O: FnMut(&Accepted<'_, T>) -> bool,
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | `&Tableau<S>` | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
| `f` | `impl FnMut(T, &[T], &mut [T])` | U_y/U_t | your function. | It writes the rate of change of the state into its last argument. |
| `t0` | `T` | U_t | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `t1` | `T` | U_t | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
| `y` | `&mut [T]` | U_y | the state. | It holds the start state when you call, and the end state when the function returns. At least one value, all finite. |
| `options` | `&Options<T>` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
| `work` | `&mut [T]` | none | work space. | At least `work_len(S, y.len())` values, where `S` is the number of stages of the tableau. |
| `observe` | `impl FnMut(&Accepted<'_, T>) -> bool` | none | your function. | It gets each accepted step. When it returns true, the run stops. |

- **Result:** type `Result<Stats, Error<T>>`. Unit: U_y for the state, no unit for counts. The statistics of the run. `y` holds the state at the end of the last accepted step.

- **Errors:**

  - An input is not valid (`InvalidInput`, with the name of the first wrong input). Correct the input that the error names.
  - `f` is not finite at the start (`NonFiniteValue`). Make `f` give finite values at the start state.
  - The solver makes `max_steps` steps before the end (`TooManySteps`). Raise `max_steps`, loosen the tolerance, or use `rosenbrock23` for a stiff problem.
  - The step size gets too small (`StepSizeTooSmall`). Loosen the tolerance, check `f` for a jump, or use `rosenbrock23` for a stiff problem.
  - The tableau has no error estimate (`InvalidInput`, name `tableau`). Correct the input that the error names.

- **Example:**

```rust
use ricemath_ode::{Accepted, DOPRI5, Options, solve_with, work_len};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut work = [0.0; work_len(7, 1)];
let mut seen = 0;
let options = Options::default();
let observe = |step: &Accepted<'_, f64>| {
    seen += 1;
    step.t1 >= 0.5
};
solve_with(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work, observe).unwrap();
println!("steps seen: {seen}");
println!("y at the stop = {:.4}", y[0]);
```

Printed result:

```text
steps seen: 2
y at the stop = 0.3681
```

- **Method:** It makes the same steps as `solve` and calls `observe` after each accepted step.

- **Notes:** The observer gets the end points and the rates of change of each accepted step. When it returns true, the run stops at that step.

**Type that this function uses:** `Accepted<'a, T>` holds one accepted step. Fields: `t0`, `t1` (`T`, U_t, the end times), `y0`, `y1` (`&[T]`, U_y, the states) and `f0`, `f1` (`&[T]`, U_y/U_t, the rates of change at both ends).

### `work_len`

- **In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

- **Call:**

```rust
pub const fn work_len(stages: usize, n: usize) -> usize
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stages` | `usize` | none | the number of stages of the tableau. | A whole number. |
| `n` | `usize` | none | the number of values in the state. | A whole number. |

- **Result:** type `usize`. Unit: count of values, no unit. The number of values that the work space must hold.

- **Errors:**

  - None. It does not fail. Very large inputs can overflow the whole number.

- **Example:**

```rust
use ricemath_ode::work_len;
println!("{}", work_len(7, 3));
```

Printed result:

```text
27
```

- **Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.

- **Notes:** The result is a count of values, not bytes. It saturates on overflow.

### `step`

- **In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

- **Call:**

```rust
pub fn step<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    f: &mut F,
    t: T,
    h: T,
    y: &[T],
    k: &mut [T],
    y_new: &mut [T],
    err: &mut [T],
) -> Result<(), Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | `&Tableau<S>` | none | the method table. | none |
| `f` | `&mut impl FnMut(T, &[T], &mut [T])` | U_y/U_t | your function for the rate of change. | none |
| `t` | `T` | U_t | the time at the start of the step. | Finite. |
| `h` | `T` | U_t | the step size, in your unit of time. | Finite. A negative value steps back in time. |
| `y` | `&[T]` | U_y | the state at `t`. | At least one value. |
| `k` | `&mut [T]` | U_y/U_t | work space for the stages. | It holds `S * n` values. The first `n` values must hold `f(t, y)` when you call. |
| `y_new` | `&mut [T]` | U_y | the new state. | At least `n` values. |
| `err` | `&mut [T]` | U_y | the error estimate. | At least `n` values. |

- **Result:** type `Result<(), Error<T>>`. Unit: U_y for the state, no unit for counts. The new state in `y_new` and the error estimate in `err`.

- **Errors:**

  - An input is not valid (`InvalidInput`): `t` or `h` is not finite, `y` is empty, or `k`, `y_new` or `err` is too short. Correct the input that the error names.

- **Example:**

```rust
use ricemath_ode::{DOPRI5, step};
let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let y = [1.0];
let mut k = [0.0; 7];
let mut y_new = [0.0];
let mut err = [0.0];
f(0.0, &y, &mut k[..1]);
step(&DOPRI5, &mut f, 0.0, 0.1, &y, &mut k, &mut y_new, &mut err).unwrap();
println!("y(0.1) = {:.8}", y_new[0]);
println!("error estimate = {:.2e}", err[0]);
```

Printed result:

```text
y(0.1) = 0.90483742
error estimate = 8.41e-9
```

- **Method:** It computes each stage of the tableau, then adds the weighted stages to the state.

- **Notes:** The caller puts `f(t, y)` in the first `n` values of `k`. This function makes one explicit step.

### `error_norm`

- **In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

- **Call:**

```rust
pub fn error_norm<T: Float>(err: &[T], y0: &[T], y1: &[T], atol: T, rtol: T) -> T
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `err` | `&[T]` | U_y | the error estimate of the step. | none |
| `y0` | `&[T]` | U_y | the state at the start of the step. | none |
| `y1` | `&[T]` | U_y | the state at the end of the step. | none |
| `atol` | `T` | U_y | the absolute tolerance, in the unit of the state. | At least 0. |
| `rtol` | `T` | none | the relative tolerance. | At least 0. |

- **Result:** type `T`. Unit: no unit. One number: the root mean square of the scaled error.

- **Errors:**

  - It does not return an error.
  - The result is not a number when a tolerance makes the scale zero.

- **Example:**

```rust
use ricemath_ode::error_norm;
let norm = error_norm(&[1e-4], &[1.0], &[1.0001], 1e-6, 1e-3);
println!("{norm:.4}");
```

Printed result:

```text
0.0999
```

- **Method:** It divides each error by `atol + rtol * max(|y0|, |y1|)` and takes the root mean square.

- **Notes:** The scale of each component is `atol + rtol * max(abs(y0), abs(y1))`. An empty `err` gives 0. The state slices must be at least as long as `err`. This function returns no `Result`.

### `initial_step`

- **In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

- **Call:**

```rust
pub fn initial_step<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    t0: T,
    t1: T,
    y0: &[T],
    f0: &[T],
    q: u32,
    options: &Options<T>,
    work: &mut [T],
) -> Result<T, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `&mut impl FnMut(T, &[T], &mut [T])` | U_y/U_t | your function for the rate of change. | none |
| `t0` | `T` | U_t | start time and end time. | Finite and not equal. |
| `t1` | `T` | U_t | start time and end time. | Finite and not equal. |
| `y0` | `&[T]` | U_y | the start state. | At least one value, all finite. |
| `f0` | `&[T]` | U_y/U_t | the rate of change at the start. | You must compute it first. At least as many values as `y0`. |
| `q` | `u32` | none | the order of the step size rule of the tableau. | none |
| `options` | `&Options<T>` | none | the tolerances, as for `solve`. | none |
| `work` | `&mut [T]` | none | work space of at least `2 * y0.len()` values. | none |

- **Result:** type `Result<T, Error<T>>`. Unit: U_t. A positive step size.

- **Errors:**

  - An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `t1` equals `t0`, `y0` is empty or not finite, `f0` is too short, an option is wrong or `work` is too short. Correct the input that the error names.

- **Example:**

```rust
use ricemath_ode::{Options, initial_step};
let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let y0 = [1.0];
let mut f0 = [0.0];
f(0.0, &y0, &mut f0);
let mut work = [0.0; 2];
let h = initial_step(&mut f, 0.0, 1.0, &y0, &f0, 5, &Options::default(), &mut work).unwrap();
println!("first step = {h:.6}");
```

Printed result:

```text
first step = 0.146804
```

- **Method:** It uses the usual start step rule: it tries a small test step and scales the size from the size of `y0` and of the rates of change.

- **Notes:** Give `f0 = f(t0, y0)`. `t0` and `t1` must differ. The result is a positive step size.

### `solve_dense`

- **In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

- **Call:**

```rust
pub fn solve_dense<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    f: F,
    t0: T,
    y: &mut [T],
    t_out: &[T],
    y_out: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Stats, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | `&Tableau<S>` | none | as for `solve`. | none |
| `f` | `impl FnMut(T, &[T], &mut [T])` | U_y/U_t | as for `solve`. | none |
| `options` | `&Options<T>` | none | as for `solve`. | none |
| `work` | `&mut [T]` | none | as for `solve`. | none |
| `t0` | `T` | U_t | the start time. | Finite. |
| `y` | `&mut [T]` | U_y | the start state. | It holds the state at the last output time at the end. |
| `t_out` | `&[T]` | U_t | the output times. | Not empty, all finite, and in one direction from `t0`. A time may repeat. |
| `y_out` | `&mut [T]` | U_y | room for the results. | At least `y.len() * t_out.len()` values, one group for each output time. |

- **Result:** type `Result<Stats, Error<T>>`. Unit: U_y for the state, no unit for counts. The statistics of the run. `y_out` holds the state at each output time.

- **Errors:**

  - An input is not valid (`InvalidInput`, with the name of the first wrong input). Correct the input that the error names.
  - `f` is not finite at the start (`NonFiniteValue`). Make `f` give finite values at the start state.
  - The solver makes `max_steps` steps before the end (`TooManySteps`). Raise `max_steps`, loosen the tolerance, or use `rosenbrock23` for a stiff problem.
  - The step size gets too small (`StepSizeTooSmall`). Loosen the tolerance, check `f` for a jump, or use `rosenbrock23` for a stiff problem.
  - `t_out` is empty or not in order (`InvalidInput`). Correct the input that the error names.

- **Example:**

```rust
use ricemath_ode::{DOPRI5, Options, solve_dense, work_len};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let t_out = [0.25, 0.5, 1.0];
let mut y = [1.0];
let mut y_out = [0.0; 3];
let mut work = [0.0; work_len(7, 1)];
solve_dense(&DOPRI5, f, 0.0, &mut y, &t_out, &mut y_out, &Options::default(), &mut work).unwrap();
for (t, value) in t_out.iter().zip(&y_out) {
    println!("y({t}) = {value:.4}");
}
```

Printed result:

```text
y(0.25) = 0.7785
y(0.5) = 0.6057
y(1) = 0.3681
```

- **Method:** It runs the adaptive solver and fills each output time with a cubic curve over the step that holds it.

- **Notes:** The curve between steps is cubic Hermite of order 3, even with `DOPRI5`. Output times may repeat.

### `hermite`

- **In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

- **Call:**

```rust
pub fn hermite<T: Float>(step: &Accepted<'_, T>, t: T, out: &mut [T])
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `step` | `&Accepted<'_, T>` | see meaning | the accepted step, from `solve_with`. | It holds the times, the states and the rates of change at both ends. |
| `t` | `T` | U_t | the time to read, in your unit of time. | It should lie inside the step. |
| `out` | `&mut [T]` | U_y (and U_y for the error) | room for the state. | It gets the smaller of `out.len()` and the state size. |

- **Result:** type `()`. Unit: `out` in U_y. The state at `t` in `out`.

- **Errors:**

  - It does not return an error.
  - A time outside the step gives a guess that gets worse far from the step.
  - A step of zero length gives values that are not numbers.

- **Example:**

```rust
use ricemath_ode::{Accepted, hermite};
let (y0, y1, f0, f1) = ([0.0], [1.0], [1.0], [1.0]);
let step = Accepted { t0: 0.0, t1: 1.0, y0: &y0, y1: &y1, f0: &f0, f1: &f1 };
let mut out = [0.0];
hermite(&step, 0.5, &mut out);
println!("y(0.5) = {:.4}", out[0]);
```

Printed result:

```text
y(0.5) = 0.5000
```

- **Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.

- **Notes:** The curve is a cubic. It also works outside the step (extrapolation). Equal end times give NaN. The slices must have the same length. This function returns no `Result`.

### `solve_integral`

- **In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

- **Call:**

```rust
pub fn solve_integral<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    integral: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Stats, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | `&Tableau<S>` | none | as for `solve`. | none |
| `f` | `impl FnMut(T, &[T], &mut [T])` | U_y/U_t | as for `solve`. | none |
| `options` | `&Options<T>` | none | as for `solve`. | none |
| `work` | `&mut [T]` | none | as for `solve`. | none |
| `t0` | `T` | U_t | start time and end time. | Finite. |
| `t1` | `T` | U_t | start time and end time. | Finite. |
| `y` | `&mut [T]` | U_y | the state. | At least one value, all finite. |
| `integral` | `&mut [T]` | U_y * U_t | room for the areas. | At least `y.len()` values. The function sets them to 0 first. |

- **Result:** type `Result<Stats, Error<T>>`. Unit: U_y for the state, no unit for counts. The statistics of the run. `y` holds the state at `t1`. `integral` holds the areas.

- **Errors:**

  - An input is not valid (`InvalidInput`), including an `integral` that is too short. Correct the input that the error names.
  - The other failures are those of `solve`.
  - When `t0` equals `t1`, the areas are 0 and `f` is not called.

- **Example:**

```rust
use ricemath_ode::{DOPRI5, Options, solve_integral, work_len};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut area = [0.0];
let mut work = [0.0; work_len(7, 1)];
let options = Options::default();
solve_integral(&DOPRI5, f, 0.0, 1.0, &mut y, &mut area, &options, &mut work).unwrap();
println!("y(1) = {:.4}", y[0]);
println!("area = {:.4}", area[0]);
```

Printed result:

```text
y(1) = 0.3681
area = 0.6317
```

- **Method:** It adds the area of the cubic curve of each accepted step.

### `solve_event`

- **In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

- **Call:**

```rust
pub fn solve_event<T, F, G, const S: usize>(
    tableau: &Tableau<S>,
    f: F,
    g: G,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Event<T>, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    G: FnMut(T, &[T]) -> T,
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | `&Tableau<S>` | none | as for `solve`. | none |
| `f` | `impl FnMut(T, &[T], &mut [T])` | U_y/U_t | as for `solve`. | none |
| `options` | `&Options<T>` | none | as for `solve`. | none |
| `g` | `impl FnMut(T, &[T]) -> T` | one unit that you choose | your event function. | It gives a number. The event is where the sign changes. |
| `t0` | `T` | U_t | start time and end time. | Finite. |
| `t1` | `T` | U_t | start time and end time. | Finite. |
| `y` | `&mut [T]` | U_y | the state. | It holds the state at the event, or at `t1`, when you return. |
| `work` | `&mut [T]` | none | work space of at least `work_len(S, n) + n` values. | none |

- **Result:** type `Result<Event<T>, Error<T>>`. Unit: U_y for the state, no unit for counts. An `Event`: whether the event was found, the time of it, and the statistics. `y` holds the state at the event.

- **Errors:**

  - As for `solve`.
  - A zero of `g` at `t0` is not an event.

- **Example:**

```rust
use ricemath_ode::{DOPRI5, Options, solve_event};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| {
    dy[0] = y[1];
    dy[1] = -9.81;
};
let mut y = [10.0, 0.0];
let mut work = [0.0; 20];
let g = |_t: f64, y: &[f64]| y[0];
let event = solve_event(&DOPRI5, f, g, 0.0, 5.0, &mut y, &Options::default(), &mut work).unwrap();
println!("found: {}", event.found);
println!("time of impact = {:.3}", event.t);
```

Printed result:

```text
found: true
time of impact = 1.428
```

- **Method:** It runs the adaptive solver, then finds the sign change inside the step with a bisection of the cubic curve.

- **Notes:** Only the first change of sign is found. A zero at the start is ignored. The work length is `(S + 3) * n`.

**Type that this function uses:** `Event<T>` is the result. Fields: `found` (`bool`, true when the event function changed sign before `t1`), `t` (`T`, U_t, the time of the event, or the end time when none was found) and `stats` (`Stats`).

### `solve_event_dir`

- **In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

- **Call:**

```rust
pub fn solve_event_dir<T, F, G, const S: usize>(
    tableau: &Tableau<S>,
    f: F,
    mut g: G,
    t0: T,
    t1: T,
    y: &mut [T],
    event_options: &EventOptions<'_, T>,
    work: &mut [T],
) -> Result<Event<T>, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    G: FnMut(T, &[T]) -> T,
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | `&Tableau<S>` | none | as for `solve`. | none |
| `f` | `impl FnMut(T, &[T], &mut [T])` | U_y/U_t | as for `solve`. | none |
| `g` | `impl FnMut(T, &[T]) -> T` | one unit that you choose | your event function. | It gives a number. The event is where the sign changes. |
| `t0` | `T` | U_t | start time and end time. | Finite. |
| `t1` | `T` | U_t | start time and end time. | Finite. |
| `event_options` | `&EventOptions<'_, T>` | none | the tolerances and the direction, made with `EventOptions::new` and `EventOptions::with_direction`. | The direction is 1 (rising), -1 (falling) or 0 (both). |
| `y` | `&mut [T]` | U_y | the state. | It holds the state at the event, or at `t1`, when you return. |
| `work` | `&mut [T]` | none | work space of at least `work_len(S, n) + n` values. | none |

- **Result:** type `Result<Event<T>, Error<T>>`. Unit: U_y for the state, no unit for counts. An `Event`, as for `solve_event`.

- **Errors:**

  - The direction is not 1, -1 or 0 (`InvalidInput`, name `direction`). Correct the input that the error names.
  - The other failures are those of `solve_event`.

- **Example:**

```rust
use ricemath_ode::{DOPRI5, EventOptions, Options, solve_event_dir};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| {
    dy[0] = y[1];
    dy[1] = -y[0];
};
let mut y = [0.0, 1.0];
let mut work = [0.0; 20];
let g = |_t: f64, y: &[f64]| y[0];
let options = Options::default();
let rising = EventOptions::new(&options).with_direction(1);
let event = solve_event_dir(&DOPRI5, f, g, 0.0, 10.0, &mut y, &rising, &mut work).unwrap();
println!("first rising zero at t = {:.3}", event.t);
```

Printed result:

```text
first rising zero at t = 6.281
```

- **Method:** It does the work of `solve_event`, and it accepts a sign change only in the direction that you ask for.

**Type that this function uses:** `EventOptions<'a, T>` holds `solve` (`&Options<T>`, the tolerances) and `direction` (`i8`: 1 for rising, -1 for falling, 0 for both). Make it with `EventOptions::new(&options)` and `.with_direction(d)`.

### `solve_fixed`

- **In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

- **Call:**

```rust
pub fn solve_fixed<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    mut f: F,
    t0: T,
    t1: T,
    steps: u32,
    y: &mut [T],
    work: &mut [T],
) -> Result<Stats, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | `&Tableau<S>` | none | the method table. | The error estimate is not used. |
| `f` | `impl FnMut(T, &[T], &mut [T])` | U_y/U_t | your function for the rate of change. | none |
| `t0` | `T` | U_t | start time and end time. | Finite. |
| `t1` | `T` | U_t | start time and end time. | Finite. |
| `steps` | `u32` | none | the number of steps. | At least 1. |
| `y` | `&mut [T]` | U_y | the state. | At least one value, all finite. |
| `work` | `&mut [T]` | none | work space of at least `work_len(S, y.len())` values. | none |

- **Result:** type `Result<Stats, Error<T>>`. Unit: U_y for the state, no unit for counts. The statistics of the run. `y` holds the state at `t1`.

- **Errors:**

  - An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short. Correct the input that the error names.

- **Example:**

```rust
use ricemath_ode::{RK4, solve_fixed, work_len};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut work = [0.0; work_len(4, 1)];
solve_fixed(&RK4, f, 0.0, 1.0, 10, &mut y, &mut work).unwrap();
println!("y(1) = {:.6}", y[0]);
```

Printed result:

```text
y(1) = 0.367880
```

- **Method:** It takes `steps` steps of the size `(t1 - t0) / steps` with the table that you give.

- **Notes:** Use `RK4` for the classical fourth-order method. `RK4` has no error estimate. The work length is `(S + 2) * n`.

### `solve_fixed_richardson`

- **In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

- **Call:**

```rust
pub fn solve_fixed_richardson<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    mut f: F,
    t0: T,
    t1: T,
    steps: u32,
    y: &mut [T],
    err: &mut [T],
    work: &mut [T],
) -> Result<Stats, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tableau` | `&Tableau<S>` | none | the method table. | The error estimate is not used. |
| `f` | `impl FnMut(T, &[T], &mut [T])` | U_y/U_t | your function for the rate of change. | none |
| `t0` | `T` | U_t | start time and end time. | Finite. |
| `t1` | `T` | U_t | start time and end time. | Finite. |
| `steps` | `u32` | none | the number of steps. | At least 1. |
| `y` | `&mut [T]` | U_y | the state. | At least one value, all finite. |
| `err` | `&mut [T]` | U_y | room for the error estimate. | At least `y.len()` values. |
| `work` | `&mut [T]` | none | work space of at least `richardson_work_len(S, y.len())` values. | none |

- **Result:** type `Result<Stats, Error<T>>`. Unit: U_y for the state, no unit for counts. The statistics of the run. `y` holds the improved state. `err` holds the estimate of the error.

- **Errors:**

  - An input is not valid (`InvalidInput`): as for `solve_fixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short. Correct the input that the error names.

- **Example:**

```rust
use ricemath_ode::{RK4, richardson_work_len, solve_fixed_richardson};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut err = [0.0];
let mut work = [0.0; richardson_work_len(4, 1)];
solve_fixed_richardson(&RK4, f, 0.0, 1.0, 10, &mut y, &mut err, &mut work).unwrap();
println!("y(1) = {:.6}", y[0]);
println!("error estimate = {:.2e}", err[0]);
```

Printed result:

```text
y(1) = 0.367879
error estimate = -2.09e-8
```

- **Method:** It runs with `steps` and with `2 * steps` steps and uses the difference of the two results to estimate and remove the error.

### `richardson_work_len`

- **In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

- **Call:**

```rust
pub const fn richardson_work_len(stages: usize, n: usize) -> usize
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stages` | `usize` | none | the number of stages of the tableau. | none |
| `n` | `usize` | none | the number of values in the state. | none |

- **Result:** type `usize`. Unit: count of values, no unit. The number of values that the work space must hold.

- **Errors:**

  - None. It does not fail. Very large inputs can overflow the whole number.

- **Example:**

```rust
use ricemath_ode::richardson_work_len;
println!("{}", richardson_work_len(4, 3));
```

Printed result:

```text
24
```

- **Method:** It adds the work space of one run to the room for the extra results.

### `rosenbrock23`

- **In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

- **Call:**

```rust
pub fn rosenbrock23<
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(T, &[T], &mut [T], &mut [T]),
>(
    f: F,
    mut jac: J,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `impl FnMut(T, &[T], &mut [T])` | U_y/U_t | your function for the rate of change. | none |
| `jac` | `impl FnMut(T, &[T], &mut [T], &mut [T])` | see meaning | your function for the Jacobian. | It writes the table of rates (row by row, `n * n` values) and the rate of change with time. |
| `t0` | `T` | U_t | start time and end time. | Finite. |
| `t1` | `T` | U_t | start time and end time. | Finite. |
| `y` | `&mut [T]` | U_y | the state. | none |
| `options` | `&Options<T>` | none | the tolerances, as for `solve`. | none |
| `work` | `&mut [T]` | none | work space of at least `rosenbrock23_work_len(n)` values. | none |
| `pivots` | `&mut [usize]` | none | room for `n` whole numbers. | none |

- **Result:** type `Result<Stats, Error<T>>`. Unit: U_y for the state, no unit for counts. The statistics of the run, with the count of Jacobians. `y` holds the state at `t1`.

- **Errors:**

  - As for `solve`.
  - A matrix of a step is singular (`SingularMatrix`). Change the matrix: it has no single answer.

- **Example:**

```rust
use ricemath_ode::{Options, rosenbrock23, rosenbrock23_work_len};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -100.0 * (y[0] - 1.0);
let jac = |_t: f64, _y: &[f64], dfdy: &mut [f64], dfdt: &mut [f64]| {
    dfdy[0] = -100.0;
    dfdt[0] = 0.0;
};
let mut y = [0.0];
let mut work = [0.0; rosenbrock23_work_len(1)];
let mut pivots = [0usize; 1];
let options = Options::default();
let stats = rosenbrock23(f, jac, 0.0, 1.0, &mut y, &options, &mut work, &mut pivots).unwrap();
println!("y(1) = {:.4}", y[0]);
println!("accepted steps: {}", stats.accepted);
```

Printed result:

```text
y(1) = 1.0000
accepted steps: 20
```

- **Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.

- **Notes:** You write `df/dy` row-major and `df/dt`. `dfdy[i,j]` has the unit U_y_i/(U_t * U_y_j). `dfdt[i]` has the unit U_y_i/U_t^2. Pivots need a separate `n` elements.

### `rosenbrock23_fd`

- **In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

- **Call:**

```rust
pub fn rosenbrock23_fd<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `impl FnMut(T, &[T], &mut [T])` | U_y/U_t | your function for the rate of change. | none |
| `t0` | `T` | U_t | start time and end time. | Finite. |
| `t1` | `T` | U_t | start time and end time. | Finite. |
| `y` | `&mut [T]` | U_y | the state. | none |
| `options` | `&Options<T>` | none | the tolerances, as for `solve`. | none |
| `work` | `&mut [T]` | none | work space of at least `rosenbrock23_fd_work_len(n)` values. | none |
| `pivots` | `&mut [usize]` | none | room for `n` whole numbers. | none |

- **Result:** type `Result<Stats, Error<T>>`. Unit: U_y for the state, no unit for counts. The statistics of the run. `y` holds the state at `t1`.

- **Errors:**

  - As for `rosenbrock23`.

- **Example:**

```rust
use ricemath_ode::{Options, rosenbrock23_fd, rosenbrock23_fd_work_len};
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -100.0 * (y[0] - 1.0);
let mut y = [0.0];
let mut work = [0.0; rosenbrock23_fd_work_len(1)];
let mut pivots = [0usize; 1];
let options = Options::default();
rosenbrock23_fd(f, 0.0, 1.0, &mut y, &options, &mut work, &mut pivots).unwrap();
println!("y(1) = {:.4}", y[0]);
```

Printed result:

```text
y(1) = 1.0000
```

- **Method:** It builds the Jacobian with small changes of each value (`fd_jacobian`) and then runs the same method as `rosenbrock23`.

### `rosenbrock23_step`

- **In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

- **Call:**

```rust
pub fn rosenbrock23_step<
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(T, &[T], &mut [T], &mut [T]),
>(
    f: &mut F,
    jac: &mut J,
    t: T,
    h: T,
    y: &[T],
    out: &mut [T],
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<(), Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `&mut impl FnMut(T, &[T], &mut [T])` | U_y/U_t | as for `rosenbrock23`. | none |
| `jac` | `&mut impl FnMut(T, &[T], &mut [T], &mut [T])` | see meaning | as for `rosenbrock23`. | none |
| `t` | `T` | U_t | the time at the start. | Finite. |
| `h` | `T` | U_t | the step size. | Finite and not 0. |
| `y` | `&[T]` | U_y | the state at `t`. | none |
| `out` | `&mut [T]` | U_y (and U_y for the error) | room for the new state and then the error estimate. | `2 * n` values. |
| `work` | `&mut [T]` | none | work space of at least `rosenbrock23_work_len(n)` values. | none |
| `pivots` | `&mut [usize]` | none | room for `n` whole numbers. | none |

- **Result:** type `Result<(), Error<T>>`. Unit: U_y for the state, no unit for counts. The new state and the error estimate in `out`.

- **Errors:**

  - An input is not valid (`InvalidInput`). Correct the input that the error names.
  - A matrix is singular (`SingularMatrix`). Change the matrix: it has no single answer.
  - `f` is not finite (`NonFiniteValue`). Make `f` give finite values at the start state.

- **Example:**

```rust
use ricemath_ode::{rosenbrock23_step, rosenbrock23_work_len};
let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -100.0 * (y[0] - 1.0);
let mut jac = |_t: f64, _y: &[f64], dfdy: &mut [f64], dfdt: &mut [f64]| {
    dfdy[0] = -100.0;
    dfdt[0] = 0.0;
};
let mut out = [0.0; 2];
let mut work = [0.0; rosenbrock23_work_len(1)];
let mut pivots = [0usize; 1];
rosenbrock23_step(&mut f, &mut jac, 0.0, 0.01, &[0.0], &mut out, &mut work, &mut pivots).unwrap();
println!("y(0.01) = {:.6}", out[0]);
println!("error estimate = {:.2e}", out[1]);
```

Printed result:

```text
y(0.01) = 0.649560
error estimate = -1.87e-2
```

- **Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.

- **Notes:** The Jacobian callback has the same units as in `rosenbrock23`. `out` needs `2 * n` values.

### `rosenbrock23_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

- **Call:**

```rust
pub const fn rosenbrock23_work_len(n: usize) -> usize
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | none | the number of values in the state. | none |

- **Result:** type `usize`. Unit: count of values, no unit. The number of values that the work space must hold.

- **Errors:**

  - None. It does not fail. A very large `n` can overflow the whole number.

- **Example:**

```rust
use ricemath_ode::rosenbrock23_work_len;
println!("{}", rosenbrock23_work_len(3));
```

Printed result:

```text
36
```

- **Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.

- **Notes:** The result is `n * n + 9 * n`. It saturates on overflow.

### `rosenbrock23_fd_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

- **Call:**

```rust
pub const fn rosenbrock23_fd_work_len(n: usize) -> usize
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | none | the number of values in the state. | none |

- **Result:** type `usize`. Unit: count of values, no unit. The number of values that the work space must hold.

- **Errors:**

  - None. It does not fail. A very large `n` can overflow the whole number.

- **Example:**

```rust
use ricemath_ode::rosenbrock23_fd_work_len;
println!("{}", rosenbrock23_fd_work_len(3));
```

Printed result:

```text
45
```

- **Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.

### `fd_jacobian`

- **In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

- **Call:**

```rust
pub fn fd_jacobian<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    t: T,
    y: &[T],
    f0: &[T],
    jy: &mut [T],
    jt: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `&mut impl FnMut(T, &[T], &mut [T])` | U_y/U_t | your function for the rate of change. | none |
| `t` | `T` | U_t | the time. | Finite. |
| `y` | `&[T]` | U_y | the state at `t`. | At least one value, all finite. |
| `f0` | `&[T]` | U_y/U_t | the value of `f(t, y)`. | You must compute it first. |
| `jy` | `&mut [T]` | U_y/(U_t * U_y) | room for the Jacobian, row by row. | `n * n` values. |
| `jt` | `&mut [T]` | U_y/U_t^2 | room for the rate of change with time. | `n` values. |
| `work` | `&mut [T]` | none | work space of `2 * n` values. | none |

- **Result:** type `Result<(), Error<T>>`. Unit: U_y for the state, no unit for counts. The Jacobian in `jy` and the time derivative in `jt`.

- **Errors:**

  - An input is not valid (`InvalidInput`): `t` is not finite, `y` is empty or not finite, or `f0`, `jy`, `jt` or `work` is too short. Correct the input that the error names.

- **Example:**

```rust
use ricemath_ode::fd_jacobian;
let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -100.0 * (y[0] - 1.0);
let y = [0.0];
let mut f0 = [0.0];
f(0.0, &y, &mut f0);
let (mut jy, mut jt, mut work) = ([0.0], [0.0], [0.0; 2]);
fd_jacobian(&mut f, 0.0, &y, &f0, &mut jy, &mut jt, &mut work).unwrap();
println!("df/dy = {:.3}", jy[0]);
println!("df/dt = {:.3}", jt[0]);
```

Printed result:

```text
df/dy = -100.000
df/dt = 0.000
```

- **Method:** It makes one small change in each value and in time and divides the change of `f` by the size of the change.

### `lu_factor`

- **In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

- **Call:**

```rust
pub fn lu_factor<T: Float>(a: &mut [T], n: usize, pivots: &mut [usize]) -> Result<(), Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&mut [T]` | matrix unit U_A | the matrix. | It holds the two parts when the function returns, row by row, `n * n` values. |
| `n` | `usize` | none | the size of the matrix. | It holds the two parts when the function returns. At least 1. |
| `pivots` | `&mut [usize]` | none | room for `n` whole numbers. | none |

- **Result:** type `Result<(), Error<T>>`. Unit: none. `Ok`. The matrix `a` and the `pivots` hold the factors.

- **Errors:**

  - `n` is 0, or `a` or `pivots` is too short (`InvalidInput`). Correct the input that the error names.
  - A column has no usable number (`SingularMatrix`, with the column). Change the matrix: it has no single answer.

- **Example:**

```rust
use ricemath_ode::lu_factor;
let mut a = [4.0, 3.0, 6.0, 3.0];
let mut pivots = [0usize; 2];
lu_factor(&mut a, 2, &mut pivots).unwrap();
println!("pivots: {pivots:?}");
println!("packed factors: {a:.4?}");
```

Printed result:

```text
pivots: [1, 1]
packed factors: [6.0000, 3.0000, 0.6667, 1.0000]
```

- **Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.

- **Notes:** The matrix is row-major. `L` has no unit when the matrix has the uniform unit U_A, and `U` has U_A.

### `lu_solve`

- **In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

- **Call:**

```rust
pub fn lu_solve<T: Float>(
    a: &[T],
    n: usize,
    pivots: &[usize],
    b: &mut [T],
) -> Result<(), Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&[T]` | matrix unit U_A | the factors from `lu_factor`, row by row, `n * n` values. | none |
| `n` | `usize` | none | the size of the factors from `lu_factor`. | At least 1. |
| `pivots` | `&[usize]` | none | the pivots from `lu_factor`. | Each less than `n`. |
| `b` | `&mut [T]` | U_b | the right-hand side. | At least `n` values. It holds the answer `x` when the function returns. |

- **Result:** type `Result<(), Error<T>>`. Unit: U_y for the state, no unit for counts. The answer `x` in `b`.

- **Errors:**

  - An input is not valid (`InvalidInput`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. Correct the input that the error names.
  - A diagonal number is 0 (`SingularMatrix`). Change the matrix: it has no single answer.

- **Example:**

```rust
use ricemath_ode::{lu_factor, lu_solve};
let mut a = [4.0, 3.0, 6.0, 3.0];
let mut pivots = [0usize; 2];
lu_factor(&mut a, 2, &mut pivots).unwrap();
let mut b = [10.0, 12.0];
lu_solve(&a, 2, &pivots, &mut b).unwrap();
println!("x = {b:.4?}");
```

Printed result:

```text
x = [1.0000, 2.0000]
```

- **Method:** It applies the row swaps, then solves forward and then backward.

- **Notes:** Call `lu_factor` first. For a system with mixed units, the units follow the equations.

### `lu_solve_transpose`

- **In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

- **Call:**

```rust
pub fn lu_solve_transpose<T: Float>(
    a: &[T],
    n: usize,
    pivots: &[usize],
    b: &mut [T],
) -> Result<(), Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|


- **Result:** type `Result<(), Error<T>>`. Unit: U_y for the state, no unit for counts. The answer `x` in `b`.

- **Errors:**

  - As for `lu_solve`.

- **Example:**

```rust
use ricemath_ode::{lu_factor, lu_solve_transpose};
let mut a = [4.0, 3.0, 6.0, 3.0];
let mut pivots = [0usize; 2];
lu_factor(&mut a, 2, &mut pivots).unwrap();
let mut b = [10.0, 6.0];
lu_solve_transpose(&a, 2, &pivots, &mut b).unwrap();
println!("x = {b:.4?}");
```

Printed result:

```text
x = [1.0000, 1.0000]
```

- **Method:** It solves with the two parts in the reverse order and then undoes the row swaps.

### `lu_det`

- **In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

- **Call:**

```rust
pub fn lu_det<T: Float>(a: &[T], n: usize, pivots: &[usize]) -> Result<T, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&[T]` | matrix unit U_A | the factors from `lu_factor`, row by row, `n * n` values. | none |
| `n` | `usize` | none | the size of the factors from `lu_factor`. | At least 1. |
| `pivots` | `&[usize]` | none | the pivots from `lu_factor`. | none |

- **Result:** type `Result<T, Error<T>>`. Unit: U_A^n. The determinant.

- **Errors:**

  - `n` is 0, the factors are too short or a pivot is not less than `n` (`InvalidInput`). Correct the input that the error names.

- **Example:**

```rust
use ricemath_ode::{lu_det, lu_factor};
let mut a = [4.0, 3.0, 6.0, 3.0];
let mut pivots = [0usize; 2];
lu_factor(&mut a, 2, &mut pivots).unwrap();
let det = lu_det(&a, 2, &pivots).unwrap();
println!("det = {det:.4}");
```

Printed result:

```text
det = -6.0000
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### `matrix_norm1`

- **In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

- **Call:**

```rust
pub fn matrix_norm1<T: Float>(a: &[T], n: usize) -> Result<T, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&[T]` | matrix unit U_A | the original matrix, before `lu_factor`, row by row, `n * n` values. | none |
| `n` | `usize` | none | the size of the original matrix, before `lu_factor`. | At least 1. |

- **Result:** type `Result<T, Error<T>>`. Unit: U_A. One number, the largest column sum.

- **Errors:**

  - `n` is 0, or the storage is too short (`InvalidInput`). Correct the input that the error names.

- **Example:**

```rust
use ricemath_ode::matrix_norm1;
let norm = matrix_norm1(&[4.0, 3.0, 6.0, 3.0], 2).unwrap();
println!("{norm:.4}");
```

Printed result:

```text
10.0000
```

- **Method:** It adds the absolute values in each column and takes the largest sum.

### `lu_rcond1`

- **In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

- **Call:**

```rust
pub fn lu_rcond1<T: Float>(
    a: &[T],
    n: usize,
    pivots: &[usize],
    anorm: T,
    work: &mut [T],
) -> Result<T, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&[T]` | matrix unit U_A | the factors from `lu_factor`, row by row, `n * n` values. | none |
| `n` | `usize` | none | the size of the factors from `lu_factor`. | At least 1. |
| `pivots` | `&[usize]` | none | the pivots from `lu_factor`. | none |
| `anorm` | `T` | U_A | the result of `matrix_norm1` for the original matrix. | Finite and at least 0. |
| `work` | `&mut [T]` | none | work space. | Read the rustdoc for the size. |

- **Result:** type `Result<T, Error<T>>`. Unit: no unit. An estimate of one divided by the condition number, between 0 and 1.

- **Errors:**

  - An input is not valid (`InvalidInput`), including `anorm` that is not finite or is negative. Correct the input that the error names.
  - A diagonal number is 0 (`SingularMatrix`). Change the matrix: it has no single answer.

- **Example:**

```rust
use ricemath_ode::{lu_factor, lu_rcond1, matrix_norm1};
let mut a = [4.0, 3.0, 6.0, 3.0];
let anorm = matrix_norm1(&a, 2).unwrap();
let mut pivots = [0usize; 2];
lu_factor(&mut a, 2, &mut pivots).unwrap();
let mut work = [0.0; 4];
let rcond = lu_rcond1(&a, 2, &pivots, anorm, &mut work).unwrap();
println!("rcond = {rcond:.4}");
```

Printed result:

```text
rcond = 0.0667
```

- **Method:** It estimates the size of the inverse with at most five rounds of the Hager method.

### `band_len`

- **In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

- **Call:**

```rust
pub const fn band_len(n: usize, kl: usize, ku: usize) -> usize
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | none | the size of the matrix. | none |
| `kl` | `usize` | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | `usize` | none | the number of diagonals below and above the main diagonal. | none |

- **Result:** type `usize`. Unit: count of values, no unit. The number of values of the storage.

- **Errors:**

  - None. It does not fail. A very large input can overflow the whole number.

- **Example:**

```rust
use ricemath_ode::band_len;
println!("{}", band_len(3, 1, 1));
```

Printed result:

```text
12
```

- **Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.

### `band_lu_factor`

- **In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

- **Call:**

```rust
pub fn band_lu_factor<T: Float>(
    ab: &mut [T],
    n: usize,
    kl: usize,
    ku: usize,
    pivots: &mut [usize],
) -> Result<(), Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | none | the size of the matrix. | At least 1. |
| `kl` | `usize` | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | `usize` | none | the number of diagonals below and above the main diagonal. | none |
| `ab` | `&mut [T]` | matrix unit U_A | the matrix in band storage. | At least `band_len(n, kl, ku)` values. It holds the factors when the function returns. |
| `pivots` | `&mut [usize]` | none | room for `n` whole numbers. | none |

- **Result:** type `Result<(), Error<T>>`. Unit: none. `Ok`. `ab` and `pivots` hold the factors.

- **Errors:**

  - `n` is 0 or a storage is too short (`InvalidInput`). Correct the input that the error names.
  - A pivot is 0 (`SingularMatrix`, with the column). Change the matrix: it has no single answer.

- **Example:**

```rust
use ricemath_ode::{band_len, band_lu_factor};
let (n, kl, ku) = (3_usize, 1_usize, 1_usize);
let dense = [2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0];
let width = 2 * kl + ku + 1;
let mut ab = [0.0; band_len(3, 1, 1)];
for j in 0..n {
    for i in j.saturating_sub(ku)..=(j + kl).min(n - 1) {
        ab[kl + ku + i - j + j * width] = dense[i * n + j];
    }
}
let mut pivots = [0usize; 3];
band_lu_factor(&mut ab, n, kl, ku, &mut pivots).unwrap();
println!("pivots: {pivots:?}");
```

Printed result:

```text
pivots: [0, 1, 2]
```

- **Method:** It does Gaussian elimination with row swaps, inside the band.

### `band_lu_solve`

- **In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

- **Call:**

```rust
pub fn band_lu_solve<T: Float>(
    ab: &[T],
    n: usize,
    kl: usize,
    ku: usize,
    pivots: &[usize],
    b: &mut [T],
) -> Result<(), Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | none | the size of the matrix. | At least 1. |
| `kl` | `usize` | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | `usize` | none | the number of diagonals below and above the main diagonal. | none |
| `ab` | `&[T]` | matrix unit U_A | the factors of `band_lu_factor`. | none |
| `pivots` | `&[usize]` | none | the pivots of `band_lu_factor`. | none |
| `b` | `&mut [T]` | U_b | the right-hand side, at least `n` values. | It holds `x` when the function returns. |

- **Result:** type `Result<(), Error<T>>`. Unit: U_y for the state, no unit for counts. The answer `x` in `b`.

- **Errors:**

  - An input is not valid (`InvalidInput`): `n` is 0, a storage is too short, a pivot is out of its band. Correct the input that the error names.
  - A diagonal number is 0 (`SingularMatrix`). Change the matrix: it has no single answer.

- **Example:**

```rust
use ricemath_ode::{band_len, band_lu_factor, band_lu_solve};
let (n, kl, ku) = (3_usize, 1_usize, 1_usize);
let dense = [2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0];
let width = 2 * kl + ku + 1;
let mut ab = [0.0; band_len(3, 1, 1)];
for j in 0..n {
    for i in j.saturating_sub(ku)..=(j + kl).min(n - 1) {
        ab[kl + ku + i - j + j * width] = dense[i * n + j];
    }
}
let mut pivots = [0usize; 3];
band_lu_factor(&mut ab, n, kl, ku, &mut pivots).unwrap();
let mut b = [1.0, 0.0, 1.0];
band_lu_solve(&ab, n, kl, ku, &pivots, &mut b).unwrap();
println!("x = {b:.4?}");
```

Printed result:

```text
x = [1.0000, 1.0000, 1.0000]
```

- **Method:** It applies the row swaps and solves forward and then backward inside the band.

### `band_lu_det`

- **In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

- **Call:**

```rust
pub fn band_lu_det<T: Float>(
    ab: &[T],
    n: usize,
    kl: usize,
    ku: usize,
    pivots: &[usize],
) -> Result<T, Error<T>>
```

`T` is `f32` or `f64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | none | the size of the matrix. | At least 1. |
| `kl` | `usize` | none | the number of diagonals below and above the main diagonal. | none |
| `ku` | `usize` | none | the number of diagonals below and above the main diagonal. | none |
| `ab` | `&[T]` | matrix unit U_A | the factors of `band_lu_factor`. | none |
| `pivots` | `&[usize]` | none | the pivots of `band_lu_factor`. | none |

- **Result:** type `Result<T, Error<T>>`. Unit: U_A^n. The determinant.

- **Errors:**

  - `n` is 0, a storage is too short or a pivot is out of its band (`InvalidInput`). Correct the input that the error names.

- **Example:**

```rust
use ricemath_ode::{band_len, band_lu_det, band_lu_factor};
let (n, kl, ku) = (3_usize, 1_usize, 1_usize);
let dense = [2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0];
let width = 2 * kl + ku + 1;
let mut ab = [0.0; band_len(3, 1, 1)];
for j in 0..n {
    for i in j.saturating_sub(ku)..=(j + kl).min(n - 1) {
        ab[kl + ku + i - j + j * width] = dense[i * n + j];
    }
}
let mut pivots = [0usize; 3];
band_lu_factor(&mut ab, n, kl, ku, &mut pivots).unwrap();
let det = band_lu_det(&ab, n, kl, ku, &pivots).unwrap();
println!("det = {det:.4}");
```

Printed result:

```text
det = 4.0000
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

## Errors

A function that can fail returns `Error<T>`. The enum is non-exhaustive, so add a fallback arm when you match it:

| Error | When it occurs |
|---|---|
| `InvalidInput { name, reason }` | Checked inputs fail: nonfinite times or state, empty state, short buffers, invalid options or dimensions. The first failed check names its argument. |
| `StepSizeTooSmall { t, h }` | An adaptive driver cannot continue at its time resolution: `h <= 16 * EPSILON * abs(t)`. |
| `TooManySteps { t }` | An adaptive driver reaches `max_steps` attempted steps before completion. |
| `NonFiniteValue { t }` | An adaptive driver receives a nonfinite initial derivative. Later nonfinite trial steps are rejected and reduced. |
| `SingularMatrix { column }` | `lu_factor`, `band_lu_factor`, `rosenbrock23_step` or `rosenbrock23` meets a zero pivot. `lu_solve` needs factors from a successful `lu_factor` call. |

Use finite times and a finite state that is not empty. Explicit adaptive methods need an embedded error estimate.
`rtol` and `atol` must be finite and not negative, and their sum must be positive.
A specified `first_step` must be finite and not negative. `max_step` must be positive (infinity is permitted).
A scalar absolute tolerance applies to all components. Rescale a state with mixed units when necessary.
Backward integration is supported. Equal solve endpoints do not change the state.

`error_norm`, `hermite` and the work-length helpers return no `Result`.
For Rosenbrock methods, the Jacobian callback writes `dfdy[i,j]` in units `U_y_i/(U_t*U_y_j)`
and `dfdt[i]` in `U_y_i/U_t^2`. `rosenbrock23` needs your analytical derivatives. `rosenbrock23_fd` makes finite-difference derivatives for you.

## Number types

Every function works with `f32` and with `f64`. The state selects the type, for example `[1.0_f32]` or `[1.0_f64]`.
The times, tolerances and work space must have the same type as the state.
The trait `Float` is sealed: only `f32` and `f64` implement it.
Counts (`usize`, `u32`) and pivot lists (`usize`) do not change with the number type.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-ode/blob/main/docs/validation-report.json) lists 44 groups of functions and number types, for `f32` and `f64`.
It has 3,062 test cases, and 90 of them check that the right error is returned.
The values came from independent tools: mpmath at 70 digits, independent formulas where they exist, and 1,672 comparisons with scipy and numpy.
Adaptive scipy values are coarse checks, not identical solver paths. The report also checks properties and input errors, with 396 step-count cases.
These counts are test cases, not unique problems.
The `worst` value of the report is the largest normalized error against the 70-digit mpmath values.
The largest `worst` value is 1.286e+03, for `rosenbrock23` with `f64`.
It is not an absolute error or a global accuracy guarantee. Each test case has its own bound.

## Sources

The methods are published methods:

- Adaptive Runge-Kutta pairs: Bogacki and Shampine 3(2), Dormand and Prince 5(4), Fehlberg 4(5) and Cash and Karp 5(4).
- Fixed steps: the classical method of Kutta.
- Stiff problems: the Rosenbrock 2(3) method of Shampine and Reichelt.
- Step control and Hermite interpolation: Hairer, Norsett and Wanner.
- Linear equations: Gaussian elimination with partial pivoting (Golub and Van Loan).

The code is written new from the mathematics. Nobody read or copied code from another solver library.
The reference values come from the tools mpmath, numpy and scipy, which were called for values only.
[PROVENANCE.md](https://github.com/ricemath/ricemath-ode/blob/main/PROVENANCE.md) lists each source, its licence, and whether its text was read.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md) has every change.

### Unreleased

- A plain-language page for every function: [docs/pages/functions.md](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/functions.md).
- This page now describes each function with its inputs, result, errors and an example.

### 0.1.1 (2026-12-08)

- The version number of the crate is now 0.1.1, the same number as the Python and JavaScript packages.

### 0.1.0 (2026-12-08)

First release of the crate `ricemath-ode` on crates.io.

- Solvers for `f32` and `f64` that use no extra memory by themselves. You give the work space. The crate works with `no_std`, uses `libm` as its only dependency, and has no unsafe code.
- Shared items: `Float`, `Error`, `Options`, `Stats`, `Accepted`, `Event`, `Tableau`, `VERSION`, `work_len` and `rosenbrock23_work_len`.
- Adaptive solvers: the method tables `BS23`, `DOPRI5`, `RKF45` and `CASH_KARP`; the functions `step`, `solve`, `solve_with`, `error_norm` and `initial_step`.
- Fixed-step solvers: the classical method `RK4` and the function `solve_fixed`.
- Output between steps and events: `hermite`, `solve_dense` and `solve_event`.
- Stiff problems: `rosenbrock23_step` and `rosenbrock23`, with a Jacobian that you give.
- Linear equations: `lu_factor` and `lu_solve` with row swaps.
- A [validation report](https://github.com/ricemath/ricemath-ode/blob/main/docs/validation-report.json) lists 44 measured groups of functions, methods and types.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
