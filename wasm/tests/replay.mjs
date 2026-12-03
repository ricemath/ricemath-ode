// Replays the R lines of the native example fixture_results through the module and compares the bits.
// Usage: node replay.mjs <module.wasm> <fixture_results.tsv>. Standard library only.
import { readFileSync } from 'node:fs';
import { load, OdeError } from '../js/ode.js';
const [wasmPath = '', resultsPath = ''] = process.argv.slice(2);
const view = new Float64Array(1);
const bits = new BigUint64Array(view.buffer);
const fromHex = (h) => { bits[0] = BigInt(`0x${h}`); return view[0]; };
const toHex = (x) => { view[0] = x; return bits[0].toString(16).padStart(16, '0'); };
const list = (text) => (text === '-' ? [] : text.split(','));
const fail = (message) => { console.error(`wasm replay: ${message}`); process.exit(1); };
// The callbacks of each function: f is the right-hand side, o an observer that never stops; the rest are numbers.
const ROLES = { initial_step: 'f', step: '-f', solve: '-f', solve_with: '-fo' };
/** The test problems of the fixtures, one rounding per operation (f32 rounds to single). */
const problem = (p, r) => (t, io) => {
  const n = (io.length - 1) / 2;
  const [a, b, u, v] = Array.from(io.subarray(1, 1 + n));
  const d = io.subarray(1 + n);
  if (p === 0) d[0] = -a;
  else if (p === 1) { d[0] = b; d[1] = -a; }
  else if (p === 2) d[0] = r(a * r(1 - a));
  else if (p === 3) d[0] = r(-r(2 * t) * a);
  else if (p === 4) {
    const r2 = r(r(a * a) + r(b * b));
    const r3 = r(r2 * r(Math.sqrt(r2)));
    d[0] = u; d[1] = v; d[2] = r(-a / r3); d[3] = r(-b / r3);
  } else if (p === 5) { d[0] = r(r(-501 * a) + r(500 * b)); d[1] = r(r(500 * a) + r(-501 * b)); }
  else d[0] = r(r(-10000 * r(a - r(Math.sin(t)))) + r(Math.cos(t)));
  return 0;
};
const compiled = await WebAssembly.compile(readFileSync(wasmPath));
const imports = WebAssembly.Module.imports(compiled).map((i) => `${i.module}.${i.name}:${i.kind}`);
if (imports.join() !== 'env.rm_ode_host_call:function') fail(`unexpected import list: ${imports.join()}`);
const m = await load(compiled);
const lines = readFileSync(resultsPath, 'utf8').split('\n').filter((l) => l !== '');
const rows = lines.filter((l) => l.startsWith('R\t')).map((l) => l.split('\t'));
const end = lines.find((l) => l.startsWith('END '));
if (!end || Number(end.slice(4)) !== rows.length) fail(`END ${end ?? 'missing'} but ${rows.length} R lines`);
const open = (lines.find((l) => l.startsWith('UNCOVERED ')) ?? 'UNCOVERED ').slice(10).split(',').filter((s) => s !== '');
const seen = new Set(rows.map((r) => Number(r[2])));
const missing = m.functionNames.map((_, i) => i).filter((i) => !seen.has(i) && !open.includes(String(i)));
if (missing.length > 0) fail(`no line for function number ${missing.join(',')}`);
const differences = [];
for (const [, type, number, label, argText, resultText, status, field] of rows) {
  const name = m.functionNames[Number(number)] ?? '?';
  const api = type === 'f32' ? m.f32 : m.f64;
  const round = type === 'f32' ? Math.fround : (x) => x;
  const roles = ROLES[name] ?? '';
  const args = list(argText).map((h, i) => {
    const value = fromHex(h);
    if (roles[i] === 'f') return problem(value, round);
    return roles[i] === 'o' ? () => 0 : value;
  });
  let got = { status: '0', out: [], field: '-' };
  try {
    got.out = api.call(name, args).map(toHex);
  } catch (error) {
    if (!(error instanceof OdeError)) throw error;
    got = { status: String(error.status), out: [], field: error.detail?.field || '-' };
  }
  if (got.status !== status || got.field !== field || got.out.join() !== list(resultText).join()) {
    differences.push(`${label} ${type} ${name}: wasm ${got.status}/${got.field}/${got.out.join()} native ${status}/${field}/${resultText}`);
  }
}
// Malformed caller storage is checked against the core natively; the ABI rejects its shape.
const native = lines.filter((line) => line.startsWith('N\t')).map((line) => line.split('\t'));
for (const [, type, number, label, argText] of native.filter((row) => row[2] === '14')) {
  const api = type === 'f32' ? m.f32 : m.f64;
  try { api.call(m.functionNames[Number(number)], list(argText).map(fromHex)); fail(`${label}: short matrix accepted`); }
  catch (error) { if (!(error instanceof OdeError) || error.status !== 100) throw error; }
}
console.log(`wasm replay: ${native.length} malformed caller-storage rows validated natively`);
// Three named members against call.
const members = [['workLen', 'work_len', [4, 2]], ['richardsonWorkLen', 'richardson_work_len', [4, 2]], ['bandLen', 'band_len', [3, 1, 1]]];
for (const [member, name, args] of members) {
  if (m.f64[member](...args) !== m.f64.call(name, args)[0]) differences.push(`member ${member} differs from call ${name}`);
}
if (differences.length > 0) {
  console.error(`wasm replay: ${differences.length} differences`);
  for (const d of differences.slice(0, 20)) console.error(`  ${d}`);
  process.exit(1);
}
if (open.length > 0) console.log(`wasm replay: functions without fixture lines: ${open.map((i) => m.functionNames[Number(i)]).join(' ')}`);
console.log(`wasm replay: ${rows.length} fixture rows with equal bits`);
