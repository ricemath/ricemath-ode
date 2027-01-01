import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, OdeError } from "../../wasm/js/ode.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fixtures, fromBits, results, toBits } from "./lib/fixtures.ts";
type Fixture = [string, string, string, string, string, string, string, string];
type Value = number | number[][];
type Custom = (...args: Value[]) => Value;
const custom: Record<string, Custom> = functions as unknown as Record<string, Custom>;
const rows = await results();
const path = process.env.RICEMATH_ODE_WASM;
assert.ok(path, "RICEMATH_ODE_WASM must name the wasm module");
const ode = await load(await readFile(path));
setEngine(ode);
const declarations = await readFile(new URL("../../wasm/js/ode.d.ts", import.meta.url), "utf8");
const signatures = [...declarations.matchAll(/^  (\w+)\((.*)\):/gm)];
const snake = (member: string): string =>
  member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
await test("every non-callback wrapper member has exactly one custom function", async (): Promise<void> => {
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const [, member = "", args = ""] of signatures) {
    if (member === "call" || args.includes("Callback")) continue;
    assert.equal(typeof custom[snake(member)], "function", `missing custom function for ${member}`);
    const id = `@customfunction ${snake(member).toUpperCase()}\n`;
    assert.equal(source.split(id).length, 2, member);
  }
});
await test("generated f32 aliases have declarations and a worksheet coverage reason", async (): Promise<void> => {
  // Worksheets use the existing f64 custom functions; generated F32 aliases select JavaScript precision.
  const forms = await readFile(new URL("../../wasm/js/number-forms.d.ts", import.meta.url), "utf8");
  const aliases = [...forms.matchAll(/^  (\w+)F32: Functions\['(\w+)'\];/gm)];
  const declared = new Set(signatures.map((entry) => entry[1]));
  const explained = new Set(aliases.map((entry) => `${entry[1] ?? ""}F32`));
  for (const member of Object.keys(ode.f64)) {
    assert.ok(
      declared.has(member) || explained.has(member),
      `unexplained wrapper member ${member}`,
    );
  }
  for (const [, base = "", original = ""] of aliases) {
    assert.equal(base, original);
    assert.ok(declared.has(base), base);
    const api = ode.f64 as unknown as Record<string, unknown>;
    const single = ode.f32 as unknown as Record<string, unknown>;
    assert.equal(api[`${base}F32`], single[base], base);
  }
});
function interpolate(name: string, args: number[], fn: Custom): Value {
  const norm = name === "error_norm";
  const offset = norm ? 3 : 4;
  const [x = 0, y = 0, z = 0] = args;
  const n = args[offset - 1] ?? 0;
  const vectors = Array.from({ length: norm ? 3 : 4 }, (_, i): number[] =>
    args.slice(offset + i * n, offset + (i + 1) * n),
  );
  return norm
    ? fn(...vectors.map((v): number[][] => [v]), x, y)
    : fn([[y], [z], ...vectors], x, [Array<number>(n).fill(0)]);
}
function invoke(name: string, args: number[]): Value {
  const fn = custom[name];
  assert.ok(fn, `missing custom function ${name}`);
  const n = args[0] ?? 0;
  const kl = args[1] ?? 0;
  const ku = args[2] ?? 0;
  if (name.endsWith("work_len") || name === "band_len") return fn(...args);
  if (name === "error_norm" || name === "hermite") return interpolate(name, args, fn);
  const band = name.startsWith("band_lu");
  const offset = band ? 3 : name === "lu_rcond1" ? 2 : 1;
  const length = band ? ode.f64.bandLen(n, kl, ku) : n * n;
  const a = [args.slice(offset, offset + length)];
  const pivots = [args.slice(offset + length, offset + length + n)];
  if (name === "matrix_norm1") return fn(a, n);
  if (name === "lu_rcond1") return fn(a, n, pivots, kl, [Array<number>(2 * n).fill(0)]);
  if (name.endsWith("factor"))
    return band
      ? fn(a, n, kl, ku, [Array<number>(n).fill(0)])
      : fn(a, n, [Array<number>(n).fill(0)]);
  const tail: Value[] = name.endsWith("det") ? [] : [[args.slice(offset + length + n)]];
  return band ? fn(a, n, kl, ku, pivots, ...tail) : fn(a, n, pivots, ...tail);
}
await test("every bound native R line has equal bits or its mapped Excel error", (context): void => {
  let replayed = 0;
  let unbound = 0;
  for (const row of rows) {
    const [, , id = "", label = "", input = "-", output = "-", status = ""] = row;
    const name = ode.functionNames[Number(id)] ?? "unknown";
    if (!custom[name]) {
      unbound++;
      continue;
    }
    if (status !== "0")
      assert.throws(
        (): Value => invoke(name, fromBits(input)),
        status === "1" || status === "4" ? /#NUM!/ : /#VALUE!/,
        label,
      );
    else {
      const got = invoke(name, fromBits(input));
      assert.deepEqual(bits(got), output === "-" ? [] : output.split(","), `${label}: ${name}`);
    }
    replayed++;
  }
  assert.ok(replayed > 0);
  context.diagnostic(
    [replayed, "f64 R lines replayed; unbound callback lines:", unbound].join(" "),
  );
});
function bits(value: Value): string[] {
  return (typeof value === "number" ? [value] : value.flat()).map(toBits);
}
function equal(name: string, args: number[]): void {
  let expected: readonly number[];
  try {
    expected = ode.f64.call(name, args);
  } catch (error) {
    assert.ok(error instanceof OdeError);
    assert.throws(
      (): Value => invoke(name, args),
      error.status === 1 || error.status === 4 ? /#NUM!/ : /#VALUE!/,
    );
    return;
  }
  const got = invoke(name, args);
  assert.deepEqual(bits(got), expected.map(toBits), name);
}
function checkRcond(
  row: string[],
  n: number,
  a: number[],
  factors: readonly number[],
  anorm: number,
): void {
  equal("matrix_norm1", [n, ...a]);
  if (row[6] !== "work" && row[6] !== "pivots") {
    equal("lu_rcond1", [n, anorm, ...factors]);
    return;
  }
  const p = row[6] === "pivots" ? [[]] : [factors.slice(n * n)];
  const work = row[6] === "work" ? [[]] : [Array<number>(2 * n).fill(0)];
  assert.throws(
    (): number => functions.lu_rcond1([factors.slice(0, n * n)], n, p, anorm, work),
    /#NUM!/,
  );
}
await test("newer f64 linalg fixture rows equal wrapper bits", async (context): Promise<void> => {
  let count = 0;
  const files = await fixtures();
  assert.equal(files.size, 22);
  assert.deepEqual(fromBits("-"), []);
  for (const [file, rows] of files) {
    if (!/^(band_lu|lu_extras|lu_rcond)\.tsv$/.test(file)) continue;
    for (const row of rows.slice(1)) {
      const [name, , , size, lower, upper, matrix, rhs] = row as Fixture;
      const n = Number(size),
        kl = Number(lower),
        ku = Number(upper);
      const list = (text: string): number[] => text.split(",").map(Number);
      const a = list(file === "lu_rcond.tsv" ? lower : matrix);
      const band = name.startsWith("band_");
      const head = band ? [n, kl, ku] : [n];
      const ab = band ? Array<number>(ode.f64.bandLen(n, kl, ku)).fill(0) : a;
      if (band)
        for (let j = 0; j < n; j++)
          for (let i = Math.max(0, j - ku); i <= Math.min(n - 1, j + kl); i++)
            ab[kl + ku + i - j + j * (2 * kl + ku + 1)] = a[i * n + j] ?? 0;
      const factor = band ? "band_lu_factor" : "lu_factor";
      equal(factor, [...head, ...ab]);
      count++;
      if (row.includes("SingularMatrix") || n === 0) continue;
      const factors = ode.f64.call(factor, [...head, ...ab]);
      if (file === "lu_rcond.tsv") checkRcond(row, n, a, factors, Number(upper));
      else equal(name, [...head, ...factors, ...(name.endsWith("det") ? [] : list(rhs))]);
    }
  }
  assert.ok(count > 0);
  context.diagnostic(`${String(count)} newer f64 linalg fixture rows replayed`);
});
await test("lengths and invalid integer, pivot and scratch ranges", (): void => {
  for (const n of [0, 1, 3, 16777216])
    for (const name of [
      "rosenbrock23_work_len",
      "rosenbrock23_fd_work_len",
      "dop853_work_len",
      "radau5_work_len",
      "radau5_fd_work_len",
      "bdf_work_len",
      "bdf_fd_work_len",
      "dae_work_len",
      "dae_fd_work_len",
      "dae_consistent_start_work_len",
      "dae_consistent_start_fd_work_len",
    ])
      equal(name, [n]);
  for (const n of [0, 2, 16777216]) equal("band_len", [n, n, n]);
  for (const n of [-1, 0.5, Infinity, NaN, 16777217])
    assert.throws((): Value => invoke("lu_det", [n]), /#NUM!/);
  assert.throws((): number => functions.lu_det([[1]], 1, [[0.5]]), /#NUM!.*pivots/);
  assert.throws((): number => functions.lu_rcond1([[1]], 1, [[0]], 1, [[]]), /#NUM!.*work/);
});
await test("stiff-method interpolation and invalid input", (): void => {
  equal("bdf_band_work_len", [4, 1, 1]);
  equal("dae_band_work_len", [4, 1, 1]);
  const bdf = functions.bdf_interp(0, 1, 1, [[2], [0.5]]);
  assert.deepEqual(bdf, [[2]]);
  const radau = functions.radau5_interp(0, [[1]], [[0], [0], [0]]);
  assert.deepEqual(radau, [[1]]);
  assert.throws((): Value => functions.bdf_interp(0, 6, 1, [[1], [1]]), /#NUM!/);
  assert.throws((): Value => functions.radau5_interp(0, [[1]], [[0]]), /#NUM!/);
});
