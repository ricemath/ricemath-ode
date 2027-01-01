import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
const root = resolve(import.meta.dirname, "../..");
function copy(): string {
  const dir = mkdtempSync(join(tmpdir(), "ode-addin-"));
  cpSync(join(root, "excel"), join(dir, "excel"), { recursive: true });
  cpSync(join(root, "wasm/js"), join(dir, "wasm/js"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): SpawnSyncReturns<string> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    cwd: dir,
    encoding: "utf8",
    timeout: 10000,
  });
}
function edit(dir: string, path: string, from: string, to: string): void {
  const file = join(dir, path);
  const text = readFileSync(file, "utf8");
  assert.ok(text.includes(from));
  writeFileSync(file, text.replace(from, to));
}
await test("metadata matches; changed params fail without writing", (): void => {
  const dir = copy();
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  const path = join(dir, "excel/generated/functions.json");
  const before = readFileSync(path, "utf8");
  edit(dir, "excel/src/functions.ts", "Error estimates,", "Changed estimates,");
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /ERROR_NORM.*line|line.*ERROR_NORM/);
  assert.equal(readFileSync(path, "utf8"), before);
});
await test("missing descriptions and param text fail with the function name", (): void => {
  for (const text of [
    "Compute the dimensionless RMS scaled error of a step.",
    "Error estimates, state units, range read row by row; may be empty.",
  ]) {
    const dir = copy();
    edit(dir, "excel/src/functions.ts", text, "");
    const result = run(dir, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /ERROR_NORM/);
  }
});
await test("manifest rejects bad namespace, resources, version and XML", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [from, to] of [
    ['DefaultValue="ODE"', 'DefaultValue="OTHER"'],
    ["excel/src/functions.html", "excel/src/missing.html"],
    ["0.1.2.0", "0.2.0.0"],
    ["</Hosts>", "</Wrong>"],
  ]) {
    const dir = copy();
    edit(dir, "excel/manifest.xml", from ?? "", to ?? "");
    const result = run(dir, "check-manifest");
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /namespace|resource|Version|XML/i);
  }
});
await test("registration map contains precisely the 31 metadata ids", (): void => {
  const json = readFileSync(join(root, "excel/generated/functions.json"), "utf8");
  const metadata: unknown = JSON.parse(json);
  assert.ok(typeof metadata === "object" && metadata !== null && "functions" in metadata);
  assert.ok(Array.isArray(metadata.functions));
  const ids = metadata.functions.map((fn: unknown): string => {
    assert.ok(typeof fn === "object" && fn !== null && "id" in fn);
    assert.ok(typeof fn.id === "string");
    return fn.id;
  });
  const text = readFileSync(join(root, "excel/src/register.ts"), "utf8");
  const entries = [...text.matchAll(/^  ([A-Z_0-9]+): functions\.([a-z_0-9]+),$/gm)];
  assert.equal(ids.length, 31);
  const registered = entries.map((entry): string | undefined => entry[1]);
  assert.deepEqual(registered.sort(), ids.sort());
  for (const entry of entries) assert.equal(entry[1]?.toLowerCase(), entry[2]);
});
await test("build preserves imports and copies every manifest resource", (): void => {
  const dir = copy();
  const result = run(dir, "build", "dist");
  assert.equal(result.status, 0, result.stderr);
  const paths = [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/ode.js",
    "wasm/js/number-forms.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ];
  for (const path of paths) assert.ok(existsSync(join(dir, "dist", path)), path);
  assert.match(result.stdout, /SKIPPED:.*ode.wasm/);
  edit(dir, "excel/manifest.xml", "excel/src/functions.html", "excel/src/missing.html");
  assert.notEqual(run(dir, "build", "dist").status, 0);
});
await test("runtime loads wasm before association", async (context): Promise<void> => {
  const wasm = process.env.RICEMATH_ODE_WASM;
  if (!wasm) {
    context.skip("wasm is not built");
    return;
  }
  const { engine } = await import("../src/engine.ts");
  let ready: (() => Promise<void>) | undefined;
  let status = 503;
  const associated = new Map<string, unknown>();
  const originalFetch = globalThis.fetch;
  Object.assign(globalThis, {
    Office: {
      onReady: (callback: () => Promise<void>): void => {
        ready = callback;
      },
    },
    CustomFunctions: {
      Error,
      ErrorCode: { invalidNumber: "num", notAvailable: "na", invalidValue: "value" },
      associate: (id: string, fn: unknown): void => {
        assert.ok(engine());
        associated.set(id, fn);
      },
    },
    fetch: (url: URL): Promise<Response> => {
      assert.equal(url.pathname.split("/").at(-1), "ode.wasm");
      return Promise.resolve(new Response(new Uint8Array(readFileSync(wasm)), { status }));
    },
  });
  try {
    await import("../src/register.ts");
    assert.equal(associated.size, 0);
    assert.ok(ready);
    await assert.rejects(ready(), /ODE module fetch failed: 503/);
    assert.equal(associated.size, 0);
    status = 200;
    await ready();
    assert.equal(associated.size, 31);
  } finally {
    globalThis.fetch = originalFetch;
  }
});
