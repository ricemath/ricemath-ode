# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: crate, numbered calls and module ABI | done |
| 2: JavaScript wrapper | done |
| 3: gate, types and fixture replay | done |
| 4: wrapper documentation and example | done |

The module uses the Rust core and the C library's error conversion. It has no
wasm-bindgen dependency. It is published on npm as `@ricemath/ode`.

## Install from npm

```sh
npm install @ricemath/ode
```

Use Node 22 or later. The package is an ES module. The npm page is
https://www.npmjs.com/package/@ricemath/ode

## Build from source

The owner installs the target once with `rustup target add wasm32-unknown-unknown`.
Build from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-ode-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_ode_wasm.wasm`.

## Use from Node

Use Node 22 or later. After building, run from the repository root:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_ode_wasm.wasm
```

The example reads the path from `process.argv[2]`, loads the bytes with `load`,
and calls the members below. In an application, import `load` from
`./wasm/js/ode.js` and pass bytes read with `readFileSync` from `node:fs`.

## JavaScript wrapper

`wasm/js/ode.js` is a dependency-free ES module for Node 22 and browsers.
Its exports are frozen `STATUS` (the C status kinds plus `BAD_CALL: 100`),
`OdeError`, and asynchronous `load(source)`. Load an `ArrayBuffer`, a typed-array
view (only its byte range is used), or a compiled `WebAssembly.Module`; no URL
is fetched. The returned object has exactly `version`, `exports` (raw Wasm
exports), `functionNames`, `f64`, and `f32`. Function numbers are discovered
from the module's names. `ode.d.ts` supplies handwritten types.

Both precision objects have `call(name, args)`, returning a frozen flat result
array, and the members below. Arguments follow the ABI table in order; each
vector is a separate array or numeric typed array, flattened into slots.
Expand `O` into five required positional numbers: `rtol`, `atol`, `firstStep`,
`maxStep`, `maxSteps`. No option defaults or numerical formulas run in JavaScript.
The camelCase members use one table of member names, ABI names and argument names.

| Member | ABI name | Result |
|---|---|---|
| errorNorm | error_norm | number |
| initialStep | initial_step | number |
| hermite | hermite | vector |
| step | step | `{y_new, err}` |
| workLen | work_len | number |
| solve | solve | `{y, stats}` |
| solveWith | solve_with | `{y, stats}` |
| solveDense | solve_dense | `{y_out, y, stats}` |
| solveIntegral | solve_integral | `{y, integral, stats}` |
| solveEvent | solve_event | `{y, event}` |
| solveEventDir | solve_event_dir | `{y, event}` |
| solveFixed | solve_fixed | `{y, stats}` |
| richardsonWorkLen | richardson_work_len | number |
| solveFixedRichardson | solve_fixed_richardson | `{y, err, stats}` |
| luFactor | lu_factor | `{a, p}` |
| luSolve | lu_solve | vector |
| bandLen | band_len | number |
| bandLuFactor | band_lu_factor | `{ab, p}` |
| bandLuSolve | band_lu_solve | vector |
| luDet | lu_det | number |
| luSolveTranspose | lu_solve_transpose | vector |
| bandLuDet | band_lu_det | number |
| matrixNorm1 | matrix_norm1 | number |
| luRcond1 | lu_rcond1 | number |
| rosenbrock23WorkLen | rosenbrock23_work_len | number |
| fdJacobian | fd_jacobian | `{jy, jt}` |
| rosenbrock23Step | rosenbrock23_step | `{y_new, err}` |
| rosenbrock23 | rosenbrock23 | `{y, stats}` |
| rosenbrock23FdWorkLen | rosenbrock23_fd_work_len | number |
| rosenbrock23Fd | rosenbrock23_fd | `{y, stats}` |
| dop853WorkLen | dop853_work_len | number |
| dop853Step | dop853_step | `{y_new, err5, err3, k}` |
| dop853ErrorNorm | dop853_error_norm | number |
| dop853DensePrepare | dop853_dense_prepare | vector |
| dop853DenseEval | dop853_dense_eval | vector |
| dop853Solve | dop853_solve | `{y, stats}` |
| dop853SolveDense | dop853_solve_dense | `{y_out, y, stats}` |
| dop853SolveEvent | dop853_solve_event | `{y, event}` |
| radau5WorkLen | radau5_work_len | number |
| radau5FdWorkLen | radau5_fd_work_len | number |
| bdfWorkLen | bdf_work_len | number |
| bdfFdWorkLen | bdf_fd_work_len | number |
| bdfBandWorkLen | bdf_band_work_len | number |
| radau5Interp | radau5_interp | vector |
| bdfInterp | bdf_interp | vector |
| radau5 | radau5 | `{y, stats}` |
| radau5Fd | radau5_fd | `{y, stats}` |
| radau5Mass | radau5_mass | `{y, stats}` |
| radau5MassFd | radau5_mass_fd | `{y, stats}` |
| bdf | bdf | `{y, stats}` |
| bdfFd | bdf_fd | `{y, stats}` |
| bdfBand | bdf_band | `{y, stats}` |
| daeWorkLen | dae_work_len | number |
| daeFdWorkLen | dae_fd_work_len | number |
| daeBandWorkLen | dae_band_work_len | number |
| daeConsistentStartWorkLen | dae_consistent_start_work_len | number |
| daeConsistentStartFdWorkLen | dae_consistent_start_fd_work_len | number |
| dae | dae | `{y, yp, stats}` |
| daeFd | dae_fd | `{y, yp, stats}` |
| daeBand | dae_band | `{y, yp, stats}` |
| daeDifferential | dae_differential | `{y, yp, stats}` |
| daeConsistentStart | dae_consistent_start | `{y, yp, stats}` |
| daeConsistentStartFd | dae_consistent_start_fd | `{y, yp, stats}` |

