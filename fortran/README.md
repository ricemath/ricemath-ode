# ricemath-ode for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ode/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ode/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ode/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ode/blob/main/vb/README.md)

This library solves differential equations. You give it a rule that says how fast your values change, and the values at the start. It gives you the values at a later time. The [source folder](https://github.com/ricemath/ricemath-ode/tree/main/fortran) holds the package.

## Install

You need `gfortran`, `fpm` and Rust (`cargo`). Get the source and build the C library from the top folder of the source:

```sh
git clone https://github.com/ricemath/ricemath-ode
cd ricemath-ode
cargo build --release -p ricemath-ode-capi
cd fortran
fpm build --link-flag "-L../target/release -l:libricemath_ode_capi.a -ldl -lpthread -lm"
```

Then add the package to the `fpm.toml` of your own program and use the module `ricemath_ode`.

## Example

```fortran
module decay_rhs
  use, intrinsic :: iso_c_binding
  implicit none
contains
  !> The rule y' = -y.
  subroutine decay(t, y, dy, n, ctx) bind(c)
    real(c_double), value :: t
    real(c_double), intent(in) :: y(*)
    real(c_double), intent(out) :: dy(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    dy(1) = -y(1)
  end subroutine decay
end module decay_rhs

program example
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use decay_rhs
  use ricemath_ode
  implicit none
  type(ode_options) :: opts
  type(ode_stats) :: stats
  real(c_double) :: y(1)
  integer :: status

  status = ode_default_options(opts)
  opts%rtol = 1.0e-8_c_double
  opts%atol = 1.0e-10_c_double
  y(1) = 1.0_c_double
  status = ode_solve(ODE_METHOD_DOPRI5, decay, c_null_ptr, 0.0_c_double, 1.0_c_double, y, opts, stats)
  if (status /= ODE_OK) then
    print '(2a)', 'error: ', ode_error_name(status)
    stop 1
  end if
  print '(a,f10.6)', 'y(1) = ', y(1)

  y(1) = 1.0_c_double
  status = ode_solve(ODE_METHOD_DOPRI5, decay, c_null_ptr, 0.0_c_double, &
                     ieee_value(1.0_c_double, ieee_positive_inf), y, opts, stats)
  print '(2a)', 'error: ', ode_error_name(status)
end program example
```

Output:

```text
y(1) =   0.367879
error: invalid_input
```

## Read an error

Each function returns a status as an integer. `ODE_OK` (0) means that all went well. Any other value is an error, and your program goes on. Call `ode_error_name(status)` to get the name of the kind of error, for example `invalid_input`. The kinds are: 1 invalid input, 2 step size too small, 3 too many steps, 4 non-finite value, 5 singular matrix, 6 null pointer, 7 caught panic, 8 unknown error.

## Common inputs

- `method`: one of the constants `ODE_METHOD_DOPRI5` and the other `ODE_METHOD_` names of the module.
- `f`: your subroutine, with the interface `ode_rhs(t, y, dy, n, ctx)`. It writes the rate of change of each value of `y` into `dy`.
- `t0`, `t1`: start time and end time, in your unit of time.
- `y`: the start values, in your own units. The call replaces them with the values at `t1`.
- `options`: a value of `ode_options`, filled by `ode_default_options`: `rtol` (no unit), `atol` (unit of `y`), `first_step` and `max_step` (unit of time) and `max_steps` (a count).
- `stats`: a value of `ode_stats` with the counts of steps and of calls.

## Functions

### solve

**In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

Call: `status = ode_solve(method, f, ctx, t0, t1, y, options, stats)`. Result: `y` at `t1`, and `stats`.

### solve_fixed

**In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

Call: `status = ode_solve_fixed(method, f, ctx, t0, t1, steps, y, stats)`. `steps` is a count. Result: `y` at `t1`, and `stats`.

### work_len

**In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

Call: `status = ode_work_len(method, n, length)`. Both inputs are counts. Result: `length`, a count of numbers. The module makes the work space for you.

### error_norm

**In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

Call: `status = ode_error_norm(err, y0, y1, atol, rtol, norm)`. `err`, `y0`, `y1` and `atol` are in the unit of the state. Result: `norm`, one number with no unit.

### lu_factor

**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

Call: `status = ode_lu_factor(a, n, pivots)`. `a` holds the n by n table row by row, and the call replaces it with the two parts. `pivots` holds n counts. Result: `a` and `pivots`.

### lu_solve

**In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

Call: `status = ode_lu_solve(a, n, pivots, b)`. `b` holds the right side, and the call replaces it with `x`.

### lu_det

**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

Call: `status = ode_lu_det(a, n, pivots, det)`. Result: `det`, one number.

### matrix_norm1

**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

Call: `status = ode_matrix_norm1(a, n, norm)`. `a` holds the n by n table row by row, in any unit. Result: `norm`, in the unit of `a`. Error: `ODE_INVALID_INPUT` when `n` is 0 or `a` is too short.

### lu_rcond1

**In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

Call: `status = ode_lu_rcond1(a, n, pivots, anorm, rcond)`. `a` and `pivots` come from `lu_factor`. `anorm` is the result of `matrix_norm1` for the original matrix (not negative, not infinite). Result: `rcond`, one number with no unit, from 0 to 1. Errors: `ODE_INVALID_INPUT` (for example a negative `anorm`) and `ODE_SINGULAR_MATRIX`.

### lu_solve_transpose

**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

Call: `status = ode_lu_solve_transpose(a, n, pivots, b)`. `b` holds the right side and the call replaces it with `x`. Errors: `ODE_INVALID_INPUT` and `ODE_SINGULAR_MATRIX`.

### band_lu_factor

**In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

Call: `status = ode_band_lu_factor(ab, n, kl, ku, pivots)`. `kl` and `ku` are the numbers of lower and upper diagonals. `ab` has `n * (2 kl + ku + 1)` numbers: the entry of row `i` and column `j` (counted from 1) is at `ab(kl + ku + i - j + (j - 1) * (2 kl + ku + 1) + 1)`. `pivots` holds n counts. Errors: `ODE_INVALID_INPUT` and `ODE_SINGULAR_MATRIX`.

### band_lu_solve

**In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

Call: `status = ode_band_lu_solve(ab, n, kl, ku, pivots, b)`. `b` holds the right side and the call replaces it with `x`.

### band_lu_det

**In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

Call: `status = ode_band_lu_det(ab, n, kl, ku, pivots, det)`. Result: `det`, one number.

Example for the new linear algebra calls (`A = [4 1; 2 3]`, `b = [1 2]`; the output is real):

```fortran
status = ode_matrix_norm1(a, 2, norm)             ! norm 6.0
status = ode_lu_factor(a, 2, piv)
status = ode_lu_rcond1(a, 2, piv, norm, rc)       ! rcond 0.3333
status = ode_lu_solve_transpose(a, 2, piv, b)     ! x = -0.1 and 0.7
```

```text
status 0 norm 6.0
status 0
status 0 rcond .3333
status 0 x -.1000 .7000
```

### dop853 calls

New: `ode_dop853_solve`, `ode_dop853_step`, `ode_dop853_error_norm`, `ode_dop853_dense_prepare`, `ode_dop853_dense_eval`. The first argument of the calls with a rule is the rule `f(t, y, dy, n, ctx)` (as for `ode_solve`); each gives a status (0 is good). No state is global; an error in a call comes back as a status.

- `status = ode_dop853_solve(f, ctx, t0, t1, y, options, stats)`: `y` holds the start and gets the end; the work space (26 times `n`) is made in the call. `stats` is the record of counts.
- `status = ode_dop853_step(f, ctx, t, h, y, k, y_new, err5, err3)`: `k` has 16 times `n` numbers and `k(1:n)` holds `f(t, y)` on entry. Result: `y_new`, `err5`, `err3`.
- `status = ode_dop853_error_norm(err5, err3, y0, y1, atol, rtol, norm)`: `norm` below 1 means the step is accepted. Sizes that differ give `ODE_INVALID_INPUT`.
- `status = ode_dop853_dense_prepare(f, ctx, t, h, y, y_new, k, rc)` and `status = ode_dop853_dense_eval(t0, h, y0, rc, t, out)`: `rc` has 7 times `n` numbers; `out` gets the state at `t` in the step.

Checked in `fortran/test/test_ode.f90`: `ode_dop853_solve` on `y' = -y` agrees with the six decay rows of `tests/data/dop853.tsv` within `1e-10` (options `rtol = 1e-13`, `atol = 1e-15`); one step of 0.1 gives `exp(-0.1)` and the dense value at 0.05 gives `exp(-0.05)` within `1e-10`. A NaN step, a negative `rtol` and sizes that differ give a status other than 0.

Also new: `ode_dop853_solve_dense` and `ode_dop853_solve_event`.

- `status = ode_dop853_solve_dense(f, ctx, t0, y, t_out, y_out, options, stats)`: `y` holds the start at `t0`. `t_out` has the times (rising); `y_out` gets `n` values for each time.
- `status = ode_dop853_solve_event(f, g, ctx, t0, t1, y, options, event)`: `g(t, y, n, ctx)` gives the event value. `event` is the record `ode_event`: `found` is 1 when `g` crosses 0, and `t` is the time of the crossing.

Checked in `fortran/test/test_ode.f90`: the dense values on `y' = -y` agree with `exp(-t)` within `1e-9`, and the event time is `ln 2` within `1e-8`. A short `y_out` and a negative `rtol` give a status other than 0.

### fd_jacobian

**In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

Call: `status = ode_fd_jacobian(f, ctx, t, y, f0, jy, jt)`. `f0` is `f(t, y)`. `jy` gets the `n` by `n` Jacobian row by row, and `jt` gets `df/dt`.

### hermite

**In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

Call: `status = ode_hermite(t0, t1, y0, y1, f0, f1, t, out)`. `out` gets the cubic Hermite value at `t` in the step from `t0` to `t1`. The four arrays must have the same size, else the status is `ODE_INVALID_INPUT`.

### rosenbrock23_step

**In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

Call: `status = ode_rosenbrock23_step(f, jac, ctx, t, h, y, out)`. `jac(t, y, dfdy, dfdt, n, ctx)` has the interface `ode_jac_dt`. `out` has `2 n` numbers: the new state, then the error estimate.

### rosenbrock23_fd

**In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

Call: `status = ode_rosenbrock23_fd(f, ctx, t0, t1, y, options, stats)`. `y` holds the start and gets the end.

### solve_event

**In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

Call: `status = ode_solve_event(method, f, g, ctx, t0, t1, y, options, event)`. `method` is one of the explicit methods `ODE_METHOD_*`. `found` of `event` is 1 when `g` changes sign, and `t` is the time.

### solve_fixed_richardson

**In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

Call: `status = ode_solve_fixed_richardson(method, f, ctx, t0, t1, steps, y, err, stats)`. `y` gets the improved end state and `err` the error estimate, `n` numbers each.

Checked in `fortran/test/test_extra.f90`: `ode_fd_jacobian` replays the oscillator and logistic rows of `tests/data/fd_jacobian.tsv`, and `ode_solve_fixed_richardson` replays all valid rows of `tests/data/fixed_richardson.tsv` (both read in place) at the bound of each row. The step, the stiff solver and the event time agree with `exp` and `ln 2`. Zero steps, a wrong array size, a NaN time and an empty state give a status other than 0.

### band_len

**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

Call: `status = ode_band_len(n, kl, ku, length)`. Returns the number of real values in a band matrix. Negative dimensions and a result too large for a Fortran integer give `ODE_INVALID_INPUT`.

### dop853_work_len

**In plain words:** Tells you how much work space the DOP853 functions need.

Call: `status = ode_dop853_work_len(n, length)`. Returns the number of real values needed by DOP853. A negative dimension or a result too large for a Fortran integer gives `ODE_INVALID_INPUT`.

### initial_step

**In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

Call: `status = ode_initial_step(f, ctx, t0, t1, y, f0, q, options, h)`. `f0` holds `f(t0, y)` and has the same size as `y`. `q` is the nonnegative error-estimate order. Returns a positive step length `h`, including for backward integration.

### radau5_tableau

**In plain words:** Gives the nodes and the matrix of the method, derived from the definition.

Call: `status = ode_radau5_tableau(c, a)`. `c` has at least three entries and `a` at least nine. Returns the nodes and matrix, with `a` in row-major order. A shorter array gives `ODE_INVALID_INPUT`.

### rosenbrock23

**In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

Call: `status = ode_rosenbrock23(f, jac, ctx, t0, t1, y, options, stats)`. `jac` has the `ode_jac_dt` interface and writes both the state Jacobian and the time derivative. The call replaces `y` with the final state.

### solve_with

**In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

Call: `status = ode_solve_with(method, f, observe, ctx, t0, t1, y, options, stats)`. `observe(step, ctx)` is a `bind(c)` function with the `ode_observer` interface. It takes an `ode_accepted` record by reference and returns `integer(c_int32_t)`: zero continues, any other value stops after that accepted step. The record holds `t0`, `t1`, `n` and C pointers `y0`, `y1`, `f0`, `f1`; use `c_f_pointer` to read `n` values. `y` holds the state at the stop.

### solve_integral

**In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

Call: `status = ode_solve_integral(method, f, ctx, t0, t1, y, integral, options, stats)`. `integral` has at least `size(y)` entries and gets the time integral of each state component. `y` gets the final state. The integral is signed for backward integration, and zero when `t0 == t1`.

### solve_event_dir

**In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

Call: `status = ode_solve_event_dir(method, f, g, ctx, t0, t1, y, options, direction, event)`. `direction` is -1 for a falling crossing, 0 for either direction, or 1 for a rising crossing along the integration direction. Other values give `ODE_INVALID_INPUT`. `event%found` says whether a crossing was found; `event%t` and `y` hold the stop time and state.

### bdf_observe

**In plain words:** The same as `bdf`, and it tells you about each accepted step so that you can sample the path.

Call: `status = ode_bdf_observe(f, jac, observe, ctx, t0, t1, y, options, stats)`. Uses the `ode_bdf_observer` callback described below and the same `ode_jacobian` interface as `ode_bdf`.

### dae_observe

**In plain words:** The same as `dae`, and calls `obs(t0, t1, order, d)` for each accepted step.

Call: `status = ode_dae_observe(f, jac, observe, ctx, t0, t1, y, yp, options, stats)`. Uses the `ode_bdf_observer` callback described below. `f` and `jac` use `ode_residual` and `ode_dae_jacobian`, as for `ode_dae`. `y` and `yp` must have the same size.

### radau5_observe

**In plain words:** Like `radau5`, and tells your function about each accepted step so that you can read the solution between the steps.

Call: `status = ode_radau5_observe(f, jac, observe, ctx, t0, t1, y, options, stats)`. Uses the `ode_radau_observer` callback described below and the same `ode_jacobian` interface as `ode_radau5`.

### Observer callbacks

All callback procedures use `bind(c)`. The same `ctx` pointer goes to the rule, the Jacobian and the observer. The library stores no callback state. Callback arrays and the pointers of `ode_accepted` are borrowed: read or copy them during the call, and do not keep the pointers.

- `ode_radau_observer(t0, t1, y0, z, n, ctx)` is a subroutine. Times and `n` are passed by value, with kinds `c_double` and `c_size_t`. The assumed-size arrays `y0` and `z` contain `n` and `3*n` real values. Use `ode_radau5_interp(theta, y0(1:n), z(1:3*n), out)` for the state inside this step; `theta` is 0 at its start and 1 at its end.
- `ode_bdf_observer(t0, t1, order, d, n, ctx)` is a subroutine used by BDF and DAE. Times, `order` and `n` are passed by value. Counts have kind `c_size_t`. `d` has `(order+1)*n` real values. Use `ode_bdf_interp(s, int(order), d(1:(order+1)*n), out)` with `s = 0` at the end and `s = -1` at the start.

All callback real arguments use `real(c_double)`, and `ctx` is `type(c_ptr), value`. The stiff observers report steps and cannot stop a solve.

Checked in `fortran/test/test_gaps.f90`: the length calls and two additional initial-step checks read `tests/data/plain_api.tsv`; the tableau reads `tests/data/radau5.tsv`; the initial step and Rosenbrock solver read their generated decay cases; `solve_with` reads the decay rows of `tests/data/dop853.tsv`; integrals and directed events read `tests/data/solve_integral.tsv` and `tests/data/event_dir.tsv`. The tests include backward integration, invalid dimensions and arrays, overflow, zero spans and an observer stop. The observer runs in `test_ode.f90` and `test_dae.f90` replay the stiff and implicit reference states and check their interpolation tables.

### Other calls

`ode_default_options` gives the default options. `ode_validate_options` checks them. `ode_version` gives the version of the C library as text.

Not in this language: step, batch_kernel, error_norm_batch, hermite_batch, richardson_work_len, rosenbrock23_fd_work_len, rosenbrock23_work_len, solve_dense

## Release notes

- 0.1.1: first version of the Fortran module.

## Implicit equations with algebraic constraints

Fortran has these calls for `double`: `ode_dae`, `ode_dae_fd`, `ode_dae_band`, `ode_dae_differential`, `ode_dae_consistent_start` and `ode_dae_consistent_start_fd`. They solve `F(t, y, y') = 0` of index 1. Each gives a status (0 is good). The module makes the work memory in the call.

- `status = ode_dae(f, jac, ctx, t0, t1, y, yp, options, stats)`: `f(t, y, yp, out, n, ctx)` writes `F`. `jac(t, y, yp, c, out, n, ctx)` writes `dF/dy + c dF/dyp`, row by row. `y` and `yp` hold the start values, which must satisfy `F = 0`, and get the values at `t1`. `ode_dae_fd` has no `jac`.
- `status = ode_dae_band(f, jac, ctx, kl, ku, t0, t1, y, yp, options, stats)`: `jac` writes the band layout of `ode_band_lu_factor`.
- `status = ode_dae_differential(f, jac, differential, ctx, t0, t1, y, yp, options, stats)`: `differential` is a `logical` array; the error test leaves out the variables with `.false.`.
- `status = ode_dae_consistent_start(f, jac, differential, ctx, t0, y, yp, options, stats)` and `ode_dae_consistent_start_fd(f, differential, ctx, t0, y, yp, options, stats)` repair `y` and `yp` at `t0`.

The residual and the Jacobian procedures use the interfaces `ode_residual` and `ode_dae_jacobian` with `bind(c)`. A Fortran procedure has no exception: a residual that writes a NaN gives the status `ODE_NON_FINITE_VALUE`. A wrong length, a negative band width or a negative tolerance gives `ODE_INVALID_INPUT`.

Example: the call `status = ode_dae(diagonal, diagonal_jac, c_null_ptr, 0.0_c_double, 1.0_c_double, y, yp, opts, stats)` with `yp + y = 0`, `y = 1` and `yp = -1` gives `y = exp(-1)`. The test `fortran/test/test_dae.f90` checks it.

Checked in `fortran/test/test_dae.f90`: `ode_dae` and `ode_dae_fd` replay the Robertson rows of `tests/data/dae_reference.tab` (read in place) at the tolerance of the Rust test, and each call has one invalid input.

Not in this language, with the reason:

- The `rm_ode_dae_*work_len` functions are bound but not exported: the module makes the work memory itself.
- The `_f32` forms: this module has `double` only, as for `bdf`.

## Radau IIA and BDF functions

Fortran has these calls for `double`: `ode_radau5`, `ode_radau5_fd`, `ode_radau5_mass`, `ode_radau5_mass_fd`, `ode_radau5_interp`, `ode_bdf`, `ode_bdf_fd`, `ode_bdf_band`, `ode_bdf_fixed` and `ode_bdf_interp`. Each gives a status (0 is good). The module makes the work memory in the call.

- `status = ode_radau5(f, jac, ctx, t0, t1, y, options, stats)`: `jac(t, y, dfdy, n, ctx)` writes the Jacobian row by row. `ode_radau5_fd` has no `jac`. `ode_radau5_mass` and `ode_radau5_mass_fd` take the mass matrix `mass` (row by row) after `f` (and `jac`).
- `status = ode_bdf(f, jac, ctx, t0, t1, y, options, stats)`, `ode_bdf_fd` (no `jac`) and `ode_bdf_band(f, jac, ctx, kl, ku, t0, t1, y, options, stats)`: `jac` of `ode_bdf_band` writes the band layout of `ode_band_lu_factor`.
- `status = ode_bdf_fixed(order, steps, f, jac, ctx, t0, h, hist, y)`: fixed step, fixed order 1 to 5. `hist` holds `order + 1` states.
- `status = ode_bdf_interp(s, order, d, out)` and `status = ode_radau5_interp(theta, y0, z, out)` give the state inside a step from the difference table or the stage values.

Checked in `fortran/test/test_ode.f90`: each solver replays the rows `stiff_linear` and `index1` of `tests/data/radau5.tsv` (read in place) at the tolerance of the Rust tests. An order of 0, a NaN time, and a mass matrix or `z` that is too short give a status other than 0.

Not in this language, with the reason:

- The other method work length functions are bound internally: the module makes the work memory itself. `ode_dop853_work_len` is also public.

The test `fortran/test/test_coverage.f90` reads the C header and fails, with the name, when a function has no binding and is not in its list of exceptions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
