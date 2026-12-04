# Excel Office.js add-in

## Status

The private add-in in `excel/` is not published. Nothing has been uploaded to
AppSource or npm. It uses the existing Rust WebAssembly module; no numerical
method is implemented in TypeScript. The separate native XLL chain follows this
Office.js chain.

## Functions

Worksheet names use the namespace `ODE`. All calculations use double precision
(`f64`); there is no Excel `f32` form. Arguments below are in worksheet order.
Time and state units are chosen by the workbook author and must be consistent.
Counts and indices are dimensionless integers. Every count argument is in
0 through 16777216 inclusive, with `n >= 1` for matrix operations.

Ranges are read row by row into a flat list unless stated otherwise. Extra
values beyond the requested size are ignored. A matrix `a` has at least `n*n`
entries in row-major order. Band storage `ab` has at least
`L = (2*kl+ku+1)*n` entries, arranged as consecutive columns of length
`2*kl+ku+1`: the entry at matrix row `i`, column `j` is stored at zero-based
position `kl+ku+i-j+j*(2*kl+ku+1)`. The first `kl` slots of each column are fill
space. `kl` and `ku` are the nonnegative lower and upper bandwidths.

`a`, `ab` and their factors have matrix units; `b` has right-hand-side units.
A solution has right-hand-side/matrix units. A pivot range has at least `n`
values, all dimensionless, **zero-based** swap indices. For square factors,
index `j` is in `0..n-1`; band swaps are in `j..min(n-1,j+kl)`.
Use pivots returned with the factors from the corresponding factorization.

| Excel name | Arguments, units and ranges | Rust function |
|---|---|---|
| `ODE.ERROR_NORM` | `err` (state-unit estimates, may be empty), `y0`, `y1` (state units, at least as many cells as `err`), `atol` (nonnegative state units), `rtol` (nonnegative, dimensionless); each scale `atol+rtol*max(abs(y0),abs(y1))` must be nonzero | `control::error_norm` |
| `ODE.HERMITE` | `step` (exactly six rows: `t0`, `t1`, `y0`, `y1`, `f0`, `f1`), `t` (time), `out` (range whose cell count selects the component count, capped by the `y0` row length); endpoint times use their first cell, states have state units and derivatives state/time units | `hermite::hermite` |
| `ODE.WORK_LEN` | `stages` (tableau stage count), `n` (state dimension); returns a dimensionless work-value count, saturating on overflow | `solve::work_len` |
| `ODE.RICHARDSON_WORK_LEN` | `stages` (tableau stage count), `n` (state dimension); returns a dimensionless work-value count, saturating on overflow | `fixed::richardson_work_len` |
| `ODE.LU_FACTOR` | `a` (original square matrix), `n`, `pivots` (placeholder range of at least `n` cells); returns one row of `n*n` LU entries followed by `n` swap indices | `linalg::lu_factor` |
| `ODE.LU_SOLVE` | `a` (square LU factors), `n`, `pivots` (square swaps), `b` (at least `n` values); returns a solution column | `linalg::lu_solve` |
| `ODE.BAND_LEN` | `n`, `kl`, `ku`; returns dimensionless band storage length `L`, saturating on overflow | `linalg::band_len` |
| `ODE.BAND_LU_FACTOR` | `ab` (original band storage), `n`, `kl`, `ku`, `pivots` (placeholder range of at least `n` cells); returns one row of `L` band factors followed by `n` swap indices | `linalg::band_lu_factor` |
| `ODE.BAND_LU_SOLVE` | `ab` (band factors), `n`, `kl`, `ku`, `pivots` (band swaps), `b` (at least `n` values); returns a solution column | `linalg::band_lu_solve` |
| `ODE.LU_DET` | `a` (square LU factors), `n`, `pivots` (square swaps); returns the determinant in matrix units raised to `n` | `linalg::lu_det` |
| `ODE.LU_SOLVE_TRANSPOSE` | `a` (square LU factors), `n`, `pivots` (square swaps), `b` (at least `n` values); returns the solution column for the transposed original matrix | `linalg::lu_solve_transpose` |
| `ODE.BAND_LU_DET` | `ab` (band factors), `n`, `kl`, `ku`, `pivots` (band swaps); returns the determinant in matrix units raised to `n` | `linalg::band_lu_det` |
| `ODE.MATRIX_NORM1` | `a` (original square matrix), `n`; returns the largest absolute column sum in matrix units | `linalg::matrix_norm1` |
| `ODE.LU_RCOND1` | `a` (square LU factors), `n`, `pivots` (square swaps), `anorm` (original matrix 1-norm, finite and nonnegative, matrix units), `work` (placeholder range of at least `2*n` cells); returns a dimensionless reciprocal condition estimate | `linalg::lu_rcond1` |
| `ODE.ROSENBROCK23_WORK_LEN` | `n` (state dimension); returns dimensionless work length `n*n+9*n`, saturating on overflow | `rosenbrock23::rosenbrock23_work_len` |
| `ODE.ROSENBROCK23_FD_WORK_LEN` | `n` (state dimension); returns a dimensionless finite-difference Rosenbrock work-value count, saturating on overflow | `rosenbrock23::rosenbrock23_fd_work_len` |

