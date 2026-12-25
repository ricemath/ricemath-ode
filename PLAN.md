# PLAN: ricemath-ode

Status 2026-12-01: all rows of release 0.1 are done; the owner publishes. Nothing is published;
`publish = false` remains set. Plan source: the owner's `ricemathplan` directory
(domains/num-numerics-core.md row NUM-4).

## Scope of release 0.1

Initial value problems `y' = f(t, y)`, `y(t0) = y0`, for `f32` and `f64`:

- Embedded explicit Runge-Kutta pairs with an adaptive step size: Bogacki-Shampine 3(2) (`BS23`, seed),
  Dormand-Prince 5(4) (`DOPRI5`), Fehlberg 4(5) (`RKF45`), Cash-Karp 5(4) (`CASH_KARP`). One driver
  (`solve`, `solve_with`) runs every pair; one function (`step`) makes one step of any tableau.
- Fixed-step solves (`solve_fixed`) with any tableau, and the classical RK4 tableau (`RK4`).
- Dense output (`solve_dense`) and event location (`solve_event`) from the cubic Hermite form of each
  accepted step (`hermite`, seed).
- One stiff method: the Rosenbrock 2(3) method of MATLAB `ode23s` (`rosenbrock23_step`, `rosenbrock23`),
  with an LU solve with partial pivoting (`lu_factor`, `lu_solve`).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation (the caller gives the work memory as
slices); no unsafe code; `publish = false` until the owner publishes; dependency `libm` only, no
dev-dependency.

Adjustments to the plan row NUM-4 and to the scope note (2026-12-01). The owner can change each one:

1. Hairer codes not read (licence check open). The methods are written from the published Butcher
   tableaux; the generator checks every order condition of every tableau in exact rational arithmetic.
2. DOP853 was not in 0.1; it is now in `src/dop853.rs` (see `docs/expansion/dop853-rs.md`). The text below is the 0.1 history. Its coefficients (several dozen long fractions) are in the Hairer code and in the
   book of Hairer, Norsett and Wanner; neither was read, and the seed session could not take the
   coefficients from a source it read. A later row can add `DOP853: Tableau<12>` when a source is read
   (the driver already takes any `Tableau<S>`).
3. Dense output is the cubic Hermite form (order 3), not the continuous extension of Dormand-Prince (order
   4, its coefficients are in the same unread sources). The fixture bounds of `solve_dense` were measured
   with this method.
4. Added: `BS23`, `RKF45`, `CASH_KARP` and `RK4` (cheap rows on the same driver; they give the rows
   disjoint files and the test problems more than one method).
5. The stiff method is the Rosenbrock 2(3) method (Shampine and Reichelt), not Radau IIA 5: Radau IIA 5
   needs a simplified Newton iteration with a complex 2 by 2 block solve and its own step control, too
   large for 0.1. No Verner pairs, no BDF/NDF, no DAE in 0.1.
6. The caller supplies the Jacobian of the stiff method (`jac(t, y, dfdy, dfdt)`); no finite-difference
   Jacobian in 0.1.

## Design points