The functions `dae*` take the residual callback `f` (inputs `t`, `y`, `yp`) and the Jacobian callback `j` (inputs `t`, `y`, `yp`, `c`; output `dF/dy + c dF/dy'`). Their calls list `y` and then `yp`; `daeDifferential`, `daeConsistentStart` and `daeConsistentStartFd` take `n` flags (`differential`) before `y`. `dae_observe` is not offered in WebAssembly (a per-step callback), as for `bdf_observe`. The C library has no `dae` entry point yet.

The stiff solvers `radau5*` and `bdf*` take the Jacobian callback `j` after `f`, as in Rust; the `Fd` forms estimate it. `radau5Mass` and `radau5MassFd` take `mass` (`n * n` values, row by row) after `n`. Not in JavaScript: `radau5_observe`, `bdf_observe` and `bdf_fixed` (the observer and fixed-order forms are left out of this release) and `radau5_tableau` (use the constants of the method from the Rust or Go page). Call `radau5(f, j, t0, t1, rtol, atol, firstStep, maxStep, maxSteps, n, y)`; use `0` for the options that you do not set.

Results and nested objects/arrays are frozen copies, independent of later calls
and memory growth. `stats` has the Rust fields `steps`, `accepted`, `rejected`,
`evaluations`, `jacobians`; `event` has `found` (boolean), `t`, `stats`.
Supply a JavaScript function for each callback argument: `(x, io) => number | void`.
The borrowed `Float64Array` `io` uses the callback layout below, including t;
write every output slot and do not retain the view, grow memory, or call another
member on the same instance during the callback. Event callbacks return g;
observers return nonzero to stop. Callback exceptions propagate unchanged after
the module returns, so Rust can release its borrowed buffers before the throw.

A failed module call throws `OdeError` with numeric `status`, the module's status
name in `code`, the detail field in `input`, and `reason`. Its frozen `detail`
retains the C record's field names, presence bits, and bigint integer fields.
Unknown names throw status 100 before any module call; wrapper validation errors
have code `bad_call`, empty `input`, and no `detail`.

```js
import { load } from './wasm/js/ode.js';
// bytes is an ArrayBuffer or typed array supplied by the application.
const m = await load(bytes);
console.log(m.version, m.f64.workLen(7, 2));
const result = m.f64.solveFixed(4, (t, io) => { io[2] = -io[1]; },
  0, 1, 10, 1, [1]);
console.log(result.y, result.stats);
```

