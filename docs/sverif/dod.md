SVERIF definitions of done, written from the inputs only, 2026-12-06, base f48d3be

## Input limits

Read: PLAN.md (scope, design points D1 to D12, "Later (not 0.1)"), all 22 files of spec/ (name, module, status,
items, signatures, range_note, formula, validation fields), PROVENANCE.md, the `pub use` and `pub mod` lines of
src/lib.rs, the `pub fn` lines of src/ (grep only), the function names of capi/include/ricemath_ode.h, the
`func [A-Z]` lines of go/ and go/cgo/, the file names of python/ricemath_ode/ and wasm/js/ and the export
names named in them. Not read: function bodies, tests/, capi/tests/, go/*_test.go, python tests, tools/oracle/.
No test was run.

SKIPPED: download of upstream sources. No copy of scipy, SUNDIALS or the Hairer codes was looked for or used. The
upstream function list in D1.20 to D1.24 comes from the names in PLAN.md, the spec fields and PROVENANCE.md,
plus the public names of `scipy.integrate` as the author knows them. It is not checked against a source at the pinned
version (scipy 1.18.1). SVERIF-2 must check it where scipy is installed (`python -c "import scipy.integrate as s; print(dir(s))"`).
No reference value is written here. Every number a check needs is drawn by SVERIF-2 from the oracle (route O) or
upstream (route X).

Check kinds: CMD (command output), ORA (fresh oracle point not in tests/fixtures/ or tests/data/), PROP (property run over drawn inputs), READ (read the item).
"Public function" means every `pub fn` and `pub const` in the Rust modules listed by `pub mod` in src/lib.rs, and the
items of the spec files. The spec files list more items than the PLAN.md scope list (the PLAN.md list is older); both are in scope.

## D1 Scope complete

| Id | Statement | Input | Check |
|---|---|---|---|
| D1.1 | The Rust crate has `solve`, `solve_with`, `work_len`, `step`, `error_norm`, `initial_step`, `hermite` with the spec signatures. | PLAN.md scope; spec/solve.yaml, step.yaml, control.yaml, hermite.yaml signatures | CMD: `grep -n 'pub fn' src/*.rs` and compare each with the spec `signatures` field |
| D1.2 | The tableaus `BS23`, `DOPRI5`, `RKF45`, `CASH_KARP`, `RK4` exist as `pub const Tableau<S>` with the stage count S of the spec signature of each. | PLAN.md scope; spec/tableau.yaml, dopri5.yaml, rkf45.yaml, cash_karp.yaml, fixed.yaml | CMD: grep `pub const`; READ the stage count against the spec signature |
| D1.3 | The six fixed tableaus `EULER`, `MIDPOINT`, `HEUN`, `RALSTON`, `SSPRK3`, `RK38` exist with S = 1, 2, 2, 2, 3, 4. | spec/fixed_tableaus.yaml items, signatures | CMD: grep `pub const` |
| D1.4 | `solve_fixed`, `solve_fixed_richardson`, `richardson_work_len` exist with the spec signatures. | PLAN.md scope; spec/fixed.yaml, fixed_richardson.yaml | CMD: grep `pub fn` |
| D1.5 | `solve_dense` and `solve_integral` exist with the spec signatures. | spec/dense.yaml, solve_integral.yaml | CMD: grep `pub fn` |
| D1.6 | `solve_event` and `solve_event_dir` exist with the spec signatures. | PLAN.md D9; spec/event.yaml, event_dir.yaml | CMD: grep `pub fn` |
| D1.7 | `rosenbrock23_step`, `rosenbrock23`, `rosenbrock23_work_len`, `rosenbrock23_fd`, `rosenbrock23_fd_work_len`, `fd_jacobian` exist with the spec signatures. | PLAN.md scope; spec/rosenbrock23.yaml, rosenbrock23_fd.yaml, fd_jacobian.yaml | CMD: grep `pub fn` |
| D1.8 | `lu_factor`, `lu_solve`, `band_len`, `band_lu_factor`, `band_lu_solve`, `lu_det`, `lu_solve_transpose`, `band_lu_det`, `matrix_norm1`, `lu_rcond1` exist with the spec signatures. | PLAN.md D10; spec/linalg.yaml, band_lu.yaml, lu_extras.yaml, lu_rcond.yaml | CMD: grep `pub fn` |
| D1.9 | The types `Float`, `Error<T>`, `Options<T>`, `Accepted<'a, T>`, `Event<T>`, `Stats`, `Tableau<S>` exist; `Error` has exactly the five variants of PLAN.md D3 and is `#[non_exhaustive]`; `Tableau` is `#[non_exhaustive]`. | PLAN.md D1 to D6 | READ: src/error.rs, src/tableau.rs attributes |
| D1.10 | `Options::default()` has rtol 1e-3, atol 1e-6, first_step 0, max_step infinity, max_steps 100000, and `Options::validate` exists. | PLAN.md D4 | ORA: print `Options::<f64>::default()` in a scratch example; compare |
| D1.11 | `Stats` has the five counters of PLAN.md D5 (steps, accepted, rejected, f evaluations, Jacobian calls). | PLAN.md D5 | READ: src/outcome.rs field names |
| D1.12 | `VERSION` exists and equals the Cargo package version. | src/lib.rs `pub const VERSION` | CMD: print it in a scratch example; compare with Cargo.toml |
| D1.13 | Every item in `items` of every spec file is a `pub` item of the module named in the spec `module` field. | spec/*.yaml items, module | CMD: `python3 tools/check_specs.py` (if present) and a grep loop over the items |
| D1.14 | Every function of D1.1 to D1.8 is usable from the crate root (`ricemath_ode::name`) or its spec module path; any item reachable only through its module path is a doc finding. | src/lib.rs `pub use` lines vs spec items | CMD: compile a scratch example that imports each name. Root now re-exports 15 functions and 5 tableaus only (`pub use` lines 64 to 82); the rest is reached by module path |
| D1.15 | The f32 and f64 forms of each generic function exist: every public function is generic over `T: Float` and is called with `f32` and `f64` in a scratch example. | PLAN.md scope "for `f32` and `f64`"; spec signatures | CMD: compile and run a scratch example for each function with both types |
| D1.16 | No `todo!`, `unimplemented!`, `unreachable!` placeholder or stub error remains in src/. | PLAN.md "stub" wording; AGENTS.md | CMD: `grep -rn 'todo!\|unimplemented!' src/` returns nothing |
| D1.17 | No spec file has `status: planned`; all 22 have `status: implemented`. | spec/*.yaml status | CMD: `grep -L 'status: implemented' spec/*.yaml` prints nothing; `ls spec | wc -l` is 22 |
| D1.18 | The crate is `no_std` with default feature `std`, depends only on `libm`, has no dev-dependency, no `unsafe`, `publish = false`, licence `MIT OR Apache-2.0`. | PLAN.md owner rules | CMD: `cargo build --no-default-features`; `grep -n 'unsafe' src/*.rs`; READ Cargo.toml |
| D1.19 | No function in src/ allocates (no `Vec`, `Box`, `String`, `alloc`); work memory comes from caller slices. | PLAN.md owner rules | CMD: `grep -n 'Vec\|Box<\|String\|alloc' src/*.rs` |
| D1.20 | Upstream `scipy.integrate.solve_ivp` with RK23 maps to `solve` with `BS23`, and RK45 to `solve` with `DOPRI5`; both are in scope. | PLAN.md scope; PROVENANCE.md route X | READ plus CMD: both methods run on one new problem |
| D1.21 | Upstream items named by PLAN.md as not in 0.1 are absent and listed under "Later": DOP853 (with dense output), the Dormand-Prince continuous extension, Verner pairs, Radau IIA 5 (`Radau`), BDF/NDF (`BDF`), DAE index 1, finite-difference Jacobian in the stiff method of 0.1 (done later by `rosenbrock23_fd`), sparse or banded solve (done later by `band_lu_*`). | PLAN.md "Later (not 0.1)", adjustments 2, 3, 5, 6 | READ: each name is absent from `pub fn` and `pub const`, or the crate and spec say it is implemented |
| D1.22 | Upstream and Hairer items named in neither the PLAN.md scope nor its "Later" list are reported as findings: `LSODA`, `odeint`, `ode`, `complex_ode`, Adams methods of SUNDIALS, Rosenbrock codes of Hairer (`rodas`), `solve_bvp`, `OdeSolution` as an object. | PLAN.md vs author's knowledge of scipy.integrate (not checked at the pinned version, see SKIPPED) | READ: SVERIF-2 lists each as "in neither"; not a failure of the crate |
| D1.23 | Upstream event features of `solve_ivp` (terminal, direction) are covered: `solve_event` and `solve_event_dir` with direction -1, 0, 1. | spec/event.yaml, event_dir.yaml; PLAN.md D9 | READ; ORA: a direction case with a drawn problem |
| D1.24 | Upstream `t_eval` of `solve_ivp` is covered by `solve_dense` with output times. | spec/dense.yaml | READ |
| D1.25 | Every row of the PLAN.md "Rows" table that is marked done has its module and tests: each module of `pub mod` has a file in src/ and a test file named in its spec `validation` field. | PLAN.md Rows; spec validation | CMD: `ls tests/*.rs`; compare with spec validation fields |

## D2 Formula correct

| Id | Statement | Input | Check |
|---|---|---|---|
| D2.1 | For each of the 5 embedded and 6 fixed tableaus, one step with a drawn problem, `y0` and `h` (not a fixture point) agrees with the exact-rational step of the oracle within `k eps scale` (k as in PLAN.md D12). | PLAN.md D12, route O; spec/tableau.yaml formula | ORA: draw 5 points per tableau, f64 and f32 |
| D2.2 | `step` returns an error vector `err = h sum e_i k_i` and y_new = y + h sum b_i k_i with the tableau `e` and `b`. | PLAN.md D2, D7; spec/step.yaml formula | ORA: compare y_new and err with the oracle at drawn points; PROP: err is zero when `error_order` is 0 |
| D2.3 | Each tableau satisfies the order conditions up to its stated order in exact rational arithmetic (`b` sums to 1, `c_i = sum_j a_ij`, and the conditions up to the order). | PLAN.md adjustment 1, D2 | ORA: read the coefficients through a scratch program, check with Python `fractions`; READ for the tableau constants |
| D2.4 | `error_order` of each pair is the order of the embedded solution: local error of `err` falls as h^(error_order+1) on a smooth problem. | PLAN.md D2; PLAN.md route P | PROP: halve h, ratio of local errors is near 2^(q+1) for drawn problems |
| D2.5 | `solve` of each of the 4 adaptive pairs on 3 new problems with a closed form solution ends within the spec tolerance of the exact solution (`k (atol + rtol abs(o))`, k as D12), f64 and f32. | PLAN.md D8, D12; spec/solve.yaml formula | ORA: new t1 and y0 from the oracle |
| D2.6 | `solve` of the 4 pairs on the same problems is within the coarse route X bound of `scipy.integrate.solve_ivp` (RK23 for BS23, RK45 for DOPRI5) at the same tolerances. | PLAN.md route X | ORA: only where scipy is installed; else SKIPPED in the SVERIF-2 note |
| D2.7 | The step size rule is `factor = min(10, max(0.2, 0.9 norm^(-1/(q+1))))`, at most 1 just after a rejection; a step is accepted when norm <= 1. | PLAN.md D8; spec/solve.yaml | READ the doc of `solve_with`; PROP: observer step sizes follow the rule on a drawn problem |
| D2.8 | `error_norm` equals the RMS of `err_i / (atol + rtol max(abs(y0_i), abs(y1_i)))`, and for n = 1 equals the one term. | PLAN.md D4; spec/control.yaml formula | ORA: drawn vectors vs mpmath at 70 digits; route X numpy |
| D2.9 | `initial_step` follows the start step rule of the control.rs doc and gives a positive h for t1 > t0 and a negative h for t1 < t0, never larger than abs(t1 - t0). | PLAN.md D4; spec/control.yaml | ORA: drawn problems; PROP: sign and bound |
| D2.10 | `solve_fixed` with a tableau of order p over `steps` equal steps matches the exact-rational fixed-step oracle; its global error falls as steps^-p. | PLAN.md D12; spec/fixed.yaml, fixed_tableaus.yaml | ORA: 3 drawn problems; PROP: error ratio for steps and 2 steps |
| D2.11 | `solve_fixed_richardson` gives a value of higher order than the base tableau: its error at a drawn problem is below that of the plain solve with the same steps by about 2^p. | spec/fixed_richardson.yaml | ORA: drawn problem; the oracle gives the exact solution |
| D2.12 | `hermite` evaluates the cubic Hermite form `h00 y0 + h10 dt f0 + h01 y1 + h11 dt f1` and equals the Newton form with doubled nodes of route S. | PLAN.md D6; spec/hermite.yaml formula | ORA: drawn step data and t inside and outside the step |
| D2.13 | `solve_dense` output at each output time agrees with the exact solution within `k (atol + rtol abs(o))` (cubic Hermite, order 3). | PLAN.md adjustment 3, D12; spec/dense.yaml | ORA: drawn t_out including t0 and the end |
| D2.14 | `solve_integral` returns the integral of the solution (extra equations) equal to the oracle integral within the tolerance. | spec/solve_integral.yaml formula | ORA: drawn problem with a closed form |
| D2.15 | `solve_event` finds the event time within `k (atol + rtol abs(o))` of the exact time (route O, `mpmath.findroot`), and `y` is the Hermite state at the event. | PLAN.md D9; spec/event.yaml | ORA: new event functions on 3 problems |
| D2.16 | `solve_event_dir` finds the event only for the chosen sign change: direction +1 skips a downward crossing, -1 skips an upward crossing, 0 finds both. | spec/event_dir.yaml | ORA: a drawn problem with both crossings |
| D2.17 | `rosenbrock23_step` and `rosenbrock23` follow the formulas of spec/rosenbrock23.yaml (`W = I - h d J`, d = 1/(2+sqrt 2)); one step agrees with the inverse-matrix oracle. | PLAN.md D11; spec/rosenbrock23.yaml | ORA: drawn stiff linear problems; route S |
| D2.18 | `rosenbrock23` on the stiff system (eigenvalues -1, -1001) and Prothero-Robinson ends within the tolerance of the exact solution with far fewer steps than an explicit pair at the same tolerance. | PLAN.md test problems; spec/rosenbrock23.yaml | ORA: drawn t1; CMD: compare `stats.steps` |
| D2.19 | `fd_jacobian` agrees with the exact Jacobian of a drawn smooth `f` within the finite-difference bound the spec states; `rosenbrock23_fd` agrees with `rosenbrock23` using the exact Jacobian within the tolerance. | spec/fd_jacobian.yaml, rosenbrock23_fd.yaml | ORA: drawn f; route S |
| D2.20 | `lu_factor` and `lu_solve` solve `A x = b` with partial pivoting (first largest pivot): the solution agrees with Cramer's rule in mpmath and with `numpy.linalg.solve` (route X). | PLAN.md D10; spec/linalg.yaml | ORA: drawn matrices of n = 1 to 6 |
| D2.21 | `band_lu_factor` and `band_lu_solve` agree with `lu_solve` on the same matrix stored dense, for drawn kl, ku. | spec/band_lu.yaml | ORA: drawn band matrices |
| D2.22 | `lu_det` equals the determinant of the oracle (mpmath.det) with the sign of the row swaps; `band_lu_det` agrees with `lu_det` of the dense form. | spec/lu_extras.yaml | ORA: drawn matrices |
| D2.23 | `lu_solve_transpose` solves `A^T x = b`: `A^T x` reproduces `b`. | spec/lu_extras.yaml | PROP: residual of drawn systems |
| D2.24 | `matrix_norm1` is the maximum absolute column sum; `lu_rcond1` is an estimate that is at most the exact reciprocal condition number 1 / (norm1(A) norm1(A^-1)) and gives 1 for the identity. | spec/lu_rcond.yaml what, formula | ORA: mpmath inverse for drawn matrices |
| D2.25 | `work_len(S, n) = (S + 2) n`, `rosenbrock23_work_len(n) = n n + 9 n`, `rosenbrock23_fd_work_len(n) = n n + 12 n`, `band_len(n, kl, ku) = (2 kl + ku + 1) n`; a work slice of exactly this length is enough and one value less is `InvalidInput`. | PLAN.md D8, D11; spec range_note fields | CMD: call with exact and short slices |
| D2.26 | The result of an f32 solve is the f32 rounding of the exact result within the f32 bound of D12 (unit `2^-23`), not just the f64 bound. | PLAN.md D12 | ORA: same drawn points in f32 |

## D3 Edges

| Id | Statement | Input | Check |
|---|---|---|---|
| D3.1 | Each of the 14 time-stepping functions (`step`, `solve`, `solve_with`, `solve_fixed`, `solve_fixed_richardson`, `solve_dense`, `solve_integral`, `solve_event`, `solve_event_dir`, `rosenbrock23_step`, `rosenbrock23`, `rosenbrock23_fd`, `initial_step`, `fd_jacobian`) returns `InvalidInput` with the right `name` for NaN in t0, t1, t or h. | PLAN.md D3; spec range_note fields | CMD: scratch program, each call with NaN; check variant and name |
| D3.2 | The same 14 functions return `InvalidInput` for +infinity and -infinity in each finite-only float input. | PLAN.md D3 | CMD: same program |
| D3.3 | Each state input (`y`) that is empty or has NaN or infinity is `InvalidInput` (`solve`, `solve_fixed`, `solve_dense`, `solve_event`, `rosenbrock23`, `step`). | spec/solve.yaml range_note "y not empty and finite" | CMD |
| D3.4 | Inputs are checked in the order of the arguments: with two bad arguments the error names the first. | PLAN.md D3 | CMD: 2 bad arguments for each of 5 functions |
| D3.5 | `Options::validate` rejects rtol <= 0, atol < 0, NaN, negative `first_step`, `max_step <= 0` and `max_steps = 0` with the right name, as the spec states. | PLAN.md D4; spec/solve.yaml | CMD: each field set to each bad value |
| D3.6 | `solve` with `t1 = t0` returns `y` unchanged and default `Stats`. | spec/solve.yaml range_note | CMD: drawn y |
| D3.7 | Backward integration (`t1 < t0`) is supported by `solve`, `solve_fixed`, `rosenbrock23`, `solve_dense`, `solve_event` and agrees with the oracle. | PLAN.md hard cases | ORA: drawn problem integrated backward |
| D3.8 | `TooManySteps { t }` is returned when `max_steps` is too small, with `t` the time reached. | PLAN.md D3, D8 | CMD: `max_steps = 1` on a long problem; check t is within (t0, t1) |
| D3.9 | `StepSizeTooSmall { t, h }` is returned at `h <= 16 EPSILON abs(t)`, for a problem where `f` has a singularity. | PLAN.md D8 | CMD: drawn `y' = y^2` blow-up; check variant and h |
| D3.10 | `NonFiniteValue { t }` is returned when `f` gives NaN or infinity; at the first stage the `t` is t0. | PLAN.md D3; spec/solve.yaml | CMD: `f` that returns NaN |
| D3.11 | `SingularMatrix { column }` is reached from `lu_factor`, `lu_solve`, `band_lu_factor`, `band_lu_solve`, `lu_solve_transpose`, `rosenbrock23` and `rosenbrock23_fd` with a singular matrix, and `column` is the zero pivot column. | PLAN.md D10; spec range_note fields | CMD: zero column and a rank-deficient matrix |
| D3.12 | Each of the five `Error` variants is reachable from a public call (InvalidInput, StepSizeTooSmall, TooManySteps, NonFiniteValue, SingularMatrix); the `Display` text names the variant fields. | PLAN.md D3 | CMD: one call per variant, print the message |
| D3.13 | `hermite` with `t0 = t1` gives NaN and outside the step gives extrapolation, as the spec states. | spec/hermite.yaml range_note | CMD: t = t0, t1, midpoint, outside |
| D3.14 | `solve_dense` rejects empty, non-finite and non-monotone `t_out` and `t_out` in the wrong direction with `InvalidInput t_out`; an output time equal to t0 and one equal to the end are accepted. | spec/dense.yaml range_note; PLAN.md hard cases | CMD |
| D3.15 | `solve_event`: a zero of `g` at the start does not count; an event exactly at a step end is found once; no event gives `found = false`. | PLAN.md D9 and hard cases | CMD and ORA: drawn g with each case |
| D3.16 | `solve_event_dir` checks `direction` first: 2 and -2 give `InvalidInput direction` even when other inputs are bad. | spec/event_dir.yaml range_note | CMD |
| D3.17 | `solve_fixed` with `steps = 0` is `InvalidInput steps`; `solve_fixed_richardson` with `2 * steps` over the u32 range is `InvalidInput`. | spec/fixed.yaml, fixed_richardson.yaml range_note | CMD: steps = 0, steps = u32::MAX / 2 + 1 |
| D3.18 | Work or pivot slices that are too short give `InvalidInput` (never a panic) for each function with a work, pivots, k, y_new or err slice. | spec range_note fields | CMD: slices one value short for each function |
| D3.19 | No public function panics for any of: n = 1, a huge `t1`, `y` of subnormal values, `y` of the largest finite value. The result is a value or an `Error`. | PLAN.md owner rules; spec range_note | PROP: drawn extreme inputs under `catch_unwind` |
| D3.20 | Overflow in f32 where f64 is fine gives `NonFiniteValue` or a finite value by the f32 rule, never a silent wrong value: `y' = y`, y0 = 1e30, t1 = 10 in f32 gives an error, in f64 a finite value. | PLAN.md D3 | CMD: both types |
| D3.21 | Subnormal inputs (y0 = 1e-40 in f32, 1e-310 in f64) give a finite result of the right size, not 0 or NaN, for `solve`, `error_norm`. | spec range_note | ORA: drawn subnormals vs oracle |
| D3.22 | `lu_rcond1` with zero `anorm` or a zero estimate returns zero; negative or NaN `anorm` is `InvalidInput`. | spec/lu_rcond.yaml range_note | CMD |
| D3.23 | `lu_det` of a singular matrix is zero, not an error (the spec says the determinant may be zero); `lu_solve_transpose` with a zero U diagonal is `SingularMatrix`. | spec/lu_extras.yaml range_note | CMD |
| D3.24 | `fd_jacobian` rejects an empty `y`, a short `f0`, `jy`, `jt` or `work` slice, and a non-finite `t`. | spec/fd_jacobian.yaml range_note | CMD |
| D3.25 | `solve_integral` leaves extra outputs untouched, zeroes the leading n outputs first, and keeps the accepted contributions when an error occurs. | spec/solve_integral.yaml range_note | CMD: sentinel values in extra outputs; error run |
| D3.26 | Stiff problems with an explicit pair do not fail: step count is bounded by `max_steps`, and the result is `TooManySteps` or a correct answer. | PLAN.md hard cases | CMD: stiff system with `DOPRI5` |
| D3.27 | The observer of `solve_with` can stop the run and sees adjacent steps (`t1` of one step is `t0` of the next); with the first-same-as-last reuse the `f` count per accepted step is S - 1 (fsal). | PLAN.md D8, route P | CMD: counting observer and `Stats.evaluations` |

## D4 Properties

| Id | Statement | Input | Check |
|---|---|---|---|
| D4.1 | `steps = accepted + rejected` for each adaptive solve. | PLAN.md route P, D5 | PROP: drawn problems, 4 pairs and rosenbrock23 |
| D4.2 | Tighter tolerance means smaller error: error at rtol/100 is below error at rtol on drawn smooth problems (up to the float floor). | PLAN.md D4 | PROP |
| D4.3 | Linearity: for `y' = a y` the result for `y0 = c y0'` is c times the result for y0' (to rounding) for each explicit pair. | field (linear ODE) | PROP |
| D4.4 | Time reversal: integrating forward then backward over the same span returns the start within the tolerance, for each adaptive pair. | field | PROP |
| D4.5 | Conservation: the harmonic oscillator keeps `y1^2 + y2^2` within the tolerance times the span; Kepler with e = 1/2 keeps energy and angular momentum within the tolerance times the span. | PLAN.md test problems | PROP: drawn spans |
| D4.6 | Closure: the logistic problem stays in [0, 1] for y0 in [0, 1] within the tolerance. | PLAN.md test problems | PROP |
| D4.7 | Exactness: a tableau of order p integrates a polynomial `y' = t^(p-1)` exactly (to rounding) in one step. | PLAN.md D2 | PROP: each of 11 tableaus |
| D4.8 | `hermite` is exact for cubics; `hermite(t0) = y0`, `hermite(t1) = y1`; the derivative at the ends matches `f0` and `f1`. | PLAN.md route P; spec/hermite.yaml | PROP: random cubic |
| D4.9 | The step count is at most `max(3, steps / 5)` away from the float mirror (PLAN.md D12) for the same method; the SVERIF-2 check draws only new problems and compares the counts with its own count from the oracle method. | PLAN.md D12 | PROP: step count with a mirror in numpy |
| D4.10 | `solve_dense` equals `solve` at the end time, and output at t_out between steps is the Hermite form of its step. | PLAN.md D6 | PROP |
| D4.11 | Identity: `lu_solve` of the factored identity returns `b`; `lu_det` of the identity is 1; `lu_rcond1` of the identity is 1. | spec/lu_rcond.yaml | CMD |
| D4.12 | Round trip: `A x = b`, then the residual `A x - b` is below `n eps norm(A) norm(x)` for drawn well-conditioned matrices; transposed solve gives `A^T`. | field | PROP |
| D4.13 | Permutation: `lu_det` changes sign with a row swap of A. | field | PROP |
| D4.14 | `error_norm` is zero when `err` is zero and scales linearly with `err`; it is symmetric in `y0` and `y1`. | PLAN.md D4 | PROP |
| D4.15 | Event time monotonicity: the event time moves in the direction of a moved root of `g` (monotone under a shift of `g`). | field | PROP |
| D4.16 | Scale: scaling time (`t -> c t`, `f -> f / c`) leaves the solution unchanged within the tolerance. | field | PROP |
| D4.17 | Determinism: the same call twice gives equal bits, and `Stats` equal. | AGENTS.md (bit-equal replay), PLAN.md D5 | CMD |
| D4.18 | Richardson: with `steps` and `2 steps` the solution of `solve_fixed_richardson` lies between (or near) the `2 steps` result and the extrapolated value `(2^p y_2n - y_n) / (2^p - 1)`. | spec/fixed_richardson.yaml formula | ORA |

## D5 Bindings agree

Surfaces on the base: C (capi/, header capi/include/ricemath_ode.h), wasm (wasm/src/lib.rs and wasm/js/ode.js,
ode.d.ts), Go pure (go/), Go cgo (go/cgo/), Python ctypes (python/ricemath_ode/). pyo3, SIMD and any binding
not in the base are not checked. Further directories in docs/ (excel, matlab, perl) are docs only unless a source tree exists on the base.

| Id | Statement | Input | Check |
|---|---|---|---|
| D5.1 | The C header declares the f64 and f32 form of each Rust function: `rm_ode_{band_lu_det, band_lu_factor, band_lu_solve, error_norm, fd_jacobian, hermite, initial_step, lu_det, lu_factor, lu_rcond1, lu_solve, lu_solve_transpose, matrix_norm1, rosenbrock23, rosenbrock23_fd, rosenbrock23_step, solve, solve_dense, solve_event, solve_event_dir, solve_fixed, solve_fixed_richardson, solve_integral, solve_with, step}` and `_f32`. | header names | CMD: `grep -o 'rm_ode_[a-z0-9_]*(' capi/include/ricemath_ode.h`; compare with D1.1 to D1.8 |
| D5.2 | The C header has the helpers `rm_ode_band_len`, `rm_ode_work_len`, `rm_ode_richardson_work_len`, `rosenbrock23_work_len` and `_fd_work_len`, `rm_ode_method_stages`, `rm_ode_default_options`, `rm_ode_validate_options`, `rm_ode_error_kind`, `rm_ode_error_kind_name`, `rm_ode_version`. | header names | CMD: grep |
| D5.3 | The C header names a method code for each of the 11 tableaus (BS23, DOPRI5, RKF45, CASH_KARP, RK4, EULER, MIDPOINT, HEUN, RALSTON, SSPRK3, RK38) and `rm_ode_method_stages` returns the stage count of D1.2 and D1.3. | header `RM_ODE_METHOD_*` | CMD: C program calls it for each code |
| D5.4 | The C status codes map the five Rust variants one to one (`RM_ODE_INVALID_INPUT`, `_STEP_SIZE_TOO_SMALL`, `_TOO_MANY_STEPS`, `_NON_FINITE_VALUE`, `_SINGULAR_MATRIX`), with `RM_ODE_OK`, `RM_ODE_NULL_POINTER`, `RM_ODE_PANIC`, `RM_ODE_UNKNOWN_ERROR` added; detail (t, h, column, name) is returned. | header; PLAN.md D3 | CMD: a C call per variant; compare `rm_ode_error_kind_name` |
| D5.5 | C functions return `RM_ODE_NULL_POINTER` for a null required pointer, and never abort for any input of D3 (panic is caught as `RM_ODE_PANIC`). | header status list | CMD: null pointer per function; D3.1 inputs |
| D5.6 | wasm exports each function of D5.1 in f64 and f32 (names from `functionNames`), plus the helpers; the `.d.ts` file types each one. | wasm/js/ode.js, ode.d.ts | CMD: `node` script prints `functionNames`; compare with the C list |
| D5.7 | wasm maps the status codes to `OdeError` with the `STATUS` table (OK, INVALID_INPUT, STEP_SIZE_TOO_SMALL, ...) and the five variants. | wasm/js/ode.js `STATUS`, `OdeError` | CMD: Node call per variant |
| D5.8 | Go pure has `Solve`, `SolveWith`, `SolveFixed`, `SolveFixedRichardson`, `SolveDense`, `SolveIntegral`, `SolveEvent`, `SolveEventDir`, `Step`, `ErrorNorm`, `InitialStep`, `Hermite`, `LuFactor`, `LuSolve`, `BandLuFactor`, `BandLuSolve`, `LuDet`, `LuSolveTranspose`, `BandLuDet`, `MatrixNorm1`, `LuRcond1`, `FdJacobian`, `Rosenbrock23Step`, `Rosenbrock23`, `Rosenbrock23Fd`, the work length helpers, `NewTableau` and the tableau values. | `grep -n '^func [A-Z]' go/*.go` | CMD: grep; compare with D1.1 to D1.8 |
| D5.9 | Go cgo has the same functions as the C header in f64 and f32 (`SolveF32` and so on), `DefaultOptions`, `ValidateOptions`, `ErrorKind`, `ErrorKindName`, `MethodStages`, `Version`. | `grep -n '^func [A-Z]' go/cgo/odecgo.go` | CMD: grep; list each function of D5.1 with no Go form as a finding |
| D5.10 | Go errors (go/errors.go) map the five variants to typed errors with the same detail as the Rust variant. | go/errors.go | CMD: `go test` is not run by this row's author; SVERIF-2 calls each variant |
| D5.11 | Python ctypes (python/ricemath_ode/) exposes each function of D5.1 in f64 and f32 and `OdeError` with the five variants; `__init__.pyi` types them. | python/ricemath_ode/__init__.py, `__init__.pyi`, `_errors.py` | CMD: `python -I -c 'import ricemath_ode as r; print(dir(r))'` with the C library path set by the caller |
| D5.12 | Every binding replays the fixtures in tests/fixtures/cases.tsv and cases_f32.tsv (and tests/data/*.tsv) within the route tolerance of PLAN.md D12; the replay in Python and wasm is bit-equal to Rust. | PLAN.md Rows (WASM, PYTHON rows); D12 | CMD: run each binding's replay and print the largest error in units of the bound |
| D5.13 | Each binding agrees with Rust on fresh points: for 5 drawn inputs per function and type the C, wasm, Go and Python results equal the Rust results (bit-equal for C, wasm, Python; within 1 ulp for Go pure). | PLAN.md D12 | ORA: scratch driver per binding; compare |
| D5.14 | Each binding returns the same error variant and detail as Rust for the inputs of D3.1 to D3.5, D3.8 to D3.11 and D3.17 (NaN, infinity, step limit, singular matrix, steps = 0). | D3 | CMD: one table of (input, variant) for each binding |
| D5.15 | A callback (`f`, `g`, `jac`) that fails or throws is turned into the binding's error, not a crash, in C, wasm, Go cgo and Python. | header; wasm/js/ode.js; python/ricemath_ode/_functions.py `callback` | CMD: callback that raises |
| D5.16 | The C library is thread safe: two threads calling `rm_ode_solve` with their own memory give the same answers as one thread. | PLAN.md Rows (C-LIBRARY thread test) | CMD: scratch C program with two threads |
| D5.17 | `PLAN.md` still says C, wasm and Python are "later" in places; the done bar includes them by owner decision (plans 13 and 41). A stale PLAN.md line is a doc finding, not a failure. | task text | READ |

## D6 Docs

| Id | Statement | Input | Check |
|---|---|---|---|
| D6.1 | Every `pub` item of src/ (function, constant, type, trait, field, variant) has a `///` or `//!` doc; `#![deny(missing_docs)]` is set in src/lib.rs. | AGENTS.md lint standard | CMD: `RUSTDOCFLAGS='-D missing_docs' cargo doc --no-deps` |
| D6.2 | The doc of each public function states units (time unit of t, state unit of y), the valid range, and the citation (paper, `read:` state) from its spec. | spec citations, range_note | READ: each of the 40 or so public functions |
| D6.3 | The doc of each public function says which f32 rule applies: published f64 coefficients compute in f64 and round once (tableaus), general algorithms use the caller's type (`solve`, LU). | owner decision D45 | READ: each doc; CMD: grep for the words "f32" in each module |
| D6.4 | Each public function has at least one doc example that compiles and runs (`cargo test --doc`), and each example output equals a value the oracle gives at its input within the spec tolerance. | task text D6 | CMD: `cargo test --doc` (SVERIF-2 may run tests); ORA: example value |
| D6.5 | Each spec file has a `citations` field whose entries match PROVENANCE.md (name, year), and no citation gives a locator (page, equation number) with `read: none`. | PLAN.md "Sources"; AGENTS.md citation rule | READ: spec citations vs PROVENANCE.md; CMD grep for `p\.` or `eq\.` |
| D6.6 | Docs for each binding (docs/c-api.md, wasm.md, go.md, python.md) list every function of that binding and the error mapping. | docs/*.md names | CMD: grep each function name of D5 in its doc |
| D6.7 | Docs and comments name no development branch, no build machine and no absolute path of a machine. | task text limits | CMD: `grep -rn '/home/\|/Users/' docs src go python wasm capi README.md` |
| D6.8 | README table, CHANGELOG and version agree: version 0.1.0 in Cargo.toml, CHANGELOG, `VERSION`; the PLAN.md status line says all rows done. | PLAN.md Rows (RELEASE-0-1-DRY-RUN) | READ |
| D6.9 | `docs/validation-report.json` lists every public function with its largest measured error, and the figures can be reproduced by `examples/validation_report.rs`. | PLAN.md Rows (REPORT) | CMD: run the example and diff against the file |
| D6.10 | PROVENANCE.md lists each source used by the generators and the statement about GPL, LGPL, Numerical Recipes, Hairer and SUNDIALS code holds: no file of the repository quotes their text. | PROVENANCE.md; AGENTS.md denylist | CMD: grep for known names; READ |

## D7 Tests mean what they say

| Id | Statement | Input | Check |
|---|---|---|---|
| D7.1 | Each fixture value comes from the oracle (the `o` column) or upstream (the `x` column); the generators in tools/oracle produce every row of tests/fixtures/ and tests/data/. | PLAN.md routes O, X; AGENTS.md fixture rule | CMD: run each generator into a scratch folder (mpmath installed) and diff with the files |
| D7.2 | tests/fixtures/MANIFEST holds a hash of each fixture file and the check passes. | tools/gate.sh MANIFEST step | CMD: `bash tools/gate.sh` step output |
| D7.3 | No fixture value was produced by the crate: no test or tool writes a fixture from a crate call. | PLAN.md fixture rule | READ: tools/ for any writer of tests/fixtures; the crate is not an import of the generators |
| D7.4 | No test tolerance is wider than the spec bound: `k * unit * scale` with k a power of two at least 4 times the mirror error, at least 16 (eps rows) or 1 (tolerance rows). | PLAN.md D12 | CMD: print every k of the fixture files; check each is a power of two within the rule |
| D7.5 | Each tolerance in a test file is read from the fixture row, or equals the value in the spec; no test has a constant tolerance wider than 16 eps for a single-step row. | PLAN.md D12 | CMD: `grep -n '1e-\|EPSILON' tests/*.rs` and READ each wider than the rule |
| D7.6 | No test has `#[ignore]` without a reason string, and no test has `#[should_panic]` without an `expected` text. | task text D7 | CMD: `grep -rn '#\[ignore' tests src` |
| D7.7 | Every spec `validation` entry names a test that exists. | spec validation fields | CMD: compare names with `grep -rn 'fn ' tests/` |
| D7.8 | Each test file of a function proves an input error row for each argument (route P). | PLAN.md route P | CMD: count `InvalidInput` names per file against the signature arguments |
| D7.9 | The guard test fails when a fixture value is broken: a changed `o` value in a scratch copy of the fixture makes the replay fail. | PLAN.md "Not measured" (replay_guard) | CMD: copy, change one digit, run the replay in the scratch folder |
| D7.10 | Mutation testing: the mutants record in docs/mutants/ shows no surviving mutant except the ones that have a stated reason. | docs/mutants; task text (mutants at the bar) | READ the list; CMD: spot check three mutants by hand in a scratch copy |
| D7.11 | `tools/gate.sh` runs, exits 0 and its last line is `GATE GREEN`; lint (clippy) has no `allow` and no new `expect`. | AGENTS.md | CMD: run the gate with run-local temporary and cache folders; `grep -rn 'allow(' src tests` |
