# ricemath-ode

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A drug spreads in the body. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. It is a set of tools for a program that must predict such a path. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter. You give the library that rule and the first temperature. The library tells you the temperature of the tea after ten minutes. The library works on small devices too, because it does not use extra memory by itself.

`ricemath-ode` solves ordinary differential equations (ODEs) in Rust.
It calculates initial value problems for engineers and scientists.
It uses adaptive Runge-Kutta pairs, fixed-step RK4 and the stiff Rosenbrock 2(3) method.
You select the units of time and state.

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

- Versions: the newest release on crates.io is 0.1.1. The crate needs Rust 1.85 or newer (edition 2024).
- Platforms: the crate is pure Rust. It works on every target that Rust supports, with or without an operating system.
- `no_std`: use `ricemath-ode = { version = "0.1", default-features = false }`. The crate then needs only `core` and `libm`.
- The results are the same on every platform, because all transcendental functions go through `libm`.

Import what you use. For example:

```rust,ignore
use ricemath_ode::{DOPRI5, Options, solve, work_len};
```

Other languages: use the Languages line at the top of this page.

- Python: `pip install pyrmathode`. See [docs/python.md](https://github.com/ricemath/ricemath-ode/blob/main/docs/python.md).
- JavaScript and TypeScript: `npm install @ricemath/ode`. See [docs/wasm.md](https://github.com/ricemath/ricemath-ode/blob/main/docs/wasm.md).
- Go: `go get ricemath.com/ode@latest`. See [pkg.go.dev](https://pkg.go.dev/ricemath.com/ode) and [docs/go.md](https://github.com/ricemath/ricemath-ode/blob/main/docs/go.md). For older Go versions, build from a checkout and add a `replace` line to `go.mod`.
- Perl: install with `cpanm Math::RiceMath::Ode`. See [docs/perl.md](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md).
- C, MATLAB and Octave, Excel: they are in this repository and in no package registry. Build them from a checkout, for example the C library with `cargo build --release -p ricemath-ode-capi`. See [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md), MATLAB and Octave documentation, and Excel documentation.

## Quick start

This program solves exponential decay, `y' = -y`, from `y(0) = 1` to `t = 1` with Dormand-Prince 5(4).
Here `t` and `y` have no dimension. In a physical model, the derivative has units of state per time.
The solver writes the final state into `y`. `work` is scratch memory that you own.

```rust
use ricemath_ode::{DOPRI5, Options, solve, work_len};
let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut work = [0.0; work_len(7, 1)];
let options = Options::default();
let stats = solve(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
println!("y(1) = {:.5}", y[0]);
println!("accepted steps: {}", stats.accepted);
```

```text
y(1) = 0.36809
accepted steps: 2
```

This program gives an error. The state `y` is empty, so `solve` returns `InvalidInput` and names the input.

```rust
use ricemath_ode::{DOPRI5, Error, Options, solve, work_len};
let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y: [f64; 0] = [];
let mut work = [0.0; work_len(7, 1)];
let options = Options::default();
match solve(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work) {
    Ok(_) => println!("solved"),
    Err(Error::InvalidInput { name, reason }) => println!("bad input {name}: {reason}"),
    Err(other) => println!("other error: {other}"),
}
```

```text
bad input y: must hold at least one value
```

The printed values show these examples only. They are not a global error guarantee.

## Functions

This section has one part for every function that [src/lib.rs](https://github.com/ricemath/ricemath-ode/blob/main/src/lib.rs) re-exports.
Each function is available at `ricemath_ode::<name>`.
`U_t` is your time unit and `U_y` is the unit of each state component.
`n` is the number of components and `S` is the number of stages of the tableau.
For a matrix `A` and a right-hand side `b`, `U_A` is the unit of `A` and `U_b` is the unit of `b`.
Counts, orders, coefficients and relative tolerances have no dimension. `atol` has state units.
Every function works for `f32` and for `f64`. In each signature, `T` is `f32` or `f64`.

### Guides by task

- [Integrate an initial value problem with adaptive Runge-Kutta](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/initial-value-problems-with-runge-kutta.md): Bogacki-Shampine 3(2), Dormand-Prince 5(4), Fehlberg 4(5) and Cash-Karp 5(4).
- [Integrate with fixed-step Runge-Kutta and classical RK4](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/fixed-step-runge-kutta.md).
- [Sample an ODE solution at output times](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/sample-ode-solutions-with-dense-output.md): cubic Hermite dense output.
- [Locate an ODE event](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/locate-ode-events.md): sign changes and bisection on the Hermite interpolant.
- [Solve a stiff ODE with Rosenbrock 2(3)](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/solve-stiff-odes-with-rosenbrock23.md): the Shampine-Reichelt method used by MATLAB ode23s, with a caller-supplied Jacobian.
- [Factor and solve a linear system with LU](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/solve-linear-systems-with-lu.md): Doolittle elimination with partial pivoting.
- [Control ODE error and choose a starting step](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/control-ode-error-and-step-size.md): scaled RMS error and the initial-step rule.

The [guide index and "Which function do I need?" map](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/index.md) helps you choose a task page.

### Index of functions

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

### Method tables

- `BS23`, `DOPRI5`, `RKF45` and `CASH_KARP` have an embedded error estimate. Use them for adaptive solves.
- `RK4`, `EULER`, `HEUN`, `MIDPOINT`, `RALSTON`, `RK38` and `SSPRK3` have no embedded error estimate. Use them for fixed steps.
- `VERSION` is the package version, a `&str`.
- `Float` is sealed for `f32` and `f64`.


### `solve`

- **In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tableau` | `&Tableau<S>` | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
  | `f` | `F` | U_y/U_t (result) | your function. | It writes the rate of change of the state into its last argument. |
  | `t0` | `T` | U_t | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
  | `t1` | `T` | U_t | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
  | `y` | `&mut [T]` | U_y | the state. | It holds the start state when you call, and the end state when the function returns. At least one value, all finite. |
  | `options` | `&Options<T>` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
  | `work` | `&mut [T]` | none | work space. | At least `work_len(S, y.len())` values, where `S` is the number of stages of the tableau. |

- **Result:** `Result<Stats, Error<T>>`. The statistics of the run (`Stats`: accepted steps, rejected steps, calls of `f`). The state `y` holds the value at `t1`. `y` is in U_y. The counts have no unit.
- **Errors:**

  - An input is not valid (`InvalidInput`, with the name of the first wrong input).
  - `f` is not finite at the start (`NonFiniteValue`).
  - The solver makes `max_steps` steps before the end (`TooManySteps`).
  - The step size gets too small (`StepSizeTooSmall`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{DOPRI5, Options, solve, work_len};
  let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
  let mut y = [1.0];
  let mut work = [0.0; work_len(7, 1)];
  let stats = solve(&DOPRI5, f, 0.0, 2.0, &mut y, &Options::default(), &mut work).unwrap();
  println!("y(2) = {:.5}, accepted steps: {}", y[0], stats.accepted);
  ```

  ```text
  y(2) = 0.13550, accepted steps: 4
  ```
- **Method:** It makes adaptive Runge-Kutta steps with an embedded pair and checks the error of each step against the tolerance.

**Types that this function uses:**

- `Options<T>` holds the tolerances and limits. Make it with `Options::default()`. The struct is non-exhaustive, so set fields on a variable and do not build it with a struct literal.

  | Field | Type | Unit | Meaning | Default |
  |---|---|---|---|---|
  | `rtol` | `T` | none | Relative tolerance. | `1e-3` |
  | `atol` | `T` | U_y | Absolute tolerance. | `1e-6` |
  | `first_step` | `T` | U_t | First step size. `0` means: choose it automatically. | `0` |
  | `max_step` | `T` | U_t | Largest step size. Infinity is allowed. | infinity |
  | `max_steps` | `u32` | none | Largest count of attempted steps. | `100000` |

- `Stats` counts the work of a run. All fields are `u32` with no unit: `steps` (attempted), `accepted`, `rejected` (`steps = accepted + rejected`), `evaluations` (calls of `f`) and `jacobians` (calls of the Jacobian).
- `Tableau<S>` holds the coefficients of one Runge-Kutta method. `S` is the number of stages. Use a ready table: `BS23`, `DOPRI5`, `RKF45`, `CASH_KARP`, `RK4`, `EULER`, `HEUN`, `MIDPOINT`, `RALSTON`, `RK38` or `SSPRK3`. `stages()` gives `S`. `step_order()` gives the order of the step size rule.

### `solve_with`

- **In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tableau` | `&Tableau<S>` | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
  | `f` | `F` | U_y/U_t (result) | your function. | It writes the rate of change of the state into its last argument. |
  | `t0` | `T` | U_t | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
  | `t1` | `T` | U_t | start time and end time, in your unit of time. | Both finite. `t1` may be less than `t0`. |
  | `y` | `&mut [T]` | U_y | the state. | It holds the start state when you call, and the end state when the function returns. At least one value, all finite. |
  | `options` | `&Options<T>` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
  | `work` | `&mut [T]` | none | work space. | At least `work_len(S, y.len())` values, where `S` is the number of stages of the tableau. |
  | `observe` | `O` | none | your function. | It gets each accepted step. When it returns true, the run stops. |

- **Result:** `Result<Stats, Error<T>>`. The statistics of the run. `y` holds the state at the end of the last accepted step. `y` is in U_y. The counts have no unit.
- **Errors:**

  - An input is not valid (`InvalidInput`, with the name of the first wrong input).
  - `f` is not finite at the start (`NonFiniteValue`).
  - The solver makes `max_steps` steps before the end (`TooManySteps`).
  - The step size gets too small (`StepSizeTooSmall`).
  - The tableau has no error estimate (`InvalidInput`, name `tableau`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{DOPRI5, Options, solve_with, work_len};
  let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
  let mut y = [1.0];
  let mut work = [0.0; work_len(7, 1)];
  let mut seen = 0;
  let options = Options::default();
  let observe = |_step: &ricemath_ode::Accepted<'_, f64>| {
      seen += 1;
      seen == 3
  };
  solve_with(&DOPRI5, f, 0.0, 2.0, &mut y, &options, &mut work, observe).unwrap();
  println!("stopped after {seen} accepted steps, y = {:.5}", y[0]);
  ```

  ```text
  stopped after 3 accepted steps, y = 0.14861
  ```
- **Method:** It makes the same steps as `solve` and calls `observe` after each accepted step.

**Types that this function uses:**

- `Accepted<'a, T>` borrows the data of one accepted step. Its fields are `t0` and `t1` (U_t, the ends of the step), `y0` and `y1` (`&[T]`, U_y, the states at the ends) and `f0` and `f1` (`&[T]`, U_y/U_t, the rates of change at the ends).

### `work_len`

- **In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

- **Call:**

  ```rust,ignore
  pub const fn work_len(stages: usize, n: usize) -> usize
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `stages` | `usize` | none | the number of stages of the tableau. | A whole number. |
  | `n` | `usize` | none | the number of values in the state. | A whole number. |

- **Result:** `usize`. The number of values that the work space must hold. A count of values. No unit.
- **Errors:**

  - It does not fail.
  - Very large inputs can overflow the whole number.
- **Example:**

  ```rust
  use ricemath_ode::work_len;
  println!("work for DOPRI5 (7 stages), 3 values: {}", work_len(7, 3));
  ```

  ```text
  work for DOPRI5 (7 stages), 3 values: 27
  ```
- **Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.

### `step`

- **In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tableau` | `&Tableau<S>` | none | the method table. | No other limit. |
  | `f` | `&mut F` | U_y/U_t (result) | your function for the rate of change. | No other limit. |
  | `t` | `T` | U_t | the time at the start of the step. | Finite. |
  | `h` | `T` | U_t | the step size, in your unit of time. | Finite. A negative value steps back in time. |
  | `y` | `&[T]` | U_y | the state at `t`. | At least one value. |
  | `k` | `&mut [T]` | U_y/U_t | work space for the stages. | It holds `S * n` values. The first `n` values must hold `f(t, y)` when you call. |
  | `y_new` | `&mut [T]` | U_y | the new state. | At least `n` values. |
  | `err` | `&mut [T]` | U_y | the error estimate. | At least `n` values. |

- **Result:** `Result<(), Error<T>>`. The new state in `y_new` and the error estimate in `err`. `y_new` and `err` are in U_y.
- **Errors:**

  - An input is not valid (`InvalidInput`): `t` or `h` is not finite, `y` is empty, or `k`, `y_new` or `err` is too short.
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{RK4, step};
  let mut f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
  let y = [1.0];
  let mut k = [0.0; 4];
  f(0.0, &y, &mut k[..1]);
  let (mut y_new, mut err) = ([0.0], [0.0]);
  step(&RK4, &mut f, 0.0, 0.1, &y, &mut k, &mut y_new, &mut err).unwrap();
  println!("y(0.1) = {:.6}", y_new[0]);
  ```

  ```text
  y(0.1) = 0.904837
  ```
- **Method:** It computes each stage of the tableau, then adds the weighted stages to the state.

### `error_norm`

- **In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

- **Call:**

  ```rust,ignore
  pub fn error_norm<T: Float>(err: &[T], y0: &[T], y1: &[T], atol: T, rtol: T) -> T
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `err` | `&[T]` | U_y | the error estimate of the step. | No other limit. |
  | `y0` | `&[T]` | U_y | the state at the start of the step. | No other limit. |
  | `y1` | `&[T]` | U_y | the state at the end of the step. | No other limit. |
  | `atol` | `T` | U_y | the absolute tolerance, in the unit of the state. | At least 0. |
  | `rtol` | `T` | none | the relative tolerance. | At least 0. |

- **Result:** `T`. One number: the root mean square of the scaled error. No unit.
- **Errors:**

  - It does not return an error.
  - The result is not a number when a tolerance makes the scale zero.
- **Example:**

  ```rust
  use ricemath_ode::error_norm;
  let norm = error_norm(&[2.0e-4], &[1.0], &[0.9], 1.0e-6, 1.0e-3);
  println!("scaled error: {norm:.3}");
  ```

  ```text
  scaled error: 0.200
  ```
- **Method:** It divides each error by `atol + rtol * max(|y0|, |y1|)` and takes the root mean square.

### `initial_step`

- **In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `&mut F` | U_y/U_t (result) | your function for the rate of change. | No other limit. |
  | `t0` | `T` | U_t | start time and end time. | Finite and not equal. |
  | `t1` | `T` | U_t | start time and end time. | Finite and not equal. |
  | `y0` | `&[T]` | U_y | the start state. | At least one value, all finite. |
  | `f0` | `&[T]` | U_y/U_t | the rate of change at the start. | You must compute it first. At least as many values as `y0`. |
  | `q` | `u32` | none | the order of the step size rule of the tableau. | No other limit. |
  | `options` | `&Options<T>` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
  | `work` | `&mut [T]` | none | work space of at least `2 * y0.len()` values. | No other limit. |

- **Result:** `Result<T, Error<T>>`. A positive step size. U_t (a positive step size).
- **Errors:**

  - An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `t1` equals `t0`, `y0` is empty or not finite, `f0` is too short, an option is wrong or `work` is too short.
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{DOPRI5, Options, initial_step};
  let mut f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
  let y0 = [1.0];
  let mut f0 = [0.0];
  f(0.0, &y0, &mut f0);
  let mut work = [0.0; 2];
  let h = initial_step(
      &mut f,
      0.0,
      1.0,
      &y0,
      &f0,
      DOPRI5.step_order(),
      &Options::default(),
      &mut work,
  );
  println!("first step: {:.5}", h.unwrap());
  ```

  ```text
  first step: 0.10002
  ```
- **Method:** It uses the usual start step rule: it tries a small test step and scales the size from the size of `y0` and of the rates of change.

### `solve_dense`

- **In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tableau` | `&Tableau<S>` | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
  | `f` | `F` | U_y/U_t (result) | your function. | It writes the rate of change of the state into its last argument. |
  | `t0` | `T` | U_t | the start time. | Finite. |
  | `y` | `&mut [T]` | U_y | the start state. | It holds the state at the last output time at the end. |
  | `t_out` | `&[T]` | U_t | the output times. | Not empty, all finite, and in one direction from `t0`. A time may repeat. |
  | `y_out` | `&mut [T]` | U_y | room for the results. | At least `y.len() * t_out.len()` values, one group for each output time. |
  | `options` | `&Options<T>` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
  | `work` | `&mut [T]` | none | work space. | At least `work_len(S, y.len())` values, where `S` is the number of stages of the tableau. |

- **Result:** `Result<Stats, Error<T>>`. The statistics of the run. `y_out` holds the state at each output time. `y_out` and `y` are in U_y. The counts have no unit.
- **Errors:**

  - An input is not valid (`InvalidInput`, with the name of the first wrong input).
  - `f` is not finite at the start (`NonFiniteValue`).
  - The solver makes `max_steps` steps before the end (`TooManySteps`).
  - The step size gets too small (`StepSizeTooSmall`).
  - `t_out` is empty or not in order (`InvalidInput`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{DOPRI5, Options, solve_dense, work_len};
  let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
  let mut y = [1.0];
  let t_out = [0.5, 1.0, 1.5];
  let mut y_out = [0.0; 3];
  let mut work = [0.0; work_len(7, 1)];
  let options = Options::default();
  solve_dense(
      &DOPRI5, f, 0.0, &mut y, &t_out, &mut y_out, &options, &mut work,
  )
  .unwrap();
  println!("{:.4} {:.4} {:.4}", y_out[0], y_out[1], y_out[2]);
  ```

  ```text
  0.6056 0.3681 0.2233
  ```
- **Method:** It runs the adaptive solver and fills each output time with a cubic curve over the step that holds it.

### `hermite`

- **In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

- **Call:**

  ```rust,ignore
  pub fn hermite<T: Float>(step: &Accepted<'_, T>, t: T, out: &mut [T])
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `step` | `&Accepted<'_, T>` | none | the accepted step, from `solve_with`. | It holds the times, the states and the rates of change at both ends. |
  | `t` | `T` | U_t | the time to read, in your unit of time. | It should lie inside the step. |
  | `out` | `&mut [T]` | U_y | room for the state. | It gets the smaller of `out.len()` and the state size. |

- **Result:** `()`. The state at `t` in `out`. `out` is in U_y.
- **Errors:**

  - It does not return an error.
  - A time outside the step gives a guess that gets worse far from the step.
  - A step of zero length gives values that are not numbers.
- **Example:**

  ```rust
  use ricemath_ode::{Accepted, hermite};
  let step = Accepted {
      t0: 0.0,
      t1: 1.0,
      y0: &[1.0],
      y1: &[0.5],
      f0: &[-1.0],
      f1: &[-0.5],
  };
  let mut out = [0.0];
  hermite(&step, 0.5, &mut out);
  println!("y(0.5) = {:.5}", out[0]);
  ```

  ```text
  y(0.5) = 0.68750
  ```
- **Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.

### `solve_integral`

- **In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tableau` | `&Tableau<S>` | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
  | `f` | `F` | U_y/U_t (result) | your function. | It writes the rate of change of the state into its last argument. |
  | `t0` | `T` | U_t | start time and end time. | Finite. |
  | `t1` | `T` | U_t | start time and end time. | Finite. |
  | `y` | `&mut [T]` | U_y | the state. | At least one value, all finite. |
  | `integral` | `&mut [T]` | U_y*U_t | room for the areas. | At least `y.len()` values. The function sets them to 0 first. |
  | `options` | `&Options<T>` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
  | `work` | `&mut [T]` | none | work space. | At least `work_len(S, y.len())` values, where `S` is the number of stages of the tableau. |

- **Result:** `Result<Stats, Error<T>>`. The statistics of the run. `y` holds the state at `t1`. `integral` holds the areas. `y` is in U_y. `integral` is in U_y times U_t.
- **Errors:**

  - An input is not valid (`InvalidInput`), including an `integral` that is too short.
  - The other failures are those of `solve`.
  - When `t0` equals `t1`, the areas are 0 and `f` is not called.
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{DOPRI5, Options, solve_integral, work_len};
  let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
  let mut y = [1.0];
  let mut area = [0.0];
  let mut work = [0.0; work_len(7, 1)];
  let options = Options::default();
  solve_integral(&DOPRI5, f, 0.0, 1.0, &mut y, &mut area, &options, &mut work).unwrap();
  println!("y(1) = {:.5}, area = {:.5}", y[0], area[0]);
  ```

  ```text
  y(1) = 0.36809, area = 0.63175
  ```
- **Method:** It adds the area of the cubic curve of each accepted step.

### `solve_event`

- **In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tableau` | `&Tableau<S>` | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
  | `f` | `F` | U_y/U_t (result) | your function. | It writes the rate of change of the state into its last argument. |
  | `g` | `G` | any one unit | your event function. | It gives a number. The event is where the sign changes. |
  | `t0` | `T` | U_t | start time and end time. | Finite. |
  | `t1` | `T` | U_t | start time and end time. | Finite. |
  | `y` | `&mut [T]` | U_y | the state. | It holds the state at the event, or at `t1`, when you return. |
  | `options` | `&Options<T>` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
  | `work` | `&mut [T]` | none | work space of at least `work_len(S, n) + n` values. | No other limit. |

- **Result:** `Result<Event<T>, Error<T>>`. An `Event`: whether the event was found, the time of it, and the statistics. `y` holds the state at the event. `t` is in U_t. `y` is in U_y.
- **Errors:**

  - As for `solve`.
  - A zero of `g` at `t0` is not an event.
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{DOPRI5, Options, solve_event, work_len};
  let f = |_: f64, y: &[f64], dy: &mut [f64]| {
      dy[0] = y[1];
      dy[1] = -9.81;
  };
  let mut y = [10.0, 0.0];
  let mut work = [0.0; work_len(7, 2) + 2];
  let options = Options::default();
  let event = solve_event(
      &DOPRI5,
      f,
      |_, y: &[f64]| y[0],
      0.0,
      5.0,
      &mut y,
      &options,
      &mut work,
  )
  .unwrap();
  println!(
      "found: {}, t = {:.4}, speed = {:.3}",
      event.found, event.t, y[1]
  );
  ```

  ```text
  found: true, t = 1.4278, speed = -14.007
  ```
- **Method:** It runs the adaptive solver, then finds the sign change inside the step with a bisection of the cubic curve.

**Types that this function uses:**

- `Event<T>` is the result. Its fields are `found` (`bool`: the event was found), `t` (`T`, U_t: the event time, or `t1` when there is no event) and `stats` (`Stats`). Read the state at the event from `y`.

### `solve_event_dir`

- **In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tableau` | `&Tableau<S>` | none | the method table, for example `DOPRI5`. | It must have an error estimate. |
  | `f` | `F` | U_y/U_t (result) | your function. | It writes the rate of change of the state into its last argument. |
  | `g` | `G` | any one unit | your event function. | It gives a number. The event is where the sign changes. |
  | `t0` | `T` | U_t | start time and end time. | Finite. |
  | `t1` | `T` | U_t | start time and end time. | Finite. |
  | `y` | `&mut [T]` | U_y | the state. | It holds the state at the event, or at `t1`, when you return. |
  | `event_options` | `&EventOptions<'_, T>` | none | the tolerances and the direction, made with `EventOptions::new` and `EventOptions::with_direction`. | The direction is 1 (rising), -1 (falling) or 0 (both). |
  | `work` | `&mut [T]` | none | work space of at least `work_len(S, n) + n` values. | No other limit. |

- **Result:** `Result<Event<T>, Error<T>>`. An `Event`, as for `solve_event`. `t` is in U_t. `y` is in U_y.
- **Errors:**

  - The direction is not 1, -1 or 0 (`InvalidInput`, name `direction`).
  - The other failures are those of `solve_event`.
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{DOPRI5, EventOptions, Options, solve_event_dir, work_len};
  let f = |_: f64, y: &[f64], dy: &mut [f64]| {
      dy[0] = y[1];
      dy[1] = -9.81;
  };
  let mut y = [0.0, 10.0];
  let mut work = [0.0; work_len(7, 2) + 2];
  let options = Options::default();
  let falling = EventOptions::new(&options).with_direction(-1);
  let event = solve_event_dir(
      &DOPRI5,
      f,
      |_, y: &[f64]| y[0],
      0.0,
      5.0,
      &mut y,
      &falling,
      &mut work,
  )
  .unwrap();
  println!("found: {}, t = {:.4}", event.found, event.t);
  ```

  ```text
  found: true, t = 2.0387
  ```
- **Method:** It does the work of `solve_event`, and it accepts a sign change only in the direction that you ask for.

**Types that this function uses:**

- `EventOptions<'a, T>` has the fields `solve` (`&Options<T>`, the tolerances) and `direction` (`i8`: `1` for a rising crossing, `-1` for a falling crossing, `0` for both). `EventOptions::new(&options)` gives direction `0`. `.with_direction(d)` sets the direction.

### `solve_fixed`

- **In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tableau` | `&Tableau<S>` | none | the method table. | The error estimate is not used. |
  | `f` | `F` | U_y/U_t (result) | your function for the rate of change. | No other limit. |
  | `t0` | `T` | U_t | start time and end time. | Finite. |
  | `t1` | `T` | U_t | start time and end time. | Finite. |
  | `steps` | `u32` | none | the number of steps. | At least 1. |
  | `y` | `&mut [T]` | U_y | the state. | At least one value, all finite. |
  | `work` | `&mut [T]` | none | work space of at least `work_len(S, y.len())` values. | No other limit. |

- **Result:** `Result<Stats, Error<T>>`. The statistics of the run. `y` holds the state at `t1`. `y` is in U_y. The counts have no unit.
- **Errors:**

  - An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short.
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{RK4, solve_fixed, work_len};
  let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
  let mut y = [1.0];
  let mut work = [0.0; work_len(4, 1)];
  let stats = solve_fixed(&RK4, f, 0.0, 1.0, 10, &mut y, &mut work).unwrap();
  println!("y(1) = {:.6}, steps: {}", y[0], stats.steps);
  ```

  ```text
  y(1) = 0.367880, steps: 10
  ```
- **Method:** It takes `steps` steps of the size `(t1 - t0) / steps` with the table that you give.

### `solve_fixed_richardson`

- **In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tableau` | `&Tableau<S>` | none | the method table. | The error estimate is not used. |
  | `f` | `F` | U_y/U_t (result) | your function for the rate of change. | No other limit. |
  | `t0` | `T` | U_t | start time and end time. | Finite. |
  | `t1` | `T` | U_t | start time and end time. | Finite. |
  | `steps` | `u32` | none | the number of steps. | At least 1. |
  | `y` | `&mut [T]` | U_y | the state. | At least one value, all finite. |
  | `err` | `&mut [T]` | U_y | room for the error estimate. | At least `y.len()` values. |
  | `work` | `&mut [T]` | none | work space of at least `richardson_work_len(S, y.len())` values. | No other limit. |

- **Result:** `Result<Stats, Error<T>>`. The statistics of the run. `y` holds the improved state. `err` holds the estimate of the error. `y` and `err` are in U_y. The counts have no unit.
- **Errors:**

  - An input is not valid (`InvalidInput`): as for `solve_fixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short.
- **Example:**

  ```rust
  use ricemath_ode::{RK4, richardson_work_len, solve_fixed_richardson};
  let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
  let mut y = [1.0];
  let mut err = [0.0];
  let mut work = [0.0; richardson_work_len(4, 1)];
  solve_fixed_richardson(&RK4, f, 0.0, 1.0, 10, &mut y, &mut err, &mut work).unwrap();
  println!("y(1) = {:.8}, error estimate = {:.2e}", y[0], err[0]);
  ```

  ```text
  y(1) = 0.36787944, error estimate = -2.09e-8
  ```
- **Method:** It runs with `steps` and with `2 * steps` steps and uses the difference of the two results to estimate and remove the error.

### `richardson_work_len`

- **In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

- **Call:**

  ```rust,ignore
  pub const fn richardson_work_len(stages: usize, n: usize) -> usize
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `stages` | `usize` | none | the number of stages of the tableau. | No other limit. |
  | `n` | `usize` | none | the number of values in the state. | No other limit. |

- **Result:** `usize`. The number of values that the work space must hold. A count of values. No unit.
- **Errors:**

  - It does not fail.
  - Very large inputs can overflow the whole number.
- **Example:**

  ```rust
  use ricemath_ode::richardson_work_len;
  println!(
      "work for RK4 (4 stages), 3 values: {}",
      richardson_work_len(4, 3)
  );
  ```

  ```text
  work for RK4 (4 stages), 3 values: 24
  ```
- **Method:** It adds the work space of one run to the room for the extra results.

### `rosenbrock23`

- **In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `F` | U_y/U_t (result) | your function for the rate of change. | No other limit. |
  | `jac` | `J` | U_y/(U_t*U_y), U_y/U_t^2 | your function for the Jacobian. | It writes the table of rates (row by row, `n * n` values) and the rate of change with time. |
  | `t0` | `T` | U_t | start time and end time. | Finite. |
  | `t1` | `T` | U_t | start time and end time. | Finite. |
  | `y` | `&mut [T]` | U_y | the state. | No other limit. |
  | `options` | `&Options<T>` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
  | `work` | `&mut [T]` | none | work space of at least `rosenbrock23_work_len(n)` values. | No other limit. |
  | `pivots` | `&mut [usize]` | none | room for `n` whole numbers. | No other limit. |

- **Result:** `Result<Stats, Error<T>>`. The statistics of the run, with the count of Jacobians. `y` holds the state at `t1`. `y` is in U_y. The counts have no unit.
- **Errors:**

  - As for `solve`.
  - A matrix of a step is singular (`SingularMatrix`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{Options, rosenbrock23, rosenbrock23_work_len};
  let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -50.0 * (y[0] - 1.0);
  let jac = |_: f64, _: &[f64], dfdy: &mut [f64], dfdt: &mut [f64]| {
      dfdy[0] = -50.0;
      dfdt[0] = 0.0;
  };
  let mut y = [1.0];
  let mut work = [0.0; rosenbrock23_work_len(1)];
  let mut pivots = [0usize; 1];
  let options = Options::default();
  let stats = rosenbrock23(f, jac, 0.0, 1.0, &mut y, &options, &mut work, &mut pivots).unwrap();
  println!("y(1) = {:.4}, Jacobian calls: {}", y[0], stats.jacobians);
  ```

  ```text
  y(1) = 1.0000, Jacobian calls: 7
  ```
- **Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.

### `rosenbrock23_fd`

- **In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `F` | U_y/U_t (result) | your function for the rate of change. | No other limit. |
  | `t0` | `T` | U_t | start time and end time. | Finite. |
  | `t1` | `T` | U_t | start time and end time. | Finite. |
  | `y` | `&mut [T]` | U_y | the state. | No other limit. |
  | `options` | `&Options<T>` | none | the tolerances. | `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1. |
  | `work` | `&mut [T]` | none | work space of at least `rosenbrock23_fd_work_len(n)` values. | No other limit. |
  | `pivots` | `&mut [usize]` | none | room for `n` whole numbers. | No other limit. |

- **Result:** `Result<Stats, Error<T>>`. The statistics of the run. `y` holds the state at `t1`. `y` is in U_y. The counts have no unit.
- **Errors:**

  - As for `rosenbrock23`.
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{Options, rosenbrock23_fd, rosenbrock23_fd_work_len};
  let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -50.0 * (y[0] - 1.0);
  let mut y = [1.0];
  let mut work = [0.0; rosenbrock23_fd_work_len(1)];
  let mut pivots = [0usize; 1];
  let options = Options::default();
  let stats = rosenbrock23_fd(f, 0.0, 1.0, &mut y, &options, &mut work, &mut pivots).unwrap();
  println!("y(1) = {:.4}, Jacobian calls: {}", y[0], stats.jacobians);
  ```

  ```text
  y(1) = 1.0000, Jacobian calls: 7
  ```
- **Method:** It builds the Jacobian with small changes of each value (`fd_jacobian`) and then runs the same method as `rosenbrock23`.

### `rosenbrock23_step`

- **In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `&mut F` | U_y/U_t (result) | your function for the rate of change. | No other limit. |
  | `jac` | `&mut J` | U_y/(U_t*U_y), U_y/U_t^2 | your function for the Jacobian. | It writes the table of rates (row by row, `n * n` values) and the rate of change with time. |
  | `t` | `T` | U_t | the time at the start. | Finite. |
  | `h` | `T` | U_t | the step size. | Finite and not 0. |
  | `y` | `&[T]` | U_y | the state at `t`. | No other limit. |
  | `out` | `&mut [T]` | U_y | room for the new state and then the error estimate. | `2 * n` values. |
  | `work` | `&mut [T]` | none | work space of at least `rosenbrock23_work_len(n)` values. | No other limit. |
  | `pivots` | `&mut [usize]` | none | room for `n` whole numbers. | No other limit. |

- **Result:** `Result<(), Error<T>>`. The new state and the error estimate in `out`. `out` is in U_y.
- **Errors:**

  - An input is not valid (`InvalidInput`).
  - A matrix is singular (`SingularMatrix`).
  - `f` is not finite (`NonFiniteValue`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{rosenbrock23_step, rosenbrock23_work_len};
  let mut f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -50.0 * (y[0] - 1.0);
  let mut jac = |_: f64, _: &[f64], dfdy: &mut [f64], dfdt: &mut [f64]| {
      dfdy[0] = -50.0;
      dfdt[0] = 0.0;
  };
  let mut out = [0.0; 2];
  let mut work = [0.0; rosenbrock23_work_len(1)];
  let mut pivots = [0usize; 1];
  rosenbrock23_step(
      &mut f,
      &mut jac,
      0.0,
      0.01,
      &[0.0],
      &mut out,
      &mut work,
      &mut pivots,
  )
  .unwrap();
  println!("y(0.01) = {:.5}, error estimate = {:.2e}", out[0], out[1]);
  ```

  ```text
  y(0.01) = 0.39674, error estimate = -3.35e-3
  ```
- **Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.

### `rosenbrock23_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

- **Call:**

  ```rust,ignore
  pub const fn rosenbrock23_work_len(n: usize) -> usize
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `usize` | none | the number of values in the state. | No other limit. |

- **Result:** `usize`. The number of values that the work space must hold. A count of values. No unit.
- **Errors:**

  - It does not fail.
  - A very large `n` can overflow the whole number.
- **Example:**

  ```rust
  use ricemath_ode::rosenbrock23_work_len;
  println!("work for 3 values: {}", rosenbrock23_work_len(3));
  ```

  ```text
  work for 3 values: 36
  ```
- **Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.

### `rosenbrock23_fd_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

- **Call:**

  ```rust,ignore
  pub const fn rosenbrock23_fd_work_len(n: usize) -> usize
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `usize` | none | the number of values in the state. | No other limit. |

- **Result:** `usize`. The number of values that the work space must hold. A count of values. No unit.
- **Errors:**

  - It does not fail.
  - A very large `n` can overflow the whole number.
- **Example:**

  ```rust
  use ricemath_ode::rosenbrock23_fd_work_len;
  println!("work for 3 values: {}", rosenbrock23_fd_work_len(3));
  ```

  ```text
  work for 3 values: 45
  ```
- **Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.

### `fd_jacobian`

- **In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

- **Call:**

  ```rust,ignore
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
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `&mut F` | U_y/U_t (result) | your function for the rate of change. | No other limit. |
  | `t` | `T` | U_t | the time. | Finite. |
  | `y` | `&[T]` | U_y | the state at `t`. | At least one value, all finite. |
  | `f0` | `&[T]` | U_y/U_t | the value of `f(t, y)`. | You must compute it first. |
  | `jy` | `&mut [T]` | 1/U_t | room for the Jacobian, row by row. | `n * n` values. |
  | `jt` | `&mut [T]` | U_y/U_t^2 | room for the rate of change with time. | `n` values. |
  | `work` | `&mut [T]` | none | work space of `2 * n` values. | No other limit. |

- **Result:** `Result<(), Error<T>>`. The Jacobian in `jy` and the time derivative in `jt`. `jy` is in U_y/(U_t*U_y). `jt` is in U_y/U_t^2.
- **Errors:**

  - An input is not valid (`InvalidInput`): `t` is not finite, `y` is empty or not finite, or `f0`, `jy`, `jt` or `work` is too short.
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::fd_jacobian;
  let mut f = |_: f64, y: &[f64], dy: &mut [f64]| {
      dy[0] = -2.0 * y[0] + y[1];
      dy[1] = y[0] * y[0];
  };
  let y = [1.0, 3.0];
  let mut f0 = [0.0; 2];
  f(0.0, &y, &mut f0);
  let (mut jy, mut jt, mut work) = ([0.0; 4], [0.0; 2], [0.0; 4]);
  fd_jacobian(&mut f, 0.0, &y, &f0, &mut jy, &mut jt, &mut work).unwrap();
  println!("row 0: {:.3} {:.3}", jy[0], jy[1]);
  println!("row 1: {:.3} {:.3}", jy[2], jy[3]);
  ```

  ```text
  row 0: -2.000 1.000
  row 1: 2.000 0.000
  ```
- **Method:** It makes one small change in each value and in time and divides the change of `f` by the size of the change.

### `lu_factor`

- **In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

- **Call:**

  ```rust,ignore
  pub fn lu_factor<T: Float>(a: &mut [T], n: usize, pivots: &mut [usize]) -> Result<(), Error<T>>
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&mut [T]` | U_A | the matrix. | It holds the two parts when the function returns, row by row, `n * n` values. |
  | `n` | `usize` | none | the size of the matrix. | It holds the two parts when the function returns. At least 1. |
  | `pivots` | `&mut [usize]` | none | room for `n` whole numbers. | No other limit. |

- **Result:** `Result<(), Error<T>>`. `Ok`. The matrix `a` and the `pivots` hold the factors. The factors have the unit U_A (the lower part has no unit).
- **Errors:**

  - `n` is 0, or `a` or `pivots` is too short (`InvalidInput`).
  - A column has no usable number (`SingularMatrix`, with the column).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::lu_factor;
  let mut a = [4.0, 3.0, 6.0, 3.0];
  let mut pivots = [0usize; 2];
  lu_factor(&mut a, 2, &mut pivots).unwrap();
  println!("factors: {a:?}");
  println!("pivots: {pivots:?}");
  ```

  ```text
  factors: [6.0, 3.0, 0.6666666666666666, 1.0]
  pivots: [1, 1]
  ```
- **Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.

### `lu_solve`

- **In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

- **Call:**

  ```rust,ignore
  pub fn lu_solve<T: Float>(
      a: &[T],
      n: usize,
      pivots: &[usize],
      b: &mut [T],
  ) -> Result<(), Error<T>>
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&[T]` | U_A | the factors from `lu_factor`, row by row, `n * n` values. | No other limit. |
  | `n` | `usize` | none | the size of the factors from `lu_factor`. | At least 1. |
  | `pivots` | `&[usize]` | none | the pivots from `lu_factor`. | Each less than `n`. |
  | `b` | `&mut [T]` | U_b | the right-hand side. | At least `n` values. It holds the answer `x` when the function returns. |

- **Result:** `Result<(), Error<T>>`. The answer `x` in `b`. `b` gets `x`, in the unit U_b/U_A.
- **Errors:**

  - An input is not valid (`InvalidInput`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`.
  - A diagonal number is 0 (`SingularMatrix`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{lu_factor, lu_solve};
  let mut a = [4.0, 3.0, 6.0, 3.0];
  let mut pivots = [0usize; 2];
  lu_factor(&mut a, 2, &mut pivots).unwrap();
  let mut b = [10.0, 12.0];
  lu_solve(&a, 2, &pivots, &mut b).unwrap();
  println!("x = {:.3} {:.3}", b[0], b[1]);
  ```

  ```text
  x = 1.000 2.000
  ```
- **Method:** It applies the row swaps, then solves forward and then backward.

### `lu_solve_transpose`

- **In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

- **Call:**

  ```rust,ignore
  pub fn lu_solve_transpose<T: Float>(
      a: &[T],
      n: usize,
      pivots: &[usize],
      b: &mut [T],
  ) -> Result<(), Error<T>>
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&[T]` | U_A | the factors from `lu_factor`, row by row, `n * n` values. | No other limit. |
  | `n` | `usize` | none | the size of the factors from `lu_factor`. | At least 1. |
  | `pivots` | `&[usize]` | none | the pivots from `lu_factor`. | Each less than `n`. |
  | `b` | `&mut [T]` | U_b | the right-hand side. | At least `n` values. It holds the answer `x` when the function returns. |

- **Result:** `Result<(), Error<T>>`. The answer `x` in `b`. `b` gets `x`, in the unit U_b/U_A.
- **Errors:**

  - As for `lu_solve`.
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{lu_factor, lu_solve_transpose};
  let mut a = [4.0, 3.0, 6.0, 3.0];
  let mut pivots = [0usize; 2];
  lu_factor(&mut a, 2, &mut pivots).unwrap();
  let mut b = [10.0, 12.0];
  lu_solve_transpose(&a, 2, &pivots, &mut b).unwrap();
  println!("x = {:.3} {:.3}", b[0], b[1]);
  ```

  ```text
  x = 7.000 -3.000
  ```
- **Method:** It solves with the two parts in the reverse order and then undoes the row swaps.

### `lu_det`

- **In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

- **Call:**

  ```rust,ignore
  pub fn lu_det<T: Float>(a: &[T], n: usize, pivots: &[usize]) -> Result<T, Error<T>>
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&[T]` | U_A | the factors from `lu_factor`, row by row, `n * n` values. | No other limit. |
  | `n` | `usize` | none | the size of the factors from `lu_factor`. | At least 1. |
  | `pivots` | `&[usize]` | none | the pivots from `lu_factor`. | No other limit. |

- **Result:** `Result<T, Error<T>>`. The determinant. U_A to the power `n`.
- **Errors:**

  - `n` is 0, the factors are too short or a pivot is not less than `n` (`InvalidInput`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{lu_det, lu_factor};
  let mut a = [4.0, 3.0, 6.0, 3.0];
  let mut pivots = [0usize; 2];
  lu_factor(&mut a, 2, &mut pivots).unwrap();
  println!("determinant: {:.3}", lu_det(&a, 2, &pivots).unwrap());
  ```

  ```text
  determinant: -6.000
  ```
- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### `matrix_norm1`

- **In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

- **Call:**

  ```rust,ignore
  pub fn matrix_norm1<T: Float>(a: &[T], n: usize) -> Result<T, Error<T>>
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&[T]` | U_A | the original matrix, before `lu_factor`, row by row, `n * n` values. | No other limit. |
  | `n` | `usize` | none | the size of the original matrix, before `lu_factor`. | At least 1. |

- **Result:** `Result<T, Error<T>>`. One number, the largest column sum. U_A.
- **Errors:**

  - `n` is 0, or the storage is too short (`InvalidInput`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::matrix_norm1;
  let a = [4.0, 3.0, 6.0, -3.0];
  println!("norm: {}", matrix_norm1(&a, 2).unwrap());
  ```

  ```text
  norm: 10
  ```
- **Method:** It adds the absolute values in each column and takes the largest sum.

### `lu_rcond1`

- **In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

- **Call:**

  ```rust,ignore
  pub fn lu_rcond1<T: Float>(
      a: &[T],
      n: usize,
      pivots: &[usize],
      anorm: T,
      work: &mut [T],
  ) -> Result<T, Error<T>>
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&[T]` | U_A | the factors from `lu_factor`, row by row, `n * n` values. | No other limit. |
  | `n` | `usize` | none | the size of the factors from `lu_factor`. | At least 1. |
  | `pivots` | `&[usize]` | none | the pivots from `lu_factor`. | No other limit. |
  | `anorm` | `T` | U_A | the result of `matrix_norm1` for the original matrix. | Finite and at least 0. |
  | `work` | `&mut [T]` | none | work space. | Read the rustdoc for the size. |

- **Result:** `Result<T, Error<T>>`. An estimate of one divided by the condition number, between 0 and 1. No unit.
- **Errors:**

  - An input is not valid (`InvalidInput`), including `anorm` that is not finite or is negative.
  - A diagonal number is 0 (`SingularMatrix`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{lu_factor, lu_rcond1, matrix_norm1};
  let mut a = [4.0, 3.0, 6.0, 3.0];
  let anorm = matrix_norm1(&a, 2).unwrap();
  let mut pivots = [0usize; 2];
  lu_factor(&mut a, 2, &mut pivots).unwrap();
  let mut work = [0.0; 4];
  let rcond = lu_rcond1(&a, 2, &pivots, anorm, &mut work).unwrap();
  println!("1 / condition number: {rcond:.4}");
  ```

  ```text
  1 / condition number: 0.0667
  ```
- **Method:** It estimates the size of the inverse with at most five rounds of the Hager method.

### `band_len`

- **In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

- **Call:**

  ```rust,ignore
  pub const fn band_len(n: usize, kl: usize, ku: usize) -> usize
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `usize` | none | the size of the matrix. | No other limit. |
  | `kl` | `usize` | none | the number of diagonals below and above the main diagonal. | No other limit. |
  | `ku` | `usize` | none | the number of diagonals below and above the main diagonal. | No other limit. |

- **Result:** `usize`. The number of values of the storage. A count of values. No unit.
- **Errors:**

  - It does not fail.
  - A very large input can overflow the whole number.
- **Example:**

  ```rust
  use ricemath_ode::band_len;
  println!("storage for n = 3, kl = 1, ku = 1: {}", band_len(3, 1, 1));
  ```

  ```text
  storage for n = 3, kl = 1, ku = 1: 12
  ```
- **Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.

### `band_lu_factor`

- **In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

- **Call:**

  ```rust,ignore
  pub fn band_lu_factor<T: Float>(
      ab: &mut [T],
      n: usize,
      kl: usize,
      ku: usize,
      pivots: &mut [usize],
  ) -> Result<(), Error<T>>
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ab` | `&mut [T]` | U_A | the matrix in band storage. | At least `band_len(n, kl, ku)` values. It holds the factors when the function returns. |
  | `n` | `usize` | none | the size of the matrix. | At least 1. |
  | `kl` | `usize` | none | the number of diagonals below and above the main diagonal. | No other limit. |
  | `ku` | `usize` | none | the number of diagonals below and above the main diagonal. | No other limit. |
  | `pivots` | `&mut [usize]` | none | room for `n` whole numbers. | No other limit. |

- **Result:** `Result<(), Error<T>>`. `Ok`. `ab` and `pivots` hold the factors. The factors have the unit U_A.
- **Errors:**

  - `n` is 0 or a storage is too short (`InvalidInput`).
  - A pivot is 0 (`SingularMatrix`, with the column).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{band_len, band_lu_factor};
  // Matrix [[2, -1, 0], [-1, 2, -1], [0, -1, 2]] in band storage.
  let mut ab = [
      0.0, 0.0, 2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0, 0.0,
  ];
  assert_eq!(ab.len(), band_len(3, 1, 1));
  let mut pivots = [0usize; 3];
  band_lu_factor(&mut ab, 3, 1, 1, &mut pivots).unwrap();
  println!("pivots: {pivots:?}");
  ```

  ```text
  pivots: [0, 1, 2]
  ```
- **Method:** It does Gaussian elimination with row swaps, inside the band.

### `band_lu_solve`

- **In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

- **Call:**

  ```rust,ignore
  pub fn band_lu_solve<T: Float>(
      ab: &[T],
      n: usize,
      kl: usize,
      ku: usize,
      pivots: &[usize],
      b: &mut [T],
  ) -> Result<(), Error<T>>
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ab` | `&[T]` | U_A | the factors of `band_lu_factor`. | No other limit. |
  | `n` | `usize` | none | the size of the matrix. | At least 1. |
  | `kl` | `usize` | none | the number of diagonals below and above the main diagonal. | No other limit. |
  | `ku` | `usize` | none | the number of diagonals below and above the main diagonal. | No other limit. |
  | `pivots` | `&[usize]` | none | the pivots of `band_lu_factor`. | No other limit. |
  | `b` | `&mut [T]` | U_b | the right-hand side, at least `n` values. | It holds `x` when the function returns. |

- **Result:** `Result<(), Error<T>>`. The answer `x` in `b`. `b` gets `x`, in the unit U_b/U_A.
- **Errors:**

  - An input is not valid (`InvalidInput`): `n` is 0, a storage is too short, a pivot is out of its band.
  - A diagonal number is 0 (`SingularMatrix`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{band_lu_factor, band_lu_solve};
  let mut ab = [
      0.0, 0.0, 2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0, 0.0,
  ];
  let mut pivots = [0usize; 3];
  band_lu_factor(&mut ab, 3, 1, 1, &mut pivots).unwrap();
  let mut b = [1.0, 0.0, 1.0];
  band_lu_solve(&ab, 3, 1, 1, &pivots, &mut b).unwrap();
  println!("x = {:.3} {:.3} {:.3}", b[0], b[1], b[2]);
  ```

  ```text
  x = 1.000 1.000 1.000
  ```
- **Method:** It applies the row swaps and solves forward and then backward inside the band.

### `band_lu_det`

- **In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

- **Call:**

  ```rust,ignore
  pub fn band_lu_det<T: Float>(
      ab: &[T],
      n: usize,
      kl: usize,
      ku: usize,
      pivots: &[usize],
  ) -> Result<T, Error<T>>
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ab` | `&[T]` | U_A | the factors of `band_lu_factor`. | No other limit. |
  | `n` | `usize` | none | the size of the matrix. | At least 1. |
  | `kl` | `usize` | none | the number of diagonals below and above the main diagonal. | No other limit. |
  | `ku` | `usize` | none | the number of diagonals below and above the main diagonal. | No other limit. |
  | `pivots` | `&[usize]` | none | the pivots of `band_lu_factor`. | No other limit. |

- **Result:** `Result<T, Error<T>>`. The determinant. U_A to the power `n`.
- **Errors:**

  - `n` is 0, a storage is too short or a pivot is out of its band (`InvalidInput`).
  - To correct an error, fix the input that the error names. See [Errors](#errors).
- **Example:**

  ```rust
  use ricemath_ode::{band_lu_det, band_lu_factor};
  let mut ab = [
      0.0, 0.0, 2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0, 0.0,
  ];
  let mut pivots = [0usize; 3];
  band_lu_factor(&mut ab, 3, 1, 1, &mut pivots).unwrap();
  println!(
      "determinant: {:.3}",
      band_lu_det(&ab, 3, 1, 1, &pivots).unwrap()
  );
  ```

  ```text
  determinant: 4.000
  ```
- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

## Errors

A fallible function returns `Error<T>`. The enum is non-exhaustive, so add a fallback arm when you match it:

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { name, reason }` | A checked input fails: nonfinite times or state, empty state, short buffers, invalid options or dimensions. The first failed check names its argument. | Fix the input that `name` gives. The rustdoc of each function lists the exact checks. |
| `StepSizeTooSmall { t, h }` | An adaptive driver cannot continue at its time resolution: `h <= 16 * EPSILON * abs(t)`. | Check that `f` is smooth. Loosen the tolerances, or use a stiff method. |
| `TooManySteps { t }` | An adaptive driver reaches `max_steps` attempted steps before it finishes. | Raise `max_steps`, loosen the tolerances, or use a stiff method. |
| `NonFiniteValue { t }` | An adaptive driver receives a nonfinite initial derivative. Later nonfinite trial steps are rejected and reduced. | Check `f` and the start state. |
| `SingularMatrix { column }` | `lu_factor`, `rosenbrock23_step` or `rosenbrock23` meets a zero pivot. `lu_solve` needs factors from a successful `lu_factor` call. | Check the matrix or the Jacobian. A column with only zeros has no solution. |

Rules for the inputs:

- Use finite times and a finite state that is not empty. Explicit adaptive methods need an embedded error estimate.
- `rtol` and `atol` must be finite and not negative, and their sum must be positive.
- The defaults are `rtol = 1e-3`, `atol = 1e-6`, automatic `first_step = 0`, unlimited `max_step` and `max_steps = 100000`.
- A specified `first_step` must be finite and not negative. `max_step` must be positive (infinity is permitted).
- A step is accepted when the RMS scaled local error is at most one.
- A scalar absolute tolerance applies to all components. Rescale a state with mixed units when necessary.
- Backward integration is supported. Equal solve endpoints do not change the state.
- `error_norm`, `hermite` and the work-length helpers return no `Result`.
- Give `error_norm` state slices that are at least as long as `err`.
- Give `hermite` endpoint and derivative slices of the same length, and sufficient output space.
- For Rosenbrock methods, the Jacobian callback writes `dfdy[i,j]` in units `U_y_i/(U_t*U_y_j)` and `dfdt[i]` in `U_y_i/U_t^2`. You can write the derivatives yourself, or use `rosenbrock23_fd` and `fd_jacobian` for a finite-difference Jacobian.

## Number types

The state selects `f32` or `f64`, for example `[1.0_f32]` or `[1.0_f64]`. All functions are generic over the sealed trait `Float`, which only `f32` and `f64` implement.
Times, tolerances and the state all use the same type `T`. Counts use `u32` or `usize`.
All transcendental operations go through `libm`, so the results are bit-identical on every platform.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-ode/blob/main/docs/validation-report.json) has 44 records for `f32` and `f64`.
It has 3,062 comparison rows, and 90 of them are rows that expect an error.

- Reference values from the mpmath library at 70 digits.
- Independent formulas, where they are available.
- 1,672 comparisons with scipy and numpy. Adaptive scipy values are coarse checks, not identical solver paths.
- Checks of properties and input errors, with 396 step-count rows from a float mirror of the methods.

These counts are rows, not unique problems.
The `worst` value of each record is its largest normalized error against the mpmath values. The largest `worst` value in the report is 1286, for `rosenbrock23` in `f64`.
A normalized value is not an absolute error and it is not a global accuracy guarantee. Each comparison row has its own bound.

## Sources

- The Runge-Kutta pairs are the published methods of Bogacki and Shampine (`BS23`), Dormand and Prince (`DOPRI5`), Fehlberg (`RKF45`) and Cash and Karp (`CASH_KARP`). `RK4` is the classical method of Kutta.
- The stiff method is the Rosenbrock 2(3) pair of Shampine and Reichelt.
- Step control and Hermite interpolation follow Hairer, Norsett and Wanner. The linear solver is Gaussian elimination with partial pivoting, as in Golub and Van Loan.
- The code is written new from the mathematics. Nobody read or copied upstream solver code.
- mpmath, numpy and scipy supply reference values only. See [NOTICE](https://github.com/ricemath/ricemath-ode/blob/main/NOTICE).

[PROVENANCE.md](https://github.com/ricemath/ricemath-ode/blob/main/PROVENANCE.md) has the details and the citation table with its "Read" column.

## Batch calls (Rust only)

### `error_norm_batch`

**In plain words:** Computes one error norm for each lane with the same result as a separate scalar call.

**Inputs:** Slices of error vectors, start states, end states, absolute tolerances and relative tolerances, plus an output slice. All outer lengths must equal the number of error vectors. Inner vectors follow `error_norm`.

**Result:** Each output lane has the bits of `error_norm` for that lane. An empty batch succeeds.

**It fails when:** An outer length differs. `BatchError` gives the argument name, expected length and found length. No output changes on this error. Invalid numerical inputs keep the scalar behavior.

**Method:** Scalar calls in groups of at most 64 lanes. No allocation.

### `hermite_batch`

**In plain words:** Samples one accepted step per lane with the same result as a separate scalar call.

**Inputs:** A slice of accepted steps, a slice of sample times and a slice of output slices. All outer lengths must equal the number of steps. Inner vectors follow `hermite`.

**Result:** Each output lane has the bits of `hermite` for that lane. Unwritten inner components stay unchanged. An empty batch succeeds.

**It fails when:** An outer length differs. `BatchError` gives the argument name, expected length and found length. No output changes on this error. Equal step times keep the scalar behavior.

**Method:** Scalar calls in groups of at most 64 lanes. No allocation.

### `batch_kernel`

**In plain words:** Tells you which implementation runs the batch calls.

**Inputs:** None.

**Result:** The string `scalar`.

**It fails when:** It cannot fail.

**Method:** Returns the implementation name.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md) has the full list.

- **Unreleased:** a plain-language page for every function, [docs/pages/functions.md](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/functions.md). You can use it today.
- **0.1.1 (2026-12-08):** the version number of the crate is now 0.1.1, the same number as the Python and JavaScript packages.
- **0.1.0 (2026-12-08):** first release of `ricemath-ode` on crates.io.
  - Solvers for `f32` and `f64` that use no extra memory by themselves. You give the work space. The crate works with `no_std`, uses `libm` as its only dependency, and has no unsafe code.
  - Shared items: `Float`, `Error`, `Options`, `Stats`, `Accepted`, `Event`, `Tableau`, `VERSION`, `work_len` and `rosenbrock23_work_len`.
  - Adaptive solvers: `BS23`, `DOPRI5`, `RKF45`, `CASH_KARP`, `step`, `solve`, `solve_with`, `error_norm` and `initial_step`.
  - Fixed-step solvers: `RK4` and `solve_fixed`.
  - Output between steps and events: `hermite`, `solve_dense` and `solve_event`.
  - Stiff problems: `rosenbrock23_step` and `rosenbrock23`, with a Jacobian that you give.
  - Linear equations: `lu_factor` and `lu_solve` with row swaps.
  - A validation report of 44 measured groups.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
