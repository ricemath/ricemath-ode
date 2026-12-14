// README test: runs every js code block of wasm/js/README.md that is followed by a text block, on the built
// package, and compares its printed output with that text block. Checks the section order, that every link is
// absolute (https://) or a # link inside the page, that every function has its own section with the fields of
// the row, and that no line names the old repository. Usage: node --test wasm/tests/readme.mjs
// Standard library only.
import '../../capi/tests/readme.mjs';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const readme = readFileSync(join(pkgDir, 'README.md'), 'utf8');
const lines = readme.split('\n');
const OLD_NAME = ['ricemath-ode', 'rust'].join('-');
const SECTIONS = ['# @ricemath/ode, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
const FIELDS = ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**', '**Method:**'];

/** @param {string[]} readmeLines @returns {string[]} */
function headings(readmeLines) {
  let fenced = false;
  return readmeLines.filter((line) => {
    if (line.startsWith('```')) fenced = !fenced;
    return !fenced && /^#{1,2} /.test(line);
  });
}

/** @param {string[]} readmeLines @returns {string[]} the lines that name the old repository, with numbers */
function oldNameLines(readmeLines) {
  return readmeLines.flatMap((line, i) => (line.includes(OLD_NAME) ? [`wasm/js/README.md:${i + 1}: ${line}`] : []));
}

/** @param {string[]} readmeLines @returns {string[]} the link targets that are not https:// or a # link */
function badLinks(readmeLines) {
  const bad = [];
  let fenced = false;
  for (const [i, line] of readmeLines.entries()) {
    if (line.startsWith('```')) fenced = !fenced;
    if (fenced) continue;
    for (const m of line.matchAll(/\]\(([^)]*)\)|<(\w+:[^>]*)>|(?<![\w/])(\w+:\/\/[^\s)>`]*)/g)) {
      const target = m[1] ?? m[2] ?? m[3];
      if (!target.startsWith('https://') && !target.startsWith('#')) bad.push(`wasm/js/README.md:${i + 1}: ${target}`);
    }
  }
  return bad;
}

/** @param {string[]} readmeLines @returns {{code: string, expected: string[]}[]} each js block with its text block */
function examples(readmeLines) {
  const out = [];
  for (let i = 0; i < readmeLines.length; i += 1) {
    if (readmeLines[i] !== '```js') continue;
    const close = readmeLines.indexOf('```', i + 1);
    const open = readmeLines.findIndex((l, k) => k > close && l.startsWith('```'));
    if (readmeLines.slice(close + 1, open).join('').trim() !== 'Output:' || readmeLines[open] !== '```text') continue;
    const end = readmeLines.indexOf('```', open + 1);
    out.push({ code: readmeLines.slice(i + 1, close).join('\n'), expected: readmeLines.slice(open + 1, end) });
  }
  return out;
}

test('sections are in the order of the row', () => {
  assert.deepEqual(headings(lines), SECTIONS);
  assert.ok(lines[2].startsWith('**Languages:**'), 'the Languages line follows the title');
});

test('every link is https:// or a # link; a bad link is reported with its number', () => {
  assert.deepEqual(badLinks(lines), []);
  assert.deepEqual(badLinks(['[a](http://x.y/z)', '[b](#ok)']), ['wasm/js/README.md:1: http://x.y/z']);
  assert.ok(readme.includes('https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md'));
});

test('no line names the old repository; a bad line is reported with its number', () => {
  assert.deepEqual(oldNameLines(lines), []);
  assert.deepEqual(oldNameLines(['ok', `see ${OLD_NAME} here`]), [`wasm/js/README.md:2: see ${OLD_NAME} here`]);
});

test('every function of the declarations has its own section with all fields', () => {
  const dts = readFileSync(join(pkgDir, 'ode.d.ts'), 'utf8');
  const iface = dts.slice(dts.indexOf('export interface Functions'), dts.indexOf('export interface OdeModule'));
  const names = ['load', 'OdeError', ...[...iface.matchAll(/^ {2}(\w+)\(/gm)].map((m) => m[1])];
  assert.ok(names.length >= 30);
  for (const name of names) {
    const start = lines.indexOf(`### \`${name}\``);
    assert.ok(start >= 0, `section of ${name}`);
    let end = lines.findIndex((l, i) => i > start && (l.startsWith('## ') || l.startsWith('### ')));
    if (end < 0) end = lines.length;
    const body = lines.slice(start, end).join('\n');
    for (const field of FIELDS) assert.ok(body.includes(field), `${name} lacks ${field}`);
  }
});

test('each js example prints the text block after it', { timeout: 60_000 }, () => {
  const found = examples(lines);
  assert.ok(found.length >= 30, `found ${found.length} examples`);
  if (!existsSync(join(pkgDir, 'ode.wasm'))) {
    const b = spawnSync('bash', [join(root, 'wasm/build-npm.sh')], { encoding: 'utf8', maxBuffer: 1 << 26 });
    assert.equal(b.status, 0, `build-npm.sh failed:\n${String(b.stderr).slice(-4000)}`);
  }
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-readme-'));
  try {
    mkdirSync(join(tmp, 'node_modules/@ricemath'), { recursive: true });
    symlinkSync(pkgDir, join(tmp, 'node_modules/@ricemath/ode'), 'dir');
    for (const [i, { code, expected }] of found.entries()) {
      const bootstrap = code.includes("fetch('/assets/ode.wasm')")
        ? `import { readFileSync } from 'node:fs';\nglobalThis.fetch = async (url) => { if (url !== '/assets/ode.wasm') throw Error('wrong URL'); const b = readFileSync(${JSON.stringify(join(pkgDir, 'ode.wasm'))}); return { arrayBuffer: async () => b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) }; };\n` : '';
      writeFileSync(join(tmp, `example${i}.mjs`), `${bootstrap}${code}\n`);
      const r = spawnSync('node', [`example${i}.mjs`], { cwd: tmp, encoding: 'utf8' });
      assert.equal(r.status, 0, `example ${i} failed:\n${r.stderr}\n${code}`);
      assert.deepEqual(r.stdout.trimEnd().split('\n'), expected, `example ${i}:\n${code}`);
    }
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
