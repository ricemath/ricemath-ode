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
const declared = names(dts);
const exported = Object.keys(await import(new URL('ode.js', here).href));
same('value exports of ode.js against Object.keys(import)', names(js), exported);
same('value exports of ode.js against ode.d.ts', exported, declared);

const block = /^export interface Functions \{\n([\s\S]*?)^\}/m.exec(dts);
const members = [...(block?.[1] ?? '').matchAll(/^ {2}(\w+)\(/gm)].map((m) => m[1]);
const { load } = await import(new URL('ode.js', here).href);
const module = await load(readFileSync(process.argv[2] ?? ''));
same('Functions in ode.d.ts against Object.keys(m.f64)', members, Object.keys(module.f64));
same('Functions in ode.d.ts against Object.keys(m.f32)', members, Object.keys(module.f32));

const pack = JSON.parse(text('package.json'));
if (pack.private !== true) failures.push('package.json: not private');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (key in pack) failures.push(`package.json: has ${key}`);
}

if (failures.length > 0) {
  console.error(`types check: ${failures.length} failures`);
  for (const line of failures.slice(0, 20)) console.error(`  ${line}`);
  process.exit(1);
}
console.log(`types check: ${exported.length} value exports and ${members.length} members agree`);
