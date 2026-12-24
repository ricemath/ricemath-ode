# ricemath-ode for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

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

### Other calls

`ode_default_options` gives the default options. `ode_validate_options` checks them. `ode_version` gives the version of the C library as text.

Not in this language: solve_fixed_richardson, solve_integral, solve_with, step, band_len, band_lu_det, band_lu_factor, band_lu_solve, batch_kernel, error_norm_batch, fd_jacobian, hermite, hermite_batch, initial_step, lu_rcond1, lu_solve_transpose, matrix_norm1, richardson_work_len, rosenbrock23, rosenbrock23_fd, rosenbrock23_fd_work_len, rosenbrock23_step, rosenbrock23_work_len, solve_dense, solve_event, solve_event_dir

## Release notes

- 0.1.1: first version of the Fortran module.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Radau IIA and BDF functions (not in Fortran yet)

Fortran does not offer the Radau IIA and BDF functions yet. The C library has them, for `double` and `float`. A Fortran call is planned for a later release.

- `rm_ode_bdf` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_bdf_band` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_bdf_band_work_len` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_bdf_fd` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_bdf_fd_work_len` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_bdf_fixed` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_bdf_interp` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_bdf_observe` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_bdf_work_len` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_radau5` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_radau5_fd` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_radau5_fd_work_len` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_radau5_interp` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_radau5_mass` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_radau5_mass_fd` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_radau5_observe` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_radau5_tableau` and its `_f32` form: not offered in Fortran yet.
- `rm_ode_radau5_work_len` and its `_f32` form: not offered in Fortran yet.
