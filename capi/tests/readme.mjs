// Given the C user page, when its examples run, then their output matches the page.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const root = fileURLToPath(new URL('../..', import.meta.url));
const page = readFileSync(join(root, 'docs/c-api.md'), 'utf8');
const header = readFileSync(join(root, 'capi/include/ricemath_ode.h'), 'utf8');
const fields = ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'];

test('C page covers every header function and both precisions', () => {
  const names = [...header.matchAll(/^(?:int32_t |const char \*)(rm_ode_\w+)\(/gm)].map(m => m[1]);
  assert.ok(names.length > 50);
  for (const fullName of names) {
    const name = fullName.replace(/^rm_ode_/, '').replace(/_f32$/, '');
    const body = page.split(`### \`${name}\`\n`)[1]?.split(/\n##/)[0];
    assert.ok(body, `missing ${name}`);
    for (const field of fields) assert.ok(body.includes(`**${field}:**`), `${name}: ${field}`);
    const declaration = header.split('\n').find(line => line.includes(`${fullName}(`));
    assert.ok(body.includes(declaration), `missing exact declaration ${fullName}`);
    assert.match(body, /```c\n[\s\S]*?Output:\n\n```text/);
  }
  const sections = ['Install', 'Quick start', 'Functions', 'Errors', 'Number types', 'Accuracy', 'Prebuilt archives', 'Release notes', 'Help', 'Technical notes'];
  assert.deepEqual([...page.matchAll(/^## (.*)$/gm)].map(m => m[1]), sections);
  assert.ok(page.trimEnd().endsWith('<!-- user-page -->'));
  for (const [, target] of page.matchAll(/\]\(([^)]+)\)/g)) {
    assert.ok(target.startsWith('https://') || target.startsWith('#'), target);
  }
});

test('each C example compiles and prints its documented output', { timeout: 60_000 }, () => {
  const blocks = [...page.matchAll(/```c\n((?:(?!```)[\s\S])*)\n```\n\nOutput:\n\n```text\n([\s\S]*?)\n```/g)];
  assert.ok(blocks.length >= 35, `only ${blocks.length} examples`);
  const dir = mkdtempSync(join(tmpdir(), 'ode-c-page-'));
  try {
    // Combine complete programs by renaming main; compile and link once.
    const source = blocks.map(([, code], i) => `#define main example_${i}\n${code}\n#undef main\n`).join('\n')
      + `\nint main(void) {\n${blocks.map((_, i) => `if (example_${i}() != 0) return 1;`).join('\n')}\nreturn 0;\n}\n`;
    const path = join(dir, 'examples.c');
    const binary = join(dir, 'examples');
    writeFileSync(path, source);
    const compile = spawnSync('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I', join(root, 'capi/include'), path,
      join(root, 'target/release/libricemath_ode_capi.a'), '-ldl', '-lpthread', '-lm', '-o', binary], { encoding: 'utf8' });
    assert.equal(compile.status, 0, compile.stderr.slice(0, 6000));
    const run = spawnSync(binary, [], { encoding: 'utf8' });
    assert.equal(run.status, 0, run.stderr);
    assert.equal(run.stdout, blocks.map(([, , expected]) => `${expected}\n`).join(''));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