`ERROR_NORM` returns a dimensionless RMS scaled error; a step is accepted when
it is at most 1. `HERMITE` returns a column of state values. Each state or
derivative row must contain enough components. Interpolation is intended for
`t` between `t0` and `t1`; outside it extrapolates. Equal endpoint times can
produce NaN or infinity. `LU_RCOND1` may overflow internally.

Range arguments named `pivots`, `work` or `out` that select storage sizes are
inputs, not cells the function overwrites. Factorization results spill into a
single row; separate the factor entries from the final pivot entries before
passing them to solve, determinant or condition-estimate functions. Leave room
for array results to spill. The output of `HERMITE` is capped by the width of
its `y0` row even when `out` contains more cells.

The callback-based module functions have no Excel formula form:
`initial_step`, `step`, `solve`, `solve_with`, `solve_dense`, `solve_integral`,
`solve_event`, `solve_event_dir`, `solve_fixed`, `solve_fixed_richardson`,
`fd_jacobian`, `rosenbrock23_step`, `rosenbrock23` and `rosenbrock23_fd`.
Use the [JavaScript wrapper](wasm.md) for these functions.

## Errors

The adapter maps module `OdeError` failures to custom-function error cells:

| Module failure | Excel cell |
|---|---|
| Invalid input (`INVALID_INPUT`) | `#NUM!` |
| Nonfinite value (`NON_FINITE_VALUE`) | `#NUM!` |
| Error code `no_value` | `#NUM!` |
| Other module errors, including singular matrices and bad calls | `#VALUE!` |

The hover message is `input: reason`, preserving the module's input name and
reason; either field can be empty (giving `: ` when both are empty). For example, a negative stage count gives `#NUM!` with the message
`stages: invalid range or value`. A singular factorization gives `#VALUE!`.
`#N/A` is present in the runtime's error-code factory but no current adapter
mapping selects it. Exceptions that are not `OdeError` propagate unchanged.

## How it works

`excel/manifest.xml` declares the `ODE` namespace, a shared runtime and the
custom-function resources. The shared runtime page
`excel/src/functions.html` loads Office.js and `register.js`. After
`Office.onReady`, registration fetches `ode.wasm` relative to that script,
loads it, installs the engine and Excel error factory, and associates all 16
function IDs. Failed fetches stop registration.

`excel/generated/functions.json` is generated from the JSDoc in
`excel/src/functions.ts` by `excel/tools/addin.mjs functions-json`. Do not edit
the generated metadata by hand. The build compiles erasable TypeScript,
preserves ES module imports, copies the wrapper and manifest resources, and
copies `target/wasm/ode.wasm` to `excel/src/ode.wasm` under the output directory
when that module exists. A missing module prints `SKIPPED`; such an output
cannot run the functions in Excel until the module is supplied.

