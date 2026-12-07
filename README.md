# ricemath-ode

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 06:09:29 UTC
Development branch: `dev-002`
Commits main..dev-002: 1
Commits to the 500 close: 499

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 88 | 1 | 0 | 2 |

Last 10 merged tasks:
- None recorded.

In work now:
- `ODE-SVERIF-FIX-R2-3-FRESH-CORE-ORACLES`
- `ODE-SVERIF-FIX-R2-6-VERIFICATION-AUDIT`

Last cycle close: dev-001 → dev-002 at 2026-12-07 06:06:48 UTC
<!-- factory-progress:end -->

Rust ordinary differential equation (ODE) solvers compute initial value problems for engineers and scientists using adaptive Runge-Kutta pairs, fixed-step RK4 and stiff Rosenbrock 2(3) integration in caller-defined units.

## What you can compute

- [Integrate an initial value problem with adaptive Runge-Kutta](docs/guide/initial-value-problems-with-runge-kutta.md): Bogacki-Shampine 3(2), Dormand-Prince 5(4), Fehlberg 4(5) and Cash-Karp 5(4).
- [Integrate with fixed-step Runge-Kutta and classical RK4](docs/guide/fixed-step-runge-kutta.md).
- [Sample an ODE solution at output times](docs/guide/sample-ode-solutions-with-dense-output.md): cubic Hermite dense output.
- [Locate an ODE event](docs/guide/locate-ode-events.md): sign changes and bisection on the Hermite interpolant.
- [Solve a stiff ODE with Rosenbrock 2(3)](docs/guide/solve-stiff-odes-with-rosenbrock23.md): the Shampine-Reichelt method used by MATLAB ode23s, with a caller-supplied Jacobian.
- [Factor and solve a linear system with LU](docs/guide/solve-linear-systems-with-lu.md): Doolittle elimination with partial pivoting.
- [Control ODE error and choose a starting step](docs/guide/control-ode-error-and-step-size.md): scaled RMS error and the initial-step rule.

See the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a task page.

## Install and solve an initial value problem

Release 0.1.0 is ready for the owner; it is not published on crates.io. The manifest keeps
`publish = false`. In this checkout, test examples with `cargo test --offline --locked -j 2 --test doc_examples`.
For local use, set `path` to this checkout in your application's Cargo.toml:

```toml
[dependencies]
ricemath-ode = { path = "../ricemath-ode" }
```

Solve exponential decay, `y' = -y`, from `y(0) = 1` to `t = 1` with Dormand-Prince 5(4).
Here `t` and `y` are dimensionless. In a physical model, the derivative must have units of state per time.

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

The solver overwrites `y` with the final state. `work` is caller-owned scratch memory.
The assertion checks this example; it is not a global error guarantee.

## Find a function

This index follows every function re-export in [src/lib.rs](src/lib.rs).
All functions are available at `ricemath_ode::<name>`. Let `U_t` denote the caller's time unit,
`U_y` each state component's unit, `n` the number of components and `S` the tableau's stage count.
Counts, orders, coefficients and relative tolerances are dimensionless; `atol` has state units.
The table describes both return values and outputs written into caller slices.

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

Choose `BS23`, `DOPRI5`, `RKF45` or `CASH_KARP` for adaptive explicit solves.
`RK4` has no embedded error estimate and is for fixed steps.
`Tableau<S>` stores the coefficients; `Options<T>` holds tolerances and limits.
`Stats` counts attempted, accepted and rejected steps, RHS evaluations and Jacobian calls.
`Accepted` borrows step endpoints; `Event<T>` holds `found`, `t` and `stats`.
`Float` is sealed for `f32` and `f64`; `VERSION` is the package version.

## Handle errors and choose inputs

Fallible functions return `Error<T>`. Match its variants and include a fallback because the enum is non-exhaustive:

