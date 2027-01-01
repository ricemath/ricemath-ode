// Checks the names of wasm/js/ode.d.ts against wasm/js/ode.js and the loaded module.
// Usage: node check-types.mjs <module.wasm>. Standard library only.
import { readFileSync } from 'node:fs';
const here = new URL('../js/', import.meta.url);
const text = (name) => readFileSync(new URL(name, here), 'utf8');
const js = text('ode.js');
const dts = text('ode.d.ts');
const failures = [];
const same = (what, a, b) => {
  const only = (x, y) => [...x].filter((v) => !y.has(v));
  const [left, right] = [new Set(a), new Set(b)];
  for (const name of only(left, right)) failures.push(`${what}: ${name} only on the left`);
  for (const name of only(right, left)) failures.push(`${what}: ${name} only on the right`);
};
if (/^\s*export\s*\{/m.test(js) || /^\s*export\s+default\b/m.test(js)) failures.push('ode.js: export { } or export default');
const names = (source) => [...source.matchAll(/^export\s+(?:async\s+)?(?:const|class|function|let|var)\s+(\w+)/gm)].map((m) => m[1]);
const imported = await import(new URL('ode.js', here).href);
const exported = Object.keys(imported);
same('value exports of ode.js against Object.keys(import)', names(js), exported);
same('value exports of ode.js against ode.d.ts', exported, names(dts));
const block = /^export interface Functions extends NumberForms \{\n([\s\S]*?)^\}/m.exec(dts);
const members = [...(block?.[1] ?? '').matchAll(/^ {2}(\w+)\(/gm)].map((m) => m[1]);
members.push(...[...text('number-forms.d.ts').matchAll(/^ {2}(\w+): Functions/gm)].map((m) => m[1]));
const module = await imported.load(readFileSync(process.argv[2] ?? ''));
same('Functions in ode.d.ts against Object.keys(m.f64)', members, Object.keys(module.f64));
same('Functions in ode.d.ts against Object.keys(m.f32)', members, Object.keys(module.f32));
// D5.6: functionNames against the C list of capi/include/ricemath_ode.h (f64 names; f32 uses the same
// table with call_f32). C-only helpers have a JavaScript counterpart and are declared here exactly.
const header = readFileSync(new URL('../../capi/include/ricemath_ode.h', import.meta.url), 'utf8');
const cNames = [...header.matchAll(/\brm_ode_(\w+)\(/g)].map((m) => m[1]).filter((n) => !n.endsWith('_f32'));
const cOnly = { default_options: 'positional option arguments', validate_options: 'positional option arguments',
  method_stages: 'm codes in the d.ts doc', error_kind: 'OdeError.status', error_kind_name: 'OdeError.code',
  version: 'OdeModule.version',
  // Native entry points of the stiff solvers that WebAssembly does not offer: no function, no d.ts member.
  radau5_tableau: 'none: C-only constants export', radau5_observe: 'none: C-only per-step observer callback',
  bdf_observe: 'none: C-only per-step observer callback',
  // The implicit DAE solvers: the native-ports row adds them to WebAssembly.
  dae_work_len: 'none: not in WebAssembly yet', dae_fd_work_len: 'none: not in WebAssembly yet', dae_band_work_len: 'none: not in WebAssembly yet', dae_consistent_start_work_len: 'none: not in WebAssembly yet', dae_consistent_start_fd_work_len: 'none: not in WebAssembly yet', dae: 'none: not in WebAssembly yet', dae_observe: 'none: not in WebAssembly yet', dae_differential: 'none: not in WebAssembly yet', dae_fd: 'none: not in WebAssembly yet', dae_band: 'none: not in WebAssembly yet', dae_consistent_start: 'none: not in WebAssembly yet', dae_consistent_start_fd: 'none: not in WebAssembly yet' };
// dop853 is in the C header and in wasm: both lists must agree on all eight names.
// The solve entry points of the stiff solvers (radau5, bdf) are in both lists; the three native
// entry points are declared in cOnly above, so any new C name without a wasm name still fails here.
// The dae functions are in the module and not yet in the C header: the C library is a later task.
const wasmOnly = ['dae_work_len', 'dae_fd_work_len', 'dae_band_work_len', 'dae_consistent_start_work_len',
  'dae_consistent_start_fd_work_len', 'dae', 'dae_fd', 'dae_band', 'dae_differential', 'dae_consistent_start',
  'dae_consistent_start_fd'];
same('C header functions (less C-only helpers, plus wasm-only) against functionNames',
  [...new Set(cNames)].filter((n) => !(n in cOnly)).concat(wasmOnly), module.functionNames);
const camel = (n) => n.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase()).replace(/(\d)([a-z])/g, (_, d, c) => d + c.toUpperCase());
for (const n of module.functionNames) {
  if (!members.includes(camel(n))) failures.push(`functionNames: ${n} has no ${camel(n)} declaration in ode.d.ts`);
}
for (const n of Object.keys(cOnly)) if (!cNames.includes(n)) failures.push(`C-only helper ${n} is not in the C header`);
// D5.7 and D5.14: one call per error variant in both precisions; status, code name and detail agree.
const decay = (_t, io) => { io[2] = -io[1]; };
const variants = [
  ['INVALID_INPUT', 'InvalidInput', (p) => p.solve(1, decay, 0, 1, -1, 1e-6, 0, Infinity, 1000, 1, [1]), 'rtol'],
  ['STEP_SIZE_TOO_SMALL', 'StepSizeTooSmall', (p) => p.solve(1, (_t, io) => { io[2] = io[1] * io[1]; }, 0, 2, 1e-6, 1e-6, 0, Infinity, 100000, 1, [1]), ''],
  ['TOO_MANY_STEPS', 'TooManySteps', (p) => p.solve(1, decay, 0, 1, 1e-6, 1e-6, 0, Infinity, 1, 1, [1]), ''],
  ['NON_FINITE_VALUE', 'NonFiniteValue', (p) => p.solve(1, (_t, io) => { io[2] = NaN; }, 0, 1, 1e-6, 1e-6, 0, Infinity, 1000, 1, [1]), ''],
  ['SINGULAR_MATRIX', 'SingularMatrix', (p) => p.luFactor(2, [0, 0, 0, 0]), ''],
];
let reached = 0;
for (const [kind, codeName, run, input] of variants) {
  for (const [precisionName, p] of [['f64', module.f64], ['f32', module.f32]]) {
    try { run(p); failures.push(`${kind} ${precisionName}: no error`); } catch (error) {
      if (!(error instanceof imported.OdeError)) { failures.push(`${kind} ${precisionName}: ${error}`); continue; }
      if (error.status !== imported.STATUS[kind]) failures.push(`${kind} ${precisionName}: status ${error.status}`);
      // The code is the C kind name (rm_ode_error_kind_name), lower snake case of the STATUS key.
      if (error.code !== kind.toLowerCase() || error.message.length === 0 || !codeName) failures.push(`${kind} ${precisionName}: code ${error.code}`);
      if ((error.detail?.code ?? -1) % 256 !== imported.STATUS[kind]) failures.push(`${kind} ${precisionName}: detail code ${error.detail?.code}`);
      if (input && error.input !== input) failures.push(`${kind} ${precisionName}: input ${error.input}`);
      reached += 1;
    }
  }
}
// D5.15: a throwing f, g or jac callback is rethrown as the same JavaScript error, not a crash.
const boom = new Error('callback failed');
const throws = () => { throw boom; };
const calls = [
  ['f', (p) => p.solve(1, throws, 0, 1, 1e-6, 1e-6, 0, Infinity, 1000, 1, [1])],
  ['g', (p) => p.solveEvent(1, decay, throws, 0, 1, 1e-6, 1e-6, 0, Infinity, 1000, 1, [1])],
  ['jac', (p) => p.rosenbrock23(decay, throws, 0, 1, 1e-6, 1e-6, 0, Infinity, 1000, 1, [1])],
];
for (const [what, run] of calls) {
  for (const p of [module.f64, module.f32]) {
    try { run(p); failures.push(`callback ${what}: no error`); } catch (error) {
      if (error !== boom) failures.push(`callback ${what}: got ${error}`);
    }
  }
  // The instance stays usable after the failure.
  if (module.f64.solveFixed(4, decay, 0, 1, 10, 1, [1]).y.length !== 1) failures.push(`after ${what}: instance unusable`);
}
const pack = JSON.parse(text('package.json'));
// The package is published as @ricemath/ode (wasm/tests/package.mjs checks the tarball); it stays dependency-free.
if ('private' in pack) failures.push('package.json: has private');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (key in pack) failures.push(`package.json: has ${key}`);
}
if (failures.length > 0) {
  console.error(`types check: ${failures.length} failures`);
  for (const line of failures.slice(0, 20)) console.error(`  ${line}`);
  process.exit(1);
}
console.log(`types check: ${exported.length} value exports and ${members.length} members agree`);
console.log(`d5.6: ${module.functionNames.length} functionNames match the C list; d5.7: ${reached} variant calls; d5.15: 3 callbacks rethrow`);