The dependency-free wrapper in `wasm/js/ode.js` calls the Rust wasm ABI. That
module uses the Rust numerical core and the C library's error conversion.
The TypeScript layer only handles ranges, dispatch and Excel errors; the
calculated values retain the Rust `f64` bits.

## Build and sideload

These are **owner steps**, not actions run by the gate in an Excel host.
Nothing in this sequence publishes the add-in.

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

The `https://localhost:3000/` URLs in the manifest are sideload placeholders,
not a deployment service. The local manifest checker verifies XML, namespace,
version and referenced local resources. It does not establish Office catalog
acceptance. Online `office-addin-manifest validate` is a separate owner check,
not a gate step; run it against the built manifest with owner-provided tooling
and network access. HTTPS hosting, certificate trust and Excel UI sideloading
are also owner checks.

## Lint and tests

Install host-only tools once (not in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The package is private and has no runtime npm dependency. The gate uses this
prefix by default; `RICEMATH_JS_TOOLS` can select another host-tool prefix.
Run `nice -n 10 tools/gate.sh` from the repository root. Its Excel steps are:

- `functions.json matches the JSDoc`: regenerate in memory and compare.
- `tsc --strict --noEmit`: check source and test types with erasable syntax.
- `eslint (typescript-eslint strict) and prettier --check`: check source and
  tests with strict type-aware rules, check formatting throughout `excel/`,
  and reject unnamed or unexplained lint suppressions.
- `manifest check`: check the local XML and its referenced resources.
- `custom functions under Node over the wasm module`: run every
  `excel/tests/*.test.ts` with `node:test`, no Excel host needed.
- `add-in build`: compile and copy assets to `target/excel/dist`.

Missing host tools or the wasm target print `SKIPPED`. The gate never runs
`npm install`. The only lint exception syntax is
`// eslint-disable-next-line <rule> -- <reason>` on the smallest applicable
line. This example and its tests add no exception.

The Node tests check dispatch, invalid arguments and error mapping, replay
native results and fixtures with equal bits, check metadata and manifest
failures, and check that the runtime loads wasm before association.
`excel/tests/docs.test.ts` runs the example with `RICEMATH_ODE_WASM`, compares
every output line with this document, checks the source block and all metadata
IDs, and checks the README addition. Its mutation check changes an output line
in memory and verifies that the assertion names its document line.

After building the module, run the documentation checks alone with:

```sh
RICEMATH_ODE_WASM="$PWD/target/wasm/ode.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

Run the complete program from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ode.wasm
```

These formulas use English Excel separators: commas between arguments, commas
between columns in array constants, and semicolons between rows. Localized Excel
may use other separators. The `LU_SOLVE` example supplies the factors of a
diagonal matrix and its zero-based swap indices. The result column below lists
spilled values separated by semicolons. Numbers are printed to 12 significant
digits; the error rows show the cell codes, with the hover message for `#NUM!`.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (12 significant digits)
=ODE.ERROR_NORM({0.1},{1},{1},1,0) | 0.100000000000
=ODE.HERMITE({0;1;0;1;0;3},0.5,{0}) | 0.125000000000
=ODE.LU_SOLVE({2,0;0,4},2,{0,1},{6;8}) | 3.00000000000; 2.00000000000
=ODE.BAND_LEN(3,1,1) | 12.0000000000
=ODE.ROSENBROCK23_WORK_LEN(2) | 22.0000000000
=ODE.WORK_LEN(-1,2) | #NUM!: stages: invalid range or value
=ODE.LU_FACTOR({0},1,{0}) | #VALUE!
```

The complete source is [excel/examples/example.ts](../excel/examples/example.ts):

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
    [
      "=ODE.LU_SOLVE({2,0;0,4},2,{0,1},{6;8})",
      (): number[][] =>
        ode.lu_solve(
          [
            [2, 0],
            [0, 4],
          ],
          2,
          [[0, 1]],
          [[6], [8]],
        ),
    ],
    ["=ODE.BAND_LEN(3,1,1)", (): number => ode.band_len(3, 1, 1)],
    ["=ODE.ROSENBROCK23_WORK_LEN(2)", (): number => ode.rosenbrock23_work_len(2)],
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
