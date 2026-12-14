import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { example } from "../examples/example.ts";

const document = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";
function block(text: string, language: string): string {
  const match = new RegExp(`\x60\x60\x60${language}\\n([\\s\\S]*?)\x60\x60\x60`).exec(text);
  assert.ok(match?.[1], `missing ${language} block`);
  return match[1];
}
function compareOutput(text: string, actual: string): void {
  const start = text.indexOf(marker);
  assert.ok(start >= 0, "missing example output marker");
  const tail = text.slice(start + marker.length);
  const expected = block(tail, "text");
  const firstLine = text.slice(0, text.indexOf(expected, start)).split("\n").length;
  const lines = expected.split("\n");
  const output = actual.split("\n");
  for (let i = 0; i < Math.max(lines.length, output.length); i++) {
    assert.equal(output[i], lines[i], `docs/excel.md line ${String(firstLine + i)}`);
  }
}
await test("Given the module, when the example runs, then the documented output matches", (): void => {
  const path = process.env.RICEMATH_ODE_WASM;
  assert.ok(path, "RICEMATH_ODE_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("../examples/example.ts", import.meta.url)),
      path,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
});
await test("Given a changed output line, when compared, then its document line is named", (): void => {
  const output = block(document.slice(document.indexOf(marker)), "text");
  const changed = document.replace(output, output.replace("Formula", "Changed"));
  const line = document.slice(0, document.indexOf(output)).split("\n").length;
  assert.throws(
    (): void => {
      compareOutput(changed, output);
    },
    new RegExp(`docs/excel\\.md line ${String(line)}`),
  );
});
await test("Given the example source, when read, then the ts block is identical", async (): Promise<void> => {
  assert.equal(typeof example, "function");
  const source = await readFile(new URL("../examples/example.ts", import.meta.url), "utf8");
  assert.equal(block(document, "ts"), source);
});
await test("Given the guide, when read, then all sections and metadata ids are documented", async (): Promise<void> => {
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ])
    assert.ok(document.includes(`## ${heading}\n`), heading);
  assert.match(document, /owner steps/i);
  assert.ok(!document.includes("TO" + "DO"));
  const metadata: unknown = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  );
  assert.ok(typeof metadata === "object" && metadata !== null && "functions" in metadata);
  assert.ok(Array.isArray(metadata.functions));
  for (const fn of metadata.functions as unknown[]) {
    assert.ok(typeof fn === "object" && fn !== null && "id" in fn && typeof fn.id === "string");
    assert.ok(document.includes(`| [\`ODE.${fn.id}\`](#${fn.id.toLowerCase()})`), fn.id);
    const start = document.indexOf(`\n### \`${fn.id.toLowerCase()}\`\n`);
    assert.ok(start >= 0, `section of ${fn.id}`);
    const end = document.indexOf("\n## ", start);
    const next = document.indexOf("\n### ", start + 5);
    const stop = Math.min(end, next);
    const body = document.slice(start, stop);
    let at = 0;
    const labels = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"];
    for (const label of labels) {
      const found = body.indexOf(`- **${label}:**`, at);
      assert.ok(found >= at, `${fn.id}: ${label}`);
      at = found;
    }
    assert.ok(body.includes(`\`=ODE.${fn.id}(`), `${fn.id}: call formula`);
  }
});
await test("Given README, when compared with the base, then only the binding bullet is added", async (): Promise<void> => {
  const root = new URL("../../", import.meta.url);
  const diff = spawnSync(
    "git",
    ["diff", "--no-ext-diff", "--unified=0", "HEAD", "--", "README.md"],
    {
      cwd: root,
      encoding: "utf8",
    },
  );
  assert.equal(diff.status, 0, diff.stderr);
  const current = await readFile(new URL("README.md", root), "utf8");
  const bullet = "- [Excel add-in](docs/excel.md)";
  assert.equal(current.split(bullet).length, 2);
  for (const line of diff.stdout.split("\n")) {
    if (line.startsWith("---") || line.startsWith("+++")) continue;
    if (line.startsWith("+") || line.startsWith("-")) assert.equal(line, `+${bullet}`);
  }
});
