# Excel XLL

## Install

This private add-in supports **64-bit Excel for Windows desktop only**. It is not published. The XLL is never code-signed; the build has no signing step, certificate requirement or certificate placeholder.

1. Copy `ricemath_ode.xll` to a trusted folder on Windows.
2. For a downloaded file, right-click the copied XLL, choose **Properties**, tick
   **Unblock** on the General tab, then select **Apply** and **OK**. If Unblock
   is absent, the file has no download block to clear.
3. In 64-bit Excel, select **File > Options > Add-ins**. Choose **Excel Add-ins**
   in Manage, select **Go**, then **Browse** to the XLL. Enable its checkbox.
4. Load only one of the XLL and Office.js routes, then enter an `ODE.` formula.

The add-in is never code-signed. Windows SmartScreen or Excel may warn about an unsigned add-in. You must decide whether to
trust this local build and follow the organization's Excel policy; unblocking does not provide a signature.

## Which route

Use the Office.js add-in in `excel/` where available for Excel on the web, Mac and Windows. Use the XLL for Windows desktop
without a web server; its native calls are intended for faster calculation on large sheets. Speed has not been measured. Both
routes use names of the form `ODE.<ID>`, so **load only one route** in Excel. The XLL currently exposes the functions below, not
the full solver API of the [C library](c-api.md).

The main page with a section for every function is [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md).

## Functions

Arguments appear in registered Excel order. All computations use double precision. Ranges are read row by row and must contain
finite numbers; text, blanks and cell errors are rejected. Counts, dimensions, stage counts, bandwidths and pivots are
dimensionless integers from 0 through 16777216; individual functions may require positive dimensions. Length results count numeric
elements, not bytes. Use consistent state units Y, time units T and matrix units A.

| Excel name | Arguments with units | C function |
|---|---|---|
| `ODE.ERROR_NORM` | `err, y0, y1` (Y ranges), `atol` (Y), `rtol` (dimensionless) | `rm_ode_error_norm` |
| `ODE.HERMITE` | `step` (six rows: T, T, Y, Y, Y/T, Y/T), `t` (T), `out` (Y range selecting component count) | `rm_ode_hermite` |
| `ODE.WORK_LEN` | `stages, n` (counts) | `rm_ode_work_len` |
| `ODE.RICHARDSON_WORK_LEN` | `stages, n` (counts) | `rm_ode_richardson_work_len` |
| `ODE.LU_FACTOR` | `a` (A, row-major), `n` (dimension), `pivots` (count-selecting range) | `rm_ode_lu_factor` |
| `ODE.LU_SOLVE` | `a` (packed factors), `n` (dimension), `pivots` (zero-based indices), `b` (Y) | `rm_ode_lu_solve` |
| `ODE.BAND_LEN` | `n` (dimension), `kl, ku` (lower and upper bandwidths) | `rm_ode_band_len` |
| `ODE.BAND_LU_FACTOR` | `ab` (A, band storage), `n, kl, ku` (counts), `pivots` (count-selecting range) | `rm_ode_band_lu_factor` |
| `ODE.BAND_LU_SOLVE` | `ab` (band factors), `n, kl, ku` (counts), `pivots` (zero-based indices), `b` (Y) | `rm_ode_band_lu_solve` |
| `ODE.LU_DET` | `a` (packed factors), `n` (dimension), `pivots` (zero-based indices) | `rm_ode_lu_det` |
| `ODE.LU_SOLVE_TRANSPOSE` | `a` (packed factors), `n` (dimension), `pivots` (zero-based indices), `b` (Y) | `rm_ode_lu_solve_transpose` |
| `ODE.BAND_LU_DET` | `ab` (band factors), `n, kl, ku` (counts), `pivots` (zero-based indices) | `rm_ode_band_lu_det` |
| `ODE.MATRIX_NORM1` | `a` (A, row-major), `n` (dimension) | `rm_ode_matrix_norm1` |
| `ODE.LU_RCOND1` | `a` (packed factors), `n` (dimension), `pivots` (zero-based indices), `anorm` (A), `work` (range of at least `2*n` numbers) | `rm_ode_lu_rcond1` |
| `ODE.ROSENBROCK23_WORK_LEN` | `n` (state dimension) | `rm_ode_rosenbrock23_work_len` |
| `ODE.ROSENBROCK23_FD_WORK_LEN` | `n` (state dimension) | `rm_ode_rosenbrock23_fd_work_len` |
| `ODE.BDF_INTERP` | `s` (step fraction), `order` (1 to 5), `d` (Y, order+1 rows of n values), `n` (state dimension) | `rm_ode_bdf_interp` |
| `ODE.RADAU5_INTERP` | `theta` (step fraction), `y0` (Y), `z` (Y, 3 rows of n values) | `rm_ode_radau5_interp` |
| `ODE.DOP853_DENSE_EVAL` | `t0, h` (T), `y0` (Y), `rc` (Y, 7 rows of n values), `t` (T) | `rm_ode_dop853_dense_eval` |
| `ODE.BDF_BAND_WORK_LEN` | `n, kl, ku` (counts) | `rm_ode_bdf_band_work_len` |
| `ODE.BDF_FD_WORK_LEN` | `n` (state dimension) | `rm_ode_bdf_fd_work_len` |
| `ODE.BDF_WORK_LEN` | `n` (state dimension) | `rm_ode_bdf_work_len` |
| `ODE.DAE_BAND_WORK_LEN` | `n, kl, ku` (counts) | `rm_ode_dae_band_work_len` |
| `ODE.DAE_CONSISTENT_START_FD_WORK_LEN` | `n` (state dimension) | `rm_ode_dae_consistent_start_fd_work_len` |
| `ODE.DAE_CONSISTENT_START_WORK_LEN` | `n` (state dimension) | `rm_ode_dae_consistent_start_work_len` |
| `ODE.DAE_FD_WORK_LEN` | `n` (state dimension) | `rm_ode_dae_fd_work_len` |
| `ODE.DAE_WORK_LEN` | `n` (state dimension) | `rm_ode_dae_work_len` |
| `ODE.DOP853_ERROR_NORM` | `err5, err3, y0, y1` (Y ranges), `atol` (Y), `rtol` (dimensionless) | `rm_ode_dop853_error_norm` |
| `ODE.DOP853_WORK_LEN` | `n` (dimension) | `rm_ode_dop853_work_len` |
| `ODE.RADAU5_WORK_LEN` | `n` (dimension) | `rm_ode_radau5_work_len` |
| `ODE.RADAU5_FD_WORK_LEN` | `n` (dimension) | `rm_ode_radau5_fd_work_len` |
| `ODE.METHOD_STAGES` | `method` (ID from 0 through 10) | `rm_ode_method_stages` |
| `ODE.RADAU5_TABLEAU` | none; returns three nodes then nine row-major coefficients, all dimensionless | `rm_ode_radau5_tableau` |
| `ODE.VALIDATE_OPTIONS` | `rtol` (dimensionless), `atol` (Y), `first_step, max_step` (T), `max_steps` (count) | `rm_ode_validate_options` |
| `ODE.VERSION` | none; returns the linked core version as text | `rm_ode_version` |

