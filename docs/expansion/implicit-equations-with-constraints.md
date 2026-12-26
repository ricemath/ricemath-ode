# Implicit equations with algebraic constraints, index 1 (Rust)

Row ODE-IMPLICIT-EQUATIONS-WITH-CONSTRAINTS-RS. The code is in `src/dae.rs`, the spec in `spec/dae.yaml`,
the tests in `tests/dae.rs`, the reference values in `tests/data/dae_reference.tab` (from
`tools/oracle/gen_dae.py`). Item S7 of `docs/sverif/expansion.md` waited for this design. No present
function changed; `src/bdf.rs` only made six private helpers visible inside the crate
(`pub(crate)`: `gamma`, `from_usize`, `binom`, `MAX_ORDER`, `ROWS`, `Shape`), so every result of `bdf` is
bit for bit the same. `capi/` and the other language folders are not changed by that row: the task `ODE-IMPLICIT-EQUATIONS-WITH-CONSTRAINTS-C-BINDINGS` adds them.

## Scope

- Index 1 only. A problem of index above 1 ends in an error (`StepSizeTooSmall` or `TooManySteps`, or the
  error of `dae_consistent_start` for a singular start matrix), never in a silent wrong result. The test
  `pendulum_of_index_3_gives_an_error` checks this with a pendulum in `x` and `y` with the length constraint.
- Use `radau5_mass` when the equation has the form `M y' = f(t, y)`.
- To lower the index of a mechanism by one: differentiate the constraint once in time and replace the
  constraint by its derivative. Example: the pendulum has `0 = x^2 + y^2 - L^2` (index 3). Differentiate it
  once: `0 = x u + y v` (index 2). Differentiate it again, and replace `u'` and `v'` by their equations:
  `0 = u^2 + v^2 - lambda (x^2 + y^2) - g y` (index 1: now `lambda` is in the constraint). Each step drops the
  index by one. The solution of the lowered problem satisfies the old constraint only when the start does,
  and a drift is possible; start from values that satisfy all lowered constraints.

## Method

In the notation of `src/bdf.rs`: order `k` from 1 to 5, `gamma_k = 1 + 1/2 + ... + 1/k`, differences
`D_j = nabla^j y_n`, step `h`. The equations are derived for the task text from the rule
`sum_j (1/j) nabla^j y = h y'` (read: via the task text; no other source was read; no code of another
library was read or remembered):

    y_pred = sum_{j=0..k} D_j,   psi = sum_{j=1..k} gamma_j D_j,   y = y_pred + d,   y' = (psi + gamma_k d) / h
    solve F(t + h, y_pred + d, (psi + gamma_k d) / h) = 0 for d, matrix dF/dy + c dF/dy', c = gamma_k / h
    error of order k: d / ((k + 1) gamma_k); after an accepted step d is nabla^(k+1)

Start: order 1, `D_0 = y0`, `D_1 = h yp0`. The first step is `1e-3 |y| / |y'|` (root mean square), limited
by the span and `max_step`. The factors are kept while `c` stays within 25 percent of the factored `c`;
the Newton step is multiplied by `2 / (1 + c' / c)`. Change of step, choice of order and the dense output
(`bdf_interp`) are those of `bdf`. All variables take part in the error test; `dae_differential` leaves
the algebraic ones out.

## New signatures

```rust
pub const fn dae_work_len(n: usize) -> usize                                   // n^2 + 24 n
pub const fn dae_fd_work_len(n: usize) -> usize                                // dae_work_len(n) + 4 n
pub const fn dae_band_work_len(n: usize, kl: usize, ku: usize) -> usize        // band_len(n, kl, ku) + 24 n
pub const fn dae_consistent_start_work_len(n: usize) -> usize                  // 2 n^2 + 6 n
pub const fn dae_consistent_start_fd_work_len(n: usize) -> usize               // + 4 n
pub fn dae<T, F, J>(residual: F, jacobian: J, span: (T, T), y: &mut [T], yp: &mut [T],
    options: &Options<T>, work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>
pub fn dae_observe<T, F, J, O>(residual: F, jacobian: J, obs: &mut O, span: (T, T),
    state: (&mut [T], &mut [T]), options: &Options<T>, mem: (&mut [T], &mut [usize]))
pub fn dae_differential<T, F, J>(residual: F, jacobian: J, differential: &[bool], span: (T, T),
    state: (&mut [T], &mut [T]), options: &Options<T>, mem: (&mut [T], &mut [usize]))
pub fn dae_fd<T, F>(residual: F, span: (T, T), state: (&mut [T], &mut [T]),
    options: &Options<T>, mem: (&mut [T], &mut [usize]))
pub fn dae_band<T, F, J>(residual: F, jacobian: J, band: (usize, usize), span: (T, T),
    state: (&mut [T], &mut [T]), options: &Options<T>, mem: (&mut [T], &mut [usize]))
pub fn dae_consistent_start<T, F, J>(residual: F, jacobian: J, t0: T, state: (&mut [T], &mut [T]),
    differential: &[bool], options: &Options<T>, mem: (&mut [T], &mut [usize]))
pub fn dae_consistent_start_fd<T, F>(residual: F, t0: T, state: (&mut [T], &mut [T]),
    differential: &[bool], options: &Options<T>, mem: (&mut [T], &mut [usize]))
// residual(t, y, yp, out); jacobian(t, y, yp, c, out) = dF/dy + c dF/dy' (dense, row-major;
// band layout of band_lu_factor for dae_band)
```

