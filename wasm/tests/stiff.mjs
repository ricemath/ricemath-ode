// Tests of the Radau IIA and BDF members: the common reference files of tests/data (read in place) and one invalid input.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load, OdeError, STATUS } from '../js/ode.js';

/** Rows [t, index, value] of one problem of a reference file. */
const wasmBytes = () => (process.env.RICEMATH_ODE_WASM ? readFileSync(process.env.RICEMATH_ODE_WASM) : undefined);

function rows(file, problem) {
  const text = readFileSync(new URL(`../../tests/data/${file}`, import.meta.url), 'utf8');
  const out = text.split('\n').filter((l) => !l.startsWith('#')).map((l) => l.split('\t'))
    .filter((p) => p.length >= 6 && p[2] === problem).map((p) => [Number(p[3]), Number(p[4]), Number(p[5])]);
  assert.ok(out.length > 0, `no rows for ${problem}`);
  return out;
}
const close = (got, want, rel, abs) => assert.ok(Math.abs(got - want) <= rel * Math.abs(want) + abs, `${got} vs ${want}`);
const stiff = (_t, io) => { io[3] = -1000 * io[1] + io[2]; io[4] = io[1] - 2 * io[2]; };
const stiffJ = (_t, io) => { io.set([-1000, 1, 1, -2], 3); };
const rob = (_t, io) => {
  const [a, b, c] = [io[1], io[2], io[3]];
  const [r1, r2, r3] = [0.04 * a, 1e4 * b * c, 3e7 * b * b];
  io[4] = -r1 + r2; io[5] = r1 - r2 - r3; io[6] = r3;
};
const robJ = (_t, io) => {
  const [, b, c] = [io[1], io[2], io[3]];
  io.set([-0.04, 1e4 * c, 1e4 * b, 0.04, -1e4 * c - 6e7 * b, -1e4 * b, 0, 6e7 * b, 0], 4);
};
const lin = (_t, io) => { io[3] = -io[1] + io[2]; io[4] = 0.5 * io[1] - 2 * io[2]; };
const linJ = (_t, io) => { io.set([-1, 1, 0.5, -2], 3); };

test('the work lengths are the Rust ones', async () => {
  const f = (await load(wasmBytes())).f64;
  assert.equal(f.radau5WorkLen(2), 56);
  assert.equal(f.bdfWorkLen(1), 25);
  assert.ok(f.radau5FdWorkLen(2) > f.radau5WorkLen(2));
  assert.ok(f.bdfFdWorkLen(1) > f.bdfWorkLen(1));
  assert.ok(f.bdfBandWorkLen(3, 1, 1) > 0);
});

test('radau5 and radau5Fd replay the stiff linear reference rows', async () => {
  const f = (await load(wasmBytes())).f64;
  for (const [t, i, v] of rows('radau5.tsv', 'stiff_linear')) {
    close(f.radau5(stiff, stiffJ, 0, t, 1e-10, 1e-13, 0, Infinity, 100000, 2, [1, 1]).y[i], v, 1e-7, 1e-9);
    close(f.radau5Fd(stiff, 0, t, 1e-10, 1e-13, 0, Infinity, 100000, 2, [1, 1]).y[i], v, 1e-6, 1e-8);
  }
});

test('radau5 replays the Robertson reference rows', async () => {
  const f = (await load(wasmBytes())).f64;
  for (const [t, i, v] of rows('radau5.tsv', 'robertson')) {
    close(f.radau5(rob, robJ, 0, t, 1e-10, 1e-14, 0, Infinity, 100000, 3, [1, 0, 0]).y[i], v, 1e-6, 1e-12);
  }
});