After the build above, run these checks from the repository root. The first
prints `0.1.2 18 10`; the second checks both precisions, error details and the
exact declaration/member correspondence, and prints `wrapper checks passed`.

```sh
node --input-type=module -e "import {readFileSync} from 'node:fs'; import {load} from './wasm/js/ode.js'; const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_ode_wasm.wasm')); console.log(m.version, m.f64.workLen(7,2), m.f64.matrixNorm1(2,[4,3,6,3]));"
node --input-type=module <<'JS'
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {load, OdeError} from './wasm/js/ode.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_ode_wasm.wasm'));
for (const p of [m.f64, m.f32]) {
  assert.equal(p.workLen(7,2), p.call('work_len',[7,2])[0]);
  assert.equal(p.matrixNorm1(2,[4,3,6,3]), p.call('matrix_norm1',[2,4,3,6,3])[0]);
  assert.throws(() => p.initialStep(() => {},0,1,3,-1,1e-6,0,Infinity,100000,1,[1],[-1]),
    e => e instanceof OdeError && e.status === 1 && e.code === 'invalid_input' && e.input === 'rtol');
  assert.throws(() => p.call('missing',[]), e => e instanceof OdeError && e.status === 100);
}
const marker = Error('callback failure');
assert.throws(() => m.f64.solveFixed(4, () => { throw marker; },0,1,1,1,[1]), e => e === marker);
assert.equal(m.f64.workLen(7,2),18);
const body = readFileSync('wasm/js/ode.d.ts','utf8').split('export interface Functions {')[1].split('\n}')[0];
assert.deepEqual([...body.matchAll(/^  (\w+)\(/gm)].map(x => x[1]), Object.keys(m.f64));
console.log('wrapper checks passed');
JS
nice -n 10 tools/gate.sh
```

## Rules

- Use one instance per thread. Do not reenter that instance from a callback;
  create a separate instance in each worker.
- The complete host import list is `env.rm_ode_host_call(slot: u32, x: f64) -> f64`.
  `load` supplies it; no other host imports are required.
- The f32 interface rounds floating inputs and callback outputs to f32, computes
  in f32, then widens results to JavaScript numbers. Counts remain integers.
- Argument lists have a limit of 16777216 values, not bytes.
  Counts must be whole numbers from 0 through that limit, inclusive.
- A Rust panic traps as a `WebAssembly.RuntimeError`; it does not return an
  `OdeError` status. Discard that instance after a trap.
- You can also build and use the module from this checkout.

## Module ABI

All addresses are byte offsets in exported linear `memory`. Lists contain
little-endian f64 slots, including the f32 interface's inputs and outputs.
The f32 call rounds floating arguments to f32 before calling the core, then
widens results to f64. Counts, method numbers and callback slots remain integers.
Counts must be whole numbers between 0 and 16777216, inclusive.

| Export | Arguments | Return |
|---|---|---|
| `rm_ode_wasm_args` | count: u32 | argument address: u32; 0 if count exceeds the limit |
| `rm_ode_wasm_call` | function: u32 | status: i32; f64 computation |
| `rm_ode_wasm_call_f32` | function: u32 | status: i32; f32 computation |
| `rm_ode_wasm_result_ptr` | none | result address: u32 |
| `rm_ode_wasm_result_len` | none | result slot count: u32 |
| `rm_ode_wasm_error_ptr` | none | error record address: u32 |
| `rm_ode_wasm_io_ptr` | none | callback buffer address: u32 |
| `rm_ode_wasm_io_len` | none | callback buffer slot count: u32 |
| `rm_ode_wasm_function_count` | none | 30: u32 |
| `rm_ode_wasm_function_name` | function: u32 | NUL-terminated name address, or 0 |
| `rm_ode_wasm_status_name` | status: i32 | NUL-terminated status name address |
| `rm_ode_wasm_version` | none | NUL-terminated core version address |

