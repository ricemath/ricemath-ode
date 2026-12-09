# @ricemath/ode

This package solves ordinary differential equations and linear systems (LU factorisation) in JavaScript.
Every number comes from the packaged ode.wasm file. The JavaScript wrapper computes nothing and has no dependency.

## Install

```sh
npm install @ricemath/ode
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/ode';

const m = await load();
console.log('errorNorm:', m.f64.errorNorm(1e-6, 1e-3, 1, [1e-4], [1], [0.9]));
// errorNorm: 0.09990009990009992
console.log('hermite:', m.f64.hermite(0.5, 0, 1, 1, [1], [0.5], [-1], [-0.5]).join(' '));
// hermite: 0.6875
const { a, p } = m.f64.luFactor(2, [4, 3, 6, 3]);
console.log('luSolve:', m.f64.luSolve(2, a, p, [10, 12]).join(' '));
// luSolve: 1 2
```

## Example (browser)

Call `load()` with no argument. In Node, it reads the ode.wasm file that is next to ode.js.
In a browser, it fetches that file with a URL that is relative to ode.js.
A bundler can move the file. In that case, get the bytes yourself and pass them to `load`.
You can pass an `ArrayBuffer`, a typed array or a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/ode';

const bytes = await (await fetch('/assets/ode.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

`m.f64` and `m.f32` have the same members. `m.f32` rounds inputs to f32 and computes in f32.
All positional arguments are required, also the five option values (`rtol`, `atol`, `firstStep`, `maxStep`, `maxSteps`).
A callback has the form `(x, io) => void`. It writes its outputs into the `io` array.

| Function | What it does |
|---|---|
| `call(name, args)` | Calls a module function by its ABI name. Returns a flat frozen array. |
| `errorNorm`, `initialStep` | Error scaling and first step size. |
| `hermite` | Cubic Hermite interpolation. |
| `step`, `workLen` | One step of a Runge-Kutta method. Work length. |
| `solve`, `solveWith` | Adaptive integration. `solveWith` also calls an observer. |
| `solveDense` | Adaptive integration with output at the times that you give. |
| `solveIntegral` | Adaptive integration that also integrates quantities. |
| `solveEvent`, `solveEventDir` | Integration that stops at a root of an event function. |
| `solveFixed`, `solveFixedRichardson`, `richardsonWorkLen` | Fixed steps, with or without Richardson error estimate. |
| `luFactor`, `luSolve`, `luSolveTranspose`, `luDet`, `luRcond1`, `matrixNorm1` | Dense LU factorisation and its uses. |
| `bandLen`, `bandLuFactor`, `bandLuSolve`, `bandLuDet` | Band LU factorisation and its uses. |
| `fdJacobian` | Finite-difference Jacobian. |
| `rosenbrock23Step`, `rosenbrock23`, `rosenbrock23WorkLen` | Rosenbrock 2(3) method with a Jacobian callback. |
| `rosenbrock23Fd`, `rosenbrock23FdWorkLen` | Rosenbrock 2(3) method with a finite-difference Jacobian. |

The `load` result also has `version`, `exports` and `functionNames`. The file ode.d.ts has the types.

## Errors

A failed call throws `OdeError`. It has `status` (a number), `code` (a name), `input`, `reason` and `detail`.
The object `STATUS` holds the numbers.

| Status | Code |
|---|---|
| 1 | `invalid_input` |
| 2 | `step_size_too_small` |
| 3 | `too_many_steps` |
| 4 | `non_finite_value` |
| 5 | `singular_matrix` |
| 8 | `unknown_error` |
| 100 | `bad_call` |

Status 100 means a bad function name, argument count, count value, method or size.
An error that a callback throws is thrown again without change.
A Rust panic gives a `WebAssembly.RuntimeError`. Discard that instance after it.

## Numbers and accuracy

All numbers are JavaScript numbers (f64). Counts are whole numbers from 0 to 16777216.
Vectors are arrays or typed arrays. Results are frozen arrays.
The `f32` object rounds floating inputs and callback outputs to f32, computes in f32, and widens the results.
The wrapper runs no numerical formula. Accuracy is the accuracy of the Rust core in the .wasm file.

## Documentation

The full reference is at https://github.com/ricemath/ricemath-ode/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
