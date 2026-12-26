# ricemath-ode for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

This library solves differential equations. You give it a rule that says how fast your values change, and the values at the start. It gives you the values at a later time. The [source folder](https://github.com/ricemath/ricemath-ode/tree/main/r) holds the package.

## Install

You need R, a C compiler and Rust (`cargo`). The package is not on CRAN. Get the source and build it from the top folder of the source:

```sh
git clone https://github.com/ricemath/ricemath-ode
cd ricemath-ode
cargo build --release -p ricemath-ode-capi
R CMD INSTALL --preclean r
```

## Example

```r
library(ricemathode)

oscillator <- function(t, y) c(y[2], -y[1])
options <- ode_options(rtol = 1e-8, atol = 1e-10)
result <- ode_solve(oscillator, 0, 10, c(1, 0), options = options)
cat(sprintf("%.15g", result$y), "\n")
print(result$stats[c("accepted", "rejected", "evaluations")])
```

Output:

```text
-0.839071517801335 0.544021105799963 
   accepted    rejected evaluations 
        126           9         812 
```

## Read an error

A call that fails stops with an R error of the class `ricemath_ode_error`. The R session goes on. The error holds `status` (the kind of error as a number), `kind` (its name), `field` (the name of the wrong input, or empty) and `reason`.

```r
result <- tryCatch(
  ode_solve(oscillator, 0, 10, c(1, 0), method = "rk4"),
  ricemath_ode_error = function(e) cat(e$status, e$kind, e$field, "\n")
)
```

Output:

```text
1 invalid_input tableau 
```

The kinds are: 1 invalid input, 2 step size too small, 3 too many steps, 4 non-finite value, 5 singular matrix, 6 null pointer, 7 caught panic, 8 unknown error. If your own function stops with an error, you get your own error.

## Common inputs

- `f`: your function `f(t, y)`. It returns the rate of change of each value of `y`.
- `t0`, `t1`: start time and end time, in your unit of time.
- `y`: the start values, a numeric vector, in your own units.
- `method`: a name: `"dopri5"`, `"bs23"`, `"rkf45"`, `"cash_karp"`, `"rk4"`, `"euler"`, `"midpoint"`, `"heun"`, `"ralston"`, `"ssprk3"` or `"rk38"`.
- `options`: made with `ode_options()`: `rtol` (no unit), `atol` (unit of `y`), `first_step` and `max_step` (unit of time) and `max_steps` (a count).
- `single`: `TRUE` computes in single precision.

Most solvers return a list with `y` and `stats` (counts of steps and of calls).

## Solve a problem with an adaptive step

### solve

**In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

Call: `ode_solve(f, t0, t1, y, method, options)`. Result: `y` at `t1`, and `stats`.

### solve_with

**In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

Call: `ode_solve_with(f, t0, t1, y, observe)`. `observe(step)` gets a list with `t0`, `t1`, `y0`, `y1`, `f0` and `f1`. Return `TRUE` to stop. Result: `y` and `stats`.

### work_len

**In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

Call: `ode_work_len(stages, n)`. Both inputs are counts. Result: a count of numbers. R makes the work space for you.

### step

**In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

Call: `ode_step(f, t, h, y, method)`, where `h` is the step size in your unit of time. Result: the new state `y` and the error estimate `err`.

### error_norm

**In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

Call: `ode_error_norm(err, y0, y1, atol, rtol)`. `err`, `y0`, `y1` and `atol` are in the unit of the state. Result: one number with no unit.

### initial_step

**In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

Call: `ode_initial_step(f, t0, t1, y, q)`, where `q` is the order of the step size rule. Result: a step size in your unit of time.

## Sample the path and measure it

### solve_dense

**In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

Call: `ode_solve_dense(f, t0, y, t_out)`. `t_out` holds times. Result: `y_out`, one row for each time, and `y` and `stats`.

### hermite

**In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

Call: `ode_hermite(step, t)`, where `t` is a time inside the step. Result: the state at `t`.

### solve_integral

**In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

Call: `ode_solve_integral(f, t0, t1, y)`. Result: `y`, `stats` and `integral` (unit of the state times unit of time).

## Stop at an event

### solve_event

**In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

Call: `ode_solve_event(f, g, t0, t1, y)`. `g(t, y)` returns one number. Result: `y`, `stats` and `event` with `found` and the time `t`.

### solve_event_dir

**In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

Call: `ode_solve_event_dir(f, g, t0, t1, y, direction)`. `direction` is 1 (rising), -1 (falling) or 0 (both). Result: as for `ode_solve_event`.

## Fixed steps

### solve_fixed

**In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

Call: `ode_solve_fixed(f, t0, t1, y, steps, method)`. `steps` is a count. Result: `y` and `stats`.

### solve_fixed_richardson

**In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

Call: `ode_solve_fixed_richardson(f, t0, t1, y, steps, method)`. Result: `y`, `stats` and `err` (unit of the state).

### richardson_work_len

**In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

Call: `ode_richardson_work_len(stages, n)`. Result: a count of numbers.

## Order 8 with DOP853

New: the method DOP853 (order 8, error estimate of order 5 and 3, dense output of order 7). The R functions are named `ode_` plus the C name without the prefix.
Units: time in the unit of `t`, state in the unit of the state; `rtol` has no unit and `atol` has the unit of the state. A wrong input or a size that is too small gives the error `InvalidInput` (see Errors). An error in your callback stops the call and is returned as an error; it does not cross the C call.

- `ode_dop853_step(f, t, h, y)` gives `y`, `err5`, `err3` and `k`; `ode_dop853_error_norm(err5, err3, y0, y1, atol, rtol)`; `ode_dop853_dense_prepare(f, t, h, y, y_new, k)` gives the 7 * n coefficients; `ode_dop853_dense_eval(t0, h, y0, rc, t)`; `ode_dop853_solve(f, t0, t1, y, options)`; `ode_dop853_solve_dense(f, t0, y, t_out, options)`; `ode_dop853_solve_event(f, g, t0, t1, y, options)`. Each has the argument `single = TRUE` for single precision. The work space is made for you, so there is no `work_len` argument.

Example (a decay `y' = -y`, `rtol` 1e-10, `atol` 1e-12, from 0 to 1):

```r
library(ricemathode)
out <- ode_dop853_solve(function(t, y) -y, 0, 1, 1, ode_options(rtol = 1e-10, atol = 1e-12))
print(round(out$y, 6))
```

```text
[1] 0.367879
```

The exact value is exp(-1) = 0.367879441171. The values come from the C library and the reference file `tests/data/dop853.tsv` (tolerance 1e-11, as the Rust test).

## Stiff problems

For these, `jac(t, y)` returns `list(J, dfdt)`: the matrix of rates of `f` with respect to `y`, and the rate of `f` with respect to time.

### rosenbrock23

**In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

Call: `ode_rosenbrock23(f, jac, t0, t1, y)`. Result: `y` and `stats`.

### rosenbrock23_fd

**In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

Call: `ode_rosenbrock23_fd(f, t0, t1, y)`. Result: `y` and `stats`.

### radau5, radau5_fd, radau5_mass and radau5_mass_fd

**In plain words:** Follow a stiff system with the Radau IIA method of order 5. Use them for strict tolerances. `radau5` needs the Jacobian: `jac(t, y)` returns the n by n matrix. `radau5_fd` estimates the Jacobian. `radau5_mass` and `radau5_mass_fd` solve `M y' = f(t, y)` with a mass matrix `M`.

Calls: `ode_radau5(f, jac, t0, t1, y)`, `ode_radau5_fd(f, t0, t1, y)`, `ode_radau5_mass(f, jac, mass, t0, t1, y)`, `ode_radau5_mass_fd(f, mass, t0, t1, y)`. Result: `y` and `stats`. `ode_radau5_interp(theta, y0, z)` gives the value inside a step. `ode_radau5_work_len(n)` and `ode_radau5_fd_work_len(n)` give the work size; the R functions make the work space for you.

### bdf, bdf_fd, bdf_band and bdf_fixed

**In plain words:** Follow a stiff system with a BDF method of order 1 to 5. `bdf` needs the Jacobian. `bdf_fd` estimates it. `bdf_band` takes the number of lower and upper diagonals `kl` and `ku` of the Jacobian. `bdf_fixed` makes fixed steps from a history of `order + 1` values (a diagnostic).

Calls: `ode_bdf(f, jac, t0, t1, y)`, `ode_bdf_fd(f, t0, t1, y)`, `ode_bdf_band(f, jac, kl, ku, t0, t1, y)`, `ode_bdf_fixed(f, jac, order, steps, t0, h, hist, y)`. `ode_bdf_interp(s, order, d, n)` gives the value inside a step. `ode_bdf_work_len(n)`, `ode_bdf_fd_work_len(n)` and `ode_bdf_band_work_len(n, kl, ku)` give the work size.

R does not offer `radau5_tableau`, `radau5_observe`, `bdf_observe` (constants and per-step callbacks with native arrays; use the C library) and `dop853_work_len` (the DOP853 functions make the work space). The tests `r/tests/testthat/test-stiff.R` replay `tests/data/radau5.tsv` and `tests/data/bdf_reference.tab`.

### dae, dae_fd, dae_band, dae_differential and the consistent start

**In plain words:** Follow an implicit equation `F(t, y, y') = 0` of index 1 from `t0` to `t1`. Algebraic constraints are allowed. `dae` needs the Jacobian. `dae_fd` estimates it. `dae_band` takes the diagonals `kl` and `ku`. `dae_differential` leaves the algebraic variables out of the error test: `differential` has one flag per variable. `dae_consistent_start` and `dae_consistent_start_fd` repair the start values `y` and `yp` first.

Calls: `ode_dae(residual, jac, t0, t1, y, yp)`, `ode_dae_fd(residual, t0, t1, y, yp)`, `ode_dae_band(residual, jac, kl, ku, t0, t1, y, yp)`, `ode_dae_differential(residual, jac, differential, t0, t1, y, yp)`, `ode_dae_consistent_start(residual, jac, t0, y, yp, differential)` and `ode_dae_consistent_start_fd(residual, t0, y, yp, differential)`. Each takes `options` and `single` at the end. `ode_dae_work_len(n)`, `ode_dae_fd_work_len(n)`, `ode_dae_band_work_len(n, kl, ku)`, `ode_dae_consistent_start_work_len(n)` and `ode_dae_consistent_start_fd_work_len(n)` give the work size.

Inputs: `residual(t, y, yp)` returns `n` values of `F`. `jac(t, y, yp, c)` returns `dF/dy + c dF/dyp`: a matrix, or a vector row by row (band layout for `dae_band`). `y` and `yp` hold the start values, and they must satisfy `F = 0`. Result: a list with `y` and `yp` at `t1` (the repaired values for the start functions) and `stats`. Errors: a bad input, a singular start matrix or a step that gets too small is an R error; an R error in a callback is raised again after the C call.

Example (the output is `0.3678794` `0.7357589`; the test `r/tests/testthat/test-dae.R` checks this kind of call):

```r
res <- function(t, y, yp) c(yp[1] + y[1], y[2] - 2 * y[1])
jac <- function(t, y, yp, cc) c(1 + cc, 0, -2, 1)
r <- ode_dae(res, jac, 0, 1, c(1, 2), c(-1, -2), ode_options(rtol = 1e-8, atol = 1e-10))
print(r$y)
```

R does not offer `dae_observe` (a per-step callback with native history arrays; use the C library). The test replays `tests/data/dae_reference.tab`.

### rosenbrock23_step

**In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

Call: `ode_rosenbrock23_step(f, jac, t, h, y)`. Result: the new state `y` and the error estimate `err`.

### rosenbrock23_work_len

**In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

Call: `ode_rosenbrock23_work_len(n)`. Result: a count of numbers.

### rosenbrock23_fd_work_len

**In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

Call: `ode_rosenbrock23_fd_work_len(n)`. Result: a count of numbers.

### fd_jacobian

**In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

Call: `ode_fd_jacobian(f, t, y)`. Result: the matrix `dfdy` and the vector `dfdt`.

## Linear equations

A square matrix is a normal R matrix. Numbers in `pivots` start at 1.

### lu_factor

**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

Call: `ode_lu_factor(a)`. Result: the factors `a` and the `pivots`.

### lu_solve

**In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

Call: `ode_lu_solve(a, pivots, b)` with the factors. Result: `x`.

### lu_solve_transpose

**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

Call: `ode_lu_solve_transpose(a, pivots, b)`. Result: `x`.

### lu_det

**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

Call: `ode_lu_det(a, pivots)`. Result: one number.

### matrix_norm1

**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

Call: `ode_matrix_norm1(a)` with the original matrix. Result: one number.

### lu_rcond1

**In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

Call: `ode_lu_rcond1(a, pivots, anorm)` with the factors and the result of `ode_matrix_norm1`. Result: a number from 0 to 1.

## Band matrices

A band matrix is a plain vector in the band storage of the C library. `kl` and `ku` are the counts of diagonals below and above the main one.

### band_len

**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

Call: `ode_band_len(n, kl, ku)`. Result: a count of numbers.

### band_lu_factor

**In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

Call: `ode_band_lu_factor(ab, n, kl, ku)`. Result: the factors `ab` and the `pivots`.

### band_lu_solve

**In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

Call: `ode_band_lu_solve(ab, n, kl, ku, pivots, b)`. Result: `x`.

### band_lu_det

**In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

Call: `ode_band_lu_det(ab, n, kl, ku, pivots)`. Result: one number.

Not in this language: error_norm_batch, hermite_batch, batch_kernel

## Release notes

- 0.1.1: first version of the R package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Radau IIA and BDF functions (not in R yet)

R does not offer the Radau IIA and BDF functions yet. The C library has them, for `double` and `float`. A R call is planned for a later release.

- `rm_ode_bdf` and its `_f32` form: not offered in R yet.
- `rm_ode_bdf_band` and its `_f32` form: not offered in R yet.
- `rm_ode_bdf_band_work_len` and its `_f32` form: not offered in R yet.
- `rm_ode_bdf_fd` and its `_f32` form: not offered in R yet.
- `rm_ode_bdf_fd_work_len` and its `_f32` form: not offered in R yet.
- `rm_ode_bdf_fixed` and its `_f32` form: not offered in R yet.
- `rm_ode_bdf_interp` and its `_f32` form: not offered in R yet.
- `rm_ode_bdf_observe` and its `_f32` form: not offered in R yet.
- `rm_ode_bdf_work_len` and its `_f32` form: not offered in R yet.
- `rm_ode_radau5` and its `_f32` form: not offered in R yet.
- `rm_ode_radau5_fd` and its `_f32` form: not offered in R yet.
- `rm_ode_radau5_fd_work_len` and its `_f32` form: not offered in R yet.
- `rm_ode_radau5_interp` and its `_f32` form: not offered in R yet.
- `rm_ode_radau5_mass` and its `_f32` form: not offered in R yet.
- `rm_ode_radau5_mass_fd` and its `_f32` form: not offered in R yet.
- `rm_ode_radau5_observe` and its `_f32` form: not offered in R yet.
- `rm_ode_radau5_tableau` and its `_f32` form: not offered in R yet.
- `rm_ode_radau5_work_len` and its `_f32` form: not offered in R yet.
