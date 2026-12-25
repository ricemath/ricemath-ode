# BDF of variable order 1 to 5 (Rust)

Row ODE-BDF-RS. The code is in `src/bdf.rs`, the spec in `spec/bdf.yaml`, the tests in `tests/bdf.rs`, the
reference values in `tests/data/bdf_reference.tab` (from `tools/oracle/gen_bdf.py`). No present function was
changed. `capi/` and the other language folders are not changed: the next tasks add them.

## When to choose BDF, Radau or Rosenbrock

- `bdf`: large systems, a cheap or banded Jacobian, accuracy of `rtol` `1e-3` to `1e-6`. One solve of order `n`
  per step; the Jacobian and the LU factors are reused over many steps.
- `radau5`: small or medium systems, strict tolerances, mass matrices, oscillating stiff modes. One solve of
  order `n` and one of order `2 n` per Newton iteration.
- `rosenbrock23`: small systems, cheap Jacobian, loose tolerance. No Newton iteration; the Jacobian is renewed
  in each step.

## New signatures

```rust
pub const fn bdf_work_len(n: usize) -> usize                      // 2 n^2 + 23 n
pub const fn bdf_fd_work_len(n: usize) -> usize                   // bdf_work_len(n) + 3 n
pub const fn bdf_band_work_len(n: usize, kl: usize, ku: usize) -> usize   // 2 band_len(n, kl, ku) + 23 n
pub fn bdf_interp<T: Float>(s: T, order: usize, d: &[T], out: &mut [T]) -> Result<(), Error<T>>
pub fn bdf<T, F, J>(f: F, jac: J, t0: T, t1: T, y: &mut [T], options: &Options<T>,
    work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>          // pivots: n
pub fn bdf_observe<T, F, J, O>(f: F, jac: J, obs: &mut O, span: (T, T), y: &mut [T],
    options: &Options<T>, work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>
pub fn bdf_fd<T, F>(f: F, t0: T, t1: T, y: &mut [T], options: &Options<T>,
    work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>
pub fn bdf_band<T, F, J>(f: F, jac: J, band: (usize, usize), span: (T, T), y: &mut [T],
    options: &Options<T>, work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>
pub fn bdf_fixed<T, F, J>(plan: (usize, u32), f: F, jac: J, time: (T, T), hist: &[T],
    y: &mut [T], work: &mut [T], pivots: &mut [usize]) -> Result<(), Error<T>>
```

`f(t, y, dy)` as in the other solvers. `jac(t, y, j)` writes the row-major `n * n` matrix `df/dy`; for
`bdf_band` it writes the band layout of `band_lu_factor` (`df_i/dy_j` at `ab[(kl + ku + i - j) + j (2 kl + ku + 1)]`).
`obs(t0, t1, order, d)` gets each accepted step: `d` holds the `order + 1` rows of `n` backward differences at
`t1`; `bdf_interp(s, order, d, out)` with `s = (t - t1) / (t1 - t0)` gives dense output. `bdf_fixed` takes fixed
steps of a fixed order from `order + 1` given states; the tests use it for the measured order.

## Method (derived, not copied)

- The method of order `k` is `sum_{j=1..k} (1/j) nabla^j y_{n+1} = h f(t_{n+1}, y_{n+1})`. It follows from
  `h D = -ln(1 - nabla)`. The generator derives the coefficients from the derivative of the interpolation
  polynomial at the newest node in exact rational arithmetic and checks them against this form.
- Predictor: the polynomial of the differences, `sum_j nabla^j y_n`. Corrector: simplified Newton with
  `I - (h / gamma_k) J`, `gamma_k = 1 + 1/2 + ... + 1/k`. The correction `d` is the new `nabla^(k+1) y_{n+1}`.
- Error of order `q`: `nabla^(q+1) y_{n+1} / ((q+1) gamma_q)`, for `q = k - 1, k, k + 1`. The order with the
  largest step factor `0.9 err^(-1/(q+1))` is used; the factor is limited to `[0.2, 10]`, kept at 1 below 1.2.
  The order and the step change only after `k + 1` steps of equal size (a rejection acts at once).
- Step change: the new differences are the polynomial evaluated at the new nodes,
  `sum_m (-1)^m C(i, m) sum_j (-1)^j C(rho m, j) nabla^j y_n`.
- Jacobian reuse: kept while Newton converges; renewed after a Newton failure with an old Jacobian or after a
  rejection. The factors are made again when `h / gamma_k` moved by more than 25 percent. Newton stops when the
  estimated remaining error is below 0.01 of the tolerance, and fails after 6 iterations or a rate of 0.95.
- Start: order 1 with `nabla y_0 = h f(t0, y0)` and the start step rule of `initial_step`.

## Measured accuracy

- Fixed order on a linear system against the mpmath matrix exponential, `h = 1/16 -> 1/32`: measured orders
  0.94, 1.95, 2.94, 3.92 and 4.89 for the orders 1 to 5 (test bound: between `k - 0.45` and `k + 0.7`).
- Robertson at `t = 0.4` against the mpmath Taylor solution (`rtol = 1e-8`): `1e-5` relative; at `t = 40` against
  scipy Radau: about `3e-7` relative, mass conserved to `1e-8`.
- Van der Pol with `mu = 1000` at `t = 500` against scipy Radau (`rtol = 1e-9`): about `2e-7` relative.
- Heat equation with 20 points and a tridiagonal Jacobian against its closed form: `1e-6` absolute; the band and
  the dense run give the same steps and agree to `1e-9`.

## Left out, with the reason

- Uncertainty versions (`_u`): the crate has no `_u` function for any ODE solver, so no first-order rule exists
  to follow; none added.
- Mass matrix: `bdf` solves `y' = f(t, y)` only; Radau covers `M y' = f`.
- Banded finite-difference Jacobian: `bdf_band` needs the band `jac` of the caller.
- NDF (the Klopfenstein-Shampine variant) and a sparse solve: not in this task.
- Error control of the Newton rate by iteration counts and a Gustafsson-type controller: the plain factor is used.
- Other languages (`capi/`, Java, Python, ...): later tasks.

## Languages that have the functions now

- Rust and Go: all BDF functions. WebAssembly/JavaScript: the solvers, interpolators and work lengths. Excel: the work lengths and interpolators (the solvers need callbacks). Ada: the work lengths and the interpolation function (the solvers need an Ada solver base that does not exist yet).
- C (`capi/`, `docs/c-api.md`): all functions, `double` and `float`.
- C#: all functions, `double` and `float` (`csharp/src/Ode.g.cs`).
- Java: not yet. The page `java/README.md` names each function and says it is not offered.
- Python: not yet. The C names are listed as an open gap in `python/tests/test_inventory.py`.
- Perl (`docs/perl.md`), MATLAB and Octave (`docs/matlab.md`), R (`r/README.md`), Fortran (`fortran/README.md`): not yet. Each page names the functions. COBOL and the Excel XLL have no code folder for these.