test('radau5Mass and radau5MassFd replay the index 1 reference rows', async () => {
  const f = (await load(wasmBytes())).f64;
  const g = (_t, io) => { io[3] = -io[1] + io[2]; io[4] = io[1] + 2 * io[2]; };
  const j = (_t, io) => { io.set([-1, 1, 1, 2], 3); };
  for (const [t, i, v] of rows('radau5.tsv', 'index1')) {
    close(f.radau5Mass(g, j, 0, t, 1e-10, 1e-12, 0, Infinity, 100000, 2, [1, 0, 0, 0], [1, -0.5]).y[i], v, 1e-7, 1e-9);
    close(f.radau5MassFd(g, 0, t, 1e-10, 1e-12, 0, Infinity, 100000, 2, [1, 0, 0, 0], [1, -0.5]).y[i], v, 1e-6, 1e-8);
  }
});

test('bdf and bdfFd replay the Robertson reference rows', async () => {
  const f = (await load(wasmBytes())).f64;
  for (const [t, i, v] of rows('bdf_reference.tab', 'robertson')) {
    close(f.bdf(rob, robJ, 0, t, 1e-8, 1e-12, 0, Infinity, 100000, 3, [1, 0, 0]).y[i], v, 1e-5, 1e-10);
  }
  const r = f.bdf(rob, robJ, 0, 40, 1e-8, 1e-12, 0, Infinity, 100000, 3, [1, 0, 0]);
  assert.ok(r.stats.jacobians < r.stats.steps);
  for (const [t, i, v] of rows('bdf_reference.tab', 'robertson_x')) {
    close(f.bdfFd(rob, 0, t, 1e-8, 1e-12, 0, Infinity, 100000, 3, [1, 0, 0]).y[i], v, 1e-3, 1e-8);
  }
});

test('bdfBand with a full band equals bdf', async () => {
  const f = (await load(wasmBytes())).f64;
  const dense = f.bdf(lin, linJ, 0, 1, 1e-9, 1e-12, 0, Infinity, 100000, 2, [1, 1]);
  const band = f.bdfBand(lin, linJ, 0, 1, 1e-9, 1e-12, 0, Infinity, 100000, 1, 1, 2, [1, 1]);
  close(band.y[0], dense.y[0], 1e-6, 1e-9);
  close(band.y[1], dense.y[1], 1e-6, 1e-9);
});

test('radau5Interp and bdfInterp return the end state at the ends', async () => {
  const f = (await load(wasmBytes())).f64;
  assert.deepEqual([...f.radau5Interp(0, 1, [2], [0.1, 0.2, 0.3])], [2]);
  assert.equal(f.bdfInterp(0, 1, 1, [5, 4])[0], 5);
});

test('bdfFixed follows exp(-t) from a start history and rejects order 0', async () => {
  const f = (await load(wasmBytes())).f64;
  const decay = (_t, io) => { io[2] = -io[1]; };
  const decayJ = (_t, io) => { io[2] = -1; };
  const y = f.bdfFixed(decay, decayJ, 1, 9, 0, 0.1, 1, [1, Math.exp(-0.1)], [1]);
  assert.ok(Math.abs(y[0] - Math.exp(-1)) < 3e-2, `${y[0]}`);
  assert.throws(() => f.bdfFixed(decay, decayJ, 0, 1, 0, 0.1, 1, [1], [1]),
    (e) => e instanceof OdeError && e.status === STATUS.INVALID_INPUT);
});

test('an invalid input is an OdeError and a callback error does not cross the call', async () => {
  const f = (await load(wasmBytes())).f64;
  const bad = (call) => assert.throws(call, (e) => e instanceof OdeError && e.status === STATUS.INVALID_INPUT);
  bad(() => f.radau5(stiff, stiffJ, 0, 1, 1e-6, 1e-9, 0, Infinity, 100, 0, []));
  bad(() => f.bdf(stiff, stiffJ, 0, 1, -1, 1e-9, 0, Infinity, 100, 2, [1, 1]));
  assert.throws(() => f.bdf(stiff, stiffJ, 0, 1), (e) => e instanceof OdeError && e.status === STATUS.BAD_CALL);
  const boom = () => { throw new Error('boom'); };
  assert.throws(() => f.radau5Fd(boom, 0, 1, 1e-6, 1e-9, 0, Infinity, 100, 1, [1]), /boom/);
  assert.throws(() => f.bdf(stiff, boom, 0, 1, 1e-6, 1e-9, 0, Infinity, 100, 2, [1, 1]), /boom/);
});

