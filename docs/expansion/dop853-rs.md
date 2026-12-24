# DOP853 in Rust (row ODE-DOP853-RS)

Later tasks for other languages read this note. Everything is in the module `ricemath_ode::dop853`
(`src/dop853.rs` and `src/dop853_solve.rs`, coefficients in `src/dop853_coeffs.rs`). The names are
not re-exported at the crate root, so the check of the language pages (which lists the root
exports) stays green until a language task adds them. When a language task exports them, it adds
a section for each name to its page.

## Signatures (all generic over `T: Float`, `f32` and `f64`)

```text
pub const fn dop853_work_len(n: usize) -> usize                      // 26 * n
pub fn dop853_step<T, F: FnMut(T, &[T], &mut [T])>(f: &mut F, t: T, h: T, y: &[T], k: &mut [T],
    y_new: &mut [T], err5: &mut [T], err3: &mut [T]) -> Result<(), Error<T>>
pub fn dop853_error_norm<T>(err5: &[T], err3: &[T], y0: &[T], y1: &[T], atol: T, rtol: T) -> T
pub fn dop853_dense_prepare<T, F>(f: &mut F, t: T, h: T, y: &[T], y_new: &[T], k: &mut [T],
    rc: &mut [T]) -> Result<(), Error<T>>
pub fn dop853_dense_eval<T>(t0: T, h: T, y0: &[T], rc: &[T], t: T, out: &mut [T])
pub fn dop853_solve<T, F>(f: F, t0: T, t1: T, y: &mut [T], options: &Options<T>,
    work: &mut [T]) -> Result<Stats, Error<T>>
pub fn dop853_solve_dense<T, F>(f: F, t0: T, y: &mut [T], t_out: &[T], y_out: &mut [T],
    options: &Options<T>, work: &mut [T]) -> Result<Stats, Error<T>>
pub fn dop853_solve_event<T, F, G>(f: F, g: G, t0: T, t1: T, y: &mut [T], options: &Options<T>,
    work: &mut [T]) -> Result<Event<T>, Error<T>>
```

There is no `Tableau` constant: the existing `Tableau<S>` has one error vector and no dense
output, so this is a new driver path. The old driver, `step` and every existing result are
unchanged (no existing source file was edited, apart from the two `mod` lines of `src/lib.rs`).

Memory: `k` holds 13 stages for `dop853_step` and 16 for `dop853_dense_prepare` (stage `j` at
`j * n .. (j + 1) * n`); `rc` holds 7 vectors of `n`. The drivers use `dop853_work_len(n)`
(`dop853_work_len(n + 1)` for the event function). `f` calls: 12 for each step (the 13th stage
is the first stage of the next step), 3 more for the dense output of a step, and only when an
output time or an event is in that step.

Error norm: `err = e5 / sqrt((e5 + 0.01 * e3) * n)` where `e5` and `e3` are the sums of squares
of `err5_i / sc_i` and `err3_i / sc_i`, `sc_i = atol + rtol * max(|y0_i|, |y1_i|)`. The error
vectors of the step already hold the factor `h`, so this equals `|h| * E5 / sqrt((E5 + 0.01 * E3) * n)`
of the vectors without `h`. A step is accepted when `err <= 1`; the step rule has the exponent
`-1/8`. The start step uses the rule of `initial_step` with order 7.

Dense output (order 7): `ydiff = y1 - y0`, `bspl = h f0 - ydiff`, `ydiff - h f1 - bspl` and four
vectors `h * sum_j d_ij k_j` over 16 stages; `y(t) = y0 + th (r0 + (1-th)(r1 + th (r2 + (1-th)(r3 +
th (r4 + (1-th)(r5 + th r6))))))`, `th = (t - t0) / h`.

## Coefficients and source

`src/dop853_coeffs.rs` is made by `tools/oracle/gen_dop853_coeffs.py` from
`docs/sources/dop853_coefficients.py` (sha256 in `PROVENANCE.md`): the decimal strings are copied,
no number is typed. `E3` is `B` minus the three offsets of the source, computed by the script.
The code of the crate is written new; only the numbers are from the source.
`docs/sources/` is not in the published packages (`Cargo.toml` `include` does not list it).

## Measured accuracy (tests/dop853.rs, all pass)

- Exact rational check (`tools/oracle/gen_dop853.py`, standard library): each row of `A` sums to
  `c` (residual 5.8e-29) and the weights meet all 200 order conditions of the rooted trees up to
  order 8 (residual 2.9e-29).
- Fixed steps on the oscillator: measured order between 7.5 and 8.8 (asserted), global.
- Dense output: local error ratio of one step of `h = 1` and `h = 0.5`: order between 7 and 9.5
  (asserted), error below 1e-7 at `h = 0.5`.
- `dop853_solve` at `rtol = 1e-13`, `atol = 1e-15` against mpmath (40 digits): within 1e-11 for
  `decay` and `oscillator` at six times. `dop853_solve_dense` at `rtol = 1e-12`: within 1e-9.
- The event of `cos t` at `pi/2`: time and state within 1e-9.

## Left out, with the reason

- **Items of the work list not done: none of the Rust functions.** The next items are open:
- **The BSD notice text.** `docs/sources/scipy-LICENSE.txt` did not arrive in this run (the offline
  run had only the coefficient file). `NEEDS_INPUT.json` asks for it. After it arrives, copy the
  licence text verbatim into `NOTICE` (item 6 refers to it) and check that
  `tools/gate.sh` still lists no `docs/sources/` file in the package.
- **`_u` versions (uncertainties).** This crate has no `_u` function for any existing method, so
  none was added; there is nothing to follow.
- **`solve_event_dir` form (direction filter) and `solve_integral` for DOP853.** Not written; the
  event function finds the first sign change in any direction. A later task can add a direction
  option on top of `dop853_dense_prepare` and `dop853_dense_eval`.
- **Batch and SIMD forms.** Not written.
- **Route X (scipy values).** Not used; the references are closed-form mpmath solutions
  (`decay`, `oscillator`). The `kepler` and `logistic` problems have no DOP853 reference yet.
- **The language folders and `capi/`.** Not changed, as the task says.

## Languages that have the functions now

- C (`capi/`, `docs/c-api.md`): all eight functions, `double` and `float` (the work length once).
- Go: all eight functions (`Dop853Solve` and the others), in pure Go, in `go/dop853.go`. Page: `docs/go.md`.
- WebAssembly and JavaScript: all eight functions (`dop853Solve` and the others), in `wasm/src/lib.rs` (function numbers 30 to 37) and `wasm/js/ode.js`. Page: `wasm/js/README.md`.
- Excel: `DOP853_WORK_LEN`, `DOP853_ERROR_NORM` and `DOP853_DENSE_EVAL`. The other five need a callback, which a cell cannot give. Page: `docs/excel.md`.
- Ada: not done yet.
- Not yet: C#, Java, Python, Perl, MATLAB and Octave, R, Fortran. COBOL and the Excel XLL have no folder.
