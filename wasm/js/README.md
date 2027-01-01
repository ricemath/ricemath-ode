# @ricemath/ode, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ode/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ode/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ode/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ode/blob/main/vb/README.md)

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A drug spreads in the body. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. It is a set of tools for a program that must predict such a path. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter. You give the library that rule and the first temperature. The library tells you the temperature of the tea after ten minutes. The library works on small devices too, because it does not use extra memory by itself.

This package solves ordinary differential equations and linear systems (LU factorisation) in JavaScript and TypeScript. Every number comes from the packaged `ode.wasm` file. The JavaScript wrapper computes nothing and has no dependency. The file `ode.d.ts` has the TypeScript types.

## Install

```sh
npm install @ricemath/ode
```

- Version: 0.1.1 (npm package `@ricemath/ode`).
- Node 22 or later. Every modern browser that runs WebAssembly.
- The package is an ES module only. Import it:

```js
import { load } from '@ricemath/ode';
```

In Node, `load()` with no argument reads the `ode.wasm` file that is next to `ode.js`. In a browser, it fetches that file with a URL that is relative to `ode.js`. A bundler can move the file. In that case, get the bytes yourself and pass them to `load`. You can pass an `ArrayBuffer`, a typed array or a compiled `WebAssembly.Module`.

Browser. Serve `ode.wasm` at `/assets/ode.wasm` and run this in a module script. It prints to the browser console.

```js
import { load } from '@ricemath/ode';

const bytes = await (await fetch('/assets/ode.wasm')).arrayBuffer();
const m = await load(bytes);
console.log(m.version, m.f64.workLen(7, 2));
```

Output:

```text
0.1.2 18
```

## Quick start

Node. This program solves `y' = -y` from 0 to 1 with start value 1. It prints the state and the number of steps.

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.solve(1, decay, 0, 1, 1e-6, 1e-9, 0, Infinity, 100000, 1, [1]);
console.log(r.y.join(' '), r.stats.steps);
```

Output:

```text
0.3678795361496677 6
```

An error. A wrong tolerance throws `OdeError`. This program shows its fields.

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
try {
  m.f64.solve(1, decay, 0, 1, -1, 0, 0, Infinity, 100000, 1, [1]);
} catch (e) {
  console.log(e.name, e.status, e.code, e.input, e.reason);
}
```

Output:

```text
OdeError 1 invalid_input rtol must be finite and at least 0
```

## Functions

Every `m.f64` call below also works as `m.f32` with the same arguments and result shape. The f32 call rounds state, time and rate values to single precision. Returned values remain JavaScript numbers.

- **Differential equation:** a rule that tells how fast a value changes at each moment.
- **State:** the list of values that you follow, for example the position and the speed of a ball.
- **Right-hand side:** the function `f` that you write. It gives the rate of change of the state at time `t`.
- **Solver:** a function that follows the state from a start time to an end time.
- **Step:** one small move forward in time. A solver makes many steps.
- **Step size:** the length of one step in time. Small steps give a better answer but take more work.
- **Tolerance:** the error that you accept. `rtol` is the relative part. `atol` is the absolute part, in the unit of the state.
- **Adaptive:** the solver changes the step size by itself to keep the error inside the tolerance.
- **Tableau:** a table of numbers that defines one Runge-Kutta method. The library has ready tables, for example `DOPRI5`, `RKF45`, `BS23` and `RK4`.
- **Runge-Kutta method:** a common way to make steps. It calls `f` a few times for each step.
- **Embedded pair:** a Runge-Kutta method that also gives an estimate of the error of each step.
- **Dense output:** values of the state at times between the steps.
- **Event:** a moment when a value `g` that you choose changes sign, for example when a ball touches the floor.
- **Stiff problem:** a problem with some very fast changes and some slow ones. An ordinary solver needs tiny steps for it. A stiff solver does not.
- **Jacobian:** the table of rates of change of `f` with respect to each value of the state. A stiff solver uses it.
- **LU factorisation:** a way to split a table of numbers (a matrix) in two parts. Then you can solve linear equations fast.
- **Pivot:** the number that the LU method picks in each column. Row swaps are stored in a list of pivots.
- **Work space:** an array that you give to a function for its own use. The JavaScript wrapper supplies the work space for you.
- **Row-major:** a matrix stored row after row in one array.


An ABI is the list of names, types and argument positions at the module boundary.

`m.f64` and `m.f32` have the same members. All positional arguments are required, also the five option values (`rtol`, `atol`, `firstStep`, `maxStep`, `maxSteps`). A callback has the form `(x, io) => void`. It reads its inputs from the `io` array and writes its outputs into it. `m.f32` rounds inputs to single precision (f32) and computes in f32: every function below exists on `m.f32` with the same arguments and the same result fields, and its numbers are widened to f64 when it returns. The `load` result also has `version`, `exports` and `functionNames`.