| Point | Rule |
|---|---|
| D1 | `Float` (`src/float.rs`): a sealed trait for `f32` and `f64` with the constants and the `libm` functions the crate needs; `from_f64` rounds to the type. |
| D2 | `Tableau<S>` (`src/tableau.rs`, `#[non_exhaustive]`): `a`, `b`, `e = b - b_hat`, `c` as `f64` literals `p / q`, `order`, `error_order` (0: no estimate), `fsal`. The solution has the order of `b` (local extrapolation). `step_order() = min(order, error_order)` is the `q` of the step size rule. |
| D3 | `Error<T>` (`src/error.rs`, `#[non_exhaustive]`): `InvalidInput { name, reason }`, `StepSizeTooSmall { t, h }`, `TooManySteps { t }`, `NonFiniteValue { t }`, `SingularMatrix { column }`. Inputs are checked first, in the order of the arguments; helpers `crate::error::{invalid, check_finite, check_state, check_len}`. |
| D4 | `Options<T>` (`src/options.rs`): `rtol` 1e-3, `atol` 1e-6, `first_step` 0 (automatic), `max_step` infinite, `max_steps` 100000; `validate()`. `error_norm`: the RMS of `err_i / (atol + rtol max(|y0_i|, |y1_i|))`. `initial_step`: the usual start step rule of embedded Runge-Kutta codes (in the doc of `src/control.rs`). |
| D5 | `Stats` (`src/outcome.rs`): steps, accepted, rejected, evaluations of `f`, Jacobian calls. Every solve returns it. |
| D6 | `Accepted<'a, T>` holds one accepted step (`t0`, `t1`, `y0`, `y1`, `f0`, `f1`); `hermite` evaluates its cubic Hermite form. Dense output and events use only this form. `Event<T> { found, t, stats }`. |
| D7 | `step` makes one step of any explicit tableau into caller slices (`k`: `S n`, `y_new`, `err`: `n` each). Stage 1 (`k[0..n]`) is given by the caller. |
| D8 | The driver `solve_with` (rule in its doc): accept when the norm is at most 1; factor `min(10, max(0.2, 0.9 norm^(-1/(q+1))))`, at most 1 just after a rejection; `StepSizeTooSmall` at `h <= 16 EPSILON |t|`; `TooManySteps` at `max_steps` steps; first same as last reuse; the observer may stop the run. Work: `work_len(S, n) = (S + 2) n`. |
| D9 | Events: the first step where `g` changes sign (a zero at the start of the run does not count), then bisection of `g(t, hermite(t))` to adjacent floats; `y` is the Hermite state at the event. |
| D10 | `lu_factor` and `lu_solve`: Doolittle with the first largest pivot of each column, row-major `n n` matrix, caller `pivots`; a zero pivot gives `SingularMatrix`. |
| D11 | Rosenbrock 2(3): the formulas of `spec/rosenbrock23.yaml`; the same norm and step size rule as D8 with `q = 2`; `W = I - h d J` is factored once per step. Work: `n n + 9 n`, pivots `n`. |
| D12 | Accuracy. Each fixture row holds its bound `|y - o| <= k * unit * scale`: unit `eps` (`2^-52` or `2^-23`) for a single step, a fixed-step solve, the error norm, the start step, the Hermite form and the LU solve; unit `atol + rtol |o|` (the tolerance) for the adaptive solves, dense output and events. `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16 (eps rows) or 1 (tolerance rows). The step count of an adaptive solve row must be within `max(3, steps / 5)` of the mirror. |

One public module per row, declared in the seed. A stub holds only its doc (row, signatures, spec name,
method). Only the seed items are re-exported at the crate root now; the report row adds the other
re-exports, so no function row edits `src/lib.rs`.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites the paper of its
method with `read: none` and no locator. No code of the Hairer codes, SUNDIALS or `scipy.integrate` was
read or copied (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | mpmath at 70 digits: one step and the fixed-step solves in exact arithmetic with the exact rational coefficients; the exact (closed-form) solution of the test problems for the adaptive solves, dense output and events; the exact event times | `tools/oracle/formulas.py`, the `o` column |
| S | Independent mpmath calculations: the stage vector as a fixed point; `mpmath.odefun` (Taylor) for the small problems; Cramer's rule with `mpmath.det` for the LU rows; the Newton form with doubled nodes for the Hermite form; `mpmath.findroot` of the event functions; the inverse matrix of `W` for the Rosenbrock step; `mpmath.norm`. The generator stops when O and S differ (largest difference 7.5e-42 over 550 values) | the generator only |
| X | scipy `solve_ivp` (RK23, RK45, Radau) with the same tolerances, `numpy.linalg.solve`, numpy float64 of the error norm and the Hermite form: a coarse check | the `x` column |
| P | The step counts against the mirror; the local error order of each pair; `steps = accepted + rejected`; the observer sees adjacent steps; the Hermite form is exact for cubics; input error rows for every argument | `tests/common/`, the test files |

Test problems (`tests/common/problems.rs` mirrors `formulas.py`): decay, harmonic oscillator, logistic,
`y' = -2 t y`, Kepler with eccentricity 1/2, a stiff linear system (eigenvalues -1 and -1001) and
Prothero-Robinson with `lambda = -1e4`. Hard cases: backward integration, `t1 = t0`, `max_steps` too small,
a step size that falls below the time resolution, stiff problems with the explicit pairs (step count only
bounded by the mirror), output times at `t0` and at the end, an event at a step end.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
items are set from a float mirror of the method stated in the stub doc, not from the code of the row. If a
row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (method, problem, variant), the largest measured error in
units of the fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `step`, `solve`, `solve_with`, `error_norm`, `initial_step`, `hermite`, `BS23`, oracle, fixtures, stubs, specs, gate | - |
| DORMAND-PRINCE-5-4 | `dopri5`: `DOPRI5` | - |
| FEHLBERG-4-5 | `rkf45`: `RKF45` | - |
| CASH-KARP-5-4 | `cash_karp`: `CASH_KARP` | - |
| FIXED-STEP-RK4 | `fixed`: `RK4`, `solve_fixed` | - |
| LU-SOLVE | `linalg`: `lu_factor`, `lu_solve` | - |
| HERMITE-DENSE-OUTPUT | `dense`: `solve_dense` | Dormand-Prince row (its fixture rows use `DOPRI5`) |
| EVENT-LOCATION | `event`: `solve_event` | Dormand-Prince row |
| ROSENBROCK-2-3 | `rosenbrock23`: 3 items | LU row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 15 functions in f64 and f32 with C callbacks, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | Private WebAssembly module, JavaScript wrapper and types, native-bit fixture replay, docs/wasm.md and gate-checked Node example | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Private Python package `python/ricemath_ode` (ctypes over the C library), fixture replay with equal bits, thread test, docs/python.md and checked example | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the five
rows without a dependency run in parallel without conflicts.

## Later (not 0.1)

The Dormand-Prince continuous extension, Verner pairs, NDF,
a sparse linear solve. (Radau IIA 5 with a mass matrix, index 1 and a
finite-difference Jacobian is in `src/radau5.rs`; see `docs/expansion/radau-iia-rs.md`. BDF of
variable order 1 to 5, with dense, finite-difference and banded Jacobians, is in `src/bdf.rs`; see
`docs/expansion/bdf-rs.md`. Implicit equations `F(t, y, y') = 0` of index 1 are in `src/dae.rs`; see
`docs/expansion/implicit-equations-with-constraints.md`.)

## Not measured or not done in the seed

- The fixtures of the stub items were checked in the seed session with a throwaway test that wrote each
  stub method from its doc (all rows pass, f64 and f32); that test is not committed. The committed seed
  tests prove that the oracle values meet the bounds and that broken values fail (`tests/replay_guard.rs`).
- The float mirror uses the C library of the host for `exp`, `sin`, `cos`, `sqrt` and `pow`, the crate
  uses `libm`; the factor 4 covers the difference.
- Route X of the adaptive solves is coarse: scipy runs its own step control, so `x` is only near `o`.
  There is no route X for a single step or for the fixed-step solve.
- Route S `mpmath.odefun` runs only for `0 < t1 <= 10` on the small problems (time).
- No comparison with the tables of Hairer, Norsett and Wanner (not read, not on this machine).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
