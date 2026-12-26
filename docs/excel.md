# ricemath-ode, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter.

## Install

The functions `ODE.*` are not in AppSource or any other registry. Build them from a checkout of the repository. There are two add-ins. Choose one and load only that one, because both use the same names.

- **Office add-in** (`excel/`): works in Excel on the web, Mac and Windows. It needs Node 22 or later, the Rust `wasm32-unknown-unknown` target and a local HTTPS server. The install steps are in [Technical notes](#technical-notes).
- **XLL add-in** (`excel-xll/`): works in 64-bit Excel for Windows desktop only. It needs no web server. The install steps are on the [XLL page](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel-xll.md).

Use the Office add-in if you are not sure. Use the XLL only if you work in Windows desktop Excel and want native calls.

After the add-in loads, type `=ODE.WORK_LEN(7,2)` in a cell. The result is `18`.

## Quick start

Type a formula in a cell. Commas separate arguments and array columns. Semicolons separate array rows. Localized Excel can use other separators. The program `excel/examples/example.ts` runs ten formulas through the add-in code. Eight give a result and two give an error. Run it from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ode.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (12 significant digits)
=ODE.ERROR_NORM({0.1},{1},{1},1,0) | 0.100000000000
=ODE.HERMITE({0;1;0;1;0;3},0.5,{0}) | 0.125000000000
=ODE.LU_SOLVE({2},1,{0},{6}) | 3.00000000000
=ODE.BAND_LEN(3,1,1) | 12.0000000000
=ODE.ROSENBROCK23_WORK_LEN(2) | 22.0000000000
=ODE.DOP853_WORK_LEN(2) | 52.0000000000
=ODE.RADAU5_WORK_LEN(2) | 56.0000000000
=ODE.BDF_INTERP(0,1,1,{2;0.5}) | 2.00000000000
=ODE.WORK_LEN(-1,2) | #NUM!: stages: invalid range or value
=ODE.LU_FACTOR({0},1,{0}) | #VALUE!
```

## Functions

Each name links to its section. Excel reads ranges row by row. Extra cells past the requested size are ignored. Units of time and state are your choice but must agree. Counts are whole numbers from 0 to 16777216.

| Excel name | Arguments, units and ranges | Library function |
|---|---|---|
| [`ODE.ERROR_NORM`](#error_norm) | `err` (state-unit estimates, may be empty), `y0`, `y1` (state units, at least as many cells as `err`), `atol` (nonnegative state units), `rtol` (nonnegative, dimensionless); each scale `atol+rtol*max(abs(y0),abs(y1))` must be nonzero | `control::error_norm` |
| [`ODE.HERMITE`](#hermite) | `step` (exactly six rows: `t0`, `t1`, `y0`, `y1`, `f0`, `f1`), `t` (time), `out` (range whose cell count selects the component count, capped by the `y0` row length); endpoint times use their first cell, states have state units and derivatives state/time units | `hermite::hermite` |
| [`ODE.WORK_LEN`](#work_len) | `stages` (tableau stage count), `n` (state dimension); returns a dimensionless work-value count, saturating on overflow | `solve::work_len` |
| [`ODE.RICHARDSON_WORK_LEN`](#richardson_work_len) | `stages` (tableau stage count), `n` (state dimension); returns a dimensionless work-value count, saturating on overflow | `fixed::richardson_work_len` |
| [`ODE.LU_FACTOR`](#lu_factor) | `a` (original square matrix), `n`, `pivots` (placeholder range of at least `n` cells); returns one row of `n*n` LU entries followed by `n` swap indices | `linalg::lu_factor` |
| [`ODE.LU_SOLVE`](#lu_solve) | `a` (square LU factors), `n`, `pivots` (square swaps), `b` (at least `n` values); returns a solution column | `linalg::lu_solve` |
| [`ODE.BAND_LEN`](#band_len) | `n`, `kl`, `ku`; returns dimensionless band storage length `L`, saturating on overflow | `linalg::band_len` |
| [`ODE.BAND_LU_FACTOR`](#band_lu_factor) | `ab` (original band storage), `n`, `kl`, `ku`, `pivots` (placeholder range of at least `n` cells); returns one row of `L` band factors followed by `n` swap indices | `linalg::band_lu_factor` |
| [`ODE.BAND_LU_SOLVE`](#band_lu_solve) | `ab` (band factors), `n`, `kl`, `ku`, `pivots` (band swaps), `b` (at least `n` values); returns a solution column | `linalg::band_lu_solve` |
| [`ODE.LU_DET`](#lu_det) | `a` (square LU factors), `n`, `pivots` (square swaps); returns the determinant in matrix units raised to `n` | `linalg::lu_det` |
| [`ODE.LU_SOLVE_TRANSPOSE`](#lu_solve_transpose) | `a` (square LU factors), `n`, `pivots` (square swaps), `b` (at least `n` values); returns the solution column for the transposed original matrix | `linalg::lu_solve_transpose` |
| [`ODE.BAND_LU_DET`](#band_lu_det) | `ab` (band factors), `n`, `kl`, `ku`, `pivots` (band swaps); returns the determinant in matrix units raised to `n` | `linalg::band_lu_det` |
| [`ODE.MATRIX_NORM1`](#matrix_norm1) | `a` (original square matrix), `n`; returns the largest absolute column sum in matrix units | `linalg::matrix_norm1` |
| [`ODE.LU_RCOND1`](#lu_rcond1) | `a` (square LU factors), `n`, `pivots` (square swaps), `anorm` (original matrix 1-norm, finite and nonnegative, matrix units), `work` (placeholder range of at least `2*n` cells); returns a dimensionless reciprocal condition estimate | `linalg::lu_rcond1` |
| [`ODE.ROSENBROCK23_WORK_LEN`](#rosenbrock23_work_len) | `n` (state dimension); returns dimensionless work length `n*n+9*n`, saturating on overflow | `rosenbrock23::rosenbrock23_work_len` |
| [`ODE.ROSENBROCK23_FD_WORK_LEN`](#rosenbrock23_fd_work_len) | `n` (state dimension); returns a dimensionless finite-difference Rosenbrock work-value count, saturating on overflow | `rosenbrock23::rosenbrock23_fd_work_len` |
| [`ODE.DOP853_WORK_LEN`](#dop853_work_len) | `n` (state dimension); returns a dimensionless DOP853 work-value count `26*n`, saturating on overflow | `dop853::dop853_work_len` |
| [`ODE.DOP853_ERROR_NORM`](#dop853_error_norm) | `err5`, `err3`, `y0`, `y1` (state-unit ranges; `err3`, `y0` and `y1` have at least as many cells as `err5`), `atol` (nonnegative state units), `rtol` (nonnegative, dimensionless); returns a dimensionless error norm | `dop853::dop853_error_norm` |
| [`ODE.DOP853_DENSE_EVAL`](#dop853_dense_eval) | `t0` (time), `h` (step size, not zero), `t` (time), `y0` (state units), `rc` (at least `7*n` dense values from the library); returns a state column | `dop853::dop853_dense_eval` |
| [`ODE.RADAU5_WORK_LEN`](#radau5_work_len) | `n` (state dimension); returns a dimensionless Radau IIA work-value count `6*n*n+16*n`, saturating on overflow | `radau5::radau5_work_len` |
| [`ODE.RADAU5_FD_WORK_LEN`](#radau5_fd_work_len) | `n` (state dimension); returns a dimensionless finite-difference Radau IIA work-value count, saturating on overflow | `radau5::radau5_fd_work_len` |
| [`ODE.BDF_WORK_LEN`](#bdf_work_len) | `n` (state dimension); returns a dimensionless BDF work-value count `2*n*n+23*n`, saturating on overflow | `bdf::bdf_work_len` |
| [`ODE.BDF_FD_WORK_LEN`](#bdf_fd_work_len) | `n` (state dimension); returns a dimensionless finite-difference BDF work-value count, saturating on overflow | `bdf::bdf_fd_work_len` |
| [`ODE.BDF_BAND_WORK_LEN`](#bdf_band_work_len) | `n` (state dimension), `kl`, `ku` (band widths); returns a dimensionless banded BDF work-value count, saturating on overflow | `bdf::bdf_band_work_len` |
| [`ODE.DAE_WORK_LEN`](#dae_work_len) | `n` (state dimension); returns a dimensionless DAE work-value count `n*n+24*n`, saturating on overflow | `dae::dae_work_len` |
| [`ODE.DAE_FD_WORK_LEN`](#dae_fd_work_len) | `n` (state dimension); returns a dimensionless finite-difference DAE work-value count, saturating on overflow | `dae::dae_fd_work_len` |
| [`ODE.DAE_BAND_WORK_LEN`](#dae_band_work_len) | `n` (state dimension), `kl`, `ku` (band widths); returns a dimensionless banded DAE work-value count, saturating on overflow | `dae::dae_band_work_len` |
| [`ODE.DAE_CONSISTENT_START_WORK_LEN`](#dae_consistent_start_work_len) | `n` (state dimension); returns a dimensionless work-value count of the start repair `2*n*n+6*n`, saturating on overflow | `dae::dae_consistent_start_work_len` |
| [`ODE.DAE_CONSISTENT_START_FD_WORK_LEN`](#dae_consistent_start_fd_work_len) | `n` (state dimension); returns a dimensionless finite-difference work-value count of the start repair, saturating on overflow | `dae::dae_consistent_start_fd_work_len` |
| [`ODE.RADAU5_INTERP`](#radau5_interp) | `theta` (dimensionless position in the step), `y0` (state units), `z` (at least `3*n` stage increments from the library); returns a state column | `radau5::radau5_interp` |
| [`ODE.BDF_INTERP`](#bdf_interp) | `s` (dimensionless position), `order` (1 to 5), `n` (state dimension), `d` (at least `(order+1)*n` differences from the library); returns a state column | `bdf::bdf_interp` |

Not in this language: bdf, bdf_band, bdf_fd, dae, dae_band, dae_consistent_start, dae_consistent_start_fd, dae_differential, dae_fd, dae_observe, radau5, radau5_fd, radau5_mass, radau5_mass_fd, dop853_dense_prepare, dop853_solve, dop853_solve_dense, dop853_solve_event, dop853_step, fd_jacobian, initial_step, rosenbrock23, rosenbrock23_fd, rosenbrock23_step, solve, solve_dense, solve_event, solve_event_dir, solve_fixed, solve_fixed_richardson, solve_integral, solve_with, step
These functions need a callback, which a cell cannot give. Use the [JavaScript package](https://github.com/ricemath/ricemath-ode/blob/main/docs/wasm.md) for them.

A matrix `a` has at least `n*n` entries in row-major order. Band storage `ab` has at least `(2*kl+ku+1)*n` entries. Pivot ranges hold zero-based swap indices. Storage ranges (`pivots`, `work`, `out`) are never changed. Put the factor part and the pivot part of a factorisation row in separate ranges before you use them.

### `error_norm`

- **In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

- **Call:** `=ODE.ERROR_NORM(err, y0, y1, atol, rtol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `err` | cell range (numbers) | state | state-unit estimates, may be empty | Finite numbers only. |
  | `y0` | cell range (numbers) | state | state units, at the start of the step, at least as many cells as `err` | Finite numbers only. |
  | `y1` | cell range (numbers) | state | state units, at least as many cells as `err` | Finite numbers only. |
  | `atol` | single cell (number) | state | nonnegative state units | Finite numbers only. |
  | `rtol` | single cell (number) | none | nonnegative, dimensionless | Finite numbers only. |

- **Result:** one dimensionless number: the weighted error of the step. A value of 1 or less means the step is good. Each scale `atol+rtol*max(abs(y0),abs(y1))` must be nonzero. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.ERROR_NORM(err, y0, y1, atol, rtol)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It divides each error by `atol + rtol * max(|y0|, |y1|)` and takes the root mean square.

### `hermite`

- **In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

- **Call:** `=ODE.HERMITE(step, t, out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `step` | cell range (numbers) | none | exactly six rows: `t0`, `t1`, `y0`, `y1`, `f0`, `f1` | Finite numbers only. |
  | `t` | single cell (number) | time | time | Finite numbers only. |
  | `out` | cell range (numbers) | none | range whose cell count selects the component count, capped by the `y0` row length | Finite numbers only. |

- **Result:** endpoint times use their first cell, states have state units and derivatives state/time units. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.HERMITE(step, t, out)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.

### `work_len`

- **In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

- **Call:** `=ODE.WORK_LEN(stages, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `stages` | single cell (number) | none (count) | tableau stage count | Whole number, 0 to 16777216. |
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.WORK_LEN(stages, n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.

### `richardson_work_len`

- **In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

- **Call:** `=ODE.RICHARDSON_WORK_LEN(stages, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `stages` | single cell (number) | none (count) | tableau stage count | Whole number, 0 to 16777216. |
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.RICHARDSON_WORK_LEN(stages, n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It adds the work space of one run to the room for the extra results.

### `lu_factor`

- **In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

- **Call:** `=ODE.LU_FACTOR(a, n, pivots)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | cell range (numbers) | matrix | original square matrix | Finite numbers only. |
  | `n` | single cell (number) | none (count) | n | Whole number, 0 to 16777216. |
  | `pivots` | cell range (numbers) | none | placeholder range of at least `n` cells | Finite numbers only. |

- **Result:** returns one row of `n*n` LU entries followed by `n` swap indices. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.LU_FACTOR(a, n, pivots)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.

### `lu_solve`

- **In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

- **Call:** `=ODE.LU_SOLVE(a, n, pivots, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | cell range (numbers) | matrix | square LU factors | Finite numbers only. |
  | `n` | single cell (number) | none (count) | n | Whole number, 0 to 16777216. |
  | `pivots` | cell range (numbers) | none | square swaps | Finite numbers only. |
  | `b` | cell range (numbers) | right-hand side | at least `n` values | Finite numbers only. |

- **Result:** returns a solution column. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.LU_SOLVE(a, n, pivots, b)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It applies the row swaps, then solves forward and then backward.

### `band_len`

- **In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

- **Call:** `=ODE.BAND_LEN(n, kl, ku)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | n | Whole number, 0 to 16777216. |
  | `kl` | single cell (number) | none (count) | kl | Whole number, 0 to 16777216. |
  | `ku` | single cell (number) | none (count) | ku | Whole number, 0 to 16777216. |

- **Result:** returns dimensionless band storage length `L`, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.BAND_LEN(n, kl, ku)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.

### `band_lu_factor`

- **In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

- **Call:** `=ODE.BAND_LU_FACTOR(ab, n, kl, ku, pivots)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ab` | cell range (numbers) | matrix | original band storage | Finite numbers only. |
  | `n` | single cell (number) | none (count) | n | Whole number, 0 to 16777216. |
  | `kl` | single cell (number) | none (count) | kl | Whole number, 0 to 16777216. |
  | `ku` | single cell (number) | none (count) | ku | Whole number, 0 to 16777216. |
  | `pivots` | cell range (numbers) | none | placeholder range of at least `n` cells | Finite numbers only. |

- **Result:** returns one row of `L` band factors followed by `n` swap indices. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.BAND_LU_FACTOR(ab, n, kl, ku, pivots)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It does Gaussian elimination with row swaps, inside the band.

### `band_lu_solve`

- **In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

- **Call:** `=ODE.BAND_LU_SOLVE(ab, n, kl, ku, pivots, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ab` | cell range (numbers) | matrix | band factors | Finite numbers only. |
  | `n` | single cell (number) | none (count) | n | Whole number, 0 to 16777216. |
  | `kl` | single cell (number) | none (count) | kl | Whole number, 0 to 16777216. |
  | `ku` | single cell (number) | none (count) | ku | Whole number, 0 to 16777216. |
  | `pivots` | cell range (numbers) | none | band swaps | Finite numbers only. |
  | `b` | cell range (numbers) | right-hand side | at least `n` values | Finite numbers only. |

- **Result:** returns a solution column. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.BAND_LU_SOLVE(ab, n, kl, ku, pivots, b)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It applies the row swaps and solves forward and then backward inside the band.

### `lu_det`

- **In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

- **Call:** `=ODE.LU_DET(a, n, pivots)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | cell range (numbers) | matrix | square LU factors | Finite numbers only. |
  | `n` | single cell (number) | none (count) | n | Whole number, 0 to 16777216. |
  | `pivots` | cell range (numbers) | none | square swaps | Finite numbers only. |

- **Result:** returns the determinant in matrix units raised to `n`. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.LU_DET(a, n, pivots)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### `lu_solve_transpose`

- **In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

- **Call:** `=ODE.LU_SOLVE_TRANSPOSE(a, n, pivots, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | cell range (numbers) | matrix | square LU factors | Finite numbers only. |
  | `n` | single cell (number) | none (count) | n | Whole number, 0 to 16777216. |
  | `pivots` | cell range (numbers) | none | square swaps | Finite numbers only. |
  | `b` | cell range (numbers) | right-hand side | at least `n` values | Finite numbers only. |

- **Result:** returns the solution column for the transposed original matrix. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.LU_SOLVE_TRANSPOSE(a, n, pivots, b)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It solves with the two parts in the reverse order and then undoes the row swaps.

### `band_lu_det`

- **In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

- **Call:** `=ODE.BAND_LU_DET(ab, n, kl, ku, pivots)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ab` | cell range (numbers) | matrix | band factors | Finite numbers only. |
  | `n` | single cell (number) | none (count) | n | Whole number, 0 to 16777216. |
  | `kl` | single cell (number) | none (count) | kl | Whole number, 0 to 16777216. |
  | `ku` | single cell (number) | none (count) | ku | Whole number, 0 to 16777216. |
  | `pivots` | cell range (numbers) | none | band swaps | Finite numbers only. |

- **Result:** returns the determinant in matrix units raised to `n`. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.BAND_LU_DET(ab, n, kl, ku, pivots)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### `matrix_norm1`

- **In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

- **Call:** `=ODE.MATRIX_NORM1(a, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | cell range (numbers) | matrix | original square matrix | Finite numbers only. |
  | `n` | single cell (number) | none (count) | n | Whole number, 0 to 16777216. |

- **Result:** returns the largest absolute column sum in matrix units. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.MATRIX_NORM1(a, n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It adds the absolute values in each column and takes the largest sum.

### `lu_rcond1`

- **In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

- **Call:** `=ODE.LU_RCOND1(a, n, pivots, anorm, work)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | cell range (numbers) | matrix | square LU factors | Finite numbers only. |
  | `n` | single cell (number) | none (count) | n | Whole number, 0 to 16777216. |
  | `pivots` | cell range (numbers) | none | square swaps | Finite numbers only. |
  | `anorm` | single cell (number) | matrix | original matrix 1-norm, finite and nonnegative, matrix units | Finite numbers only. |
  | `work` | cell range (numbers) | none | placeholder range of at least `2*n` cells | Finite numbers only. |

- **Result:** returns a dimensionless reciprocal condition estimate. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.LU_RCOND1(a, n, pivots, anorm, work)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It estimates the size of the inverse with at most five rounds of the Hager method.

### `rosenbrock23_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

- **Call:** `=ODE.ROSENBROCK23_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns dimensionless work length `n*n+9*n`, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.ROSENBROCK23_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.

### `rosenbrock23_fd_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

- **Call:** `=ODE.ROSENBROCK23_FD_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless finite-difference Rosenbrock work-value count, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.ROSENBROCK23_FD_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.

### `dop853_work_len`

- **In plain words:** Tells you how big the work space must be for the DOP853 functions. DOP853 is a method of order 8.

- **Call:** `=ODE.DOP853_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count, `26*n`, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.DOP853_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It multiplies `n` by 26: 16 stages, 3 work vectors and 7 dense vectors.

### `dop853_error_norm`

- **In plain words:** Tells you how big the error of a DOP853 step is, compared with what you accept. A step is good when the value is at most 1.

- **Call:** `=ODE.DOP853_ERROR_NORM(err5, err3, y0, y1, atol, rtol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `err5` | range | state | order 5 error estimates, read row by row | May be empty. |
  | `err3` | range | state | order 3 error estimates | At least as many cells as `err5`. |
  | `y0` | range | state | state at the start of the step | At least as many cells as `err5`. |
  | `y1` | range | state | state at the end of the step | At least as many cells as `err5`. |
  | `atol` | single cell (number) | state | absolute tolerance | Nonnegative. |
  | `rtol` | single cell (number) | none | relative tolerance | Nonnegative. |

- **Result:** returns a dimensionless error norm. It is 0 for empty ranges. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.DOP853_ERROR_NORM(err5, err3, y0, y1, atol, rtol)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It scales each error value by `atol + rtol * max(abs(y0), abs(y1))` and combines the two vectors with the weight of the method.

### `dop853_dense_eval`

- **In plain words:** Gives you the state at a time inside a DOP853 step, from the dense values that the library made for that step.

- **Call:** `=ODE.DOP853_DENSE_EVAL(t0, h, t, y0, rc)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t0` | single cell (number) | time | time at the start of the step | Finite. |
  | `h` | single cell (number) | time | step size | Not 0. |
  | `t` | single cell (number) | time | time that you want | Inside the step; outside it extrapolates. |
  | `y0` | range | state | state at the start of the step | At least one cell. |
  | `rc` | range | state | the dense values of the step | At least 7 times as many cells as `y0`. |

- **Result:** returns a state column, one value for each cell of `y0`. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.DOP853_DENSE_EVAL(t0, h, t, y0, rc)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It evaluates a polynomial of order 7 with the dense values.

### `radau5_work_len`

- **In plain words:** Tells you how big the work space must be for the Radau IIA functions. Radau IIA is a method of order 5 for stiff problems.

- **Call:** `=ODE.RADAU5_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count `6*n*n+16*n`, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.RADAU5_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It gives six matrices of size `n * n` and sixteen arrays of size `n`.

### `radau5_fd_work_len`

- **In plain words:** Tells you how big the work space must be for the Radau IIA functions that make their own Jacobian.

- **Call:** `=ODE.RADAU5_FD_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.RADAU5_FD_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It adds three arrays of size `n` to the work space of `radau5`.

### `bdf_work_len`

- **In plain words:** Tells you how big the work space must be for the BDF functions. BDF is a method of variable order for stiff problems.

- **Call:** `=ODE.BDF_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count `2*n*n+23*n`, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.BDF_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It gives two matrices of size `n * n` and 23 arrays of size `n`.

### `bdf_fd_work_len`

- **In plain words:** Tells you how big the work space must be for the BDF functions that make their own Jacobian.

- **Call:** `=ODE.BDF_FD_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.BDF_FD_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It adds room for the finite difference Jacobian to the work space of `bdf`.

### `bdf_band_work_len`

- **In plain words:** Tells you how big the work space must be for the BDF functions with a banded Jacobian.

- **Call:** `=ODE.BDF_BAND_WORK_LEN(n, kl, ku)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |
  | `kl` | single cell (number) | none (count) | lower band width | Whole number, 0 to 16777216. |
  | `ku` | single cell (number) | none (count) | upper band width | Whole number, 0 to 16777216. |

- **Result:** Returns a dimensionless work-value count, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.BDF_BAND_WORK_LEN(n, kl, ku)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It adds the room for the band storage to the work space of `bdf`.

### `dae_work_len`

- **In plain words:** Tells you how big the work space must be for the DAE functions (implicit equations `F(t, y, y') = 0` of index 1).

- **Call:** `=ODE.DAE_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count `n*n+24*n`, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.DAE_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It gives one matrix of size `n * n` and 24 arrays of size `n`.

### `dae_fd_work_len`

- **In plain words:** Tells you how big the work space must be for the DAE function that makes its own Jacobian.

- **Call:** `=ODE.DAE_FD_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.DAE_FD_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It adds room for `4*n` values to the work space of `dae`.

### `dae_band_work_len`

- **In plain words:** Tells you how big the work space must be for the DAE function with a banded Jacobian.

- **Call:** `=ODE.DAE_BAND_WORK_LEN(n, kl, ku)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |
  | `kl` | single cell (number) | none (count) | lower band width | Whole number, 0 to 16777216. |
  | `ku` | single cell (number) | none (count) | upper band width | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.DAE_BAND_WORK_LEN(n, kl, ku)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It adds the room for the band storage to `24*n` values.

### `dae_consistent_start_work_len`

- **In plain words:** Tells you how big the work space must be for the repair of the start values of a DAE.

- **Call:** `=ODE.DAE_CONSISTENT_START_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count `2*n*n+6*n`, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.DAE_CONSISTENT_START_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It gives two matrices of size `n * n` and six arrays of size `n`.

### `dae_consistent_start_fd_work_len`

- **In plain words:** Tells you how big the work space must be for the repair of the start values when the library makes the Jacobian.

- **Call:** `=ODE.DAE_CONSISTENT_START_FD_WORK_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 0 to 16777216. |

- **Result:** returns a dimensionless work-value count, saturating on overflow. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.DAE_CONSISTENT_START_FD_WORK_LEN(n)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It adds room for `4*n` values to the work space of the start repair.

### `radau5_interp`

- **In plain words:** Gives you the state at a position inside a Radau IIA step, from the stage increments that the library made for that step.

- **Call:** `=ODE.RADAU5_INTERP(theta, y0, z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | single cell (number) | none | position in the step | 0 is the start and 1 is the end; outside it extrapolates. |
  | `y0` | range | state | state at the start of the step | At least one cell. |
  | `z` | range | state | the stage increments of the step | At least 3 times as many cells as `y0`. |

- **Result:** Returns a state column, one value for each cell of `y0`. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.RADAU5_INTERP(theta, y0, z)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It evaluates the polynomial of degree 3 through the start state and the three stage values.

### `bdf_interp`

- **In plain words:** Gives you the state at a position inside a BDF step, from the difference table that the library kept for that step.

- **Call:** `=ODE.BDF_INTERP(s, order, n, d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | single cell (number) | none | position, 0 at the last accepted time | Finite. |
  | `order` | single cell (number) | none (count) | order of the method | Whole number, 1 to 5. |
  | `n` | single cell (number) | none (count) | state dimension | Whole number, 1 to 16777216. |
  | `d` | range | state | the differences of the step | At least `(order+1)*n` cells. |

- **Result:** Returns a state column with `n` values. All calculations use double precision. Excel has no single-precision form.
- **Errors:** `#NUM!` when an input is not valid or not finite: check the cell range, its size and the counts. `#VALUE!` for any other core error, for example a singular matrix: check that the matrix can be inverted. Hover over the cell to read the message `input: reason`.
- **Example:** type `=ODE.BDF_INTERP(s, order, n, d)` with your own cells. Checked formulas are in [Quick start](#quick-start).
- **Method:** It sums the backward differences with Newton weights. With `s = 0` it gives the last accepted state.

## Errors

| Cause | Excel cell |
|---|---|
| Input not valid, not finite, or a count out of range | `#NUM!` |
| Other core errors, for example a singular matrix | `#VALUE!` |

Hover over the cell to read the message `input: reason`. A negative stage count gives `#NUM!` with `stages: invalid range or value`.

## Number types

- All values are double precision (`f64`). There is no single-precision form in Excel.
- Ranges must hold finite numbers. Text, blanks and cell errors are rejected.

## Accuracy

The add-in returns the same bits as the Rust core. The test `excel/tests/replay.test.ts` compares each reference row with the Rust result. The test `excel/tests/docs.test.ts` runs the example of this page and compares its output.

Not in this language: error_norm_batch, hermite_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md).

- Unreleased: the Excel add-ins (Office.js and XLL) are in the repository. They are in no registry. Build them from a checkout.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

## Technical notes

The XLL has its own page: [Excel XLL](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel-xll.md).

The private add-in in `excel/` is unpublished (no AppSource or npm upload). It uses the Rust WebAssembly
module for numerical methods. The native XLL chain follows this Office.js chain.

### How it works

`excel/manifest.xml` declares the `ODE` namespace, a shared runtime and the custom-function resources. The
shared runtime page `excel/src/functions.html` loads Office.js and `register.js`. After `Office.onReady`,
registration fetches `ode.wasm` relative to that script, loads it, installs the engine and Excel error
factory, and associates all 16 function IDs. Failed fetches stop registration.

`excel/generated/functions.json` is generated from the JSDoc in `excel/src/functions.ts` by
`excel/tools/addin.mjs functions-json`. Do not edit the generated metadata by hand. The build compiles
erasable TypeScript, preserves ES module imports, copies the wrapper and manifest resources, and copies
`target/wasm/ode.wasm` to `excel/src/ode.wasm` under the output directory when that module exists. A missing
module prints `SKIPPED`; such an output cannot run the functions in Excel until the module is supplied.

The dependency-free wrapper in `wasm/js/ode.js` calls the Rust wasm ABI. That module uses the Rust numerical
core and the C library's error conversion. The TypeScript layer only handles ranges, dispatch and Excel
errors; the calculated values retain the Rust `f64` bits.

### Build and sideload

These are **owner steps**, outside the gate. They do not publish the add-in.

1. Install Node 22 or later, the Rust `wasm32-unknown-unknown` target and the
   host JavaScript tools below. From the repository root, build the module:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-ode-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_ode_wasm.wasm target/wasm/ode.wasm
   ```

2. Make the host tool binaries available and build the add-in:

   ```sh
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`,
   using a certificate trusted by the Excel host. Confirm that
   `/excel/src/functions.html`, `/excel/src/register.js`,
   `/excel/src/ode.wasm`, `/wasm/js/ode.js` and
   `/excel/generated/functions.json` are served from that root.
4. In an Excel host supporting custom functions and shared runtime, use
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. After the runtime loads, try
   `=ODE.WORK_LEN(7,2)`; the result is `18`.

The manifest URLs at `https://localhost:3000/` are sideload placeholders. The local checker verifies XML,
namespace, version and local resources, not Office catalog acceptance. Online `office-addin-manifest validate`
is a separate owner check against the built manifest, using owner-provided tooling and network access.
HTTPS hosting, certificate trust and Excel UI sideloading are also owner checks.

### Lint and tests

Install host-only tools once (not in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The package is private and has no runtime npm dependency. The gate uses this prefix by default;
`RICEMATH_JS_TOOLS` can select another host-tool prefix. Run `nice -n 10 tools/gate.sh` from the repository
root. Its Excel steps are:

- `functions.json matches the JSDoc`: regenerate in memory and compare.
- `tsc --strict --noEmit`: check source and test types with erasable syntax.
- `eslint (typescript-eslint strict) and prettier --check`: check source and
  tests with strict type-aware rules, check formatting throughout `excel/`,
  and reject unnamed or unexplained lint suppressions.
- `manifest check`: check the local XML and its referenced resources.
- `custom functions under Node over the wasm module`: run every
  `excel/tests/*.test.ts` with `node:test`, no Excel host needed.
- `add-in build`: compile and copy assets to `target/excel/dist`.

Missing host tools or the wasm target print `SKIPPED`. The gate never runs `npm install`. The only lint
exception syntax is `// eslint-disable-next-line <rule> -- <reason>` on the smallest applicable line. This
example and its tests add no exception.

Node tests check dispatch, errors, native/fixture bits, metadata, manifest failures and runtime load order.
`excel/tests/docs.test.ts` uses `RICEMATH_ODE_WASM` to compare the example output and source with this guide,
checks every metadata ID and the README addition, and proves a changed output line reports its line number.

After building the module, run the documentation checks alone with:

```sh
RICEMATH_ODE_WASM="$PWD/target/wasm/ode.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

### Example source

```ts
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/ode.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as ode from "../src/functions.ts";

export async function example(path: string): Promise<string> {
  setEngine(await load(await readFile(path)));
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const rows: [string, () => number | number[][]][] = [
    [
      "=ODE.ERROR_NORM({0.1},{1},{1},1,0)",
      (): number => ode.error_norm([[0.1]], [[1]], [[1]], 1, 0),
    ],
    [
      "=ODE.HERMITE({0;1;0;1;0;3},0.5,{0})",
      (): number[][] => ode.hermite([[0], [1], [0], [1], [0], [3]], 0.5, [[0]]),
    ],
    ["=ODE.LU_SOLVE({2},1,{0},{6})", (): number[][] => ode.lu_solve([[2]], 1, [[0]], [[6]])],
    ["=ODE.BAND_LEN(3,1,1)", (): number => ode.band_len(3, 1, 1)],
    ["=ODE.ROSENBROCK23_WORK_LEN(2)", (): number => ode.rosenbrock23_work_len(2)],
    ["=ODE.DOP853_WORK_LEN(2)", (): number => ode.dop853_work_len(2)],
    ["=ODE.RADAU5_WORK_LEN(2)", (): number => ode.radau5_work_len(2)],
    ["=ODE.BDF_INTERP(0,1,1,{2;0.5})", (): number[][] => ode.bdf_interp(0, 1, 1, [[2], [0.5]])],
    ["=ODE.WORK_LEN(-1,2)", (): number => ode.work_len(-1, 2)],
    ["=ODE.LU_FACTOR({0},1,{0})", (): number[][] => ode.lu_factor([[0]], 1, [[0]])],
  ];
  const lines = ["Formula | Result (12 significant digits)"];
  for (const [formula, evaluate] of rows) {
    let result: string;
    try {
      const value = evaluate();
      result = (typeof value === "number" ? [value] : value.flat())
        .map((number: number): string => number.toPrecision(12))
        .join("; ");
    } catch (error) {
      if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
      result = error.message.startsWith("#VALUE!") ? "#VALUE!" : error.message;
    }
    lines.push(`${formula} | ${result}`);
  }
  return lines.join("\n") + "\n";
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: example.ts <wasm module>");
  process.stdout.write(await example(path));
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