`ERROR_NORM` returns a dimensionless RMS scaled error; `y0` and `y1` must each contain at least as many values as `err`. `HERMITE`
requires six rows and at least one column. Only the first cell of each time row is used. It returns a horizontal array with
`min(columns in step, cells in out)` components; outside the step, `t` extrapolates. All cells in `out` must be numeric even
though their values are replaced in the returned array.

`VALIDATE_OPTIONS` returns zero for valid options and a worksheet error otherwise. It accepts five scalar fields;
`first_step=0` selects automatic step size, `max_step` must be finite and positive, and `max_steps` must be an integer
from 1 through 16777216. Both tolerances must be finite and nonnegative, with a positive sum. `VERSION` returns an Excel text value.
`RADAU5_TABLEAU` returns a horizontal array of twelve values: `c[0..3]`, then the row-major 3 by 3 matrix `a`.

`DOP853_ERROR_NORM` uses the cell count of `err5` as the state dimension; `err3`, `y0` and `y1` must each contain at least that many numeric cells. Extra cells are ignored after range validation. The returned scaled error is dimensionless. BDF and DAE workspace helpers return counts without invoking a solver or callback.

Matrix inputs are copied; worksheet arguments are not overwritten. Factorization returns a horizontal array containing the entire
factor storage followed by `n` zero-based pivots. Supply at least `n` numeric cells in the `pivots` argument to select storage.
Split the returned factors and pivots into separate ranges before calling a solve or determinant. Packed factors contain upper
entries in A and dimensionless lower multipliers. Solves return `n` horizontal values in Y/A; determinants have units A raised to
`n`. The 1-norm has units A; reciprocal condition estimates are dimensionless. `anorm` is the original matrix's 1-norm, computed
before factorization.

Band storage has `(2*kl + ku + 1)*n` entries. With `w = 2*kl + ku + 1`, store `A[i][j]` at zero-based offset `kl + ku + i - j +
j*w`; the first `kl` slots of each column reserve fill space. This differs from a full row-major matrix. Length functions saturate
on integer overflow. Rosenbrock workspace lengths are `n*n + 9*n` and, for finite differences, `n*n + 12*n`; these helpers do not
run a solver in Excel.

`METHOD_STAGES` takes the C method ID. Method numbers are BS23 = 0, DOPRI5 = 1, RKF45 = 2,
CASH_KARP = 3, RK4 = 4, EULER = 5, MIDPOINT = 6, HEUN = 7, RALSTON = 8, SSPRK3 = 9, RK38 = 10. C error kinds are ok = 0, invalid_input = 1, step_size_too_small = 2, too_many_steps = 3, non_finite_value
= 4, singular_matrix = 5, null_pointer = 6, panic = 7, unknown_error = 8. These numbers are converted to Excel errors below; they
are not worksheet results.

## Errors

