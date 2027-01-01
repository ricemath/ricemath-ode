import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const read = (path: string): Promise<string> => readFile(new URL(path, root), "utf8");
const callbacks = [
  "bdf_band",
  "bdf_fd",
  "bdf_fixed",
  "bdf_observe",
  "dae_band",
  "dae_consistent_start",
  "dae_consistent_start_fd",
  "dae_differential",
  "dae_fd",
  "dae_observe",
  "dop853_dense_prepare",
  "dop853_solve",
  "dop853_solve_dense",
  "dop853_solve_event",
  "dop853_step",
  "fd_jacobian",
  "initial_step",
  "radau5",
  "radau5_fd",
  "radau5_mass",
  "radau5_mass_fd",
  "radau5_observe",
  "rosenbrock23",
  "rosenbrock23_fd",
  "rosenbrock23_step",
  "solve_dense",
  "solve_event",
  "solve_event_dir",
  "solve_fixed",
  "solve_fixed_richardson",
  "solve_integral",
  "solve_with",
];
const abiHelpers = ["method_stages", "radau5_tableau", "validate_options"];
const names = [...callbacks, "default_options", ...abiHelpers];
const coverage = await read("docs/language-coverage.md");
const rows = coverage
  .split("\n")
  .filter((line) => line.startsWith("| excel |"))
  .map((line) =>
    line
      .split("|")
      .slice(1, -1)
      .map((cell) => cell.trim()),
  );
const header = await read("capi/include/ricemath_ode.h");
function reason(name: string): string {
  const matches = rows.filter((row) => row[1] === name);
  assert.equal(matches.length, 1, `${name}: exactly one Excel reason`);
  const text = matches[0]?.[2];
  assert.ok(text, `${name}: reason must have text`);
  assert.doesNotMatch(text, /not written|to ?do|tbd|later|missing|not done/i);
  return text;
}

await test("Given callback C functions, when Excel coverage is read, then each has a cell constraint", (): void => {
  assert.equal(callbacks.length, 32);
  for (const name of callbacks) {
    const signature = new RegExp(`int32_t rm_ode_${name}\\(([^;]+)\\);`).exec(header)?.[1];
    assert.ok(signature, name);
    assert.match(signature, /rm_ode_(?:rhs|residual|jacobian|observer)\b/, name);
    assert.match(reason(name), /callback.*worksheet cell/i, name);
  }
});
await test("Given default options, when coverage is read, then it explains the infinite cell value", async (): Promise<void> => {
  assert.match(header, /rm_ode_default_options\(rm_ode_options \*out,/);
  const options = await read("src/options.rs");
  assert.match(options, /max_step: T::INFINITY/);
  assert.match(reason("default_options"), /infinity.*Excel numeric cells/i);
});
await test("Given native helpers, when the WebAssembly boundary is checked, then exclusions name its absent calls", async (): Promise<void> => {
  const wasm = await read("wasm/src/lib.rs");
  const table = /pub const FUNCTION_NAMES:[\s\S]*?= \[([\s\S]*?)\];/.exec(wasm)?.[1];
  assert.ok(table);
  const available = [...table.matchAll(/c"(\w+)"/g)].map((match) => match[1]);
  const wrapper = await read("wasm/js/ode.d.ts");
  for (const name of abiHelpers) {
    assert.ok(header.includes(`rm_ode_${name}(`), name);
    assert.ok(!available.includes(name), name);
    const camel = name.replace(/_([a-z])/g, (_, letter: string): string => letter.toUpperCase());
    assert.ok(!wrapper.includes(`${camel}(`), name);
    assert.match(reason(name), /WebAssembly ABI.*native C ABI/i, name);
  }
});
await test("Given the 36 task names, when gaps and documentation are read, then all are explained and f32 gaps remain", async (): Promise<void> => {
  assert.equal(new Set(names).size, 36);
  const gaps = (await read("tools/language_gaps/excel.txt")).split("\n");
  const guide = await read("excel/README.md");
  for (const name of names) {
    reason(name);
    assert.ok(!gaps.includes(name), name);
    if (name !== "method_stages") assert.ok(gaps.includes(`${name}_f32`), name);
    assert.ok(guide.includes(`\`${name}\``), name);
  }
  const languages = coverage
    .split("\n")
    .filter((line) => /^\| (?:excel|excel-xll) \|/.test(line))
    .map((line) => line.split("|")[1]?.trim());
  assert.deepEqual(languages, [...languages].sort());
});
