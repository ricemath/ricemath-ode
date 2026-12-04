import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, OdeError } from "../../wasm/js/ode.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fixtures, fromBits, results, toBits } from "./lib/fixtures.ts";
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
    assert.equal(
      source.split(`@customfunction ${snake(member).toUpperCase()}\n`).length,
      2,
      member,
    );
  }
});
function interpolate(name: string, args: number[], fn: Custom): Value {
  if (name === "error_norm") {
    const [atol = 0, rtol = 0, count = 0] = args;
    return fn(
      [args.slice(3, 3 + count)],
      [args.slice(3 + count, 3 + 2 * count)],
      [args.slice(3 + 2 * count)],
      atol,
      rtol,
    );
  }
  {
    const [t = 0, t0 = 0, t1 = 0, count = 0] = args;
    return fn(
      [
        [t0],
        [t1],
        ...Array.from({ length: 4 }, (_, i): number[] =>
          args.slice(4 + i * count, 4 + (i + 1) * count),
        ),
      ],
      t,
      [Array<number>(count).fill(0)],
    );
  }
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
      assert.deepEqual(
        (typeof got === "number" ? [got] : got.flat()).map(toBits),
        output === "-" ? [] : output.split(","),
        `${label}: ${name}`,
      );
    }
    replayed++;
  }
  assert.ok(replayed > 0);
  context.diagnostic(
    `${String(replayed)} f64 R lines replayed with equal bits or mapped errors; ${String(unbound)} callback lines unbound`,
  );
});
await test("fixture reader loads all twenty tab-separated fixture files and none sentinel", async (): Promise<void> => {
  assert.deepEqual(fromBits("-"), []);
  const files = await fixtures();
  assert.equal(files.size, 20);
  for (const [name, values] of files)
    assert.ok(values.length > 0 && values.every((row): boolean => row.length > 1), name);
});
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
  assert.deepEqual(
    (typeof got === "number" ? [got] : got.flat()).map(toBits),
    expected.map(toBits),
    name,
  );
}
await test("newer f64 linalg fixture rows equal wrapper bits", async (context): Promise<void> => {
  let count = 0;
  for (const [file, rows] of await fixtures()) {
    if (!/^(band_lu|lu_extras|lu_rcond)\.tsv$/.test(file)) continue;
    for (const row of rows.slice(1)) {
      const [name = "", , , size = "", lower = "", upper = "", matrix = "", rhs = ""] = row;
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
      if (file === "lu_rcond.tsv") {
        equal("matrix_norm1", [n, ...a]);
        const anorm = Number(upper);
        if (row[6] === "work" || row[6] === "pivots") {
          const fn = (): number =>
            functions.lu_rcond1(
              [factors.slice(0, n * n)],
              n,
              row[6] === "pivots" ? [[]] : [factors.slice(n * n)],
              anorm,
              row[6] === "work" ? [[]] : [Array<number>(2 * n).fill(0)],
            );
          assert.throws(fn, /#NUM!/);
        } else equal(name, [n, anorm, ...factors]);
      } else equal(name, [...head, ...factors, ...(name.endsWith("det") ? [] : list(rhs))]);
    }
  }
  assert.ok(count > 0);
  context.diagnostic(`${String(count)} newer f64 linalg fixture rows replayed`);
});
await test("lengths and invalid integer, pivot and scratch ranges", (): void => {
  for (const n of [0, 1, 3, 16777216])
    for (const name of ["rosenbrock23_work_len", "rosenbrock23_fd_work_len"]) equal(name, [n]);
  for (const args of [
    [0, 0, 0],
    [2, 1, 1],
    [16777216, 16777216, 16777216],
  ])
    equal("band_len", args);
  for (const n of [-1, 0.5, Infinity, NaN, 16777217])
    assert.throws((): Value => invoke("lu_det", [n]), /#NUM!/);
  assert.throws((): number => functions.lu_det([[1]], 1, [[0.5]]), /#NUM!.*pivots/);
  assert.throws((): number => functions.lu_rcond1([[1]], 1, [[0]], 1, [[]]), /#NUM!.*work/);
});