Call order: allocate arguments with `args(count)`, write every slot, call the
chosen precision export, check its status, then read results or error detail.
Allocation and calls can grow memory; recreate JavaScript views from
`memory.buffer` after them. Result storage is replaced on the next call. Error
detail is replaced on every call, including success. An error clears results.
Do not call the solver again from inside a callback on the same instance.

Status 0 means success. Core status codes use the C library's conversion without
a C argument index: 1 invalid input, 2 step size too small, 3 too many steps,
4 nonfinite value, 5 singular matrix, 8 unknown error. Status 100 (`bad_call`)
means an invalid function number, argument count, count value, method or size.

The error record is the C library's `RmOdeErrorDetail`, shared by both precisions:

| Byte offset | Field | Type |
|---|---|---|
| 0 | code | i32 |
| 4 | set | u32 presence bits |
| 8 | expected | u64 |
| 16 | found | u64 |
| 24 | index | u64 |
| 32 | expected_value | f64 |
| 40 | found_value | f64 |
| 48 | field | 32 bytes, NUL-terminated UTF-8 |
| 80 | reason | 128 bytes, NUL-terminated UTF-8 |

The record is 208 bytes. Presence bits are 1 for expected, 2 for found, 4 for
index, 8 for expected_value and 16 for found_value. Absent fields are zero.
Read u64 fields with `DataView.getBigUint64`; they need not fit a JavaScript
Number. An integer wider than 53 bits in an f64 slot must be transported by its
bits, not numeric conversion. The current numbered calls return floating values,
u32 counters and bounded lengths; their result lists have no such u64 slot.

### Callbacks

There is one host import, `env.rm_ode_host_call(slot: u32, x: f64) -> f64`.
Slots in the argument list select host callbacks. During the import, read
`io_ptr()` and `io_len()` to access the buffer. Inputs precede output space:

| Callback | Inputs | Output space | Import return |
|---|---|---|---|
| RHS f | t, y[n] | dy[n] | ignored |
| Jacobian j | t, y[n] | dfdy[n*n], dfdt[n] | ignored |
| Event g | t, y[n] | none | g(t,y) |
| Observer observe | t0, t1, y0[n], y1[n], f0[n], f1[n] | none | zero continues; nonzero stops |

`x` is t, or t1 for an observer. Write every requested output before returning.
Jacobian storage is row-major. f32 callbacks receive rounded values and their
outputs are rounded to f32. Callback views are borrowed only for that import.

### Function numbers and lists

Lists below are concatenated in order. `v[n]` means n slots; `k[*]` means all
remaining slots. Work and output buffers are allocated by the module.
`O` expands to rtol, atol, first_step, max_step, max_steps; its defaults are
1e-3, 1e-6, 0, positive infinity, 100000. `S` expands to the five Stats fields:
steps, accepted, rejected, evaluations, jacobians. Method m is 0 BS23, 1 DOPRI5,
2 RKF45, 3 CASH_KARP, or 4 RK4. Callback names denote slot numbers.
Matrices a have n*n slots. Band storage ab has L = band_len(n,kl,ku) slots.
Pivots p have n slots. Factorization results supply subsequent solve calls.

