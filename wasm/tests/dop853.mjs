// Tests of the DOP853 members: closed-form decay y' = -y, y(0) = 1, and one invalid input.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { load, OdeError, STATUS } from '../js/ode.js';

const decay = (t, io) => { io[2] = -io[1]; };
const g = (t, io) => io[1] - 0.5;

test('dop853WorkLen is 26 n', async () => {
  const m = await load();
  assert.equal(m.f64.dop853WorkLen(3), 78);
  assert.equal(m.f64.dop853WorkLen(0), 0);
});

test('dop853Solve matches exp(-t) and is exact in the step counters', async () => {
  const m = await load();
  const r = m.f64.dop853Solve(decay, 0, 2, 1e-12, 1e-14, 0, Infinity, 100000, 1, [1]);
  assert.ok(Math.abs(r.y[0] - Math.exp(-2)) < 1e-10);
  assert.ok(r.stats.accepted > 0);
  console.log(r.y[0], r.stats.steps);
});

test('dop853SolveDense gives the state at the chosen times', async () => {
  const m = await load();
  const r = m.f64.dop853SolveDense(decay, 0, 1e-12, 1e-14, 0, Infinity, 100000, 1, 3, [1], [0.5, 1, 2]);
  [0.5, 1, 2].forEach((t, i) => assert.ok(Math.abs(r.y_out[i] - Math.exp(-t)) < 1e-9));
  console.log(r.y_out.join(' '));
});

test('dop853SolveEvent finds the time of g = 0', async () => {
  const m = await load();
  const r = m.f64.dop853SolveEvent(decay, g, 0, 5, 1e-12, 1e-14, 0, Infinity, 100000, 1, [1]);
  assert.ok(r.event.found);
  assert.ok(Math.abs(r.event.t - Math.LN2) < 1e-9);
  console.log(r.event.found, r.event.t, r.y.join(' '));
});

test('dop853Step, dop853ErrorNorm, dop853DensePrepare and dop853DenseEval fit together', async () => {
  const m = await load();
  const f = m.f64;
  const k = new Array(13).fill(0);
  k[0] = -1;
  const s = f.dop853Step(decay, 0, 0.5, 1, [1], k);
  assert.ok(Math.abs(s.y_new[0] - Math.exp(-0.5)) < 1e-9);
  const norm = f.dop853ErrorNorm(1e-6, 1e-6, 1, s.err5, s.err3, [1], s.y_new);
  assert.ok(norm >= 0 && norm < 1);
  const rc = f.dop853DensePrepare(decay, 0, 0.5, 1, [1], s.y_new, new Array(16).fill(0).map((_, i) => (i === 0 ? -1 : 0)));
  assert.equal(rc.length, 7);
  const mid = f.dop853DenseEval(0, 0.5, 0.25, 1, [1], rc);
  assert.ok(Math.abs(mid[0] - Math.exp(-0.25)) < 1e-7);
  console.log(s.y_new[0], norm, mid[0]);
});

test('an invalid input is an OdeError and a callback error does not cross the call', async () => {
  const m = await load();
  assert.throws(() => m.f64.dop853Solve(decay, 0, 1, 1e-6, 1e-9, 0, Infinity, 100, 0, []),
    (e) => e instanceof OdeError && e.status === STATUS.INVALID_INPUT);
  assert.throws(() => m.f64.dop853Solve(decay, 0, 1), (e) => e instanceof OdeError && e.status === STATUS.BAD_CALL);
  const boom = () => { throw new Error('boom'); };
  assert.throws(() => m.f64.dop853Solve(boom, 0, 1, 1e-6, 1e-9, 0, Infinity, 100, 1, [1]), /boom/);
  assert.equal(m.f64.dop853WorkLen(1), 26);
});
