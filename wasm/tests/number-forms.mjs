// Catalog coverage, one call per generated form, and numeric input boundaries.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load } from '../js/ode.js';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const rows = read('docs/number-forms.tsv').trimEnd().split('\n').slice(1).map((line) => {
  const [module, name, , f32, , ratio, integer] = line.split('\t');
  return { module, name, f32, ratio, integer };
});
const m = await load(readFileSync(process.env.RICEMATH_ODE_WASM ?? 'target/wasm/ode.wasm'));
const camel = (name) => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const page = read('wasm/js/README.md');

test('Given the catalog, every form exists or has a technical page reason', () => {
  for (const row of rows) {
    for (const form of ['f32', 'ratio', 'integer']) {
      const member = camel(row.name) + { f32: 'F32', ratio: 'Ratio', integer: 'Integer' }[form];
      if (row[form] === '-') {
        assert.equal(member in m.f64, false, member);
      } else if (typeof m.f64[member] === 'function') {
        assert.equal(row.f32, 'native');
        assert.equal(m.f64[member], m.f32[camel(row.name)], member);
        assert.equal(m.f32[member], m.f32[camel(row.name)], member);
      } else {
        assert.match(page, new RegExp(`\\| ${row.name} \\| ${form} \\| .+ \\|`), member);
      }
    }
  }
});

test('Given unsupported exact forms, bigint and fraction inputs fail without rounding', () => {
  assert.equal(rows.some((r) => r.ratio !== '-' || r.integer !== '-'), false);
  for (const value of [2n ** 53n + 1n, 2n ** 63n, { num: 1n, den: 0n }]) {
    assert.throws(() => m.f64.errorNormF32(value, 1e-3, 1, [0], [1], [1]));
  }
});

const zero = (_t, io) => { io.fill(0, 2); };
const zeroJac = (_t, io) => { io.fill(0, 2); };
const options = [1e-3, 1e-6, 0, Infinity, 1000];
const k = Array(13).fill(0);
const samples = {
  errorNorm: [1e-6, 1e-3, 1, [1e-6], [1], [0.5]],
  initialStep: [zero, 0, 1, 2, ...options, 1, [1], [0]],
  hermite: [0.25, 0, 1, 1, [1], [1], [0], [0]],
  step: [1, zero, 0, 0.1, 1, [1], Array(7).fill(0)],
  solve: [1, zero, 0, 0.1, ...options, 1, [1]],
  solveDense: [1, zero, 0, ...options, 1, 2, [1], [0, 0.1]],
  solveIntegral: [1, zero, 0, 0.1, ...options, 1, [1], [0]],
  solveFixed: [1, zero, 0, 0.1, 2, 1, [1]],
  solveFixedRichardson: [1, zero, 0, 0.1, 2, 1, [1]],
  luFactor: [1, [2]],
  luSolve: [1, [2], [0], [1]],
  luSolveTranspose: [1, [2], [0], [1]],
  luDet: [1, [2], [0]],
  bandLuFactor: [1, 0, 0, [2]],
  bandLuSolve: [1, 0, 0, [2], [0], [1]],
  bandLuDet: [1, 0, 0, [2], [0]],
  matrixNorm1: [2, [1, -2, 3, 4]],
  luRcond1: [1, 2, [2], [0]],
  dop853Step: [zero, 0, 0.1, 1, [1], k],
  dop853ErrorNorm: [1e-6, 1e-6, 1, [1e-9], [1e-9], [1], [1]],
  dop853DensePrepare: [zero, 0, 0.1, 1, [1], [1], Array(16).fill(0)],
  dop853DenseEval: [0, 0.1, 0.05, 1, [1], Array(7).fill(0)],
  radau5Interp: [0.25, 1, [1], [0, 0, 0]],
  bdfInterp: [0.25, 1, 1, [1, 0]],
  bdfFixed: [zero, zeroJac, 1, 2, 0, 0.1, 1, [1, 1], [1]],
  fdJacobian: [zero, 0, 1, [1], [0]],
  rosenbrock23Step: [zero, zeroJac, 0, 0.1, 1, [1]],
};
for (const name of ['radau5', 'bdf', 'rosenbrock23']) {
  samples[name] = [zero, zeroJac, 0, 0.1, ...options, 1, [1]];
  samples[`${name}Fd`] = [zero, 0, 0.1, ...options, 1, [1]];
}
samples.bdfBand = [zero, zeroJac, 0, 0.1, ...options, 0, 0, 1, [1]];
samples.radau5Mass = [zero, zeroJac, 0, 0.1, ...options, 1, [1], [1]];
samples.radau5MassFd = [zero, 0, 0.1, ...options, 1, [1], [1]];

test('Given each supported form, a catalog example or constant-state example agrees with plain f32', () => {
  const supported = rows.filter((r) => r.f32 !== '-' && typeof m.f64[`${camel(r.name)}F32`] === 'function');
  assert.equal(Object.keys(samples).length, supported.length);
  for (const row of supported) {
    const member = camel(row.name);
    const args = samples[member];
    assert.ok(args, `${member}: needs an example`);
    const result = m.f64[`${member}F32`](...args);
    assert.deepEqual(result, m.f32[member](...args), member);
  }
});

test('Given f32 input and output boundaries, rounding and overflow match the existing f32 functions', () => {
  assert.equal(m.f64.matrixNorm1(1, [1.00000001]), 1.00000001);
  assert.equal(m.f64.matrixNorm1F32(1, [1.00000001]), 1);
  assert.equal(m.f64.matrixNorm1F32(1, [Number.MAX_VALUE]), Infinity);
  assert.deepEqual(m.f64.hermiteF32(0.25, 0, 1, 1, [1.00000001], [1.00000001], [0], [0]), [1]);
  assert.throws(() => m.f64.solveF32(1, zero, Number.MAX_VALUE, 1, ...options, 1, [1]));
  assert.equal(m.f64.matrixNorm1(1, [Number.MAX_VALUE]), Number.MAX_VALUE);
});
