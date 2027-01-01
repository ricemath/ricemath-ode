# Excel Office.js add-in

The add-in provides numeric worksheet functions in the `ODE` namespace over the
WebAssembly wrapper. See the [Excel guide](../docs/excel.md) for installation,
worksheet signatures, examples and error codes.

## C API coverage

Worksheet arguments are numbers or numeric ranges. A cell cannot supply a JavaScript
callback. Use the [JavaScript wrapper](../docs/wasm.md) for callback-based operations.
Office.js runs in a browser and cannot load the native C library. Its numeric
operations use the numbered WebAssembly ABI; they do not duplicate core methods
or coefficients in TypeScript. Default options also contain an infinite maximum
step, which cannot be returned in an Excel numeric cell.

The following C API functions have technical exclusions in the
[language coverage register](../docs/language-coverage.md). Names here omit the
`rm_ode_` prefix. These exclusions apply to the double-precision names in this task;
the single-precision gap entries are unchanged.

| C function                | Technical reason                                                                                                                                                         |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `bdf_band`                | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `bdf_fd`                  | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `bdf_fixed`               | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `bdf_observe`             | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `dae_band`                | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `dae_consistent_start`    | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `dae_consistent_start_fd` | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `dae_differential`        | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `dae_fd`                  | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `dae_observe`             | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `default_options`         | Returns an options record whose default max_step is infinity; Excel numeric cells cannot represent infinity.                                                             |
| `dop853_dense_prepare`    | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `dop853_solve`            | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `dop853_solve_dense`      | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `dop853_solve_event`      | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `dop853_step`             | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `fd_jacobian`             | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `initial_step`            | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `method_stages`           | The Office.js WebAssembly ABI exposes work lengths but no method-to-stage query; the browser cannot call the native C ABI.                                               |
| `radau5`                  | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `radau5_fd`               | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `radau5_mass`             | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `radau5_mass_fd`          | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `radau5_observe`          | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `radau5_tableau`          | The Office.js WebAssembly ABI exposes Radau interpolation but no tableau retrieval; the browser cannot call the native C ABI.                                            |
| `rosenbrock23`            | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `rosenbrock23_fd`         | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `rosenbrock23_step`       | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `solve_dense`             | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `solve_event`             | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `solve_event_dir`         | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `solve_fixed`             | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `solve_fixed_richardson`  | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `solve_integral`          | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `solve_with`              | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer.                                |
| `validate_options`        | The Office.js WebAssembly ABI checks options inside callback-based solver calls and has no standalone options-validation call; the browser cannot call the native C ABI. |

## Validation

Run `node --experimental-strip-types --test excel/tests/coverage.test.ts` to check
the exclusions against the C signatures, core default options, WebAssembly function
table and wrapper declarations. This test also checks the gap list and this page.
The existing replay tests exercise the supported worksheet functions through
WebAssembly against native fixture results. The project gate runs these tests,
strict TypeScript checks, ESLint, Prettier, generated metadata and manifest checks.