// DAE: the callbacks read t, y and yp from io and write F (and dF/dy + c dF/dy' for the Jacobian).
const robDae = (_t, io) => {
  const [a, b, c, da, db] = [io[1], io[2], io[3], io[4], io[5]];
  io[7] = da + 0.04 * a - 1e4 * b * c;
  io[8] = db - 0.04 * a + 1e4 * b * c + 3e7 * b * b;
  io[9] = a + b + c - 1;
};
const robDaeJ = (_t, io) => {
  const [, b, c] = [io[1], io[2], io[3]];
  const k = io[7];
  io.set([0.04 + k, -1e4 * c, -1e4 * b, -0.04, 1e4 * c + 6e7 * b + k, 1e4 * b, 1, 1, 1], 8);
};
const robOpts = [1e-8, 1e-12, 0, Infinity, 100000];

test('dae, daeFd and daeDifferential replay the Robertson reference rows', async () => {
  const f = (await load(wasmBytes())).f64;
  for (const [t, i, v] of rows('dae_reference.tab', 'robertson')) {
    const y0 = [1, 0, 0]; const yp0 = [-0.04, 0.04, 0];
    close(f.dae(robDae, robDaeJ, 0, t, ...robOpts, 3, y0, yp0).y[i], v, 1e-5, 1e-10);
    if (t === 40) {
      close(f.daeFd(robDae, 0, t, ...robOpts, 3, y0, yp0).y[i], v, 1e-5, 1e-10);
      close(f.daeDifferential(robDae, robDaeJ, 0, t, ...robOpts, 3, [1, 1, 0], y0, yp0).y[i], v, 1e-4, 1e-9);
    }
  }
});

test('daeConsistentStart repairs the start and the work lengths agree with Rust', async () => {
  const f = (await load(wasmBytes())).f64;
  for (const [, i, v] of rows('dae_reference.tab', 'start')) {
    if (i < 3) {
      const r = f.daeConsistentStart(robDae, robDaeJ, 0, 1.49e-8, 1.49e-8, 0, Infinity, 100000, 3, [1, 1, 0], [1, 0, 0.5], [0, 0, 0]);
      close(r.yp[i], v, 1e-6, 1e-9);
    }
  }
  const r = f.daeConsistentStartFd(robDae, 0, 1.49e-8, 1.49e-8, 0, Infinity, 100000, 3, [1, 1, 0], [1, 0, 0.5], [0, 0, 0]);
  close(r.y[2], rows('dae_reference.tab', 'start').find(([, i]) => i === 2)[2], 1e-6, 1e-6);
  assert.equal(f.daeWorkLen(3), 81);
  assert.equal(f.daeFdWorkLen(3), 93);
  assert.equal(f.daeBandWorkLen(4, 1, 1), 112);
  assert.equal(f.daeConsistentStartWorkLen(3), 36);
  assert.equal(f.daeConsistentStartFdWorkLen(3), 48);
});

test('a dae invalid input is an OdeError and a callback error does not cross the call', async () => {
  const f = (await load(wasmBytes())).f64;
  assert.throws(() => f.dae(robDae, robDaeJ, 0, 1, -1, 1e-9, 0, Infinity, 100, 3, [1, 0, 0], [-0.04, 0.04, 0]),
    (e) => e instanceof OdeError && e.status === STATUS.INVALID_INPUT);
  assert.throws(() => f.dae(robDae, robDaeJ, 0, 1, ...robOpts, 3, [1, 0, 0.5], [0, 0, 0]),
    (e) => e instanceof OdeError && /daeConsistentStart|dae_consistent_start/.test(e.message));
  const boom = () => { throw new Error('boom'); };
  assert.throws(() => f.daeFd(boom, 0, 1, ...robOpts, 3, [1, 0, 0], [-0.04, 0.04, 0]), /boom/);
});
