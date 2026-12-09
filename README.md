# ricemath-ode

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

```sh
cargo add ricemath-ode
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-ode = "0.1"
```

For `no_std`, use `ricemath-ode = { version = "0.1", default-features = false }`.

For JavaScript, use `npm install @ricemath/ode`. See [docs/wasm.md](docs/wasm.md).

## Example

This example solves exponential decay, `y' = -y`, from `y(0) = 1` to `t = 1` with Dormand-Prince 5(4).
Here `t` and `y` have no dimension. In a physical model, the derivative has units of state per time.

```rust
use ricemath_ode::{DOPRI5, Options, solve, work_len};
let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut work = [0.0; work_len(7, 1)];
let options = Options::default();
let stats = solve(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
assert!(stats.accepted > 0);
assert_eq!(stats.steps, stats.accepted + stats.rejected);
let expected = (-1.0_f64).exp();
assert!((y[0] - expected).abs() < options.atol + options.rtol);
```

The solver writes the final state into `y`. `work` is scratch memory that you own.
The assertion checks this example only. It is not a global error guarantee.

## What you can calculate

- [Integrate an initial value problem with adaptive Runge-Kutta](docs/guide/initial-value-problems-with-runge-kutta.md): Bogacki-Shampine 3(2), Dormand-Prince 5(4), Fehlberg 4(5) and Cash-Karp 5(4).
- [Integrate with fixed-step Runge-Kutta and classical RK4](docs/guide/fixed-step-runge-kutta.md).
- [Sample an ODE solution at output times](docs/guide/sample-ode-solutions-with-dense-output.md): cubic Hermite dense output.
- [Locate an ODE event](docs/guide/locate-ode-events.md): sign changes and bisection on the Hermite interpolant.
- [Solve a stiff ODE with Rosenbrock 2(3)](docs/guide/solve-stiff-odes-with-rosenbrock23.md): the Shampine-Reichelt method used by MATLAB ode23s, with a caller-supplied Jacobian.
- [Factor and solve a linear system with LU](docs/guide/solve-linear-systems-with-lu.md): Doolittle elimination with partial pivoting.
- [Control ODE error and choose a starting step](docs/guide/control-ode-error-and-step-size.md): scaled RMS error and the initial-step rule.


The [guide index and “Which function do I need?” map](docs/guide/index.md) helps you choose a task page.

## Functions