The task text wrote `dae(residual, jacobian, t0, t1, y, yp, options, work, pivots)`, nine arguments. The
lint standard of the crate (`too-many-arguments-threshold = 8`) allows no exception, so `dae` takes
`span = (t0, t1)`, as `bdf_observe` does. The same reason gives the tuples `state` and `mem`.

## Consistent start

`dae` checks `max |F(t0, y, yp)| <= 100 (atol + rtol) max(1, |y|, |yp|)`, and returns an `InvalidInput`
error of `y` that names `dae_consistent_start` when this fails. `dae_consistent_start` keeps `y_j` of each
differential variable and finds `yp_j` of it together with `y_j` of each algebraic variable by Newton. The
matrix has column `j` equal to `dF/dy'_j` (differential) or `dF/dy_j` (algebraic); both come from two calls of
`jacobian` with `c = 0` and `c = 1`. The step halves (at most 12 times) while the residual norm grows; at most
50 iterations; it stops at `max |F| <= (atol + rtol) max(1, |y|, |yp|)`. A singular matrix gives an error that
says the problem may have an index above 1.

## Measured accuracy

Robertson kinetics from `(1, 0, 0)` with `rtol = 1e-8`, `atol = 1e-12`, dense Jacobian, against the
mpmath 3-stage Radau IIA reference (two grids that agree to 1e-9), relative error:

| t | y1 | y2 | y3 |
|---|---|---|---|
| 0.4 | 4.7e-10 | 2.4e-9 | 3.2e-8 |
| 40 | 9.0e-8 | 2.7e-7 | 2.3e-7 |
| 4e4 | 4.8e-7 | 5.0e-7 | 2.0e-8 |

The test asks for 1e-5. The known solution `y1 = exp(-t)`, `y2 = sin t` (with `rtol = 1e-9`) and
`y = sqrt(1 + t^2)` for `y y' = t` agree to 1e-6. An equation without constraint agrees with `bdf_fd` to 1e-6.
The error at `t = 40` falls when `rtol` goes from `1e-4` to `1e-6` to `1e-8`.

## Left out, with the reason

- Uncertainty versions (`_u`, `_propagate`): the crate has no such version for any ODE solver, and no
  first-order rule exists for a step-size-controlled iterative solve. `f32` is the same code with `T = f32`
  (`f32_runs` in `tests/dae.rs`).
- A banded finite-difference Jacobian: the band form needs a Jacobian from the caller, as `bdf_band`.
- Index 2 and 3 and a mass matrix with variable structure: out of scope; use the index reduction above.
- A Jacobian-free Newton-Krylov solve and a sparse solve: not in the crate.

## Languages that have the functions now

- C library (`capi/`): all twelve functions, in `double` and in `float` (`rm_ode_dae`, `rm_ode_dae_observe`,
  `rm_ode_dae_differential`, `rm_ode_dae_fd`, `rm_ode_dae_band`, `rm_ode_dae_consistent_start`,
  `rm_ode_dae_consistent_start_fd` and the five `rm_ode_dae_*work_len` functions, each with the suffix `_f32`
  for `float`). The residual callback is `rm_ode_residual`, the Jacobian callback is `rm_ode_dae_jacobian`;
  the flags `differential` are one byte per variable. The test is `capi/tests/dae.rs`.
- Python: the ctypes layer declares the C prototypes; the Python names are not offered yet (the same open gap
  as `bdf`, see `PYTHON_GAP` in `python/tests/test_inventory.py`).
- C# (`csharp/`): all twelve functions, in `double` and `float`, with the delegates `Residual` and
  `DaeJacobian`; the test is `Dae` in `csharp/tests/Program.cs`, and the page has an example whose output the test checks.
- Java (`java/`): eleven of the twelve functions, in `double` and `float` (`dae`, `daeFd`, `daeBand`,
  `daeDifferential`, `daeConsistentStart`, `daeConsistentStartFd` and the five `*WorkLen` functions); the
  interfaces are `Residual` and `DaeJacobian`; the test is `DaeTest`, and the page has an example whose output
  `PageTest` checks. `rm_ode_dae_observe` is not offered, as `rm_ode_bdf_observe`: the page names the reason.
- Perl (`perl/`): the same eleven functions with the `_f32` twins; the test is `perl/t/07-dae.t`; `dae_observe`
  is named on the page with the reason.
- MATLAB and Octave (`matlab/`): six functions (`dae`, `dae_fd`, `dae_band`, `dae_differential`, `dae_consistent_start`, `dae_consistent_start_fd`), each in `double` and `single`; the test is `matlab/tests/test_dae.m`. `dae_observe` and the work-length functions are named on `docs/matlab.md` with the reason.
- R (`r/`): eleven of the twelve functions (the six solvers and the five `ode_dae_*work_len` functions), with `single = TRUE` for `float`; the test is `r/tests/testthat/test-dae.R`. `dae_observe` is named on `r/README.md` with the reason.
- Fortran (`fortran/`): the six solvers, in `double` only (as `bdf`); the test is `fortran/test/test_dae.f90`. `dae_observe` and the `_f32` forms are named on `fortran/README.md` with the reason.
- COBOL and the Excel XLL: none of the functions. As for `bdf`, they need a function pointer, and COBOL has no callback type and a worksheet cell cannot pass one. `cobol/README.md` and `docs/excel-xll.md` name each function with this reason, and `excel-xll/tests/harness.c` lists them.
- Go has every function (a native port in `go/dae.go`). WebAssembly and JavaScript have every function but `dae_observe` (`wasm/`). Ada has the five work length functions only, and the Excel add-in has the five work length functions only: the reasons are on their pages.
