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
    assert.throws(() => m.f64.matrixNorm1F32(1, [value]));
  }
});