This index contains every function that [src/lib.rs](src/lib.rs) re-exports.
Each function is available at `ricemath_ode::<name>`.
`U_t` is your time unit and `U_y` is the unit of each state component.
`n` is the number of components and `S` is the number of stages of the tableau.
Counts, orders, coefficients and relative tolerances have no dimension. `atol` has state units.
The table shows return values and the outputs that the function writes into your slices.

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `solve` | `Result<Stats, Error<T>>`; final `y` (U_y), counts (dimensionless) | Tableau; `f` (U_y/U_t), `t0`, `t1` (U_t), `y` (U_y), options, work | Adaptive embedded Runge-Kutta; work length `(S + 2)n`. |
| `solve_with` | `Result<Stats, Error<T>>`; final `y` (U_y), counts | Same as `solve`; accepted-step observer | Observer receives endpoints and derivatives; returning true stops integration. |
| `work_len` | `usize` scratch element count (dimensionless) | Stage count `S`, state count `n` | `(S + 2)n`, saturating on overflow; not a byte count. |
| `step` | `Result<(), Error<T>>`; `y_new`, `err` (U_y), stages (U_y/U_t) | Tableau, `f`, `t`, signed `h` (U_t), `y` (U_y), stage/output slices | Caller supplies the first derivative in `k`; one explicit step. |
| `error_norm` | RMS scaled error (dimensionless) | `err`, `y0`, `y1`, `atol` (U_y); `rtol` (dimensionless) | Scale is `atol + rtol * max(abs(y0), abs(y1))`; empty error gives zero. |
| `initial_step` | `Result<T, Error<T>>`, positive step magnitude (U_t) | `f`, distinct `t0`, `t1` (U_t), `y0` (U_y), `f0` (U_y/U_t), order, options, work | Supply `f0 = f(t0, y0)` and at least `2n` scratch elements. |
| `solve_fixed` | `Result<Stats, Error<T>>`; final `y` (U_y), counts | Tableau, `f`, `t0`, `t1` (U_t), `y` (U_y), step count, work | Use `RK4` for classical fourth-order Runge-Kutta; work length `(S + 2)n`. |
| `hermite` | `()`; interpolated state in `out` (U_y) | `Accepted` endpoints (U_t, U_y, U_y/U_t), sample time (U_t) | Cubic Hermite interpolation; extrapolates outside the step; equal endpoint times give NaN. |
| `solve_dense` | `Result<Stats, Error<T>>`; `y_out`, final `y` (U_y), counts | Tableau, `f`, `t0`, monotone output times (U_t), `y` (U_y), options, work | Output grouped by time; repeats allowed; cubic Hermite order 3 even with `DOPRI5`. |
| `solve_event` | `Result<Event<T>, Error<T>>`; event flag, time (U_t), counts; `y` (U_y) | Tableau, `f`, event function `g(t,y)` (any consistent scalar unit), times, state, options, work | First detected sign change; initial zero ignored; work length `(S + 3)n`. |
| `lu_factor` | `Result<(), Error<T>>`; packed L/U, pivot indices | Row-major matrix `a`, dimension `n`, pivot buffer | In-place Doolittle LU with partial pivoting; for uniform matrix unit U_A, L is dimensionless and U has U_A. |
| `lu_solve` | `Result<(), Error<T>>`; solution overwrites `b` (U_b/U_A) | Packed LU, dimension `n`, pivots, RHS `b` (U_b) | Solves `Ax = b` after `lu_factor`; units follow the equations for mixed-unit systems. |
| `rosenbrock23_work_len` | `usize` scratch element count (dimensionless) | State count `n` | `n*n + 9*n`, saturating on overflow; pivots need a separate `n` elements. |
| `rosenbrock23_step` | `Result<(), Error<T>>`; state and error in `out` (U_y) | `f`, Jacobian, `t`, signed `h` (U_t), `y` (U_y), output, work, pivots | One stiff order-2 step with order-3 error estimate; `out` needs `2n` elements. |
| `rosenbrock23` | `Result<Stats, Error<T>>`; final `y` (U_y), counts | `f`, Jacobian, `t0`, `t1` (U_t), `y` (U_y), options, work, pivots | Adaptive stiff integration; caller writes row-major `df/dy` and `df/dt`. |

Use `BS23`, `DOPRI5`, `RKF45` or `CASH_KARP` for adaptive explicit solves.
`RK4` has no embedded error estimate. Use it for fixed steps.
`Tableau<S>` keeps the coefficients. `Options<T>` keeps the tolerances and limits.
`Stats` counts attempted, accepted and rejected steps, RHS evaluations and Jacobian calls.
`Accepted` borrows the step endpoints. `Event<T>` keeps `found`, `t` and `stats`.
`Float` is sealed for `f32` and `f64`. `VERSION` is the package version.

## Errors and inputs

A fallible function returns `Error<T>`. The enum is non-exhaustive, so add a fallback arm when you match it:

| Error | When it occurs |
|---|---|
| `InvalidInput { name, reason }` | Checked inputs fail: nonfinite times or state, empty state, short buffers, invalid options or dimensions. The first failed check names its argument; exact checks are in each function's rustdoc. |
| `StepSizeTooSmall { t, h }` | An adaptive driver cannot continue at its time resolution: `h <= 16 * EPSILON * abs(t)`. |
| `TooManySteps { t }` | An adaptive driver reaches `max_steps` attempted steps before completion. |
| `NonFiniteValue { t }` | An adaptive driver receives a nonfinite initial derivative. Later nonfinite trial steps are rejected and reduced. |
| `SingularMatrix { column }` | `lu_factor`, `rosenbrock23_step` or `rosenbrock23` encounters a zero pivot. `lu_solve` requires factors from a successful `lu_factor` call. |