`#NUM!` represents invalid input or a nonfinite input/result: for example a negative count, fractional pivot, short range, text
cell or invalid tolerance. `#VALUE!` represents other C errors, including a singular matrix, or a failure to allocate result
storage. Excel can also reject an argument before calling the XLL. The worksheet interface does not expose the C error-detail
struct.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own declarations for the public Excel C interface, in its own text from the
public reference. No Microsoft SDK file is in the tree or fetched by the build. These declarations use the project's `MIT OR
Apache-2.0` licence, not an imported SDK licence. No SDK implementation is included. Compile-time size checks pin Win64 `XLOPER12`
to 32 bytes with its type tag at byte offset 24; the harness checks registration and callback use.

## Example

The harness uses error estimate 0.2, both states 2, `atol=0.1`, `rtol=0.01`; the row-major matrix `[1,2;3,4]`; and state dimension
2. Equivalent worksheet calls are `ODE.ERROR_NORM(E1,F1,F1,0.1,0.01)` with E1 = 0.2 and F1 = 2, `ODE.MATRIX_NORM1(A1:B2,2)` with
that matrix in A1:B2, `ODE.ROSENBROCK23_WORK_LEN(2)`, and `ODE.WORK_LEN(-1,2)`. The harness prints three modules' scalar results
using 12 significant digits (`%.12g`, so trailing zeroes are omitted), then the invalid-count error:

<!-- expected output of the XLL harness example -->
```text
ODE.ERROR_NORM: 1.66666666667
ODE.MATRIX_NORM1: 6
ODE.ROSENBROCK23_WORK_LEN: 22
ODE.WORK_LEN: #NUM!
```

## Callback-based solvers

The interpolation and workspace functions above take only numeric arguments. The BDF solver functions
`bdf_band`, `bdf_fd`, `bdf_fixed` and `bdf_observe`, and the DAE functions `dae`, `dae_band`,
`dae_consistent_start`, `dae_consistent_start_fd`, `dae_differential`, `dae_fd` and `dae_observe`
require native callbacks for the right-hand side, residual, Jacobian or observer. Worksheet cells cannot pass
native function pointers. The same limitation applies to `dop853_dense_prepare`, `dop853_solve`,
`dop853_solve_dense` and `dop853_solve_event`, including their `_f32` forms. Use the C API for these calls.

The same callback limitation excludes `dop853_step`, `fd_jacobian`, `initial_step`, `radau5`, `radau5_fd`,
`radau5_mass`, `radau5_mass_fd`, `radau5_observe`, `rosenbrock23`, `rosenbrock23_fd`, `rosenbrock23_step`,
`solve_dense`, `solve_event`, `solve_event_dir`, `solve_fixed`, `solve_fixed_richardson`, `solve_integral` and
`solve_with`. The Radau workspace helpers and tableau are exposed above. All registered numeric calculations use double precision.

`default_options` returns a C options record with an infinite default `max_step`; Excel numeric cells cannot
represent infinity. The XLL therefore does not expose this record. Explicit exceptions for this coverage task
are listed in [Language coverage](language-coverage.md).

## Technical notes

### Build

Run from the repository root:

```sh
nice -n 10 bash tools/gate.sh
```

The gate limits Cargo builds to two jobs, offline with the lockfile. Its XLL steps require `x86_64-w64-mingw32-gcc`, the installed
Rust target `x86_64-pc-windows-gnu`, and Wine for execution. The static-library step runs:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-ode-capi
```

The gate obtains native link libraries with `cargo rustc --print native-static-libs`, then cross-compiles `excel-xll/src/xll.c` as
a shared library linked to the C static library. Output is **`target/xll/ricemath_ode.xll`**; the test executable is
`target/xll/harness.exe`. Missing cross-build prerequisites skip the XLL steps; a complete Windows validation requires all
prerequisites. A successful gate ends with `GATE GREEN`.

### Lint and tests

The gate compiles the XLL and harness with GCC's static analyzer and these flags:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion
-Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
-Icapi/include -Iexcel-xll/src
```

It runs `clang-tidy` with `excel-xll/.clang-tidy` for the Win64 target and `cppcheck --platform=win64` with warning, style,
performance and portability checks. Optional lint tools are used when installed. Exceptions use only `// NOLINT(<check>):
<reason>` or `// cppcheck-suppress <id> ; <reason>`; the repository lint baseline must remain consistent.

The Wine harness replays the workspace, tableau and norm functions from `tests/data/plain_api.tsv` and checks invalid arguments.
It checks all 35 registrations, argument signatures, range handling, errors and numerical results against direct C calls. It replays applicable f64 fixture results with identical bits; unregistered functions and f32 rows are counted separately.
The gate creates native fixture results and runs:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-ode-wasm \
  --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_ode.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is isolated in `target/xll/wine`; the DLL overrides disable `mscoree` and `mshtml`. Run from the repository root
so documentation and fixture paths resolve. `excel-xll/tests/docs.h` checks that every registered Excel id has one function-table
row and compares the example below with exported UDF results. It reports the first differing line and exits unsuccessfully through
the harness. For a focused check without fixture replay, replace the results-file argument with `--docs-only`; an optional
following path selects a copy of this guide for negative tests, such as a changed example line or missing function row.
