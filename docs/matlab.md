# ricemath-ode, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter.

## Install

The functions are in the package `ricemath.ode`. They are not in a package registry or on File Exchange. Build them from a checkout of the repository.

- Supported: Octave 8.0.0 or later, and MATLAB with a configured C compiler (R2018a API). The commands are for Linux. Change the platform libraries for other systems.
- You need Rust, Python 3 and `mkoctfile` (Octave) or `mex` (MATLAB).

Build with Octave. Run this from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ode-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ode_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_ode_mex.mex
```

Then add the paths. This is the import line:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Build with MATLAB. Build the Rust library first, then run:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_ode_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_ode_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

MATLAB build and `checkcode` checks are owner steps: the gate has no MATLAB licence. To install an Octave package, see [Technical notes](#technical-notes).

## Quick start

The script `matlab/examples/example.m` gets results and also shows an error. Run it after you set the paths. The first three output lines are results. The last line is the error of `method_stages(99)`.

```matlab
% Example calls through the MATLAB/Octave C gateway.
% Copyright (c) 2026 Kevin J. Rice
options = ricemath.ode.default_options();
options.rtol = 1e-8;
options.atol = 1e-10;
solution = ricemath.ode.solve(1, @(t, y) -y, 0, 1, 1, 1, options);
fprintf('solve: y=%.12g\n', solution.y);
event = ricemath.ode.solve_event(1, @(t, y) -y, @(t, y) y - .5, ...
                                 0, 1, 1, 1, options);