| Number | Name | Arguments | Results |
|---|---|---|---|
| 0 | error_norm | atol, rtol, n, err[n], y0[n], y1[n] | norm |
| 1 | initial_step | f, t0, t1, q, O, n, y0[n], f0[n] | h |
| 2 | hermite | t, t0, t1, n, y0[n], y1[n], f0[n], f1[n] | y[n] |
| 3 | step | m, f, t, h, n, y[n], k[*] | y_new[n], err[n] |
| 4 | work_len | stages, n | length |
| 5 | solve | m, f, t0, t1, O, n, y[n] | y[n], S |
| 6 | solve_with | m, f, observe, t0, t1, O, n, y[n] | y[n], S |
| 7 | solve_dense | m, f, t0, O, n, count, y[n], t_out[count] | y_out[n*count], y[n], S |
| 8 | solve_integral | m, f, t0, t1, O, n, y[n], integral[n] | y[n], integral[n], S |
| 9 | solve_event | m, f, g, t0, t1, O, n, y[n] | y[n], found, t, S |
| 10 | solve_event_dir | m, f, g, t0, t1, O, direction, n, y[n] | y[n], found, t, S |
| 11 | solve_fixed | m, f, t0, t1, steps, n, y[n] | y[n], S |
| 12 | richardson_work_len | stages, n | length |
| 13 | solve_fixed_richardson | m, f, t0, t1, steps, n, y[n] | y[n], err[n], S |
| 14 | lu_factor | n, a[n*n] | a[n*n], p[n] |
| 15 | lu_solve | n, a[n*n], p[n], b[n] | b[n] |
| 16 | band_len | n, kl, ku | length |
| 17 | band_lu_factor | n, kl, ku, ab[L] | ab[L], p[n] |
| 18 | band_lu_solve | n, kl, ku, ab[L], p[n], b[n] | b[n] |
| 19 | lu_det | n, a[n*n], p[n] | determinant |
| 20 | lu_solve_transpose | n, a[n*n], p[n], b[n] | b[n] |
| 21 | band_lu_det | n, kl, ku, ab[L], p[n] | determinant |
| 22 | matrix_norm1 | n, a[n*n] | norm |
| 23 | lu_rcond1 | n, anorm, a[n*n], p[n] | reciprocal condition estimate |
| 24 | rosenbrock23_work_len | n | length |
| 25 | fd_jacobian | f, t, n, y[n], f0[n] | jy[n*n], jt[n] |
| 26 | rosenbrock23_step | f, j, t, h, n, y[n] | y_new[n], err[n] |
| 27 | rosenbrock23 | f, j, t0, t1, O, n, y[n] | y[n], S |
| 28 | rosenbrock23_fd_work_len | n | length |
| 29 | rosenbrock23_fd | f, t0, t1, O, n, y[n] | y[n], S |

Direction is -1, 0 or 1; found is 0 or 1. Dense states are grouped by output
time. Supply the first n entries of k as f(t,y), with enough storage for the
chosen method's stages. The numbered interface is scoped to these 30 calls;
adding a core function does not change their numbers.

## Tests and proof of equal bits

The gate step "WebAssembly" builds the module to `target/wasm/ode.wasm` and runs two Node scripts. It prints
`SKIPPED:` when `node` or the target `wasm32-unknown-unknown` is missing.

- `wasm/tests/check-types.mjs` compares the exports of `ode.js` with `ode.d.ts` and `Functions` with `Object.keys(m.f64)`.
- `wasm/examples/fixture_results.rs` (native) writes one `R` line per call (bits as 16 hex digits), then `UNCOVERED`
  and `END <count>`. Rows with callbacks call the core functions directly; the others use the numbered `call`.
  Malformed caller-storage rows use separate `N` records after native core validation. The Node replay
  checks the ABI rejects a malformed matrix with `BAD_CALL` for both precisions.
- `wasm/tests/replay.mjs` replays each `R` line through `load` and `call` and compares status, bits and error field.
  It exits 1 on a difference, a wrong `END` count or a function number without a line.

Covered now: `error_norm`, `hermite`, `initial_step`, `step`, `solve`, `solve_with` and `lu_solve` rows of
`cases.tsv` and `cases_f32.tsv`. Other fixture files and functions are on the `UNCOVERED` line.

## Example

The complete Node program is [wasm/js/example.mjs](../wasm/js/example.mjs).
It prints module results for error scaling, cubic Hermite interpolation,
fixed-step decay in f64 and f32, and an LU solve. It also prints the status,
code, input and reason returned when adaptive integration rejects RK4 because
that method has no error estimate. Every printed number comes from the module.
The gate runs the program and compares its output with this block:

<!-- expected output of wasm/js/example.mjs -->
```text
errorNorm: 0.09990009990009992
hermite: 0.6875
solveFixed: 0.3678797744124984
luSolve: 1 2
solveFixed_f32: 0.3678797781467438
error: status=1 code=invalid_input input=tableau reason=has no error estimate
```
