# Radau IIA of order 5 (Rust): expansion note

Row `ODE-RADAU-IIA-RS`. Module `ricemath_ode::radau5` (`src/radau5.rs`, `src/radau5_coef.rs`), spec
`spec/radau5.yaml`, test `tests/radau5.rs`, generator `tools/oracle/gen_radau5.py`, data
`tests/data/radau5.tsv`. Later tasks for other languages read the signatures below. `capi/` and the
other language folders are not changed.

## New signatures

```rust
pub const fn radau5_work_len(n: usize) -> usize                 // 6 n^2 + 16 n
pub const fn radau5_fd_work_len(n: usize) -> usize              // radau5_work_len(n) + 3 n
pub fn radau5_tableau<T: Float>() -> ([T; 3], [[T; 3]; 3])      // nodes c and matrix A
pub fn radau5_interp<T: Float>(theta: T, y0: &[T], z: &[T], out: &mut [T]) -> Result<(), Error<T>>
pub fn radau5<T, F, J>(f: F, jac: J, t0: T, t1: T, y: &mut [T], options: &Options<T>,
    work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>          // pivots: 3 n
pub fn radau5_observe<T, F, J, O>(f: F, jac: J, obs: &mut O, span: (T, T), y: &mut [T],
    options: &Options<T>, work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>
pub fn radau5_mass<T, F, J>(f: F, jac: J, mass: &[T], span: (T, T), y: &mut [T],
    options: &Options<T>, work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>
pub fn radau5_fd<T, F>(f: F, t0: T, t1: T, y: &mut [T], options: &Options<T>,
    work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>
pub fn radau5_mass_fd<T, F>(f: F, mass: &[T], span: (T, T), y: &mut [T], options: &Options<T>,
    work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>
```

`f(t, y, dy)` as in the other solvers. `jac(t, y, j)` writes the row-major `n * n` matrix `df/dy`.
`obs(t0, t1, y0, z)` gets each accepted step; `z` holds the `3 n` stage increments. `mass` is a
row-major `n * n` matrix; a singular `mass` gives equations of index 1. The tuple `span = (t0, t1)`
is used where the argument count would pass 8 (clippy limit).

## Method (derived, not copied)

- Nodes: zeros of the right Radau polynomial, `(4 - sqrt 6) / 10`, `(4 + sqrt 6) / 10`, 1.
  Matrix: `A_ij` = integral of the Lagrange basis `L_j` from 0 to `c_i`. The crate computes both at run
  time from this definition; no constant is typed. The generator derives the nodes from the zeros of
  `P3(2x-1) - P2(2x-1)` with mpmath and the matrix from the collocation conditions, and the test compares.
- Newton matrix: `B = A^-1` has one real eigenvalue `gamma` and one complex pair. A real similarity `T`
  (a null vector of `B - gamma I` and two columns of `B - gamma I`) gives `T^-1 B T = diag(gamma, C)`,
  `C` a real 2 by 2 block. Each iteration makes one real solve of order `n` with `(gamma / h) M - J` and
  one solve of order `2 n` for the pair (the complex solve in real form), with the present `lu_factor`
  and `lu_solve`.
- Error estimate of order 3: `err = ((gamma / h) M - J)^-1 (f(t0, y0) - sum_i L_i(0) F_i)`, where `L_i(0)` is
  the Lagrange basis of the three nodes at 0. It comes from the embedded formula
  `y1_hat = y0 + h (g0 f0 + sum b_hat_i F_i)` with `g0 = 1 / gamma` and `b_hat_i = b_i - g0 L_i(0)`, which
  has order 3 for every `g0` (stage order 3 and the three quadrature conditions). The filter is the
  already factored real matrix.
- Step size factor `0.9 err^(-1/4)`, limited to `[0.2, 8]`; after a rejection the factor is at most 1.
- Start guess for Newton from the previous collocation polynomial; zero for the first step.
- Dense output: the collocation polynomial (degree 3) through `y0` and the three stage values.
- Jacobian reuse: kept while Newton needs at most 3 iterations and the step is accepted; renewed after a
  Newton failure with an old Jacobian or a slow Newton run. The Newton matrices are factored again in
  each attempt (they depend on `h`).
- Newton failure: the step is halved and the attempt counts as rejected. The loop is bounded by
  `max_steps` (`TooManySteps`) and by `StepSizeTooSmall`.

## Measured accuracy

- Measured order from fixed steps (`h = 1/4, 1/8, 1/16`, linear system): between 4.7 and 5.6 (test bound;
  the expected value is 5).
- Stiff linear system with eigenvalues near `-1000` and `-2` against the mpmath matrix exponential:
  within `1e-7` relative at `rtol = 1e-10`.
- Robertson at `t = 0.4` against the mpmath Taylor solution: `1e-6` relative; at `t = 40` against scipy
  Radau: `1e-5` relative, mass conserved to `1e-8`.
- Van der Pol with `mu = 1000` at `t = 500` against scipy Radau: `1e-4` relative.
- Index 1 system against its closed form: `1e-7` relative.

## Left out, with the reason

- Banded Jacobian and banded LU: the Newton matrices are dense; the band form of the `2 n` system needs
  its own storage rule. A later row can add `radau5_band`.
- Uncertainty versions (`_u`): the crate has no `_u` function for the stiff solvers or any ODE solver, so no
  first-order rule exists to follow; none added.
- Mass matrix with observer: `radau5_observe` has no `mass` argument (argument limit of the lint).
- Higher-index equations: only index 1 is supported (the error estimate of algebraic rows is not scaled
  as in the specialised codes).
- Newton step-size prediction from the iteration count and a Gustafsson step controller: not added; the
  plain factor above is used.

## Languages that have the functions now

- Rust and Go: all Radau IIA functions. WebAssembly/JavaScript: the solvers, interpolators and work lengths. Excel: the work lengths and interpolators (the solvers need callbacks). Ada: the work lengths and the interpolation function (the solvers need an Ada solver base that does not exist yet).
- C (`capi/`, `docs/c-api.md`): all functions, `double` and `float`.
- C#: all functions, `double` and `float` (`csharp/src/Ode.g.cs`).
- Java: not yet. The page `java/README.md` names each function and says it is not offered.
- Python: not yet. The C names are listed as an open gap in `python/tests/test_inventory.py`.
- Perl (`docs/perl.md`), MATLAB and Octave (`docs/matlab.md`), R (`r/README.md`), Fortran (`fortran/README.md`): not yet. Each page names the functions. COBOL (`cobol/README.md`) and the Excel XLL (`docs/excel-xll.md`): not yet. Each page names the functions.
