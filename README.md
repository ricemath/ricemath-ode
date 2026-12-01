# ricemath-ode

Ordinary differential equation solvers in Rust for `f32` and `f64`: embedded explicit Runge-Kutta pairs
(Bogacki-Shampine 3(2), Dormand-Prince 5(4), Fehlberg 4(5), Cash-Karp 5(4)) with an adaptive step size,
fixed-step RK4, dense output, event location and a Rosenbrock 2(3) method for stiff problems. The caller
gives the right-hand side as a closure and the work memory as slices: no allocation, `no_std`, no unsafe
code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 items are implemented and validated. Nothing is on crates.io yet; the crate has
`publish = false`. The owner performs the first publish using the
[release checklist](docs/release-checklist-0.1.md).

Every method is checked against an mpmath oracle at 70 digits: one step and the fixed-step solve in exact
arithmetic (bounds of a few units of rounding), the adaptive solves against the exact solutions of seven
test problems (bounds in units of the tolerance, measured with a float mirror of the method), and scipy
`solve_ivp` values as a coarse check. The step counts must agree with the mirror.

```rust
use ricemath_ode::{BS23, Options, solve, work_len};

let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut work = [0.0; work_len(4, 1)];
let stats = solve(&BS23, f, 0.0, 1.0, &mut y, &Options::default(), &mut work).unwrap();
// y[0] is close to exp(-1); stats counts the steps and the calls of f.
```

Dense output with `DOPRI5` uses the cubic Hermite form of each accepted step:

```rust
use ricemath_ode::{DOPRI5, Options, solve_dense, work_len};

let mut y = [1.0_f64];
let times = [0.0, 0.5, 1.0];
let mut out = [0.0; 3];
let mut work = [0.0; work_len(7, 1)];
let mut options = Options::default();
options.rtol = 1e-8;
options.atol = 1e-11;
let stats = solve_dense(
    &DOPRI5, |_, y, dy| dy[0] = -y[0], 0.0, &mut y,
    &times, &mut out, &options, &mut work,
).unwrap();
assert_eq!(out[0], 1.0);
assert!((out[1] - (-0.5_f64).exp()).abs() < 1e-6);
assert_eq!(out[2], y[0]);
assert!(stats.accepted > 0);
```

The dense interpolant is order 3 even with the fifth-order `DOPRI5` pair.

The crate is unit-neutral: `t` and `y` are in the units of the caller.

## Functions

Summaries and shortened ranges below follow `spec/*.yaml`; shared types and namespaces follow their
API documentation. The last two columns are the largest route O errors from
[the validation report](docs/validation-report.json), taking the maximum across reported methods.
Errors are normalized as `|y - o| / (u × scale)`: `u` is machine epsilon for rounding rows and 1 for
tolerance rows. These are measured errors, not absolute errors or guaranteed bounds; each fixture
has its own bound `k`. See `tests/common/mod.rs` and design point D12 in `PLAN.md`.
A tableau's value is its step measurement; `lu_factor` uses the combined LU-solve measurement.
A dash means no separate numerical measurement (types, namespaces and work-size helpers).

