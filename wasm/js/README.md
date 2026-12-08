# @ricemath/ode

ODE solvers of the Rust crate ricemath-ode as a WebAssembly module, with a dependency-free JavaScript
wrapper. All arithmetic runs in WebAssembly; the wrapper computes nothing. Node 22 or later.

```sh
npm install @ricemath/ode
```

```js
// example.mjs: y' = -y, y(0) = 1, solved from t = 0 to t = 1.
import { load } from '@ricemath/ode';

const m = await load(); // no argument: loads the ode.wasm file of this package
const f = (_t, io) => { io[2] = -io[1]; }; // io = [t, y..., dy/dt...]
// solve(method, f, t0, t1, rtol, atol, firstStep, maxStep, maxSteps, n, y); method 1 is DOPRI5
const { y, stats } = m.f64.solve(1, f, 0, 1, 1e-8, 1e-10, 0, Infinity, 100000, 1, [1]);
console.log(m.version, y[0], stats.steps); // y[0] is close to exp(-1)
```

`load(bytes)` still takes an `ArrayBuffer`, a typed array or a compiled `WebAssembly.Module`.

The full reference (method codes, argument layout, error codes) is
[docs/wasm.md](https://github.com/ricemath/ricemath-ode-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