| Error | When it occurs |
|---|---|
| `InvalidInput { name, reason }` | Checked inputs fail: nonfinite times or state, empty state, short buffers, invalid options or dimensions. The first failed check names its argument; exact checks are in each function's rustdoc. |
| `StepSizeTooSmall { t, h }` | An adaptive driver cannot continue at its time resolution: `h <= 16 * EPSILON * abs(t)`. |
| `TooManySteps { t }` | An adaptive driver reaches `max_steps` attempted steps before completion. |
| `NonFiniteValue { t }` | An adaptive driver receives a nonfinite initial derivative. Later nonfinite trial steps are rejected and reduced. |
| `SingularMatrix { column }` | `lu_factor`, `rosenbrock23_step` or `rosenbrock23` encounters a zero pivot. `lu_solve` requires factors from a successful `lu_factor` call. |

Use finite times and a nonempty finite state. Explicit adaptive methods require an embedded error estimate.
`rtol` and `atol` must be finite and nonnegative with a positive sum. Defaults are `rtol = 1e-3`,
`atol = 1e-6`, automatic `first_step = 0`, unlimited `max_step` and `max_steps = 100000`.
A specified `first_step` must be finite and nonnegative; `max_step` must be positive (infinity is allowed).
Acceptance uses the RMS scaled local error, at most one. A scalar absolute tolerance applies to all components;
rescale mixed-unit states when needed. Backward integration is supported; equal solve endpoints leave the state unchanged.

`error_norm`, `hermite` and the work-length helpers return no `Result`.
Give `error_norm` state slices at least as long as `err`, and `hermite` matching endpoint/derivative slices and sufficient output space.
For Rosenbrock methods, the Jacobian callback writes `dfdy[i,j]` in units `U_y_i/(U_t*U_y_j)`
and `dfdt[i]` in `U_y_i/U_t²`. Supply the derivatives analytically; no finite-difference Jacobian is provided.

Choose `f32` or `f64` through the state, for example `[1.0_f32]` or `[1.0_f64]`.
For `no_std`, set `default-features = false` on the dependency. The crate allocates nothing;
all work memory comes from caller slices. Transcendental operations use `libm` through `Float`.

## Understand accuracy and validation

[The validation report](docs/validation-report.json) has 44 records across `f32` and `f64`: 3,062 fixture rows, including 90 expected-error rows.
Route O compares against mpmath at 70 digits; route S checks independent formulas where available (see [PLAN.md](PLAN.md)).
Route X supplies 1,672 scipy/numpy comparisons; adaptive scipy values are coarse checks, not identical solver trajectories.
Route P checks properties and input errors, including 396 mirror step-count rows; these counts are fixture rows, not unique problems.
The report's `worst` is the largest normalized route O error, not an absolute error or a global accuracy guarantee; each fixture supplies its own bound (design point D12).

## C library

The C library `capi/` gives every solver to C with C callbacks and the bits of the Rust result,
for f64 and f32, also as a no_std static library. It uses `unsafe` only at the C boundary;
the Rust crate has no unsafe code. It is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `ode`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The private, unpublished WebAssembly module calls the Rust core through a dependency-free
JavaScript wrapper for f64 and f32. See [docs/wasm.md](docs/wasm.md) for build commands,
Node usage, callback rules and an example whose output the gate checks.
- [Excel add-in](docs/excel.md)

## Python

The package `python/ricemath_ode` calls the C library through the standard-library `ctypes`, with
no dependency. It is not published (no wheel, no PyPI upload). See [docs/python.md](docs/python.md).
The Perl binding `perl/` uses FFI::Platypus over the C library; see [docs/perl.md](docs/perl.md).
- [Excel XLL](docs/excel-xll.md)
- MATLAB/Octave functions: [docs/matlab.md](docs/matlab.md).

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

The scipy and numpy spec citations also record `read: none`; their locator records reference-value calls only.
[PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) record mpmath, numpy and scipy as oracle/reference tools;
no upstream solver code was read or copied. The Rust implementation is written from the mathematics.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE).
Development cycle dev-002 starts from main commit d6269e1bcd579f0da29077c54de13045f1bffede.