| Item | What it gives | Stated range (short form) | Largest O error, f64 | Largest O error, f32 |
|---|---|---|---|---|
| `CASH_KARP` | the CASH_KARP tableau of an embedded 5(4) pair | As step and solve | 1.650e+00 (step) | 2.154e+00 (step) |
| `error_norm` | the error norm of a step and the start step rule | No error result for norm; start: finite distinct times, state and derivative; work ≥ 2n | 9.377e-01 | 8.023e-01 |
| `initial_step` | the error norm of a step and the start step rule | No error result for norm; start: finite distinct times, state and derivative; work ≥ 2n | 2.204e+00 | 2.550e+00 |
| `solve_dense` | the solution at the output times from the cubic Hermite form of each accepted step | Finite t0 and state; nonempty finite monotone output times; output ≥ n × count; options and work | 1.055e+03 | 2.143e+02 |
| `DOPRI5` | the DOPRI5 tableau of an embedded 5(4) pair | As step and solve | 5.003e+00 (step) | 4.667e+00 (step) |
| `solve_event` | the first sign change of g(t, y) along the solution, found by bisection on the Hermite form | Finite times and state; options; work ≥ (S + 3)n | 6.431e+00 | 4.462e+00 |
| `RK4` | the classical RK4 tableau and a fixed-step solve with any tableau | Finite times and state; steps ≥ 1; work ≥ (S + 2)n | 1.201e+00 (step) | 6.507e-01 (step) |
| `solve_fixed` | the classical RK4 tableau and a fixed-step solve with any tableau | Finite times and state; steps ≥ 1; work ≥ (S + 2)n | 3.853e-01 | 3.000e-01 |
| `hermite` | the cubic Hermite value of an accepted step | Any t (extrapolates outside step); equal endpoints give NaN | 1.000e+00 | 4.391e-01 |
| `lu_factor` | the LU factorization with partial pivoting and the solve with it | n ≥ 1; matrix ≥ n², pivots and RHS ≥ n; zero pivot: SingularMatrix | 3.611e-01 (LU solve) | 1.894e-01 (LU solve) |
| `lu_solve` | the LU factorization with partial pivoting and the solve with it | n ≥ 1; matrix ≥ n², pivots and RHS ≥ n; zero pivot: SingularMatrix | 3.611e-01 | 1.894e-01 |
| `RKF45` | the RKF45 tableau of an embedded 5(4) pair | As step and solve | 2.430e+00 (step) | 1.784e+00 (step) |
| `rosenbrock23_work_len` | a Rosenbrock 2(3) method (the method of MATLAB ode23s) for stiff problems, one step and the adaptive solve | n state values; returns n² + 9n | — | — |
| `rosenbrock23_step` | a Rosenbrock 2(3) method (the method of MATLAB ode23s) for stiff problems, one step and the adaptive solve | Finite times and state; options; work ≥ n² + 9n; pivots ≥ n; singular W is an error | 5.990e+00 | 4.220e+00 |
| `rosenbrock23` | a Rosenbrock 2(3) method (the method of MATLAB ode23s) for stiff problems, one step and the adaptive solve | Finite times and state; options; work ≥ n² + 9n; pivots ≥ n; singular W is an error | 1.286e+03 | 6.253e+01 |
| `solve` | the adaptive driver of the embedded pairs, with an observer of the accepted steps | Finite times and nonempty finite state; valid options; work ≥ (S + 2)n; equal times leave state unchanged | 1.404e+02 | 6.569e+01 |
| `solve_with` | the adaptive driver of the embedded pairs, with an observer of the accepted steps | Finite times and nonempty finite state; valid options; work ≥ (S + 2)n; equal times leave state unchanged | 1.292e+01 | 1.292e+01 |
| `work_len` | the adaptive driver of the embedded pairs, with an observer of the accepted steps | S stages, n state values; returns (S + 2)n | — | — |
| `step` | one step of an explicit tableau with its error estimate | Finite t and h; nonempty state; stages ≥ Sn; output and error ≥ n | 5.003e+00 | 4.667e+00 |
| `BS23` | the Bogacki-Shampine 3(2) pair (4 stages, first same as last) | Any finite step; fixtures: h = 0.001, 0.1, 0.5, −0.25 on six problems | 2.025e+00 (step) | 8.834e-01 (step) |
| `Float` | Sealed arithmetic trait backed by libm | f32 and f64 | — | — |
| `Error` | Input and integration errors | Invalid input, small step, step limit, nonfinite value, singular matrix | — | — |
| `Options` | Tolerances and step limits | rtol 1e-3, atol 1e-6, automatic first step, infinite max step, 100000 steps by default | — | — |
| `Stats` | Step and evaluation counts | Every solve | — | — |
| `Accepted` | Borrowed endpoints and derivatives of an accepted step | Slices for one state dimension n | — | — |
| `Event` | Event flag, time and statistics | First detected sign change | — | — |
| `Tableau` | Explicit Runge-Kutta coefficients and orders | S stages; f64 coefficients | — | — |
| `VERSION` | Crate version from Cargo.toml | 0.1.0 | — | — |
| `cash_karp` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `control` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `dense` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `dopri5` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `event` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `fixed` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `hermite` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `linalg` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `rkf45` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `rosenbrock23` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `solve` (module) | Namespace for the corresponding items above | Same item ranges | — | — |
| `step` (module) | Namespace for the corresponding items above | Same item ranges | — | — |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
