import { readFileSync } from 'node:fs';
import { load, OdeError } from './ode.js';

const m = await load(readFileSync(process.argv[2]));
const decay = (t, io) => { io[2] = -io[1]; };
console.log('errorNorm:', m.f64.errorNorm(1e-6, 1e-3, 1, [1e-4], [1], [0.9]));
console.log('hermite:', m.f64.hermite(0.5, 0, 1, 1, [1], [0.5], [-1], [-0.5]).join(' '));
console.log('solveFixed:', m.f64.solveFixed(4, decay, 0, 1, 10, 1, [1]).y.join(' '));
const { a, p } = m.f64.luFactor(2, [4, 3, 6, 3]);
console.log('luSolve:', m.f64.luSolve(2, a, p, [10, 12]).join(' '));
console.log('solveFixed_f32:', m.f32.solveFixed(4, decay, 0, 1, 10, 1, [1]).y.join(' '));
try {
  m.f64.solve(4, decay, 0, 1, 1e-3, 1e-6, 0, Infinity, 100000, 1, [1]);
  throw new Error('expected adaptive RK4 to fail');
} catch (error) {
  if (!(error instanceof OdeError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