Use finite times and a finite state that is not empty. Explicit adaptive methods need an embedded error estimate.
`rtol` and `atol` must be finite and not negative, and their sum must be positive.
The defaults are `rtol = 1e-3`, `atol = 1e-6`, automatic `first_step = 0`, unlimited `max_step` and `max_steps = 100000`.
A specified `first_step` must be finite and not negative. `max_step` must be positive (infinity is permitted).
A step is accepted when the RMS scaled local error is at most one.
A scalar absolute tolerance applies to all components. Rescale a state with mixed units when necessary.
Backward integration is supported. Equal solve endpoints do not change the state.

`error_norm`, `hermite` and the work-length helpers return no `Result`.
Give `error_norm` state slices that are at least as long as `err`.
Give `hermite` endpoint and derivative slices of the same length, and sufficient output space.
For Rosenbrock methods, the Jacobian callback writes `dfdy[i,j]` in units `U_y_i/(U_t*U_y_j)`
and `dfdt[i]` in `U_y_i/U_t²`. Supply analytical derivatives. The crate has no finite-difference Jacobian.

The state selects `f32` or `f64`, for example `[1.0_f32]` or `[1.0_f64]`.

## Accuracy and validation

[The validation report](docs/validation-report.json) has 44 records for `f32` and `f64`.
It has 3,062 fixture rows, and 90 of them are expected-error rows.
Route O compares with mpmath at 70 digits. Route S checks independent formulas where they are available (see [PLAN.md](PLAN.md)).
Route X supplies 1,672 scipy/numpy comparisons. Adaptive scipy values are coarse checks, not identical solver trajectories.
Route P checks properties and input errors, with 396 mirror step-count rows. These counts are fixture rows, not unique problems.
The `worst` value of the report is the largest normalized route O error.
It is not an absolute error or a global accuracy guarantee. Each fixture supplies its own bound (design point D12).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python: the PyPI package `pyrmathode`
(`pip install pyrmathode`, `import pyrmathode`, source `python/pyrmathode`). It calls the C library inside its platform
wheel through the standard-library `ctypes`, with no dependency.
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library (`capi/`) for C, with all solvers in `f64` and `f32` and a `no_std` static library.
Status: complete, not yet published. It uses `unsafe` only at the C boundary. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper (no dependencies) for JavaScript.
Status: complete, not yet published. Install it with `npm install @ricemath/ode` (https://www.npmjs.com/package/@ricemath/ode). See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go: package `ode` in `go/`, standard library only, `float32` and `float64`.
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`perl/`, FFI::Platypus).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office add-in for Excel over the WebAssembly module.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md):

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows desktop (XLL add-in).
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (one MEX gateway, `ricemath.ode` functions).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The method citations in [spec/](spec/) record `read: none`, with `locator: missing` for the papers and books:

- Bogacki and Shampine, *A 3(2) pair of Runge-Kutta formulas* (1989): `BS23`.
- Dormand and Prince, *A family of embedded Runge-Kutta formulae* (1980): `DOPRI5`.
- Fehlberg, *Low-order classical Runge-Kutta formulas with stepsize control and their application to some heat transfer problems* (1969): `RKF45`.
- Cash and Karp, *A variable order Runge-Kutta method for initial value problems with rapidly varying right-hand sides* (1990): `CASH_KARP`.
- Kutta, *Beitrag zur naeherungsweisen Integration totaler Differentialgleichungen* (1901): classical `RK4`.
- Shampine and Reichelt, *The MATLAB ODE Suite* (1997): Rosenbrock 2(3).
- Hairer, Norsett and Wanner, *Solving Ordinary Differential Equations I: Nonstiff Problems*: explicit steps, step control and Hermite interpolation.
- Golub and Van Loan, *Matrix Computations*: Gaussian elimination with partial pivoting.

The scipy and numpy spec citations also record `read: none`. Their locator records only the reference-value calls.
[PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) record mpmath, numpy and scipy as oracle and reference tools.
Nobody read or copied upstream solver code. The Rust implementation is written from the mathematics.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE).