fprintf('event: found=%.12g t=%.12g\n', event.out.found, event.out.t);
factors = ricemath.ode.lu_factor([4; 0; 0; 2], 2);
x = ricemath.ode.lu_solve(factors.a, 2, factors.pivots, [8; 6]);
fprintf('lu: x=%.12g %.12g\n', x);
[result, err] = ricemath.ode.method_stages(99);
fprintf('error: empty=%.12g code=%.12g kind=%s field=%s\n', ...
        isempty(result), err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
solve: y=0.367879441976
event: found=1 t=0.693147041684
lu: x=2 3
error: empty=1 code=257 kind=invalid_input field=method
```

## Functions

Calls use the `ricemath.ode` namespace. Each name links to its section.

| MATLAB call | Result |
|---|---|
| [`ricemath.ode.band_len(n, kl, ku)`](#band_len) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.band_lu_det(ab, n, kl, ku, pivots)`](#band_lu_det) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.band_lu_factor(ab, n, kl, ku)`](#band_lu_factor) | Struct: ab, pivots |
| [`ricemath.ode.band_lu_solve(ab, n, kl, ku, pivots, b)`](#band_lu_solve) | Numeric column vector |
| [`ricemath.ode.default_options([precision_exemplar])`](#default_options) | Struct: rtol, atol, first_step, max_step, max_steps |
| [`ricemath.ode.error_kind(code)`](#error_kind) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.error_kind_name(code)`](#error_kind_name) | Character string; cell array for arrays |
| [`ricemath.ode.error_norm(err, y0, y1, n, atol, rtol)`](#error_norm) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.fd_jacobian(f, t, y, n, f0)`](#fd_jacobian) | Struct: jy (row-major), jt |
| [`ricemath.ode.hermite(step, t)`](#hermite) | Numeric column vector |
| [`ricemath.ode.initial_step(f, t0, t1, y, f0, n, q, options)`](#initial_step) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.lu_det(a, n, pivots)`](#lu_det) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.lu_factor(a, n)`](#lu_factor) | Struct: a, pivots |
| [`ricemath.ode.lu_rcond1(a, n, pivots, anorm)`](#lu_rcond1) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.lu_solve(a, n, pivots, b)`](#lu_solve) | Numeric column vector |
| [`ricemath.ode.lu_solve_transpose(a, n, pivots, b)`](#lu_solve_transpose) | Numeric column vector |
| [`ricemath.ode.matrix_norm1(a, n)`](#matrix_norm1) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.method_stages(method)`](#method_stages) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.bdf(f, jac, t0, t1, y, n, options)`](#bdf) | Struct: y, pivots, out |
| [`ricemath.ode.bdf_band(f, jac, kl, ku, t0, t1, y, n, options)`](#bdf_band) | Struct: y, pivots, out |
| [`ricemath.ode.bdf_fd(f, t0, t1, y, n, options)`](#bdf_fd) | Struct: y, pivots, out |
| [`ricemath.ode.bdf_fixed(order, steps, f, jac, t0, h, hist, y, n)`](#bdf_fixed) | Struct: y, pivots, out |
| [`ricemath.ode.bdf_interp(s, order, d)`](#bdf_interp) | Struct: y, pivots, out |
| [`ricemath.ode.radau5(f, jac, t0, t1, y, n, options)`](#radau5) | Struct: y, pivots, out |
| [`ricemath.ode.radau5_fd(f, t0, t1, y, n, options)`](#radau5_fd) | Struct: y, pivots, out |
| [`ricemath.ode.radau5_interp(theta, y0, z)`](#radau5_interp) | Struct: y, pivots, out |
| [`ricemath.ode.radau5_mass(f, jac, mass, t0, t1, y, n, options)`](#radau5_mass) | Struct: y, pivots, out |
| [`ricemath.ode.radau5_mass_fd(f, mass, t0, t1, y, n, options)`](#radau5_mass_fd) | Struct: y, pivots, out |
| [`ricemath.ode.richardson_work_len(stages, n)`](#richardson_work_len) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.rosenbrock23(f, jac, t0, t1, y, n, options)`](#rosenbrock23) | Struct: y, pivots, out |
| [`ricemath.ode.rosenbrock23_fd(f, t0, t1, y, n, options)`](#rosenbrock23_fd) | Struct: y, pivots, out |
| [`ricemath.ode.rosenbrock23_fd_work_len(n)`](#rosenbrock23_fd_work_len) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.rosenbrock23_step(f, jac, t, h, y, n)`](#rosenbrock23_step) | Struct: out (state then error), pivots |
| [`ricemath.ode.rosenbrock23_work_len(n)`](#rosenbrock23_work_len) | Numeric scalar (broadcast array for scalar helpers) |
| [`ricemath.ode.solve(method, f, t0, t1, y, n, options)`](#solve) | Struct: y, out |
| [`ricemath.ode.solve_dense(method, f, t0, y, n, t_out, options)`](#solve_dense) | Struct: y, y_out (grouped by time), out |
| [`ricemath.ode.solve_event(method, f, g, t0, t1, y, n, options)`](#solve_event) | Struct: y, out |
| [`ricemath.ode.solve_event_dir(method, f, g, t0, t1, y, n, options, direction)`](#solve_event_dir) | Struct: y, out |
| [`ricemath.ode.solve_fixed(method, f, t0, t1, steps, y, n)`](#solve_fixed) | Struct: y, out |
| [`ricemath.ode.solve_fixed_richardson(method, f, t0, t1, steps, y, n)`](#solve_fixed_richardson) | Struct: y, err, out |
| [`ricemath.ode.solve_integral(method, f, t0, t1, y, n, options)`](#solve_integral) | Struct: y, integral, out |
| [`ricemath.ode.solve_with(method, f, observe, t0, t1, y, n, options)`](#solve_with) | Struct: y, out |
| [`ricemath.ode.step(method, f, t, h, y, n, k)`](#step) | Struct: k, y_new, err |
| [`ricemath.ode.validate_options(options)`](#validate_options) | Validated options struct |
| [`ricemath.ode.version()`](#version) | Version character string |
| [`ricemath.ode.work_len(stages, n)`](#work_len) | Numeric scalar (broadcast array for scalar helpers) |

Method codes: 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP, 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38. Adaptive solves need an embedded error estimate (codes 0 to 3). Dense output and events use cubic Hermite interpolation. An event at the start does not count. Event direction is -1 falling, 0 either, +1 rising.

Callbacks: `f(t,y)` returns an n-vector. `jac(t,y)` returns `[J(:) in row-major order; dfdt]` with n*n+n values. `g(t,y)` and `observe(t,y)` return a real scalar; a nonzero observer result stops the solve. Options have `rtol` (1e-3), `atol` (1e-6), `first_step` (0, automatic), `max_step` (Inf) and `max_steps` (100000). Statistics `out` have `steps`, `accepted`, `rejected`, `evaluations` and `jacobians`. Event results have `out.t`, `out.found` and `out.stats`.

### `band_len`

- **In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

- **Call:** `ricemath.ode.band_len(n, kl, ku)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `kl` | real scalar, whole number | none | Lower bandwidth. | At least 0. |
  | `ku` | real scalar, whole number | none | Upper bandwidth. | At least 0. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** It does not fail. A very large input can overflow the whole number. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.

### `band_lu_det`

- **In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

- **Call:** `ricemath.ode.band_lu_det(ab, n, kl, ku, pivots)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ab` | real vector (double or single) | matrix | Band storage array. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `kl` | real scalar, whole number | none | Lower bandwidth. | At least 0. |
  | `ku` | real scalar, whole number | none | Upper bandwidth. | At least 0. |
  | `pivots` | real column vector, whole numbers (zero-based) | none | Row swaps from the factorisation call. | Finite real values. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** `n` is 0, a storage is too short or a pivot is out of its band (`InvalidInput`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### `band_lu_factor`

- **In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

- **Call:** `ricemath.ode.band_lu_factor(ab, n, kl, ku)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ab` | real vector (double or single) | matrix | Band storage array. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `kl` | real scalar, whole number | none | Lower bandwidth. | At least 0. |
  | `ku` | real scalar, whole number | none | Upper bandwidth. | At least 0. |

- **Result:** Struct: ab, pivots. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** `n` is 0 or a storage is too short (`InvalidInput`). A pivot is 0 (`SingularMatrix`, with the column). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It does Gaussian elimination with row swaps, inside the band.

### `band_lu_solve`

- **In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

- **Call:** `ricemath.ode.band_lu_solve(ab, n, kl, ku, pivots, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ab` | real vector (double or single) | matrix | Band storage array. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `kl` | real scalar, whole number | none | Lower bandwidth. | At least 0. |
  | `ku` | real scalar, whole number | none | Upper bandwidth. | At least 0. |
  | `pivots` | real column vector, whole numbers (zero-based) | none | Row swaps from the factorisation call. | Finite real values. |
  | `b` | real vector (double or single) | right-hand side | Right-hand side vector. | Finite real values. |

- **Result:** Numeric column vector. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`): `n` is 0, a storage is too short, a pivot is out of its band. A diagonal number is 0 (`SingularMatrix`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It applies the row swaps and solves forward and then backward inside the band.

### `default_options`

- **In plain words:** Calls the function of the same name in the C library. It is a helper for the solvers.

- **Call:** `ricemath.ode.default_options([precision_exemplar])`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `precision_exemplar` | optional double or single | none | Value whose class (double or single) selects the precision. | Finite real values. |

- **Result:** Struct: rtol, atol, first_step, max_step, max_steps. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input has a wrong size or value. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It calls the function of the same name in the C library.

### `dop853_dense_eval`

- **In plain words:** Reads the dense output of a DOP853 step at one time.

- **Call:** `ricemath.ode.dop853_dense_eval(t0, h, y0, n, rc, t)`
- **Inputs:** `t0`, `h` time; `y0` state at `t0`; `n` count; `rc` the 14 coefficient rows from `dop853_dense_prepare`; `t` time inside the step. A wrong input gives `ricemath:ode:invalid_input`.
- **Result:** A struct of the C outputs, or a number. Units follow the inputs.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error and does not cross the C call. Use the two-output form to get `err`; see [Errors](#errors).
- **Example:** see [DOP853, order 8](#dop853-order-8) for a checked run.
- **Method:** It evaluates the dense polynomial of order 7.

### `dop853_dense_prepare`

- **In plain words:** Builds the dense output coefficients of one DOP853 step.

- **Call:** `ricemath.ode.dop853_dense_prepare(f, t, h, y, n, y_new, k)`
- **Inputs:** `f(t,y)` callback; `t`, `h` time; `y`, `y_new` state; `n` count; `k` stage buffer of the step. A wrong input gives `ricemath:ode:invalid_input`.
- **Result:** A struct of the C outputs, or a number. Units follow the inputs.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error and does not cross the C call. Use the two-output form to get `err`; see [Errors](#errors).
- **Example:** see [DOP853, order 8](#dop853-order-8) for a checked run.
- **Method:** It computes the extra stages and the coefficients of the order 7 polynomial.

### `dop853_error_norm`

- **In plain words:** Gives the scaled error number of a DOP853 step.

- **Call:** `ricemath.ode.dop853_error_norm(err5, err3, y0, y1, n, atol, rtol)`
- **Inputs:** `err5`, `err3` error vectors in state units; `y0`, `y1` state; `n` count; `atol` in state units; `rtol` no unit. A wrong input gives `ricemath:ode:invalid_input`.
- **Result:** A struct of the C outputs, or a number. Units follow the inputs.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error and does not cross the C call. Use the two-output form to get `err`; see [Errors](#errors).
- **Example:** see [DOP853, order 8](#dop853-order-8) for a checked run.
- **Method:** It combines the order 5 and order 3 estimates with the scale atol + rtol * max(|y0|, |y1|).

### `dop853_solve`

- **In plain words:** Solves an equation from `t0` to `t1` with DOP853.

- **Call:** `ricemath.ode.dop853_solve(f, t0, t1, y, n, options)`
- **Inputs:** `f(t,y)` callback; `t0`, `t1` time; `y` start state; `n` count; `options` struct with `rtol`, `atol`. A wrong input gives `ricemath:ode:invalid_input`.
- **Result:** A struct of the C outputs, or a number. Units follow the inputs.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error and does not cross the C call. Use the two-output form to get `err`; see [Errors](#errors).
- **Example:** see [DOP853, order 8](#dop853-order-8) for a checked run.
- **Method:** It uses adaptive steps of order 8.

### `dop853_solve_dense`

- **In plain words:** Solves with DOP853 and gives the state at chosen times.

- **Call:** `ricemath.ode.dop853_solve_dense(f, t0, y, n, t_out, options)`
- **Inputs:** `f(t,y)` callback; `t0` time; `y` start state; `n` count; `t_out` increasing times; `options` struct. A wrong input gives `ricemath:ode:invalid_input`.
- **Result:** A struct of the C outputs, or a number. Units follow the inputs.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error and does not cross the C call. Use the two-output form to get `err`; see [Errors](#errors).
- **Example:** see [DOP853, order 8](#dop853-order-8) for a checked run.
- **Method:** It uses the dense output of order 7 between steps.

### `dop853_solve_event`

- **In plain words:** Solves with DOP853 until an event function crosses zero.

- **Call:** `ricemath.ode.dop853_solve_event(f, g, t0, t1, y, n, options)`
- **Inputs:** `f(t,y)` callback; `g(t,y)` event callback; `t0`, `t1` time; `y` start state; `n` count; `options` struct. A wrong input gives `ricemath:ode:invalid_input`.
- **Result:** A struct of the C outputs, or a number. Units follow the inputs.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error and does not cross the C call. Use the two-output form to get `err`; see [Errors](#errors).
- **Example:** see [DOP853, order 8](#dop853-order-8) for a checked run.
- **Method:** It finds the crossing in the dense output of each step.

### `dop853_step`

- **In plain words:** Makes one DOP853 step.

- **Call:** `ricemath.ode.dop853_step(f, t, h, y, n, k)`
- **Inputs:** `f(t,y)` callback; `t`, `h` time; `y` state; `n` count; `k` stage buffer. A wrong input gives `ricemath:ode:invalid_input`.
- **Result:** A struct of the C outputs, or a number. Units follow the inputs.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error and does not cross the C call. Use the two-output form to get `err`; see [Errors](#errors).
- **Example:** see [DOP853, order 8](#dop853-order-8) for a checked run.
- **Method:** It uses the 12 stages of the Dormand-Prince order 8 method.

### `dop853_work_len`

- **In plain words:** Tells you how big the work space must be for DOP853.

- **Call:** `ricemath.ode.dop853_work_len(n)`
- **Inputs:** `n` whole number, at least 1. A wrong input gives `ricemath:ode:invalid_input`.
- **Result:** A struct of the C outputs, or a number. Units follow the inputs.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error and does not cross the C call. Use the two-output form to get `err`; see [Errors](#errors).
- **Example:** see [DOP853, order 8](#dop853-order-8) for a checked run.
- **Method:** It gives the number of reals the solver needs for `n` states.

### `error_kind`

- **In plain words:** Calls the function of the same name in the C library. It is a helper for the solvers.

- **Call:** `ricemath.ode.error_kind(code)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | real scalar, whole number | none | Error status code. | Finite real values. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input has a wrong size or value. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It calls the function of the same name in the C library.

### `error_kind_name`

- **In plain words:** Calls the function of the same name in the C library. It is a helper for the solvers.

- **Call:** `ricemath.ode.error_kind_name(code)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | real scalar, whole number | none | Error status code. | Finite real values. |

- **Result:** Character string; cell array for arrays. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input has a wrong size or value. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It calls the function of the same name in the C library.

### `error_norm`

- **In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

- **Call:** `ricemath.ode.error_norm(err, y0, y1, n, atol, rtol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `err` | real vector (double or single) | state | Error estimates. | Finite real values. |
  | `y0` | real vector (double or single) | state | y0 | Finite real values. |
  | `y1` | real vector (double or single) | state | y1 | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `atol` | real scalar (double or single) | state | Absolute tolerance. | Finite, at least 0. |
  | `rtol` | real scalar (double or single) | none | Relative tolerance. | Finite, at least 0. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** It does not return an error. The result is not a number when a tolerance makes the scale zero. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It divides each error by `atol + rtol * max(|y0|, |y1|)` and takes the root mean square.

### `fd_jacobian`

- **In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

- **Call:** `ricemath.ode.fd_jacobian(f, t, y, n, f0)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `t` | real scalar (double or single) | time | Time. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `f0` | real vector (double or single) | state/time | Rate of change at the start, `f(t, y)`. | Finite real values. |

- **Result:** Struct: jy (row-major), jt. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`): `t` is not finite, `y` is empty or not finite, or `f0`, `jy`, `jt` or `work` is too short. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It makes one small change in each value and in time and divides the change of `f` by the size of the change.

### `hermite`

- **In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

- **Call:** `ricemath.ode.hermite(step, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `step` | struct | none | Accepted-step struct with fields t0, t1, y0, y1, f0, f1. | Finite real values. |
  | `t` | real scalar (double or single) | time | Time. | Finite real values. |

- **Result:** Numeric column vector. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** It does not return an error. A time outside the step gives a guess that gets worse far from the step. A step of zero length gives values that are not numbers. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.

### `initial_step`

- **In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

- **Call:** `ricemath.ode.initial_step(f, t0, t1, y, f0, n, q, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `t1` | real scalar (double or single) | time | End time. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `f0` | real vector (double or single) | state/time | Rate of change at the start, `f(t, y)`. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `q` | real scalar, whole number | none | q | Finite real values. |
  | `options` | struct | none | Options struct from `default_options`. | Finite real values. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `t1` equals `t0`, `y0` is empty or not finite, `f0` is too short, an option is wrong or `work` is too short. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It uses the usual start step rule: it tries a small test step and scales the size from the size of `y0` and of the rates of change.

### `lu_det`

- **In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

- **Call:** `ricemath.ode.lu_det(a, n, pivots)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real vector (double or single) | matrix | Matrix, flattened row by row. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `pivots` | real column vector, whole numbers (zero-based) | none | Row swaps from the factorisation call. | Finite real values. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** `n` is 0, the factors are too short or a pivot is not less than `n` (`InvalidInput`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### `lu_factor`

- **In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

- **Call:** `ricemath.ode.lu_factor(a, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real vector (double or single) | matrix | Matrix, flattened row by row. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |

- **Result:** Struct: a, pivots. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** `n` is 0, or `a` or `pivots` is too short (`InvalidInput`). A column has no usable number (`SingularMatrix`, with the column). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.

### `lu_rcond1`

- **In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

- **Call:** `ricemath.ode.lu_rcond1(a, n, pivots, anorm)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real vector (double or single) | matrix | Matrix, flattened row by row. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `pivots` | real column vector, whole numbers (zero-based) | none | Row swaps from the factorisation call. | Finite real values. |
  | `anorm` | real scalar (double or single) | matrix | 1-norm of the original matrix. | Finite real values. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`), including `anorm` that is not finite or is negative. A diagonal number is 0 (`SingularMatrix`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It estimates the size of the inverse with at most five rounds of the Hager method.

### `lu_solve`

- **In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

- **Call:** `ricemath.ode.lu_solve(a, n, pivots, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real vector (double or single) | matrix | Matrix, flattened row by row. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `pivots` | real column vector, whole numbers (zero-based) | none | Row swaps from the factorisation call. | Finite real values. |
  | `b` | real vector (double or single) | right-hand side | Right-hand side vector. | Finite real values. |

- **Result:** Numeric column vector. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`SingularMatrix`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It applies the row swaps, then solves forward and then backward.

### `lu_solve_transpose`

- **In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

- **Call:** `ricemath.ode.lu_solve_transpose(a, n, pivots, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real vector (double or single) | matrix | Matrix, flattened row by row. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `pivots` | real column vector, whole numbers (zero-based) | none | Row swaps from the factorisation call. | Finite real values. |
  | `b` | real vector (double or single) | right-hand side | Right-hand side vector. | Finite real values. |

- **Result:** Numeric column vector. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** As for `lu_solve`. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It solves with the two parts in the reverse order and then undoes the row swaps.

### `matrix_norm1`

- **In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

- **Call:** `ricemath.ode.matrix_norm1(a, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real vector (double or single) | matrix | Matrix, flattened row by row. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** `n` is 0, or the storage is too short (`InvalidInput`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It adds the absolute values in each column and takes the largest sum.

### `method_stages`

- **In plain words:** Calls the function of the same name in the C library. It is a helper for the solvers.

- **Call:** `ricemath.ode.method_stages(method)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | real scalar, whole number | none | Method code (0 to 10, see Method codes). | 0 to 10. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input has a wrong size or value. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It calls the function of the same name in the C library.

### `richardson_work_len`

- **In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

- **Call:** `ricemath.ode.richardson_work_len(stages, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `stages` | real scalar, whole number | none | Number of stages of the method. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** It does not fail. Very large inputs can overflow the whole number. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It adds the work space of one run to the room for the extra results.

### `rosenbrock23`

- **In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

- **Call:** `ricemath.ode.rosenbrock23(f, jac, t0, t1, y, n, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `jac` | function handle | none | Jacobian function `jac(t,y)`. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `t1` | real scalar (double or single) | time | End time. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `options` | struct | none | Options struct from `default_options`. | Finite real values. |

- **Result:** Struct: y, pivots, out. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** As for `solve`. A matrix of a step is singular (`SingularMatrix`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.

### `rosenbrock23_fd`

- **In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

- **Call:** `ricemath.ode.rosenbrock23_fd(f, t0, t1, y, n, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `t1` | real scalar (double or single) | time | End time. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `options` | struct | none | Options struct from `default_options`. | Finite real values. |

- **Result:** Struct: y, pivots, out. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** As for `rosenbrock23`. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It builds the Jacobian with small changes of each value (`fd_jacobian`) and then runs the same method as `rosenbrock23`.

### `rosenbrock23_fd_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

- **Call:** `ricemath.ode.rosenbrock23_fd_work_len(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** It does not fail. A very large `n` can overflow the whole number. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.

### `rosenbrock23_step`

- **In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

- **Call:** `ricemath.ode.rosenbrock23_step(f, jac, t, h, y, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `jac` | function handle | none | Jacobian function `jac(t,y)`. | Finite real values. |
  | `t` | real scalar (double or single) | time | Time. | Finite real values. |
  | `h` | real scalar (double or single) | time | Step size. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |

- **Result:** Struct: out (state then error), pivots. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`). A matrix is singular (`SingularMatrix`). `f` is not finite (`NonFiniteValue`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.

### `rosenbrock23_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

- **Call:** `ricemath.ode.rosenbrock23_work_len(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** It does not fail. A very large `n` can overflow the whole number. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.

### `solve`

- **In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

- **Call:** `ricemath.ode.solve(method, f, t0, t1, y, n, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | real scalar, whole number | none | Method code (0 to 10, see Method codes). | 0 to 10. |
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `t1` | real scalar (double or single) | time | End time. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `options` | struct | none | Options struct from `default_options`. | Finite real values. |

- **Result:** Struct: y, out. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It makes adaptive Runge-Kutta steps with an embedded pair and checks the error of each step against the tolerance.

### `solve_dense`

- **In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

- **Call:** `ricemath.ode.solve_dense(method, f, t0, y, n, t_out, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | real scalar, whole number | none | Method code (0 to 10, see Method codes). | 0 to 10. |
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `t_out` | real vector (double or single) | time | Output times. | Finite real values. |
  | `options` | struct | none | Options struct from `default_options`. | Finite real values. |

- **Result:** Struct: y, y_out (grouped by time), out. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). `t_out` is empty or not in order (`InvalidInput`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It runs the adaptive solver and fills each output time with a cubic curve over the step that holds it.

### `solve_event`

- **In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

- **Call:** `ricemath.ode.solve_event(method, f, g, t0, t1, y, n, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | real scalar, whole number | none | Method code (0 to 10, see Method codes). | 0 to 10. |
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `g` | function handle | none | Event function `g(t,y)`; a sign change is an event. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `t1` | real scalar (double or single) | time | End time. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `options` | struct | none | Options struct from `default_options`. | Finite real values. |

- **Result:** Struct: y, out. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** As for `solve`. A zero of `g` at `t0` is not an event. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It runs the adaptive solver, then finds the sign change inside the step with a bisection of the cubic curve.

### `solve_event_dir`

- **In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

- **Call:** `ricemath.ode.solve_event_dir(method, f, g, t0, t1, y, n, options, direction)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | real scalar, whole number | none | Method code (0 to 10, see Method codes). | 0 to 10. |
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `g` | function handle | none | Event function `g(t,y)`; a sign change is an event. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `t1` | real scalar (double or single) | time | End time. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `options` | struct | none | Options struct from `default_options`. | Finite real values. |
  | `direction` | real scalar (-1, 0 or 1) | none | -1 falling, 0 either, +1 rising. | -1, 0 or 1. |

- **Result:** Struct: y, out. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** The direction is not 1, -1 or 0 (`InvalidInput`, name `direction`). The other failures are those of `solve_event`. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It does the work of `solve_event`, and it accepts a sign change only in the direction that you ask for.

### `solve_fixed`

- **In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

- **Call:** `ricemath.ode.solve_fixed(method, f, t0, t1, steps, y, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | real scalar, whole number | none | Method code (0 to 10, see Method codes). | 0 to 10. |
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `t1` | real scalar (double or single) | time | End time. | Finite real values. |
  | `steps` | real scalar, whole number | none | Number of fixed steps. | At least 1. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |

- **Result:** Struct: y, out. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It takes `steps` steps of the size `(t1 - t0) / steps` with the table that you give.

### `solve_fixed_richardson`

- **In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

- **Call:** `ricemath.ode.solve_fixed_richardson(method, f, t0, t1, steps, y, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | real scalar, whole number | none | Method code (0 to 10, see Method codes). | 0 to 10. |
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `t1` | real scalar (double or single) | time | End time. | Finite real values. |
  | `steps` | real scalar, whole number | none | Number of fixed steps. | At least 1. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |

- **Result:** Struct: y, err, out. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`): as for `solve_fixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It runs with `steps` and with `2 * steps` steps and uses the difference of the two results to estimate and remove the error.

### `solve_integral`

- **In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

- **Call:** `ricemath.ode.solve_integral(method, f, t0, t1, y, n, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | real scalar, whole number | none | Method code (0 to 10, see Method codes). | 0 to 10. |
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `t1` | real scalar (double or single) | time | End time. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `options` | struct | none | Options struct from `default_options`. | Finite real values. |

- **Result:** Struct: y, integral, out. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`), including an `integral` that is too short. The other failures are those of `solve`. When `t0` equals `t1`, the areas are 0 and `f` is not called. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It adds the area of the cubic curve of each accepted step.

### `solve_with`

- **In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

- **Call:** `ricemath.ode.solve_with(method, f, observe, t0, t1, y, n, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | real scalar, whole number | none | Method code (0 to 10, see Method codes). | 0 to 10. |
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `observe` | function handle | none | Observer `observe(t,y)`; a nonzero result stops. | Finite real values. |
  | `t0` | real scalar (double or single) | time | Start time. | Finite real values. |
  | `t1` | real scalar (double or single) | time | End time. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `options` | struct | none | Options struct from `default_options`. | Finite real values. |

- **Result:** Struct: y, out. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). The tableau has no error estimate (`InvalidInput`, name `tableau`). In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It makes the same steps as `solve` and calls `observe` after each accepted step.

### `step`

- **In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

- **Call:** `ricemath.ode.step(method, f, t, h, y, n, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | real scalar, whole number | none | Method code (0 to 10, see Method codes). | 0 to 10. |
  | `f` | function handle | none | Right-hand side function `f(t,y)`. | Finite real values. |
  | `t` | real scalar (double or single) | time | Time. | Finite real values. |
  | `h` | real scalar (double or single) | time | Step size. | Finite real values. |
  | `y` | real vector (double or single) | state | State vector. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |
  | `k` | real vector (double or single) | none | Work values of the method stages. | Finite real values. |

- **Result:** Struct: k, y_new, err. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input is not valid (`InvalidInput`): `t` or `h` is not finite, `y` is empty, or `k`, `y_new` or `err` is too short. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It computes each stage of the tableau, then adds the weighted stages to the state.

### `validate_options`

- **In plain words:** Calls the function of the same name in the C library. It is a helper for the solvers.

- **Call:** `ricemath.ode.validate_options(options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `options` | struct | none | Options struct from `default_options`. | Finite real values. |

- **Result:** Validated options struct. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input has a wrong size or value. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It calls the function of the same name in the C library.

### `version`

- **In plain words:** Calls the function of the same name in the C library. It is a helper for the solvers.

- **Call:** `ricemath.ode.version()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | (none) | | | | |

- **Result:** Version character string. A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** An input has a wrong size or value. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It calls the function of the same name in the C library.

### `work_len`

- **In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

- **Call:** `ricemath.ode.work_len(stages, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `stages` | real scalar, whole number | none | Number of stages of the method. | Finite real values. |
  | `n` | real scalar, whole number | none | Number of state values (dimension). | At least 1. |

- **Result:** Numeric scalar (broadcast array for scalar helpers). A `single` input gives `single` results. Numbers use the units of the inputs.
- **Errors:** It does not fail. Very large inputs can overflow the whole number. In MATLAB each of these is `ricemath:ode:<kind>` (for example `ricemath:ode:invalid_input`). Use the two-output form to get the error in `err`; see [Errors](#errors).
- **Example:** the call has the form shown under **Call**. A checked run is in [Quick start](#quick-start).
- **Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.

## DOP853, order 8

New: the method DOP853 (order 8, error estimate of order 5 and 3, dense output of order 7). The MATLAB functions have the names of the C library without the prefix.
Units: time in the unit of `t`, state in the unit of the state; `rtol` has no unit and `atol` has the unit of the state. A wrong input or a size that is too small gives the error `InvalidInput` (see Errors). An error in your callback stops the call and is returned as an error; it does not cross the C call.

- `ricemath.ode.dop853_step(f, t, h, y, n, k)`, `dop853_error_norm(err5, err3, y0, y1, n, atol, rtol)`, `dop853_dense_prepare(f, t, h, y, n, y_new, k)`, `dop853_dense_eval(t0, h, y0, n, rc, t)`, `dop853_solve(f, t0, t1, y, n, options)`, `dop853_solve_dense(...)`, `dop853_solve_event(...)` and `dop853_work_len(n)`. Results are structs, as for the other functions; the arguments are as for the matching C function. Octave runs the same files.

Example (a decay `y' = -y`, `rtol` 1e-10, `atol` 1e-12, from 0 to 1):

```matlab
opts = struct('rtol', 1e-10, 'atol', 1e-12);
r = ricemath.ode.dop853_solve(@(t, y) -y, 0, 1, 1, 1, opts);
printf('%.6f\n', r.y);
```

```text
0.367879
```

The exact value is exp(-1) = 0.367879441171. The values come from the C library and the reference file `tests/data/dop853.tsv` (tolerance 1e-11, as the Rust test).

## Errors

- One output, `result = ricemath.ode.solve(...)`: a core failure raises an error.
- Two outputs, `[result, err] = ricemath.ode.solve(...)`: `err` is `[]` on success. On failure `result` is `[]` and `err` is a struct with `status`, `kind_name`, `field`, `reason`, `message` and sometimes `position` (zero-based argument position), `expected`, `found`, `index`, `expected_value`, `found_value`.
- Error identifiers have the form `ricemath:ode:<kind_name>`: `invalid_input`, `step_size_too_small`, `too_many_steps`, `non_finite_value`, `singular_matrix`, `null_pointer`, `panic`, `unknown_error`.
- A wrong shape or type always throws `ricemath:ode:invalid_input`. A callback that returns a wrong value throws `ricemath:ode:callback`. An error inside your callback keeps its own identifier.
- Catch an error: `try, ricemath.ode.method_stages(99); catch e, disp(e.identifier); end`.

## Number types

- A `double` input gives `double` results. Any `single` input, also inside `options`, makes the whole call run in single precision (`f32`).
- Inputs must be real full numeric arrays. They are copied, never changed. Results are column vectors.
- Matrices are flat row-major vectors, for example `reshape(A.', [], 1)`. Pivot indices are zero-based.
- Times use your time unit, states your state unit, derivatives state/time. Counts and codes have no unit.

What differs between MATLAB and Octave:

- Octave can install the build as a package (`pkg install`, `pkg load ricemath-ode`). MATLAB uses the checkout paths.
- Octave builds with `mkoctfile --mex`. MATLAB builds with `mex -R2018a`.
- The gate runs the Octave build and tests. It does not run MATLAB.

## Accuracy

The gateway gives the same bits as the Rust core, in double and in single, for the same input and callback values. The test `matlab/tests/test_replay.m` compares every reference row with the Rust result: result bits, error codes and error details. Callbacks that use host functions such as `exp` can differ in the last bit from the Rust versions.

Not in this language: error_norm_batch, hermite_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md).

- Unreleased: the MATLAB and Octave functions `ricemath.ode` are in the repository. They are in no package registry. Build them from a checkout.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

## Technical notes

The binding is one MEX gateway over the [C library](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md). The text below is for maintainers.

The `ricemath.ode` functions are not published. They use one MEX gateway over the [C library](c-api.md). The Octave package is a
local binary archive; rebuild it for the target platform and Octave ABI. No File Exchange upload has been made.

### Build with Octave

From the repository root, with Rust, Python 3, Octave >= 8.0.0 and `mkoctfile` installed, run the same static library and
gateway commands as the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ode-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ode_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_ode_mex.mex
```

For checkout use, add the wrappers and gateway to the Octave path:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
run('matlab/examples/example.m');
```

To build and install an Octave package, use an output directory outside the checkout:

```matlab
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_ode_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-ode');
```

For package use in a fresh session, `pkg load ricemath-ode` supplies the paths. `build_pkg` reads the version from DESCRIPTION
and checks it against Cargo.toml. It stages the `.m` helpers from `matlab/src`, generated `+ricemath` namespace and MEX binary
under the output directory, writes INDEX from the generator's `--list`, and includes LICENSE-MIT and LICENSE-APACHE (plus
Octave's required COPYING). The staging folder is removed on return. The archive remains at
`<out_dir>/ricemath-ode-0.1.2.tar.gz`. The builder requires Python 3 for `--list`; installation of the resulting binary archive
needs neither Rust nor Python.

### Build with MATLAB

Build the same Rust static library first. With a configured MATLAB C compiler, the Linux command from the repository root is:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_ode_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_ode_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Adjust platform libraries for other systems. MATLAB compilation and `checkcode` are owner steps (D54): the gate has no MATLAB
licence and does not run them. The Octave package builder is for Octave; MATLAB uses the checkout paths above.

### API

Calls use the `ricemath.ode` namespace. In the table, the C export column gives the double export; numeric exports also have
`_f32` counterparts except the shared count helpers (`work_len`, `richardson_work_len`, `rosenbrock23_work_len`,
`rosenbrock23_fd_work_len`, `band_len`, `method_stages`). `error_kind`, `error_kind_name` and `version` are also shared.

Full real numeric inputs are required. Any `single` input, including a field in options, selects f32; otherwise the gateway uses
f64. Numeric buffers are returned as columns in the selected precision; inputs are copied, not overwritten. Supply row-major
flattened matrices, for example `reshape(A.', [], 1)`. Pivot indices are zero-based. Scalar helpers broadcast compatible array
shapes; slice calls operate on one vector system. Counts and method codes are dimensionless, times use the caller's time unit,
states use state units, and derivatives use state/time.

`f(t,y)` returns an n-vector. `jac(t,y)` returns `[J(: in row-major order); dfdt]`, with n*n+n elements. `g(t,y)` and
`observe(t,y)` return real scalars; a nonzero observer result stops integration. Callback exceptions are rethrown after C
returns. `step` below is an accepted-step struct with `t0,t1,y0,y1,f0,f1` fields.

All options have `rtol`, `atol`, `first_step`, `max_step`, `max_steps`. Defaults are 1e-3, 1e-6, 0 (automatic), Inf and 100000.
Relative tolerance is dimensionless; absolute tolerance uses state units. Statistics contain `steps`, `accepted`, `rejected`,
`evaluations`, `jacobians`, with `steps = accepted + rejected`. In the table, `out` in solver results means these statistics,
except for event results where `out` has `t`, `found`, `stats`. Work buffers are allocated by the gateway.

Method codes are 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP, 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38.
Adaptive solves need an embedded error estimate. Dense output and events use cubic Hermite interpolation; an initial event zero
does not count. Event direction is -1 falling, 0 either, +1 rising in integration order.

One output, `result = ricemath.ode.solve(...)`, raises on a core failure. Two outputs, `[result, err] =
ricemath.ode.solve(...)`, return `err = []` on success; on a core failure `result = []` and `err` contains `status`,
`kind_name`, `field`, `reason`, `message`, and `position` when the C status encodes an argument. Positions are zero-based C
argument positions. Optional detail fields are `expected`, `found`, `index` (uint64), `expected_value`, `found_value` (double),
present only when set by C. Singular matrices set `index`; solver failures set `found_value` to the time. No h value is
supplied.

Exception identifiers are `ricemath:ode:<kind_name>`: `invalid_input`, `step_size_too_small`, `too_many_steps`,
`non_finite_value`, `singular_matrix`, `null_pointer`, `panic`, `unknown_error`. Wrapper shape/type errors still throw
`ricemath:ode:invalid_input` in either output form. Callback validation throws `ricemath:ode:callback`; user callback exceptions
retain their original identifier.

### Bits

For the same representable inputs and callback values, the MEX gateway preserves Rust core IEEE bits in double and single. The
wrapper converts callback values to the selected precision at the C boundary. Host transcendental callback functions can differ
from Rust/libm callbacks; use the fixture callbacks for bit comparisons. `matlab/tests/test_replay.m` replays every fixture row
against native Rust results, including equal result bits, error codes and detail fields.

### Lint and tests

Run `tools/gate.sh` from the root. It checks generated files with `python3 -I tools/matlab/gen_mex.py --check`, runs miss_hit
`mh_style`, `mh_lint` and `mh_metric --ci` (or `--brief` where supported), and lints the gateway C with gcc, clang-tidy and
cppcheck when installed. MATLAB lint exceptions must use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `%
mh:ignore_style -- <reason>`.

The gate builds the MEX binary, generates native fixture results and runs every `matlab/tests/test_*.m` through
`matlab/tests/run_tests.m`. The new tests each run under one minute: `test_docs.m` compares the script and output with this
page, checks the catalog, and verifies that a changed output line is identified; `test_pkg.m` builds and installs the archive
with a temporary prefix and registry, loads it in an isolated Octave process, calls a helper and a single-precision solver,
uninstalls it and removes temporary folders with `onCleanup`. It checks that build/install leaves the checkout unchanged.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Radau IIA and BDF functions

These functions are in the package `ricemath.ode`. Each one has a test in `matlab/tests/test_stiff.m` that compares it with the reference data in `tests/data/radau5.tsv` or `tests/data/bdf_reference.tab`, and one invalid input.

### `bdf`

- **In plain words:** Solves y' = f(t, y) with the BDF method of variable order (1 to 5). `jac(t,y)` returns the n by n Jacobian, row by row.

- **Call:** `ricemath.ode.bdf(f, jac, t0, t1, y, n, options)`
- **Inputs:** `f(t,y)` (function handle that returns a column of `n` values), `t0` and `t1` (real numbers, same unit as `t`), `y` (column of `n` start values), `n` (integer, 1 or more), `jac(t,y)` (function handle that returns the Jacobian, n*n values, row by row), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`). All values must be finite.
- **Result:** A struct with `y` (the end state), `pivots` and `out` (the counts), or a column vector for the interpolation functions.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  f = @(t, y) -y; jac = @(t, y) -1;
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.bdf(f, jac, 0, 1, 1, 1, options);
  disp(r.y)
  ```

- **Method:** It uses backward differentiation formulas of order 1 to 5, with a variable step size and a Newton iteration.

### `bdf_band`

- **In plain words:** Solves like `bdf` for a banded Jacobian. `kl` and `ku` are the lower and upper band widths. `jac(t,y)` returns the band storage of `band_lu_factor`.

- **Call:** `ricemath.ode.bdf_band(f, jac, kl, ku, t0, t1, y, n, options)`
- **Inputs:** `f(t,y)` (function handle that returns a column of `n` values), `jac(t,y)` (band storage of the Jacobian), `kl` and `ku` (integers, 0 or more), `t0` and `t1` (real numbers), `y` (column of `n` start values), `n` (integer, 1 or more), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` (the end state), `pivots` and `out` (the counts), or a column vector for the interpolation functions.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  f = @(t, y) [-y(1); -2 * y(2)]; jac = @(t, y) [-1, -2];
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.bdf_band(f, jac, 0, 0, 0, 1, [1; 2], 2, options);
  disp(r.y)
  ```

- **Method:** It uses the method of `bdf`, with a band LU factorization of the iteration matrix.

### `bdf_fd`

- **In plain words:** Solves like `bdf` with a Jacobian that the library finds by finite differences. There is no `jac`.

- **Call:** `ricemath.ode.bdf_fd(f, t0, t1, y, n, options)`
- **Inputs:** `f(t,y)` (function handle that returns a column of `n` values), `t0` and `t1` (real numbers, same unit as `t`), `y` (column of `n` start values), `n` (integer, 1 or more), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`). All values must be finite.
- **Result:** A struct with `y` (the end state), `pivots` and `out` (the counts), or a column vector for the interpolation functions.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  f = @(t, y) -y;
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.bdf_fd(f, 0, 1, 1, 1, options);
  disp(r.y)
  ```

- **Method:** It uses the method of `bdf`. The Jacobian comes from forward finite differences of `f`.

### `bdf_fixed`

- **In plain words:** Takes `steps` steps of the fixed size `h` and the fixed order `order`. `hist` holds the `order + 1` start states, oldest first. It is for tests of the order.

- **Call:** `ricemath.ode.bdf_fixed(order, steps, f, jac, t0, h, hist, y, n)`
- **Inputs:** `order` (integer, 1 to 5), `steps` (integer, 0 or more), `f(t,y)` and `jac(t,y)` (function handles), `t0` (real number), `h` (step size, finite and not 0), `hist` (`(order + 1) * n` start states, oldest first), `y` (column of `n` values), and `n` (integer, 1 or more).
- **Result:** A struct with `y` (the end state), `pivots` and `out` (the counts), or a column vector for the interpolation functions.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  f = @(t, y) -y;
  hist = [1; exp(-0.1); exp(-0.2)];
  r = ricemath.ode.bdf_fixed(2, 7, f, @(t, y) -1, 0, 0.1, hist, 1, 1);
  disp(r.y)
  ```

- **Method:** It uses the BDF formula of the given order with a constant step size and a Newton iteration.

### `bdf_interp`

- **In plain words:** Gives the state at the step fraction `s` from the difference table `d` (`order + 1` rows of `n` values). `s` = 0 is the end of the last step.

- **Call:** `ricemath.ode.bdf_interp(s, order, d)`
- **Inputs:** `s` (finite real number, the step fraction), `order` (integer, 1 to 5), and `d` (difference table, `order + 1` rows of `n` values, as a column).
- **Result:** A struct with `y` (the end state), `pivots` and `out` (the counts), or a column vector for the interpolation functions.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  y = ricemath.ode.bdf_interp(0, 1, [2; 0.5]);
  disp(y)
  ```

- **Method:** It evaluates the Newton backward difference polynomial of the table at `s`.

### `dae`

- **In plain words:** Follows F(t, y, y') = 0 (index 1) from `t0` to `t1`. Algebraic constraints are allowed. The start values must satisfy F = 0, or use `dae_consistent_start` first.

- **Call:** `ricemath.ode.dae(residual, jac, t0, t1, y, yp, n, options)`
- **Inputs:** `residual(t,y,yp)` (function handle that returns a column of `n` values of F), `jac(t,y,yp,c)` (function handle that returns dF/dy + c dF/dyp, n*n values, row by row), `t0` and `t1` (real numbers, same unit as `t`), `y` and `yp` (columns of `n` start values that satisfy F = 0), `n` (integer, 1 or more), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` and `yp` (the values at the end), and `out` (the counts of the run).
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  res = @(t, y, yp) [yp(1) + y(1); y(2) - 2 * y(1)];
  jac = @(t, y, yp, c) [1 + c, 0, -2, 1];
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.dae(res, jac, 0, 1, [1; 2], [-1; -2], 2, options);
  disp(r.y)
  ```

- **Method:** A BDF method of order 1 to 5 with a simplified Newton iteration on the matrix dF/dy + c dF/dyp.

### `dae_fd`

- **In plain words:** Solves like `dae`, but you give no Jacobian. Finite differences make it.

- **Call:** `ricemath.ode.dae_fd(residual, t0, t1, y, yp, n, options)`
- **Inputs:** `residual(t,y,yp)` (function handle that returns a column of `n` values of F), `t0` and `t1` (real numbers, same unit as `t`), `y` and `yp` (columns of `n` start values that satisfy F = 0), `n` (integer, 1 or more), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` and `yp` (the values at the end), and `out` (the counts of the run).
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  res = @(t, y, yp) [yp(1) + y(1); y(2) - 2 * y(1)];
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.dae_fd(res, 0, 1, [1; 2], [-1; -2], 2, options);
  disp(r.y)
  ```

- **Method:** The method of `dae`, with one column of the Jacobian from one change of `y_j` and `yp_j`.

### `dae_band`

- **In plain words:** Solves like `dae` for a banded Jacobian. `kl` and `ku` are the lower and upper band widths. `jac` returns the band storage of `band_lu_factor`.

- **Call:** `ricemath.ode.dae_band(residual, jac, kl, ku, t0, t1, y, yp, n, options)`
- **Inputs:** `residual(t,y,yp)` (function handle that returns a column of `n` values of F), `jac(t,y,yp,c)` (band storage of dF/dy + c dF/dyp), `kl` and `ku` (integers, 0 or more), `t0` and `t1` (real numbers, same unit as `t`), `y` and `yp` (columns of `n` start values that satisfy F = 0), `n` (integer, 1 or more), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` and `yp` (the values at the end), and `out` (the counts of the run).
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  res = @(t, y, yp) yp + y;
  jac = @(t, y, yp, c) [1 + c, 1 + c];
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.dae_band(res, jac, 0, 0, 0, 1, [1; 2], [-1; -2], 2, options);
  disp(r.y)
  ```

- **Method:** The method of `dae`, with a band LU factorization of the iteration matrix.

### `dae_differential`

- **In plain words:** Solves like `dae`, but the error test leaves out the algebraic variables. `differential` has one entry per variable: 1 for a differential variable, 0 for an algebraic one.

- **Call:** `ricemath.ode.dae_differential(residual, jac, differential, t0, t1, y, yp, n, options)`
- **Inputs:** `residual(t,y,yp)` (function handle that returns a column of `n` values of F), `jac(t,y,yp,c)` (function handle that returns dF/dy + c dF/dyp, n*n values, row by row), `differential` (column of `n` values, 0 or not 0), `t0` and `t1` (real numbers, same unit as `t`), `y` and `yp` (columns of `n` start values that satisfy F = 0), `n` (integer, 1 or more), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` and `yp` (the values at the end), and `out` (the counts of the run).
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  res = @(t, y, yp) [yp(1) + y(1); y(2) - 2 * y(1)];
  jac = @(t, y, yp, c) [1 + c, 0, -2, 1];
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.dae_differential(res, jac, [1; 0], 0, 1, [1; 2], [-1; -2], 2, options);
  disp(r.y)
  ```

- **Method:** The method of `dae`; the error norm uses the variables with a nonzero flag.

### `dae_consistent_start`

- **In plain words:** Repairs start values. It keeps `y` of each differential variable and finds `yp` of it, together with `y` of each algebraic variable. A singular matrix gives an error: the problem may have an index above 1.

- **Call:** `ricemath.ode.dae_consistent_start(residual, jac, t0, y, yp, n, differential, options)`
- **Inputs:** `residual(t,y,yp)` (function handle that returns a column of `n` values of F), `jac(t,y,yp,c)` (function handle that returns dF/dy + c dF/dyp, n*n values, row by row), `t0` (real number), `y` and `yp` (columns of `n` guesses), `n` (integer, 1 or more), `differential` (column of `n` flags, 0 or not 0), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` and `yp` (the repaired values), and `out` (the counts).
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  res = @(t, y, yp) [yp(1) + y(1); y(2) - 2 * y(1)];
  jac = @(t, y, yp, c) [1 + c, 0, -2, 1];
  options = ricemath.ode.default_options();
  r = ricemath.ode.dae_consistent_start(res, jac, 0, [1; 0], [0; 0], 2, [1; 0], options);
  disp(r.yp)
  ```

- **Method:** A Newton iteration with step halving on the residual.

### `dae_consistent_start_fd`

- **In plain words:** Repairs start values like `dae_consistent_start`, but you give no Jacobian.

- **Call:** `ricemath.ode.dae_consistent_start_fd(residual, t0, y, yp, n, differential, options)`
- **Inputs:** `residual(t,y,yp)` (function handle that returns a column of `n` values of F), `t0` (real number), `y` and `yp` (columns of `n` guesses), `n` (integer, 1 or more), `differential` (column of `n` flags), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` and `yp` (the repaired values), and `out` (the counts).
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  res = @(t, y, yp) [yp(1) + y(1); y(2) - 2 * y(1)];
  options = ricemath.ode.default_options();
  r = ricemath.ode.dae_consistent_start_fd(res, 0, [1; 0], [0; 0], 2, [1; 0], options);
  disp(r.yp)
  ```

- **Method:** The method of `dae_consistent_start`, with finite-difference columns.

`dae_observe` and the `dae_*_work_len` functions are not offered in MATLAB and Octave. `dae_observe` calls back with the difference table of the method, as `bdf_observe`, and the callback guard of this package does not pass that table. The package makes the work memory itself, so no work length is needed.

### `radau5`

- **In plain words:** Solves y' = f(t, y) with Radau IIA of order 5. `jac(t,y)` returns the n by n Jacobian, row by row.

- **Call:** `ricemath.ode.radau5(f, jac, t0, t1, y, n, options)`
- **Inputs:** `f(t,y)` (function handle that returns a column of `n` values), `t0` and `t1` (real numbers, same unit as `t`), `y` (column of `n` start values), `n` (integer, 1 or more), `jac(t,y)` (function handle that returns the Jacobian, n*n values, row by row), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` (the end state), `pivots` and `out` (the counts), or a column vector for the interpolation functions.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  f = @(t, y) [-1000 * y(1) + y(2); y(1) - 2 * y(2)];
  jac = @(t, y) [-1000, 1, 1, -2];
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.radau5(f, jac, 0, 1, [1; 1], 2, options);
  disp(r.y)
  ```

- **Method:** It uses the 3-stage Radau IIA method of order 5, with a simplified Newton iteration and an automatic step size.

### `radau5_fd`

- **In plain words:** Solves like `radau5` with a Jacobian from finite differences. There is no `jac`.

- **Call:** `ricemath.ode.radau5_fd(f, t0, t1, y, n, options)`
- **Inputs:** `f(t,y)` (function handle that returns a column of `n` values), `t0` and `t1` (real numbers, same unit as `t`), `y` (column of `n` start values), `n` (integer, 1 or more), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` (the end state), `pivots` and `out` (the counts), or a column vector for the interpolation functions.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  f = @(t, y) [-1000 * y(1) + y(2); y(1) - 2 * y(2)];
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.radau5_fd(f, 0, 1, [1; 1], 2, options);
  disp(r.y)
  ```

- **Method:** It uses the method of `radau5`. The Jacobian comes from forward finite differences of `f`.

### `radau5_interp`

- **In plain words:** Gives the state at the step fraction `theta` of a Radau IIA step from the start state `y0` and the stage increments `z` (3 rows of `n` values).

- **Call:** `ricemath.ode.radau5_interp(theta, y0, z)`
- **Inputs:** `theta` (finite real number, the step fraction), `y0` (column of `n` start values), and `z` (stage increments, 3 rows of `n` values, as a column).
- **Result:** A struct with `y` (the end state), `pivots` and `out` (the counts), or a column vector for the interpolation functions.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  r = ricemath.ode.radau5_interp(0, [1; 2], zeros(6, 1));
  disp(r)
  ```

- **Method:** It evaluates the collocation polynomial of the Radau IIA step at `theta`.

### `radau5_mass`

- **In plain words:** Solves M y' = f(t, y). `mass` is the n by n matrix M, row by row; it can be singular (index 1).

- **Call:** `ricemath.ode.radau5_mass(f, jac, mass, t0, t1, y, n, options)`
- **Inputs:** `f(t,y)` and `jac(t,y)` (function handles), `mass` (the matrix M, n*n values, row by row; it can be singular), `t0` and `t1` (real numbers), `y` (column of `n` start values), `n` (integer, 1 or more), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` (the end state), `pivots` and `out` (the counts), or a column vector for the interpolation functions.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  f = @(t, y) [-y(1); y(1) - y(2)]; jac = @(t, y) [-1, 0, 1, -1]; mass = [1, 0, 0, 0];
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.radau5_mass(f, jac, mass, 0, 1, [1; 1], 2, options);
  disp(r.y)
  ```

- **Method:** It uses the method of `radau5` for M y' = f(t, y); a singular M gives an index 1 system.

### `radau5_mass_fd`

- **In plain words:** Solves like `radau5_mass` with a Jacobian from finite differences.

- **Call:** `ricemath.ode.radau5_mass_fd(f, mass, t0, t1, y, n, options)`
- **Inputs:** `f(t,y)` (function handle), `mass` (the matrix M, n*n values, row by row), `t0` and `t1` (real numbers), `y` (column of `n` start values), `n` (integer, 1 or more), and `options` (struct from `default_options`: `rtol`, `atol`, `first_step`, `max_step`, `max_steps`).
- **Result:** A struct with `y` (the end state), `pivots` and `out` (the counts), or a column vector for the interpolation functions.
- **Errors:** `ricemath:ode:<kind>`; an error in your callback is returned as an error. See [Errors](#errors).
- **Example:**

  ```matlab
  f = @(t, y) [-y(1); y(1) - y(2)]; mass = [1, 0, 0, 0];
  options = ricemath.ode.default_options();
  options.rtol = 1e-8;
  options.atol = 1e-10;
  r = ricemath.ode.radau5_mass_fd(f, mass, 0, 1, [1; 1], 2, options);
  disp(r.y)
  ```

- **Method:** It uses the method of `radau5_mass`. The Jacobian comes from forward finite differences of `f`.

### Functions that MATLAB and Octave do not offer, with the reason

- `rm_ode_radau5_observe` and `rm_ode_bdf_observe`: the observer gets the step tables of the method, and the callback guard of this package does not pass them to MATLAB.
- `rm_ode_radau5_work_len`, `rm_ode_radau5_fd_work_len`, `rm_ode_bdf_work_len`, `rm_ode_bdf_fd_work_len` and `rm_ode_bdf_band_work_len`: the package makes the work memory itself, so the caller does not need the length.
- `rm_ode_radau5_tableau`: it gives two fixed tables of constants, which the method page prints.

The `_f32` form of each function is used when an input is of class `single`.
