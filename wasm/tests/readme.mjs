// README test: runs the first "## Example (Node)" code block of wasm/js/README.md on the built package
// and compares its output with the expected output in its comments. Checks the section order, that every
// link starts with https:// and that no line names the old repository. Usage: node --test wasm/tests/readme.mjs
// Standard library only.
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
const SECTIONS = ['# @ricemath/ode', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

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

/** @param {string[]} readmeLines @returns {string[]} the link targets that do not start with https:// */
function badLinks(readmeLines) {
  const bad = [];
  for (const [i, line] of readmeLines.entries()) {
    for (const m of line.matchAll(/\]\(([^)]*)\)|<(\w+:[^>]*)>|(?<![\w/])(\w+:\/\/[^\s)>`]*)/g)) {
      const target = m[1] ?? m[2] ?? m[3];
      if (!target.startsWith('https://')) bad.push(`wasm/js/README.md:${i + 1}: ${target}`);
    }
  }
  return bad;
}

test('sections are in the order of the row', () => {
  assert.deepEqual(headings(lines), SECTIONS);
});

test('every link starts with https://', () => {
  assert.deepEqual(badLinks(lines), []);
  assert.ok(readme.includes('https://github.com/ricemath/ricemath-ode/blob/HEAD/docs/wasm.md'));
});

test('no line names the old repository; a bad line is reported with its number', () => {
  assert.deepEqual(oldNameLines(lines), []);
  assert.deepEqual(oldNameLines(['ok', `see ${OLD_NAME} here`]), [`wasm/js/README.md:2: see ${OLD_NAME} here`]);
  assert.deepEqual(badLinks(['[a](http://x.y/z)']), ['wasm/js/README.md:1: http://x.y/z']);
});

test('the first Node example prints the output of its comments', { timeout: 120_000 }, () => {
  const start = lines.indexOf('## Example (Node)');
  assert.ok(start >= 0);
  const open = lines.findIndex((l, i) => i > start && l === '```js');
  const close = lines.findIndex((l, i) => i > open && l === '```');
  assert.ok(open > start && close > open, 'a js code block follows the heading');
  const code = lines.slice(open + 1, close);
  const expected = code.filter((l) => l.startsWith('// ')).map((l) => l.slice(3));
  assert.ok(expected.length > 0, 'the example has expected output in comments');
  if (!existsSync(join(pkgDir, 'ode.wasm'))) {
    const b = spawnSync('bash', [join(root, 'wasm/build-npm.sh')], { encoding: 'utf8', maxBuffer: 1 << 26 });
    assert.equal(b.status, 0, `build-npm.sh failed:\n${String(b.stderr).slice(-4000)}`);
  }
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-readme-'));
  try {
    mkdirSync(join(tmp, 'node_modules/@ricemath'), { recursive: true });
    symlinkSync(pkgDir, join(tmp, 'node_modules/@ricemath/ode'), 'dir');
    writeFileSync(join(tmp, 'example.mjs'), code.join('\n') + '\n');
    const r = spawnSync('node', ['example.mjs'], { cwd: tmp, encoding: 'utf8' });
    assert.equal(r.status, 0, `example failed:\n${r.stderr}`);
    assert.deepEqual(r.stdout.trimEnd().split('\n'), expected);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