| Function | What it does |
|---|---|
| [`load`](#load) | Loads the module. |
| [`OdeError`](#odeerror) | Makes an error object. |
| [`call`](#call) | Calls a module function by its ABI name. Returns a flat frozen array. |
| [`errorNorm`](#errornorm) | Tells you how big the error of a step is, compared with what you accept. |
| [`initialStep`](#initialstep) | Suggests the size of the first step. |
| [`hermite`](#hermite) | Gives you the state at a time inside a step that the solver accepted. |
| [`step`](#step) | Makes one single step of a Runge-Kutta method. |
| [`workLen`](#worklen) | Tells you how big the work space must be for `solve` and `solve_fixed`. |
| [`solve`](#solve) | Gives you the state of your system at a later time, when you know the rule of change and the start state. |
| [`solveWith`](#solvewith) | Does the same work as `solve`, and also shows you each accepted step while it runs. |
| [`solveDense`](#solvedense) | Gives you the state at the times that you choose, for example every second. |
| [`solveIntegral`](#solveintegral) | Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. |
| [`solveEvent`](#solveevent) | Follows the system until your value `g` changes sign, for example until a ball hits the floor. |
| [`solveEventDir`](#solveeventdir) | Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. |
| [`solveFixed`](#solvefixed) | Follows the system with a number of equal steps that you choose. |
| [`richardsonWorkLen`](#richardsonworklen) | Tells you how big the work space must be for `solve_fixed_richardson`. |
| [`solveFixedRichardson`](#solvefixedrichardson) | Follows the system with fixed steps, and also tells you how large the error is. |
| [`luFactor`](#lufactor) | Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. |
| [`luSolve`](#lusolve) | Finds the unknown values `x` of the equations `A x = b`. |
| [`bandLen`](#bandlen) | Tells you how much storage a band matrix needs. |
| [`bandLuFactor`](#bandlufactor) | Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage. |
| [`bandLuSolve`](#bandlusolve) | Finds the unknown values `x` of `A x = b` for a band matrix. |
| [`luDet`](#ludet) | Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. |
| [`luSolveTranspose`](#lusolvetranspose) | Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). |
| [`bandLuDet`](#bandludet) | Gives the determinant of a band matrix. |
| [`matrixNorm1`](#matrixnorm1) | Gives the size of a matrix as the largest sum of the absolute values of one column. |
| [`luRcond1`](#lurcond1) | Tells you how safe it is to solve with a matrix. |
| [`rosenbrock23WorkLen`](#rosenbrock23worklen) | Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`. |
| [`fdJacobian`](#fdjacobian) | Estimates the Jacobian of your function by small changes of each value. |
| [`rosenbrock23Step`](#rosenbrock23step) | Makes one step of the stiff method. |
| [`rosenbrock23`](#rosenbrock23) | Follows a stiff system, one with very fast and very slow changes together. |
| [`rosenbrock23FdWorkLen`](#rosenbrock23fdworklen) | Tells you how big the work space must be for `rosenbrock23_fd`. |
| [`rosenbrock23Fd`](#rosenbrock23fd) | Does the same as `rosenbrock23`, but you do not give the Jacobian. |
| [`dop853WorkLen`](#dop853worklen) | Tells you how big the work space must be for the DOP853 functions. |
| [`dop853Step`](#dop853step) | Makes one single step of DOP853, a method of order 8. |
| [`dop853ErrorNorm`](#dop853errornorm) | Tells you how big the error of a DOP853 step is, compared with what you accept. |
| [`dop853DensePrepare`](#dop853denseprepare) | Prepares the dense output of a DOP853 step. |
| [`dop853DenseEval`](#dop853denseeval) | Gives you the state at a time inside a DOP853 step. |
| [`dop853Solve`](#dop853solve) | Gives you the state of your system at a later time with DOP853. |
| [`dop853SolveDense`](#dop853solvedense) | Gives you the state at the times that you choose, with DOP853. |
| [`dop853SolveEvent`](#dop853solveevent) | Follows the system with DOP853 until your value `g` changes sign. |
| [`radau5WorkLen`](#radau5worklen) | Tells you how big the work space must be for the Radau IIA functions. |
| [`radau5FdWorkLen`](#radau5fdworklen) | Tells you how big the work space must be for `radau5Fd` and `radau5MassFd`. |
| [`bdfWorkLen`](#bdfworklen) | Tells you how big the work space must be for the BDF functions. |
| [`bdfFdWorkLen`](#bdffdworklen) | Tells you how big the work space must be for `bdfFd`. |
| [`bdfBandWorkLen`](#bdfbandworklen) | Tells you how big the work space must be for `bdfBand`. |
| [`radau5Interp`](#radau5interp) | Gives you the state at a position inside a Radau IIA step, from the stage increments of that step. |
| [`bdfInterp`](#bdfinterp) | Gives you the state at a position inside a BDF step, from the differences of that step. |
| [`radau5`](#radau5) | Gives you the state of your stiff system at a later time with Radau IIA of order 5. |
| [`radau5Fd`](#radau5fd) | Does the same as `radau5`, but you do not give the Jacobian. |
| [`radau5Mass`](#radau5mass) | Follows the system `M y' = f(t, y)` with a mass matrix M. |
| [`radau5MassFd`](#radau5massfd) | Does the same as `radau5Mass`, but you do not give the Jacobian. |
| [`bdf`](#bdf) | Gives you the state of your stiff system at a later time with BDF of variable order 1 to 5. |
| [`bdfFd`](#bdffd) | Does the same as `bdf`, but you do not give the Jacobian. |
| [`bdfBand`](#bdfband) | Does the same as `bdf` for a Jacobian with a band: `kl` diagonals below and `ku` above the main diagonal. |
| [`bdfFixed`](#bdffixed) | Makes a fixed number of BDF steps from a start history. It is a diagnostic. |
| [`daeWorkLen`](#daeworklen) | Tells you how big the work space must be for the DAE functions. |
| [`daeFdWorkLen`](#daefdworklen) | Tells you how big the work space must be for `daeFd`. |
| [`daeBandWorkLen`](#daebandworklen) | Tells you how big the work space must be for `daeBand`. |
| [`daeConsistentStartWorkLen`](#daeconsistentstartworklen) | Tells you how big the work space must be for `daeConsistentStart`. |
| [`daeConsistentStartFdWorkLen`](#daeconsistentstartfdworklen) | Tells you how big the work space must be for `daeConsistentStartFd`. |
| [`dae`](#dae) | Solves `F(t, y, y') = 0` of index 1. |
| [`daeFd`](#daefd) | Does the same as `dae` without a Jacobian. |
| [`daeBand`](#daeband) | Does the same as `dae` for a banded Jacobian. |
| [`daeDifferential`](#daedifferential) | Does the same as `dae` and leaves the algebraic variables out of the error test. |
| [`daeConsistentStart`](#daeconsistentstart) | Repairs the start values so that `F(t0, y, yp)` is small. |
| [`daeConsistentStartFd`](#daeconsistentstartfd) | Does the same as `daeConsistentStart` without a Jacobian. |

### `load`

- **In plain words:** Loads the WebAssembly module and gives you the functions in both number types.

- **Call:** `await load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<OdeModule>`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `source` | `ArrayBuffer`, `ArrayBufferView` or `WebAssembly.Module` | bytes | The module bytes or a compiled module. | Optional. Without it, load the packaged file. A view uses only its byte range. |

- **Result:** `Promise<OdeModule>`. A promise is a result that becomes available later. Use `await` to get it. The module has `version` (`string`), `functionNames` (ABI names), `f64` and `f32` (the function groups), and `exports` (raw WebAssembly exports).
- **Errors:** A failed packaged HTTP request rejects with `OdeError`, code `bad_call`. Check the URL and HTTP status in `reason`. File and network failures keep their original error. Invalid module bytes reject with a WebAssembly compile or link error. Supply the packaged module bytes.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.version, m.f64.workLen(7, 2));
```

Output:

```text
0.1.2 18
```

- **Method:** It compiles the bytes when needed and creates a WebAssembly instance.

### `OdeError`

- **In plain words:** Makes an error object with a status code and a cause in words. Failed numerical calls make this object for you.

- **Call:** `new OdeError(status: number, code: string, input: string, reason: string, detail?: ErrorDetail)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `status` | `number` | none | Status number. | Use a STATUS value. |
| `code` | `string` | none | Status name. | Use the name in the error table. |
| `input` | `string` | none | Wrong input name. | Empty if no input applies. |
| `reason` | `string` | none | Cause in words. | May be empty. |
| `detail` | `ErrorDetail` | mixed | Full detail record. | Optional. |

- **Result:** `OdeError`, which extends `Error`. Its fields are `name` (`'OdeError'`), `message` (`string`), `status` (`number`), `code`, `input`, `reason` (`string` each), and `detail` (`ErrorDetail` or `undefined`). Counts in `detail.expected`, `found` and `index` use `bigint`. `detail.set` gives presence bits. `expected_value` and `found_value` are numbers. `field` and `reason` are strings. `detail.code` is a number.
- **Errors:** None from this constructor with the declared types.
- **Example:**

```js
import { OdeError } from '@ricemath/ode';

const e = new OdeError(100, 'bad_call', '', 'unknown function');
console.log(e.name, e.status, e.code, e.reason);
```

Output:

```text
OdeError 100 bad_call unknown function
```

- **Method:** It stores the error fields and makes a readable message.

### `call`

- **In plain words:** Calls a module function by its name in the ABI (for example `'work_len'`) with a flat list of numbers and callbacks. It returns a flat frozen array of numbers.

- **Call:** `m.f64.call(name: string, args: readonly Argument[]): Vector`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | - | ABI name of the function, in snake case. | Must be a name in `m.functionNames`. |
| `args` | `readonly Argument[]` | as the function | The arguments in the order of the ABI list. | The right count. |

- **Result:** `Vector`. All numbers of the result in one flat frozen array.
- **Errors:** `OdeError` with code `bad_call` (status 100) for an unknown name or a wrong argument; other codes as for the function that you call.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.call('work_len', [7, 2]).join(' '));
```

Output:

```text
18
```

- **Method:** It looks up the function by name and calls it.

### `errorNorm`

- **In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

- **Call:** `m.f64.errorNorm(atol: number, rtol: number, n: number, err: InputVector, y0: InputVector, y1: InputVector): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `err` | `InputVector` | state | Error estimate. | n values. |
| `y0` | `InputVector` | state | State at the start of the step (or start of the accepted step). | n values. |
| `y1` | `InputVector` | state | State at the end of the step. | n values. |

- **Result:** `number`. The root mean square of the scaled error. 1 or less means the step is good.
- **Errors:** It does not return an error. The result is not a number when a tolerance makes the scale zero. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.errorNorm(1e-6, 1e-3, 1, [1e-4], [1], [0.9]));
```

Output:

```text
0.09990009990009992
```

- **Method:** It divides each error by `atol + rtol * max(|y0|, |y1|)` and takes the root mean square.

### `initialStep`

- **In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

- **Call:** `m.f64.initialStep(f: Callback, t0: number, t1: number, q: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y0: InputVector, f0: InputVector): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `q` | `number` | none | The order of the step size rule of the method. | A whole number, at least 1. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y0` | `InputVector` | state | State at the start of the step (or start of the accepted step). | n values. |
| `f0` | `InputVector` | state per time | Rate of change at the start, that you computed first. | n values. |

- **Result:** `number`. The suggested size of the first step, in time units.
- **Errors:** An input is not valid (`invalid_input`): `t0` or `t1` is not finite, `t1` equals `t0`, `y0` is empty or not finite, `f0` is too short, an option is wrong or `work` is too short. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
console.log(m.f64.initialStep(decay, 0, 1, 5, 1e-3, 1e-6, 0, Infinity, 100000, 1, [1], [-1]));
```

Output:

```text
0.14680437989650819
```

- **Method:** It uses the usual start step rule: it tries a small test step and scales the size from the size of `y0` and of the rates of change.

### `hermite`

- **In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

- **Call:** `m.f64.hermite(t: number, t0: number, t1: number, n: number, y0: InputVector, y1: InputVector, f0: InputVector, f1: InputVector): Vector`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `number` | time | The time at the start, or the time to evaluate. | Finite. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y0` | `InputVector` | state | State at the start of the step (or start of the accepted step). | n values. |
| `y1` | `InputVector` | state | State at the end of the step. | n values. |
| `f0` | `InputVector` | state per time | Rate of change at the start, that you computed first. | n values. |
| `f1` | `InputVector` | state per time | Rate of change at the end of the accepted step. | n values. |

- **Result:** `Vector`. The state at time `t`, n values.
- **Errors:** It does not return an error. A time outside the step gives a guess that gets worse far from the step. A step of zero length gives values that are not numbers. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.hermite(0.5, 0, 1, 1, [1], [0.5], [-1], [-0.5]).join(' '));
```

Output:

```text
0.6875
```

- **Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.

### `step`

- **In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

- **Call:** `m.f64.step(m: number, f: Callback, t: number, h: number, n: number, y: InputVector, k: InputVector): StepResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | Method code. | 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP; fixed calls also accept 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38. |
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t` | `number` | time | The time at the start, or the time to evaluate. | Finite. |
| `h` | `number` | time | Step size. A negative value steps back in time. | Finite. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |
| `k` | `InputVector` | state | Work values for the stages. The first n values hold f(t, y). | S * n values. |

- **Result:** `StepResult`: `y_new` (the new state, n values) and `err` (the error estimate, n values).
- **Errors:** An input is not valid (`invalid_input`): `t` or `h` is not finite, `y` is empty, or `k`, `y_new` or `err` is too short. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.step(1, decay, 0, 0.1, 1, [1], [-1, 0, 0, 0, 0, 0, 0]);
console.log(r.y_new.join(' '), r.err.join(' '));
```

Output:

```text
0.9048374183333333 8.412500000429257e-9
```

- **Method:** It computes each stage of the tableau, then adds the weighted stages to the state.

### `workLen`

- **In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

- **Call:** `m.f64.workLen(stages: number, n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stages` | `number` | count | Number of stages of the method. | A whole number. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |

- **Result:** `number`. The number of values of the work space.
- **Errors:** It does not fail. Very large inputs can overflow the whole number. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.workLen(7, 2));
```

Output:

```text
18
```

- **Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.

### `solve`

- **In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

- **Call:** `m.f64.solve(m: number, f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | Method code. | 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP; fixed calls also accept 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38. |
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `SolveResult`: `y` (state at `t1`) and `stats` (`steps`, `accepted`, `rejected`, `evaluations`, `jacobians`, all counts).
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite at the start (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.solve(1, decay, 0, 1, 1e-6, 1e-9, 0, Infinity, 100000, 1, [1]);
console.log(r.y.join(' '), r.stats.steps, r.stats.accepted);
```

Output:

```text
0.3678795361496677 6 6
```

- **Method:** It makes adaptive Runge-Kutta steps with an embedded pair and checks the error of each step against the tolerance.

### `solveWith`

- **In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

- **Call:** `m.f64.solveWith(m: number, f: Callback, observe: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | Method code. | 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP; fixed calls also accept 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38. |
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `observe` | `Callback` | - | Your function. Form `(t1, io) => number`. `io[0]` is t0 and `io[1]` is t1. Then come y0, y1, f0 and f1 (n values each). A non-zero result stops the run. | Must return a number. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `SolveResult`: `y` (a Vector in state units at the final time) and `stats` (the five counts described above).
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite at the start (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). The tableau has no error estimate (`invalid_input`, name `tableau`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
let count = 0;
const observe = () => { count += 1; return 0; };
const r = m.f64.solveWith(1, decay, observe, 0, 1, 1e-6, 1e-9, 0, Infinity, 100000, 1, [1]);
console.log(r.y.join(' '), count === r.stats.accepted);
```

Output:

```text
0.3678795361496677 true
```

- **Method:** It makes the same steps as `solve` and calls `observe` after each accepted step.

### `solveDense`

- **In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

- **Call:** `m.f64.solveDense(m: number, f: Callback, t0: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, count: number, y: InputVector, tOut: InputVector): DenseResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | Method code. | 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP; fixed calls also accept 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38. |
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `count` | `number` | count | Number of output times. | At least 1. It equals the length of `tOut`. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |
| `tOut` | `InputVector` | time | The output times. | Not empty, finite, in one direction from `t0`. A time may repeat. |

- **Result:** `DenseResult`: `y_out` (states at the output times, grouped by time), `y` (state at the last time) and `stats`.
- **Errors:** An input is not valid (`invalid_input`, with the name of the first wrong input). `f` is not finite at the start (`non_finite_value`). The solver makes `max_steps` steps before the end (`too_many_steps`). The step size gets too small (`step_size_too_small`). `t_out` is empty or not in order (`invalid_input`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.solveDense(1, decay, 0, 1e-6, 1e-9, 0, Infinity, 100000, 1, 3, [1], [0.5, 1, 2]);
console.log(r.y_out.join(' '));
```

Output:

```text
0.6065306691980132 0.3678785344264948 0.13533535239841873
```

- **Method:** It runs the adaptive solver and fills each output time with a cubic curve over the step that holds it.

### `solveIntegral`

- **In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

- **Call:** `m.f64.solveIntegral(m: number, f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector, integral: InputVector): IntegralResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | Method code. | 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP; fixed calls also accept 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38. |
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |
| `integral` | `InputVector` | state * time | Start values of the integrals (JavaScript) or room for the integrals (C). | At least n values. |

- **Result:** `IntegralResult`: `y` (state at `t1`), `integral` (Vector of n areas, in state times time units) and `stats`.
- **Errors:** An input is not valid (`invalid_input`), including an `integral` that is too short. The other failures are those of `solve`. When `t0` equals `t1`, the areas are 0 and `f` is not called. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.solveIntegral(1, decay, 0, 1, 1e-6, 1e-9, 0, Infinity, 100000, 1, [1], [0]);
console.log(r.y.join(' '), r.integral.join(' '));
```

Output:

```text
0.3678795361496677 0.6321182140711159
```

- **Method:** It adds the area of the cubic curve of each accepted step.

### `solveEvent`

- **In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

- **Call:** `m.f64.solveEvent(m: number, f: Callback, g: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): EventResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | Method code. | 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP; fixed calls also accept 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38. |
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `g` | `Callback` | - | Your event function. Form `(t, io) => number`. `io[0]` is t, then n state values. It returns g. | Must return a number. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `EventResult`: `y` (state at the event, or at `t1`) and `event` (`found`: boolean, `t`: time of the event, `stats`).
- **Errors:** As for `solve`. A zero of `g` at `t0` is not an event. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const g = (t, io) => io[1] - 0.5;
const r = m.f64.solveEvent(1, decay, g, 0, 5, 1e-6, 1e-9, 0, Infinity, 100000, 1, [1]);
console.log(r.event.found, r.event.t, r.y.join(' '));
```

Output:

```text
true 0.693145670738942 0.5
```

- **Method:** It runs the adaptive solver, then finds the sign change inside the step with a bisection of the cubic curve.

### `solveEventDir`

- **In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

- **Call:** `m.f64.solveEventDir(m: number, f: Callback, g: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, direction: number, n: number, y: InputVector): EventResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | Method code. | 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP; fixed calls also accept 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38. |
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `g` | `Callback` | - | Your event function. Form `(t, io) => number`. `io[0]` is t, then n state values. It returns g. | Must return a number. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `direction` | `number` | none | Sign change that counts: 1 rising, -1 falling, 0 both. | One of -1, 0, 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `EventResult`: `y` (Vector, state units) and `event` (`found`: boolean, `t`: number in time units, `stats`: the five counts).
- **Errors:** The direction is not 1, -1 or 0 (`invalid_input`, name `direction`). The other failures are those of `solve_event`. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const g = (t, io) => io[1] - 0.5;
const r = m.f64.solveEventDir(1, decay, g, 0, 5, 1e-6, 1e-9, 0, Infinity, 100000, -1, 1, [1]);
console.log(r.event.found, r.event.t);
```

Output:

```text
true 0.693145670738942
```

- **Method:** It does the work of `solve_event`, and it accepts a sign change only in the direction that you ask for.

### `solveFixed`

- **In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

- **Call:** `m.f64.solveFixed(m: number, f: Callback, t0: number, t1: number, steps: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | Method code. | 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP; fixed calls also accept 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38. |
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `steps` | `number` | count | Number of equal steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `SolveResult`: `y` (Vector in state units at `t1`) and `stats` (counts: steps, accepted, rejected, evaluations and jacobians).
- **Errors:** An input is not valid (`invalid_input`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.solveFixed(4, decay, 0, 1, 10, 1, [1]);
console.log(r.y.join(' '), r.stats.steps);
```

Output:

```text
0.3678797744124984 10
```

- **Method:** It takes `steps` steps of the size `(t1 - t0) / steps` with the table that you give.

### `richardsonWorkLen`

- **In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

- **Call:** `m.f64.richardsonWorkLen(stages: number, n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stages` | `number` | count | Number of stages of the method. | A whole number. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |

- **Result:** `number`. The number of values of the work space.
- **Errors:** It does not fail. Very large inputs can overflow the whole number. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.richardsonWorkLen(4, 1));
```

Output:

```text
8
```

- **Method:** It adds the work space of one run to the room for the extra results.

### `solveFixedRichardson`

- **In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

- **Call:** `m.f64.solveFixedRichardson(m: number, f: Callback, t0: number, t1: number, steps: number, n: number, y: InputVector): RichardsonResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | Method code. | 0 BS23, 1 DOPRI5, 2 RKF45, 3 CASH_KARP; fixed calls also accept 4 RK4, 5 Euler, 6 midpoint, 7 Heun, 8 Ralston, 9 SSPRK3, 10 RK38. |
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `steps` | `number` | count | Number of equal steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `RichardsonResult`: `y` (state at `t1`), `err` (error estimate, n values) and `stats`.
- **Errors:** An input is not valid (`invalid_input`): as for `solve_fixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.solveFixedRichardson(4, decay, 0, 1, 10, 1, [1]);
console.log(r.y.join(' '), r.err.join(' '));
```

Output:

```text
0.36787944026320907 -2.088433058341129e-8
```

- **Method:** It runs with `steps` and with `2 * steps` steps and uses the difference of the two results to estimate and remove the error.

### `luFactor`

- **In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

- **Call:** `m.f64.luFactor(n: number, a: InputVector): FactorResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `a` | `InputVector` | - | The matrix, row by row (n * n values). | n * n values. |

- **Result:** `FactorResult`: `a` (the two parts, n * n values) and `p` (the pivots, n values).
- **Errors:** `n` is 0, or `a` or `pivots` is too short (`invalid_input`). A column has no usable number (`singular_matrix`, with the column). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const { a, p } = m.f64.luFactor(2, [4, 3, 6, 3]);
console.log(a.join(' '), p.join(' '));
```

Output:

```text
6 3 0.6666666666666666 1 1 1
```

- **Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.

### `luSolve`

- **In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

- **Call:** `m.f64.luSolve(n: number, a: InputVector, p: InputVector, b: InputVector): Vector`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `a` | `InputVector` | - | The matrix, row by row (n * n values). | n * n values. |
| `p` | `InputVector` | - | The pivots from the factorisation. | n values. |
| `b` | `InputVector` | - | The right-hand side. | n values. |

- **Result:** `Vector`. The unknown values `x`, n values.
- **Errors:** An input is not valid (`invalid_input`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`singular_matrix`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const { a, p } = m.f64.luFactor(2, [4, 3, 6, 3]);
console.log(m.f64.luSolve(2, a, p, [10, 12]).join(' '));
```

Output:

```text
1 2
```

- **Method:** It applies the row swaps, then solves forward and then backward.

### `bandLen`

- **In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

- **Call:** `m.f64.bandLen(n: number, kl: number, ku: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `kl` | `number` | count | Number of diagonals below the main diagonal. | A whole number. |
| `ku` | `number` | count | Number of diagonals above the main diagonal. | A whole number. |

- **Result:** `number`. The number of values of the band storage.
- **Errors:** It does not fail. A very large input can overflow the whole number. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.bandLen(3, 1, 1));
```

Output:

```text
12
```

- **Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.

### `bandLuFactor`

- **In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

- **Call:** `m.f64.bandLuFactor(n: number, kl: number, ku: number, ab: InputVector): BandFactorResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `kl` | `number` | count | Number of diagonals below the main diagonal. | A whole number. |
| `ku` | `number` | count | Number of diagonals above the main diagonal. | A whole number. |
| `ab` | `InputVector` | - | The band matrix. Store A(i,j) at `(2*kl+ku+1)*j + kl+ku+i-j`; indices start at 0. Extra rows hold fill from row swaps. | bandLen(n, kl, ku) values. |

- **Result:** `BandFactorResult`: `ab` (the factors in band storage) and `p` (the pivots).
- **Errors:** `n` is 0 or a storage is too short (`invalid_input`). A pivot is 0 (`singular_matrix`, with the column). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const ab = [0, 0, 2, 1, 0, 1, 2, 1, 0, 1, 2, 0];
const r = m.f64.bandLuFactor(3, 1, 1, ab);
console.log(r.ab.join(' '), r.p.join(' '));
```

Output:

```text
0 0 2 0.5 0 1 1.5 0.6666666666666666 0 1 1.3333333333333335 0 0 1 2
```

- **Method:** It does Gaussian elimination with row swaps, inside the band.

### `bandLuSolve`

- **In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

- **Call:** `m.f64.bandLuSolve(n: number, kl: number, ku: number, ab: InputVector, p: InputVector, b: InputVector): Vector`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `kl` | `number` | count | Number of diagonals below the main diagonal. | A whole number. |
| `ku` | `number` | count | Number of diagonals above the main diagonal. | A whole number. |
| `ab` | `InputVector` | - | The band matrix. Store A(i,j) at `(2*kl+ku+1)*j + kl+ku+i-j`; indices start at 0. Extra rows hold fill from row swaps. | bandLen(n, kl, ku) values. |
| `p` | `InputVector` | - | The pivots from the factorisation. | n values. |
| `b` | `InputVector` | - | The right-hand side. | n values. |

- **Result:** `Vector`. The unknown values `x`, n values.
- **Errors:** An input is not valid (`invalid_input`): `n` is 0, a storage is too short, a pivot is out of its band. A diagonal number is 0 (`singular_matrix`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const ab = [0, 0, 2, 1, 0, 1, 2, 1, 0, 1, 2, 0];
const { ab: f, p } = m.f64.bandLuFactor(3, 1, 1, ab);
console.log(m.f64.bandLuSolve(3, 1, 1, f, p, [3, 4, 3]).join(' '));
```

Output:

```text
1 1 1
```

- **Method:** It applies the row swaps and solves forward and then backward inside the band.

### `luDet`

- **In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

- **Call:** `m.f64.luDet(n: number, a: InputVector, p: InputVector): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `a` | `InputVector` | - | The matrix, row by row (n * n values). | n * n values. |
| `p` | `InputVector` | - | The pivots from the factorisation. | n values. |

- **Result:** `number`. The determinant, in the product of the matrix row units.
- **Errors:** `n` is 0, the factors are too short or a pivot is not less than `n` (`invalid_input`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const { a, p } = m.f64.luFactor(2, [4, 3, 6, 3]);
console.log(m.f64.luDet(2, a, p));
```

Output:

```text
-6
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### `luSolveTranspose`

- **In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

- **Call:** `m.f64.luSolveTranspose(n: number, a: InputVector, p: InputVector, b: InputVector): Vector`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `a` | `InputVector` | - | The matrix, row by row (n * n values). | n * n values. |
| `p` | `InputVector` | - | The pivots from the factorisation. | n values. |
| `b` | `InputVector` | - | The right-hand side. | n values. |

- **Result:** `Vector`. The unknown values `x`, n values.
- **Errors:** As for `lu_solve`. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const { a, p } = m.f64.luFactor(2, [4, 3, 6, 3]);
console.log(m.f64.luSolveTranspose(2, a, p, [10, 12]).join(' '));
```

Output:

```text
7 -2.999999999999999
```

- **Method:** It solves with the two parts in the reverse order and then undoes the row swaps.

### `bandLuDet`

- **In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

- **Call:** `m.f64.bandLuDet(n: number, kl: number, ku: number, ab: InputVector, p: InputVector): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `kl` | `number` | count | Number of diagonals below the main diagonal. | A whole number. |
| `ku` | `number` | count | Number of diagonals above the main diagonal. | A whole number. |
| `ab` | `InputVector` | - | The band matrix. Store A(i,j) at `(2*kl+ku+1)*j + kl+ku+i-j`; indices start at 0. Extra rows hold fill from row swaps. | bandLen(n, kl, ku) values. |
| `p` | `InputVector` | - | The pivots from the factorisation. | n values. |

- **Result:** `number`. The determinant, in the product of the matrix row units.
- **Errors:** `n` is 0, a storage is too short or a pivot is out of its band (`invalid_input`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const ab = [0, 0, 2, 1, 0, 1, 2, 1, 0, 1, 2, 0];
const { ab: f, p } = m.f64.bandLuFactor(3, 1, 1, ab);
console.log(m.f64.bandLuDet(3, 1, 1, f, p));
```

Output:

```text
4
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### `matrixNorm1`

- **In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

- **Call:** `m.f64.matrixNorm1(n: number, a: InputVector): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `a` | `InputVector` | - | The matrix, row by row (n * n values). | n * n values. |

- **Result:** `number`. The largest sum of absolute values of one column, in matrix units.
- **Errors:** `n` is 0, or the storage is too short (`invalid_input`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.matrixNorm1(2, [4, 3, 6, 3]));
```

Output:

```text
10
```

- **Method:** It adds the absolute values in each column and takes the largest sum.

### `luRcond1`

- **In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

- **Call:** `m.f64.luRcond1(n: number, anorm: number, a: InputVector, p: InputVector): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `anorm` | `number` | - | The result of `matrix_norm1` for the original matrix. | Finite, at least 0. |
| `a` | `InputVector` | - | The matrix, row by row (n * n values). | n * n values. |
| `p` | `InputVector` | - | The pivots from the factorisation. | n values. |

- **Result:** `number`. The reciprocal condition number. A value near 0 means a risky solve.
- **Errors:** An input is not valid (`invalid_input`), including `anorm` that is not finite or is negative. A diagonal number is 0 (`singular_matrix`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const A = [4, 3, 6, 3];
const { a, p } = m.f64.luFactor(2, A);
console.log(m.f64.luRcond1(2, m.f64.matrixNorm1(2, A), a, p));
```

Output:

```text
0.06666666666666667
```

- **Method:** It estimates the size of the inverse with at most five rounds of the Hager method.

### `rosenbrock23WorkLen`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

- **Call:** `m.f64.rosenbrock23WorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |

- **Result:** `number`. The number of values of the work space.
- **Errors:** It does not fail. A very large `n` can overflow the whole number. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.rosenbrock23WorkLen(2));
```

Output:

```text
22
```

- **Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.

### `fdJacobian`

- **In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

- **Call:** `m.f64.fdJacobian(f: Callback, t: number, n: number, y: InputVector, f0: InputVector): JacobianResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t` | `number` | time | The time at the start, or the time to evaluate. | Finite. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |
| `f0` | `InputVector` | state per time | Rate of change at the start, that you computed first. | n values. |

- **Result:** `JacobianResult`: `jy` (the Jacobian, row by row, n * n values) and `jt` (partial rate of change with time, n values). Both fields are Vectors. `jy` has units of rate per state; `jt` has units of rate per time.
- **Errors:** An input is not valid (`invalid_input`): `t` is not finite, `y` is empty or not finite, or `f0`, `jy`, `jt` or `work` is too short. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.fdJacobian(decay, 0, 1, [1], [-1]);
console.log(r.jy.join(' '), r.jt.join(' '));
```

Output:

```text
-1 0
```

- **Method:** It makes one small change in each value and in time and divides the change of `f` by the size of the change.

### `rosenbrock23Step`

- **In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

- **Call:** `m.f64.rosenbrock23Step(f: Callback, j: Callback, t: number, h: number, n: number, y: InputVector): StepResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `j` | `Callback` | - | Your Jacobian function. Form `(t, io) => void`. `io` holds t, n state values, then n * n slots (row by row) and n slots for the time rate. | Must write n * n + n outputs. |
| `t` | `number` | time | The time at the start, or the time to evaluate. | Finite. |
| `h` | `number` | time | Step size. A negative value steps back in time. | Finite. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `StepResult`: `y_new` (state) and `err` (estimated state error), both Vectors of n numbers in state units.
- **Errors:** An input is not valid (`invalid_input`). A matrix is singular (`singular_matrix`). `f` is not finite (`non_finite_value`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const jac = (t, io) => { io[2] = -1; io[3] = 0; };
const r = m.f64.rosenbrock23Step(decay, jac, 0, 0.1, 1, [1]);
console.log(r.y_new.join(' '), r.err.join(' '));
```

Output:

```text
0.9048004636413377 0.00003708514443836649
```

- **Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.

### `rosenbrock23`

- **In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

- **Call:** `m.f64.rosenbrock23(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `j` | `Callback` | - | Your Jacobian function. Form `(t, io) => void`. `io` holds t, n state values, then n * n slots (row by row) and n slots for the time rate. | Must write n * n + n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `SolveResult`: `y` (Vector in state units at `t1`) and `stats` (counts: steps, accepted, rejected, evaluations and jacobians).
- **Errors:** As for `solve`. A matrix of a step is singular (`singular_matrix`). A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const jac = (t, io) => { io[2] = -1; io[3] = 0; };
const r = m.f64.rosenbrock23(decay, jac, 0, 1, 1e-6, 1e-9, 0, Infinity, 100000, 1, [1]);
console.log(r.y.join(' '), r.stats.jacobians > 0);
```

Output:

```text
0.3678691507329948 true
```

- **Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.

### `rosenbrock23FdWorkLen`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

- **Call:** `m.f64.rosenbrock23FdWorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |

- **Result:** `number`. The number of values of the work space.
- **Errors:** It does not fail. A very large `n` can overflow the whole number. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.rosenbrock23FdWorkLen(2));
```

Output:

```text
28
```

- **Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.

### `rosenbrock23Fd`

- **In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

- **Call:** `m.f64.rosenbrock23Fd(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `SolveResult`: `y` (Vector in state units at `t1`) and `stats` (counts: steps, accepted, rejected, evaluations and jacobians).
- **Errors:** As for `rosenbrock23`. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.rosenbrock23Fd(decay, 0, 1, 1e-6, 1e-9, 0, Infinity, 100000, 1, [1]);
console.log(r.y.join(' '));
```

Output:

```text
0.3678691507329948
```

- **Method:** It builds the Jacobian with small changes of each value (`fd_jacobian`) and then runs the same method as `rosenbrock23`.

### `dop853WorkLen`

- **In plain words:** Tells you how big the work space must be for the DOP853 functions. DOP853 is a method of order 8 with a dense output of order 7.

- **Call:** `m.f64.dop853WorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |

- **Result:** `number`. The number of values of the work space: 26 times `n`.
- **Errors:** It does not fail. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.dop853WorkLen(2));
```

Output:

```text
52
```

- **Method:** It returns 26 times `n`: 16 stages, 3 work vectors and 7 dense vectors.

### `dop853Step`

- **In plain words:** Makes one single step of DOP853. It gives you the new state, two error vectors and the stages that `dop853DensePrepare` needs.

- **Call:** `m.f64.dop853Step(f: Callback, t: number, h: number, n: number, y: InputVector, k: InputVector): Dop853StepResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t` | `number` | time | Time at the start of the step. | Finite. |
| `h` | `number` | time | Step size. It may be negative. | Finite. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. | At least 1 value, all finite. |
| `k` | `InputVector` | state per time | Stage values. The first `n` values are f(t, y). The list holds 13 times `n` values. | Exactly 13 times `n` values. |

- **Result:** `Dop853StepResult`: `y_new` (state after the step), `err5` and `err3` (error vectors, state units, already multiplied by `h`) and `k` (the 13 stages). Pass `err5` and `err3` to `dop853ErrorNorm`.
- **Errors:** `invalid_input` for a value that is not finite, for an empty `y` or for a list of the wrong length. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const k = new Array(13).fill(0);
k[0] = -1;
const s = m.f64.dop853Step(decay, 0, 0.5, 1, [1], k);
console.log(s.y_new[0], s.k.length);
```

Output:

```text
0.6065306598017752 13
```

- **Method:** It computes 12 stages of the Dormand-Prince 8(5,3) method. The 13th stage is the first stage of the next step.

### `dop853ErrorNorm`

- **In plain words:** Tells you how big the error of a DOP853 step is, compared with what you accept. A step is good when the value is at most 1.

- **Call:** `m.f64.dop853ErrorNorm(atol: number, rtol: number, n: number, err5: InputVector, err3: InputVector, y0: InputVector, y1: InputVector): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 0. |
| `err5` | `InputVector` | state | The error vector of order 5 from `dop853Step`. | `n` values. |
| `err3` | `InputVector` | state | The error vector of order 3 from `dop853Step`. | `n` values. |
| `y0` | `InputVector` | state | The state at the start of the step. | `n` values. |
| `y1` | `InputVector` | state | The state at the end of the step. | `n` values. |

- **Result:** `number`. The error norm, with no unit. It is 0 when `n` is 0.
- **Errors:** It does not check the values. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const k = new Array(13).fill(0);
k[0] = -1;
const s = m.f64.dop853Step(decay, 0, 0.5, 1, [1], k);
console.log(m.f64.dop853ErrorNorm(1e-6, 1e-6, 1, s.err5, s.err3, [1], s.y_new));
```

Output:

```text
0.001052977202792789
```

- **Method:** It scales each error value by `atol + rtol * max(|y0|, |y1|)` and combines the two vectors with the weight of the method.

### `dop853DensePrepare`

- **In plain words:** Prepares the dense output of a step that `dop853Step` made. Then `dop853DenseEval` gives the state at any time inside the step.

- **Call:** `m.f64.dop853DensePrepare(f: Callback, t: number, h: number, n: number, y: InputVector, yNew: InputVector, k: InputVector): Vector`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t` | `number` | time | Time at the start of the step. | Finite. |
| `h` | `number` | time | Step size of the step. | Finite. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start of the step. | At least 1 value, all finite. |
| `yNew` | `InputVector` | state | The state at the end of the step, from `dop853Step`. | `n` values. |
| `k` | `InputVector` | state per time | The 13 stages from `dop853Step`, then 3 more vectors of `n` zeros. | Exactly 16 times `n` values. |

- **Result:** `Vector`. The 7 dense vectors of `n` values each, for `dop853DenseEval`.
- **Errors:** `invalid_input` for a value that is not finite, for an empty `y` or for a list of the wrong length. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const k = new Array(13).fill(0);
k[0] = -1;
const s = m.f64.dop853Step(decay, 0, 0.5, 1, [1], k);
const rc = m.f64.dop853DensePrepare(decay, 0, 0.5, 1, [1], s.y_new, [...s.k, 0, 0, 0]);
console.log(rc.length);
```

Output:

```text
7
```

- **Method:** It calls your function 3 more times for the extra stages and combines the 16 stages into 7 vectors.

### `dop853DenseEval`

- **In plain words:** Gives you the state at a time inside a step that `dop853Step` made, with an error of order 7.

- **Call:** `m.f64.dop853DenseEval(t0: number, h: number, t: number, n: number, y0: InputVector, rc: InputVector): Vector`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t0` | `number` | time | Time at the start of the step. | Finite. |
| `h` | `number` | time | Step size of the step. | Not 0. |
| `t` | `number` | time | The time that you want. | Inside the step; outside it extrapolates. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y0` | `InputVector` | state | The state at the start of the step. | `n` values. |
| `rc` | `InputVector` | state | The result of `dop853DensePrepare`. | 7 times `n` values. |

- **Result:** `Vector`. The state at `t`, `n` values.
- **Errors:** It does not check the values; a step size of 0 gives NaN. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const k = new Array(13).fill(0);
k[0] = -1;
const s = m.f64.dop853Step(decay, 0, 0.5, 1, [1], k);
const rc = m.f64.dop853DensePrepare(decay, 0, 0.5, 1, [1], s.y_new, [...s.k, 0, 0, 0]);
console.log(m.f64.dop853DenseEval(0, 0.5, 0.25, 1, [1], rc)[0]);
```

Output:

```text
0.778800785778232
```

- **Method:** It evaluates a polynomial of order 7 with the 7 dense vectors.

### `dop853Solve`

- **In plain words:** Gives you the state of your system at a later time with DOP853, a method of order 8 that suits small tolerances.

- **Call:** `m.f64.dop853Solve(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `SolveResult`: `y` (Vector in state units at `t1`) and `stats` (counts: steps, accepted, rejected, evaluations and jacobians).
- **Errors:** As for `solve`. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.dop853Solve(decay, 0, 2, 1e-12, 1e-14, 0, Infinity, 100000, 1, [1]);
console.log(r.y[0], r.stats.steps);
```

Output:

```text
0.13533528323662952 13
```

- **Method:** It makes adaptive steps of the Dormand-Prince 8(5,3) method and accepts a step when `dop853ErrorNorm` is at most 1.

### `dop853SolveDense`

- **In plain words:** Gives you the state at the times that you choose, with DOP853. The times must be in increasing order after `t0`.

- **Call:** `m.f64.dop853SolveDense(f: Callback, t0: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, count: number, y: InputVector, tOut: InputVector): DenseResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `count` | `number` | count | Number of output times. | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |
| `tOut` | `InputVector` | time | The times that you want. | `count` values, in order. |

- **Result:** `DenseResult`: `y_out` (the states at `tOut`, `n` values for each time), `y` (the state at the last time) and `stats`.
- **Errors:** As for `solveDense`. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const r = m.f64.dop853SolveDense(decay, 0, 1e-12, 1e-14, 0, Infinity, 100000, 1, 3, [1], [0.5, 1, 2]);
console.log(r.y_out.join(' '));
```

Output:

```text
0.6065306597122119 0.3678794411717006 0.13533528323662952
```

- **Method:** It runs the same steps as `dop853Solve` and evaluates the dense output inside the step of each time.

### `dop853SolveEvent`

- **In plain words:** Follows the system with DOP853 until your value `g` changes sign. It tells you when this happens and where the system is then.

- **Call:** `m.f64.dop853SolveEvent(f: Callback, g: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): EventResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `g` | `Callback` | - | Your event function. Form `(t, io) => number`. `io[0]` is t, then n state values. It returns g. | Must return a number. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state (or the size of the matrix). | At least 1. |
| `y` | `InputVector` | state | The state at the start. Solvers give the state at the end. | At least 1 value, all finite. |

- **Result:** `EventResult`: `y` (state at the event, or at `t1`) and `event` (`found`: boolean, `t`: time of the event, `stats`).
- **Errors:** As for `solveEvent`. It stops for a crossing in any direction. A wrong argument count or an argument that is not a number gives `bad_call` (status 100).
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const g = (t, io) => io[1] - 0.5;
const r = m.f64.dop853SolveEvent(decay, g, 0, 5, 1e-12, 1e-14, 0, Infinity, 100000, 1, [1]);
console.log(r.event.found, r.event.t, r.y.join(' '));
```

Output:

```text
true 0.6931471805587087 0.5
```

- **Method:** It runs the DOP853 steps, then finds the sign change inside the step with a bisection of the dense output.

### `radau5WorkLen`

- **In plain words:** Tells you how big the work space must be for the Radau IIA functions. Radau IIA is a method of order 5 for stiff problems.

- **Call:** `m.f64.radau5WorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state. | At least 1. |

- **Result:** `number`. The number of values of the work space: 6*n*n+16*n.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.radau5WorkLen(2));
```

Output:

```text
56
```

- **Method:** It returns 6 times `n` squared plus 16 times `n`: six matrices and sixteen vectors.

### `radau5FdWorkLen`

- **In plain words:** Tells you how big the work space must be for `radau5Fd` and `radau5MassFd`.

- **Call:** `m.f64.radau5FdWorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state. | At least 1. |

- **Result:** `number`. The number of values of the work space, with room for the Jacobian estimate.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.radau5FdWorkLen(2));
```

Output:

```text
62
```

- **Method:** It adds three vectors of size `n` to `radau5WorkLen`.

### `bdfWorkLen`

- **In plain words:** Tells you how big the work space must be for the BDF functions. BDF is a method of variable order for stiff problems.

- **Call:** `m.f64.bdfWorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state. | At least 1. |

- **Result:** `number`. The number of values of the work space: 2*n*n+23*n.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.bdfWorkLen(2));
```

Output:

```text
54
```

- **Method:** It returns 2 times `n` squared plus 23 times `n`.

### `bdfFdWorkLen`

- **In plain words:** Tells you how big the work space must be for `bdfFd`.

- **Call:** `m.f64.bdfFdWorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state. | At least 1. |

- **Result:** `number`. The number of values of the work space, with room for the Jacobian estimate.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.bdfFdWorkLen(2));
```

Output:

```text
60
```

- **Method:** It adds the room for the Jacobian estimate to `bdfWorkLen`.

### `bdfBandWorkLen`

- **In plain words:** Tells you how big the work space must be for `bdfBand`.

- **Call:** `m.f64.bdfBandWorkLen(n: number, kl: number, ku: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `kl` | `number` | count | Number of diagonals below the main diagonal. | A whole number, at least 0. |
| `ku` | `number` | count | Number of diagonals above the main diagonal. | A whole number, at least 0. |

- **Result:** `number`. The number of values of the work space, with room for the band storage.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.bdfBandWorkLen(4, 1, 1));
```

Output:

```text
124
```

- **Method:** It adds the room for the band storage to the work space of `bdf`.

### `radau5Interp`

- **In plain words:** Gives you the state at a position inside a Radau IIA step, from the stage increments of that step.

- **Call:** `m.f64.radau5Interp(theta: number, n: number, y0: InputVector, z: InputVector): Vector`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `theta` | `number` | none | Position in the step: 0 is the start, 1 is the end. | Finite. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `y0` | `InputVector` | state | State at the start of the step. | At least 1 value. |
| `z` | `InputVector` | state | The 3*n stage increments of the step, from the library. | At least 3 times as many values as y0. |

- **Result:** `Vector` of `n` values in state units.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.radau5Interp(0, 1, [1], [0, 0, 0])[0]);
```

Output:

```text
1
```

- **Method:** It evaluates the collocation polynomial of degree 3 through the start state and the three stage values.

### `bdfInterp`

- **In plain words:** Gives you the state at a position inside a BDF step, from the differences of that step.

- **Call:** `m.f64.bdfInterp(s: number, order: number, n: number, d: InputVector): Vector`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | none | Position: 0 is the last accepted time. | Finite. |
| `order` | `number` | count | Order of the method. | A whole number, 1 to 5. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `d` | `InputVector` | state | The differences of the step, (order+1)*n values, from the library. | At least (order+1)*n values. |

- **Result:** `Vector` of `n` values in state units.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.bdfInterp(0, 1, 1, [2, 0.5])[0]);
```

Output:

```text
2
```

- **Method:** It adds the backward differences with Newton weights. At `s = 0` it gives the last accepted state.

### `radau5`

- **In plain words:** Gives you the state of your stiff system at a later time with Radau IIA of order 5. You give the Jacobian.

- **Call:** `m.f64.radau5(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `j` | `Callback` | - | Your function for the Jacobian. Same layout as `f`; the n*n output slots hold df/dy row by row. | Must write all n*n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `y` | `InputVector` | state | The state at the start. | At least 1 value, all finite. |

- **Result:** `SolveResult`: `y` (Vector in state units at `t1`) and `stats` (counts: steps, accepted, rejected, evaluations and jacobians).
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const decayJ = (t, io) => { io[2] = -1; };
const r = m.f64.radau5(decay, decayJ, 0, 2, 1e-10, 1e-12, 0, Infinity, 100000, 1, [1]);
console.log(r.y[0], r.stats.steps);
```

Output:

```text
0.13533528323661886 183
```

- **Method:** It makes adaptive Newton steps with three stages and accepts a step when the error estimate of order 3 is at most 1.

### `radau5Fd`

- **In plain words:** Does the same as `radau5`, but you do not give the Jacobian.

- **Call:** `m.f64.radau5Fd(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `y` | `InputVector` | state | The state at the start. | At least 1 value, all finite. |

- **Result:** `SolveResult`, as for `radau5`.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const decayJ = (t, io) => { io[2] = -1; };
const r = m.f64.radau5Fd(decay, 0, 2, 1e-10, 1e-12, 0, Infinity, 100000, 1, [1]);
console.log(r.y[0], r.stats.steps);
```

Output:

```text
0.13533528323661886 183
```

- **Method:** It estimates the Jacobian with forward differences and then works as `radau5`.

### `radau5Mass`

- **In plain words:** Follows the system `M y' = f(t, y)` with a mass matrix M. A singular M gives equations of index 1.

- **Call:** `m.f64.radau5Mass(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, mass: InputVector, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `j` | `Callback` | - | Your function for the Jacobian. Same layout as `f`; the n*n output slots hold df/dy row by row. | Must write all n*n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `mass` | `InputVector` | none | The mass matrix M, n*n values row by row. | Finite values. May be singular (index 1). |
| `y` | `InputVector` | state | The state at the start. | At least 1 value, all finite. |

- **Result:** `SolveResult`, as for `radau5`.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const decayJ = (t, io) => { io[2] = -1; };
const r = m.f64.radau5Mass(decay, decayJ, 0, 2, 1e-10, 1e-12, 0, Infinity, 100000, 1, [1], [1]);
console.log(r.y[0], r.stats.steps);
```

Output:

```text
0.13533528323661886 183
```

- **Method:** It works as `radau5` with the matrix `M` in the Newton matrix.

### `radau5MassFd`

- **In plain words:** Does the same as `radau5Mass`, but you do not give the Jacobian.

- **Call:** `m.f64.radau5MassFd(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, mass: InputVector, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `mass` | `InputVector` | none | The mass matrix M, n*n values row by row. | Finite values. May be singular (index 1). |
| `y` | `InputVector` | state | The state at the start. | At least 1 value, all finite. |

- **Result:** `SolveResult`, as for `radau5`.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const decayJ = (t, io) => { io[2] = -1; };
const r = m.f64.radau5MassFd(decay, 0, 2, 1e-10, 1e-12, 0, Infinity, 100000, 1, [1], [1]);
console.log(r.y[0], r.stats.steps);
```

Output:

```text
0.13533528323661886 183
```

- **Method:** It estimates the Jacobian with forward differences and then works as `radau5Mass`.

### `bdf`

- **In plain words:** Gives you the state of your stiff system at a later time with BDF of variable order 1 to 5. You give the Jacobian.

- **Call:** `m.f64.bdf(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `j` | `Callback` | - | Your function for the Jacobian. Same layout as `f`; the n*n output slots hold df/dy row by row. | Must write all n*n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `y` | `InputVector` | state | The state at the start. | At least 1 value, all finite. |

- **Result:** `SolveResult`: `y` (Vector in state units at `t1`) and `stats` (counts: steps, accepted, rejected, evaluations and jacobians).
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const decayJ = (t, io) => { io[2] = -1; };
const r = m.f64.bdf(decay, decayJ, 0, 2, 1e-8, 1e-10, 0, Infinity, 100000, 1, [1]);
console.log(r.y[0], r.stats.steps);
```

Output:

```text
0.13533529138742764 60
```

- **Method:** It changes the step size and the order from the error estimates and solves each step with Newton iterations.

### `bdfFd`

- **In plain words:** Does the same as `bdf`, but you do not give the Jacobian.

- **Call:** `m.f64.bdfFd(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `y` | `InputVector` | state | The state at the start. | At least 1 value, all finite. |

- **Result:** `SolveResult`, as for `bdf`.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const decayJ = (t, io) => { io[2] = -1; };
const r = m.f64.bdfFd(decay, 0, 2, 1e-8, 1e-10, 0, Infinity, 100000, 1, [1]);
console.log(r.y[0], r.stats.steps);
```

Output:

```text
0.13533529138742764 60
```

- **Method:** It estimates the Jacobian with forward differences and then works as `bdf`.

### `bdfBand`

- **In plain words:** Does the same as `bdf` for a Jacobian with a band: `kl` diagonals below and `ku` above the main diagonal.

- **Call:** `m.f64.bdfBand(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, kl: number, ku: number, n: number, y: InputVector): SolveResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. `io[0]` is t, then n state values, then n output slots. | Must write all n outputs. |
| `j` | `Callback` | - | Your function for the Jacobian. Same layout as `f`; the n*n output slots hold df/dy row by row. | Must write all n*n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than the start time. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0. rtol and atol are not both 0. |
| `atol` | `number` | state | Absolute tolerance, in the unit of the state. | Finite, at least 0. |
| `firstStep` | `number` | time | Size of the first step. 0 lets the library choose. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step size. | Above 0. Infinity means no limit. |
| `maxSteps` | `number` | count | Largest number of steps. | A whole number, at least 1. |
| `kl` | `number` | count | Number of diagonals below the main diagonal. | A whole number, at least 0. |
| `ku` | `number` | count | Number of diagonals above the main diagonal. | A whole number, at least 0. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `y` | `InputVector` | state | The state at the start. | At least 1 value, all finite. |

- **Result:** `SolveResult`, as for `bdf`.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value gives the error of the core, for example `invalid_input`. The solvers can also fail with `too_many_steps` or `step_size_too_small`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const decayJ = (t, io) => { io[2] = -1; };
const r = m.f64.bdfBand(decay, decayJ, 0, 2, 1e-8, 1e-10, 0, Infinity, 100000, 0, 0, 1, [1]);
console.log(r.y[0], r.stats.steps);
```

Output:

```text
0.13533529138742764 60
```

- **Method:** It works as `bdf` with a banded LU factorisation.

### `bdfFixed`

- **In plain words:** Makes `steps` fixed steps of size `h` with a BDF method of the given order, from a start history. Use it to check the method or to start your own loop. It is a diagnostic: it has no error control.

- **Call:** `m.f64.bdfFixed(f: Callback, j: Callback, order: number, steps: number, t0: number, h: number, n: number, hist: InputVector, y: InputVector): Vector`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your function for the rate of change. Form `(t, io) => void`. | Must write all n outputs. |
| `j` | `Callback` | - | Your function for the Jacobian. Same layout as `f`; the n*n output slots hold df/dy row by row. | Must write all n*n outputs. |
| `order` | `number` | count | Order of the method. | A whole number from 1 to 5. |
| `steps` | `number` | count | Number of steps. | A whole number. |
| `t0` | `number` | time | Start time. | Finite. |
| `h` | `number` | time | Step size. It may be negative. | Finite, not 0. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `hist` | `InputVector` | state | The history of `n * (order + 1)` values. | All finite. |
| `y` | `InputVector` | state | The state at the start. | n values, all finite. |

- **Result:** `Vector`: the state after the steps.
- **Errors:** A wrong argument count or an argument that is not a number gives `bad_call` (status 100). A bad value, for example an order of 0, gives `invalid_input`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const decay = (t, io) => { io[2] = -io[1]; };
const decayJ = (t, io) => { io[2] = -1; };
const y = m.f64.bdfFixed(decay, decayJ, 1, 9, 0, 0.1, 1, [1, Math.exp(-0.1)], [1]);
console.log(y[0].toFixed(4));
```

Output:

```text
0.3837
```

- **Method:** It uses the method of `bdf` with a fixed step and a Newton iteration for each step.

### `daeWorkLen`

- **In plain words:** Tells you how big the work space must be for the DAE functions (implicit equations `F(t, y, y') = 0` of index 1).

- **Call:** `m.f64.daeWorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state. | A whole number from 0 to 16777216. |

- **Result:** `number`: `n*n+24*n`, saturating on overflow.
- **Errors:** It does not fail for a valid count. A wrong argument count gives `bad_call` (status 100); a count that is not a whole number gives `invalid_input`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.daeWorkLen(2));
```

Output:

```text
52
```

- **Method:** It gives one matrix of size `n * n` and 24 arrays of size `n`.

### `daeFdWorkLen`

- **In plain words:** Tells you how big the work space must be for `daeFd`.

- **Call:** `m.f64.daeFdWorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state. | A whole number from 0 to 16777216. |

- **Result:** `number`: `daeWorkLen(n) + 4*n`, saturating on overflow.
- **Errors:** It does not fail for a valid count. A wrong argument count gives `bad_call` (status 100); a count that is not a whole number gives `invalid_input`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.daeFdWorkLen(2));
```

Output:

```text
60
```

- **Method:** It adds the room for the Jacobian estimate to `daeWorkLen`.

### `daeBandWorkLen`

- **In plain words:** Tells you how big the work space must be for `daeBand`.

- **Call:** `m.f64.daeBandWorkLen(n: number, kl: number, ku: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state. | A whole number from 0 to 16777216. |
| `kl` | `number` | count | Diagonals below the main diagonal. | A whole number. |
| `ku` | `number` | count | Diagonals above the main diagonal. | A whole number. |

- **Result:** `number`: `(2*kl+ku+1)*n + 24*n`, saturating on overflow.
- **Errors:** It does not fail for a valid count. A wrong argument count gives `bad_call` (status 100); a count that is not a whole number gives `invalid_input`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.daeBandWorkLen(4, 1, 1));
```

Output:

```text
112
```

- **Method:** It adds the room for the band storage to `24*n` values.

### `daeConsistentStartWorkLen`

- **In plain words:** Tells you how big the work space must be for `daeConsistentStart`.

- **Call:** `m.f64.daeConsistentStartWorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state. | A whole number from 0 to 16777216. |

- **Result:** `number`: `2*n*n+6*n`, saturating on overflow.
- **Errors:** It does not fail for a valid count. A wrong argument count gives `bad_call` (status 100); a count that is not a whole number gives `invalid_input`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.daeConsistentStartWorkLen(2));
```

Output:

```text
20
```

- **Method:** It gives two matrices of size `n * n` and six arrays of size `n`.

### `daeConsistentStartFdWorkLen`

- **In plain words:** Tells you how big the work space must be for `daeConsistentStartFd`.

- **Call:** `m.f64.daeConsistentStartFdWorkLen(n: number): number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | Number of values in the state. | A whole number from 0 to 16777216. |

- **Result:** `number`: `daeConsistentStartWorkLen(n) + 4*n`, saturating on overflow.
- **Errors:** It does not fail for a valid count. A wrong argument count gives `bad_call` (status 100); a count that is not a whole number gives `invalid_input`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log(m.f64.daeConsistentStartFdWorkLen(2));
```

Output:

```text
28
```

- **Method:** It adds the room for the Jacobian estimate.

### `dae`

- **In plain words:** Solves `F(t, y, y') = 0` of index 1 from `t0` to `t1`. Some lines can have no `y'` (algebraic constraints). The start values must satisfy `F(t0, y, yp) = 0` within the tolerance; `daeConsistentStart` repairs them.

- **Call:** `m.f64.dae(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector, yp: InputVector): DaeResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your residual function `F`. Form `(t, io) => void`. The input slots hold `t`, `y` (n values), `yp` (n values); the n output slots follow. | Must write all n outputs. |
| `j` | `Callback` | - | Your Jacobian function. The input slots hold `t`, `y`, `yp` and `c`; the n*n output slots hold `dF/dy + c dF/dy'` row by row. | Must write all n*n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than `t0`. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0; `rtol + atol` above 0. |
| `atol` | `number` | state | Absolute tolerance. | Finite, at least 0. |
| `firstStep` | `number` | time | First step; 0 chooses it. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step. | Above 0; `Infinity` is allowed. |
| `maxSteps` | `number` | count | Largest number of steps. | At least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `y` | `InputVector` | state | The state at the start. | n values, all finite. |
| `yp` | `InputVector` | state per time | The derivative at the start. | n values, all finite. |

- **Result:** `DaeResult`: `{ y, yp, stats }`, the state and its derivative at `t1` and the counters.
- **Errors:** A wrong argument count gives `bad_call` (status 100). A bad value gives `invalid_input`. A start that is not consistent gives `invalid_input` for `y` and names `daeConsistentStart`. A problem of index above 1 gives `step_size_too_small` or `too_many_steps`. An error in a callback is thrown again after the call.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const res = (t, io) => { io[5] = io[3] + io[1]; io[6] = io[2] - 2 * io[1]; };
const jac = (t, io) => { io.set([1 + io[5], 0, -2, 1], 6); };
const o = [1e-9, 1e-12, 0, Infinity, 100000];
const r = m.f64.dae(res, jac, 0, 1, ...o, 2, [1, 2], [-1, -2]);
console.log(r.y[0].toFixed(6), r.y[1].toFixed(6));
```

Output:

```text
0.367879 0.735759
```

- **Method:** It uses BDF of order 1 to 5 with a simplified Newton iteration on the residual, as `bdf` does on the rate of change.

### `daeFd`

- **In plain words:** Does the same as `dae`, but without a Jacobian: the library estimates it by small changes.

- **Call:** `m.f64.daeFd(f: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, y: InputVector, yp: InputVector): DaeResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your residual function `F`. Form `(t, io) => void`. The input slots hold `t`, `y` (n values), `yp` (n values); the n output slots follow. | Must write all n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than `t0`. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0; `rtol + atol` above 0. |
| `atol` | `number` | state | Absolute tolerance. | Finite, at least 0. |
| `firstStep` | `number` | time | First step; 0 chooses it. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step. | Above 0; `Infinity` is allowed. |
| `maxSteps` | `number` | count | Largest number of steps. | At least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `y` | `InputVector` | state | The state at the start. | n values, all finite. |
| `yp` | `InputVector` | state per time | The derivative at the start. | n values, all finite. |

- **Result:** `DaeResult`: `{ y, yp, stats }`.
- **Errors:** A wrong argument count gives `bad_call` (status 100). A bad value gives `invalid_input`. A start that is not consistent gives `invalid_input` for `y` and names `daeConsistentStart`. A problem of index above 1 gives `step_size_too_small` or `too_many_steps`. An error in a callback is thrown again after the call.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const res = (t, io) => { io[5] = io[3] + io[1]; io[6] = io[2] - 2 * io[1]; };
const jac = (t, io) => { io.set([1 + io[5], 0, -2, 1], 6); };
const o = [1e-9, 1e-12, 0, Infinity, 100000];
const r = m.f64.daeFd(res, 0, 1, ...o, 2, [1, 2], [-1, -2]);
console.log(r.y[0].toFixed(6));
```

Output:

```text
0.367879
```

- **Method:** It moves `y_j` by `e` and `yp_j` by `c e` together for each column.

### `daeBand`

- **In plain words:** Does the same as `dae` for a Jacobian with a band: `kl` diagonals below and `ku` above the main diagonal.

- **Call:** `m.f64.daeBand(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, kl: number, ku: number, n: number, y: InputVector, yp: InputVector): DaeResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your residual function `F`. Form `(t, io) => void`. The input slots hold `t`, `y` (n values), `yp` (n values); the n output slots follow. | Must write all n outputs. |
| `j` | `Callback` | - | Your Jacobian function. The input slots hold `t`, `y`, `yp` and `c`; the n*n output slots hold `dF/dy + c dF/dy'` in the band layout of `bandLuFactor`. | Must write all n*n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than `t0`. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0; `rtol + atol` above 0. |
| `atol` | `number` | state | Absolute tolerance. | Finite, at least 0. |
| `firstStep` | `number` | time | First step; 0 chooses it. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step. | Above 0; `Infinity` is allowed. |
| `maxSteps` | `number` | count | Largest number of steps. | At least 1. |
| `kl` | `number` | count | Diagonals below. | Below `n`. |
| `ku` | `number` | count | Diagonals above. | Below `n`. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `y` | `InputVector` | state | The state at the start. | n values, all finite. |
| `yp` | `InputVector` | state per time | The derivative at the start. | n values, all finite. |

- **Result:** `DaeResult`: `{ y, yp, stats }`.
- **Errors:** A wrong argument count gives `bad_call` (status 100). A bad value gives `invalid_input`. A start that is not consistent gives `invalid_input` for `y` and names `daeConsistentStart`. A problem of index above 1 gives `step_size_too_small` or `too_many_steps`. An error in a callback is thrown again after the call. A `kl` or `ku` that is not below `n` gives `invalid_input` with that name.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const res = (t, io) => { io[5] = io[3] + io[1]; io[6] = io[4] + 2 * io[2] - io[1]; };
const jac = (t, io) => { io.set([0, 1 + io[5], -1, 0, 2 + io[5], 0], 6); };
const r = m.f64.daeBand(res, jac, 0, 1, 1e-8, 1e-10, 0, Infinity, 100000, 1, 0, 2, [1, 1], [-1, -1]);
console.log(r.y[0].toFixed(4), r.y[1].toFixed(4));
```

Output:

```text
0.3679 0.3679
```

- **Method:** It works as `dae` with a banded LU factorisation.

### `daeDifferential`

- **In plain words:** Does the same as `dae`, and leaves the algebraic variables out of the error test.

- **Call:** `m.f64.daeDifferential(f: Callback, j: Callback, t0: number, t1: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, differential: InputVector, y: InputVector, yp: InputVector): DaeResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your residual function `F`. Form `(t, io) => void`. The input slots hold `t`, `y` (n values), `yp` (n values); the n output slots follow. | Must write all n outputs. |
| `j` | `Callback` | - | Your Jacobian function. The input slots hold `t`, `y`, `yp` and `c`; the n*n output slots hold `dF/dy + c dF/dy'` row by row. | Must write all n*n outputs. |
| `t0` | `number` | time | Start time. | Finite. |
| `t1` | `number` | time | End time. It may be less than `t0`. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0; `rtol + atol` above 0. |
| `atol` | `number` | state | Absolute tolerance. | Finite, at least 0. |
| `firstStep` | `number` | time | First step; 0 chooses it. | Finite, at least 0. |
| `maxStep` | `number` | time | Largest step. | Above 0; `Infinity` is allowed. |
| `maxSteps` | `number` | count | Largest number of steps. | At least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `differential` | `InputVector` | flag | 1 for a variable whose error counts, 0 for an algebraic one. | n values. |
| `y` | `InputVector` | state | The state at the start. | n values, all finite. |
| `yp` | `InputVector` | state per time | The derivative at the start. | n values, all finite. |

- **Result:** `DaeResult`: `{ y, yp, stats }`.
- **Errors:** A wrong argument count gives `bad_call` (status 100). A bad value gives `invalid_input`. A start that is not consistent gives `invalid_input` for `y` and names `daeConsistentStart`. A problem of index above 1 gives `step_size_too_small` or `too_many_steps`. An error in a callback is thrown again after the call. A `differential` of another length than `n` gives `invalid_input` for `differential`.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const res = (t, io) => { io[5] = io[3] + io[1]; io[6] = io[2] - 2 * io[1]; };
const jac = (t, io) => { io.set([1 + io[5], 0, -2, 1], 6); };
const o = [1e-9, 1e-12, 0, Infinity, 100000];
const r = m.f64.daeDifferential(res, jac, 0, 1, ...o, 2, [1, 1], [1, 2], [-1, -2]);
console.log(r.y[1].toFixed(6));
```

Output:

```text
0.735759
```

- **Method:** The Newton test still uses all variables.

### `daeConsistentStart`

- **In plain words:** Repairs the start values: it keeps `y` of each differential variable and finds its `yp` and `y` of each algebraic variable, so that `F(t0, y, yp)` is small.

- **Call:** `m.f64.daeConsistentStart(f: Callback, j: Callback, t0: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, differential: InputVector, y: InputVector, yp: InputVector): DaeResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your residual function `F`. Form `(t, io) => void`. The input slots hold `t`, `y` (n values), `yp` (n values); the n output slots follow. | Must write all n outputs. |
| `j` | `Callback` | - | Your Jacobian function. The input slots hold `t`, `y`, `yp` and `c`; the n*n output slots hold `dF/dy + c dF/dy'` row by row. | Must write all n*n outputs. |
| `t0` | `number` | time | The time of the start values. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0; `rtol + atol` above 0. |
| `atol` | `number` | state | Absolute tolerance. | Finite, at least 0. |
| `firstStep` | `number` | time | Not used here. | Finite, at least 0. |
| `maxStep` | `number` | time | Not used here. | Above 0. |
| `maxSteps` | `number` | count | Not used here. | At least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `differential` | `InputVector` | flag | 1 for a differential variable, 0 for an algebraic one. | n values. |
| `y` | `InputVector` | state | The state to repair. | n values, all finite. |
| `yp` | `InputVector` | state per time | The derivative to repair. | n values, all finite. |

- **Result:** `DaeResult`: `{ y, yp, stats }`, the repaired start values and the counters.
- **Errors:** A wrong argument count gives `bad_call` (status 100). A bad value gives `invalid_input`. A singular start matrix gives `invalid_input` for `jacobian` and says that the index may be above 1. An error in a callback is thrown again after the call.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const res = (t, io) => { io[5] = io[3] + io[1]; io[6] = io[2] - 2 * io[1]; };
const jac = (t, io) => { io.set([1 + io[5], 0, -2, 1], 6); };
const o = [1e-9, 1e-12, 0, Infinity, 100000];
const r = m.f64.daeConsistentStart(res, jac, 0, ...o, 2, [1, 0], [1, 0], [0, 0]);
console.log(r.y.map((v) => v.toFixed(4)).join(' '), r.yp.map((v) => v.toFixed(4)).join(' '));
```

Output:

```text
1.0000 2.0000 -1.0000 0.0000
```

- **Method:** It finds the change by Newton from the two Jacobians at `c = 0` and `c = 1`.

### `daeConsistentStartFd`

- **In plain words:** Does the same as `daeConsistentStart`, but without a Jacobian.

- **Call:** `m.f64.daeConsistentStartFd(f: Callback, t0: number, rtol: number, atol: number, firstStep: number, maxStep: number, maxSteps: number, n: number, differential: InputVector, y: InputVector, yp: InputVector): DaeResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callback` | - | Your residual function `F`. Form `(t, io) => void`. The input slots hold `t`, `y` (n values), `yp` (n values); the n output slots follow. | Must write all n outputs. |
| `t0` | `number` | time | The time of the start values. | Finite. |
| `rtol` | `number` | none | Relative tolerance. | Finite, at least 0; `rtol + atol` above 0. |
| `atol` | `number` | state | Absolute tolerance. | Finite, at least 0. |
| `firstStep` | `number` | time | Not used here. | Finite, at least 0. |
| `maxStep` | `number` | time | Not used here. | Above 0. |
| `maxSteps` | `number` | count | Not used here. | At least 1. |
| `n` | `number` | count | Number of values in the state. | At least 1. |
| `differential` | `InputVector` | flag | 1 for a differential variable, 0 for an algebraic one. | n values. |
| `y` | `InputVector` | state | The state to repair. | n values, all finite. |
| `yp` | `InputVector` | state per time | The derivative to repair. | n values, all finite. |

- **Result:** `DaeResult`: `{ y, yp, stats }`, the repaired start values and the counters.
- **Errors:** A wrong argument count gives `bad_call` (status 100). A bad value gives `invalid_input`. A singular start matrix gives `invalid_input` for `jacobian` and says that the index may be above 1. An error in a callback is thrown again after the call.
- **Example:**

```js
import { load } from '@ricemath/ode';

const m = await load();
const res = (t, io) => { io[5] = io[3] + io[1]; io[6] = io[2] - 2 * io[1]; };
const jac = (t, io) => { io.set([1 + io[5], 0, -2, 1], 6); };
const o = [1e-9, 1e-12, 0, Infinity, 100000];
const r = m.f64.daeConsistentStartFd(res, 0, ...o, 2, [1, 0], [1, 0], [0, 0]);
console.log(r.y.map((v) => v.toFixed(4)).join(' '));
```

Output:

```text
1.0000 2.0000
```

- **Method:** The library estimates the Jacobian by small changes.

## Errors

For each numerical call, correct the input named by `input` for `invalid_input`. Check your rate callback for `non_finite_value`. Increase `maxSteps` for `too_many_steps`. Relax the tolerance for `step_size_too_small`. Use a nonsingular matrix for `singular_matrix`. Correct the name, count or argument type for `bad_call`.

A failed call throws `OdeError`. It has `status` (a number), `code` (a name), `input` (the name of the wrong input), `reason` (the cause in words) and `detail` (the full record, or `undefined`). The object `STATUS` holds the numbers.

| Status | Code | Cause |
|---|---|---|
| 1 | `invalid_input` | An input is not valid. `input` names it. Correct that input. |
| 2 | `step_size_too_small` | The step size got too small. Relax the tolerance or check the problem. |
| 3 | `too_many_steps` | The solver made `maxSteps` steps. Raise `maxSteps` or relax the tolerance. |
| 4 | `non_finite_value` | The rate of change was not finite (NaN or infinite). Check your function. |
| 5 | `singular_matrix` | A pivot was 0. The matrix has no unique solution. |
| 8 | `unknown_error` | The module gave an error that this wrapper does not know. |
| 100 | `bad_call` | A bad function name, argument count, count value, method or size. |

An error that a callback throws is thrown again without change. A Rust panic gives a `WebAssembly.RuntimeError`. Discard that instance after it.

## Number types

- Plain functions take JavaScript numbers (f64). Counts are whole numbers from 0 to 16777216.
- Vectors in are arrays or typed arrays (`InputVector`). Vectors out are frozen arrays (`Vector`).
- `m.f32` rounds floating inputs and callback outputs to f32, computes in f32 and widens the results to f64. Counts, method codes and callback slots stay whole numbers.
- Append `F32` to a supported member name on either `m.f64` or `m.f32` to use its single precision form. It is the same function as the corresponding plain member of `m.f32`. Real inputs (including array elements), callback outputs and real results round to single precision, as with `Math.fround`. Counts and counters remain integers. A finite input above the range of f32 becomes infinity; the called function applies its existing input checks.
- The catalog has no ratio or integer forms for this library. There is no `Ratio` or `Integer` suffix and no exact fraction result. Keep integer counts as numbers in the allowed count range. A `bigint` or `{ num, den }` fraction is not a numeric input to the current binding; the binding does not convert either to a fraction. A scalar real argument given as `bigint` or a fraction object raises an error, including for `2n ** 53n + 1n` or a zero denominator. `bigint` results appear only in `OdeError.detail`, in the integer fields.

For example, the plain and f32 calls below show the rounding. The integer count `1` selects a one by one matrix; it is a count, not an integer arithmetic form.

```js
import { load } from '@ricemath/ode';
const m = await load();
console.log(m.f64.matrixNorm1(1, [1.00000001]));
console.log(m.f64.matrixNorm1F32(1, [1.00000001]));
try { m.f64.matrixNorm1(1, [2n ** 53n + 1n]); }
catch { console.log('integer input: error'); }
try { m.f64.errorNorm({ num: 1n, den: 0n }, 1e-3, 1, [0], [1], [1]); }
catch { console.log('fraction input: error'); }
```

Output:

```text
1.00000001
1
integer input: error
fraction input: error
```

The catalog's f32 forms below have no wrapper because the current WebAssembly ABI cannot carry their inputs or results. All other catalog f32 forms use the existing array and callback layouts; the numerical library allocates no additional work for the aliases.

| Function | Form | Reason |
| --- | --- | --- |
| error_norm_batch | f32 | The ABI has no slices of slices for batch inputs or array of per-batch results. |
| hermite_batch | f32 | The ABI has no array of accepted-step structures or array of per-batch results. |
| bdf_observe | f32 | The ABI has no per-step observer callback with the native history arrays. |
| radau5_tableau | f32 | The ABI has no tableau retrieval returning its fixed coefficient tables. |
| radau5_observe | f32 | The ABI has no per-step observer callback with the native stage arrays. |
- Use one module instance for each thread. Do not call a member of the same instance from inside a callback.

## Accuracy

The wrapper runs no numerical formula. The results are the results of the Rust library, which the `.wasm` file holds. The tests compare every function of this package, in f64 and in f32, with the Rust library on the same inputs. The results are the same bit for bit; the largest difference is 0. The Rust library itself was compared with reference values from high-precision arithmetic and from scipy.

Not in this language: error_norm_batch, hermite_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

- **0.1.1 (2026-12-11):** first release of `@ricemath/ode` on npm. A WebAssembly module with a JavaScript wrapper for f64 and f32. See the [full list of changes](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

## Technical notes

The full reference for the binding (the WebAssembly module, its host import and the numbered function lists) is in [docs/wasm.md](https://github.com/ricemath/ricemath-ode/blob/main/docs/wasm.md). Build the package folder from a checkout with `wasm/build-npm.sh`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
