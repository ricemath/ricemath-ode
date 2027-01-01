// npm package test: builds wasm/js/ with wasm/build-npm.sh, packs it with npm pack, installs the tarball
// offline into a temporary folder and calls load() (no argument) and load(bytes) through the package name.
// One recorded fixture_results row must come back with equal bits. Usage: node --test wasm/tests/package.mjs
// (RICEMATH_ODE_RESULTS may name a fixture_results.tsv made already). Standard library only.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const pkg = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
const FILES = ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'number-forms.d.ts', 'number-forms.js', 'ode.d.ts', 'ode.js', 'ode.wasm', 'package.json'];

/** @param {string} cmd @param {string[]} args @param {import('node:child_process').SpawnSyncOptions} [options] */
function run(cmd, args, options = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 1 << 26, ...options });
  assert.equal(r.status, 0, `${cmd} ${args[0]} failed:\n${String(r.stderr).slice(-4000)}`);
  return String(r.stdout);
}

test('package.json is publishable and matches the crate version', () => {
  assert.equal(pkg.name, '@ricemath/ode');
  assert.equal('private' in pkg, false);
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.version, /^version = "([^"]+)"/m.exec(cargo)?.[1]);
  assert.deepEqual([...pkg.files, 'package.json'].sort(), FILES);
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
  assert.ok(pkg.exports['.']);
});

test('package.json names the repository of the root Cargo.toml', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = /^repository = "([^"]+)"/m.exec(cargo)?.[1];
  assert.ok(repo, 'root Cargo.toml has a repository field');
  assert.equal(pkg.repository?.url, `git+${repo}.git`, 'package.json "repository.url" must be "git+" + Cargo.toml repository + ".git"');
  assert.ok(String(pkg.homepage).startsWith(repo), 'package.json "homepage" must start with the Cargo.toml repository');
  assert.ok(String(pkg.bugs?.url).startsWith(repo), 'package.json "bugs.url" must start with the Cargo.toml repository');
  assert.equal(pkg.version, /^version = "([^"]+)"/m.exec(cargo)?.[1], 'package.json "version" must equal the Cargo.toml version');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'package.json "keywords" must be a non-empty list');
});

test('npm pack tarball installs offline; load() and load(bytes) give the recorded bits', { timeout: 60_000 }, () => {
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-npm-'));
  try {
    run('bash', [join(root, 'wasm/build-npm.sh')], { stdio: ['ignore', 'pipe', 'pipe'] });
    let results = process.env.RICEMATH_ODE_RESULTS ?? '';
    if (results === '') {
      results = join(tmp, 'fixture_results.tsv');
      writeFileSync(results, run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-ode-wasm', '--example', 'fixture_results'], { cwd: root }));
    }
    const env = { ...process.env, npm_config_cache: join(tmp, 'npm-cache'), npm_config_update_notifier: 'false' };
    const packed = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], { cwd: pkgDir, env }));
    const listed = packed[0].files.map((/** @type {{ path: string }} */ f) => f.path).sort();
    assert.deepEqual(listed, FILES, 'tarball holds exactly the "files" list and package.json');
    const extract = join(tmp, 'extract');
    mkdirSync(extract);
    run('tar', ['-xzf', join(tmp, packed[0].filename), '-C', extract]);
    for (const f of listed) {
      const bytes = readFileSync(join(extract, 'package', f));
      assert.equal(bytes.includes(Buffer.from('ricemath-ode-rust')), false, `tarball file "${f}" must not contain the text "ricemath-ode-rust"`);
    }
    const app = join(tmp, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"name":"app","private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(tmp, packed[0].filename)], { cwd: app, env });

    // The first callback-free f64 row that succeeds: work_len, band_len, matrix_norm1 and so on.
    const script = `
      import { readFile } from 'node:fs/promises';
      import { load } from '@ricemath/ode';
      const rows = (await readFile(process.argv[1], 'utf8')).split('\\n')
        .filter((l) => l.startsWith('R\\tf64\\t')).map((l) => l.split('\\t'));
      const view = new Float64Array(1);
      const bits = new BigUint64Array(view.buffer);
      const fromHex = (h) => { bits[0] = BigInt('0x' + h); return view[0]; };
      const toHex = (x) => { view[0] = x; return bits[0].toString(16).padStart(16, '0'); };
      const plain = new Set(['work_len', 'richardson_work_len', 'band_len', 'matrix_norm1', 'error_norm', 'hermite', 'lu_factor']);
      const a = await load();
      const wasm = new URL('ode.wasm', import.meta.resolve('@ricemath/ode'));
      const b = await load(await readFile(wasm));
      const row = rows.find((r) => r[6] === '0' && plain.has(a.functionNames[Number(r[2])]));
      const name = a.functionNames[Number(row[2])];
      const args = (row[4] === '-' ? [] : row[4].split(',')).map(fromHex);
      console.log(JSON.stringify({ name, label: row[3], expected: row[5], noArg: a.f64.call(name, args).map(toHex).join(),
        bytes: b.f64.call(name, args).map(toHex).join(), wasmInPackage: wasm.pathname.includes('node_modules/@ricemath/ode/') }));
    `;
    const out = JSON.parse(run(process.execPath, ['--input-type=module', '-e', script, results], { cwd: app }));
    assert.ok(out.wasmInPackage, 'ode.wasm resolved inside the installed package');
    assert.notEqual(out.expected, '-', `${out.label} ${out.name} has a result`);
    assert.equal(out.noArg, out.expected, `load(): ${out.label} ${out.name}`);
    assert.equal(out.bytes, out.expected, `load(bytes): ${out.label} ${out.name}`);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
