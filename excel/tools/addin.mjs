import { readFileSync, writeFileSync, readdirSync, mkdirSync, copyFileSync, existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { resolve, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  if (!["number", "Range"].includes(type)) fail(`Unsupported type ${type}`);
  return { type: "number", dimensionality: type === "Range" ? "matrix" : "scalar" };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src")).filter((f) => f.endsWith(".ts")).sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(/\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\):\s*(\w+)/g)) {
      const doc = match[1].split("\n").map((line) => line.replace(/^\s*\*?\s?/, "")).join("\n").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!description) fail(`${id}: missing description`);
      const parameters = match[3].split(",").filter((p) => p.trim()).map((parameter) => {
        const [name, type] = parameter.trim().split(/:\s*/);
        const text = new RegExp(`@param ${name}([^@]*)`).exec(doc)?.[1]?.trim();
        if (!text) fail(`${id}: @param ${name} missing text`);
        return { name, description: text.replace(/\s+/g, " "), ...shape(type) };
      });
      if (functions.some((fn) => fn.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const text = JSON.stringify(data, null, 2) + "\n";
  if (check) {
    const old = read("excel/generated/functions.json").split("\n");
    const lines = text.split("\n");
    const line = lines.findIndex((value, index) => value !== old[index]);
    if (line >= 0 || old.length !== lines.length) {
      const index = line < 0 ? lines.length : line;
      const id = [...lines.slice(0, index + 1).join("\n").matchAll(/"id": "([^"]+)"/g)].at(-1)?.[1];
      fail(`${id ?? "metadata"}: functions.json differs at line ${index + 1}`);
    }
  } else {
    mkdirSync(join(root, "excel/generated"), { recursive: true });
    writeFileSync(join(root, "excel/generated/functions.json"), text);
  }
}
// Parse the manifest's XML subset without a dependency; reject DTDs and malformed markup.
function xmlElements(xml) {
  const stack = [], elements = [];
  let roots = 0;
  const tokens = xml.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== xml) fail("Malformed XML");
  for (const token of tokens) {
    if (token.startsWith("<!--")) {
      if (token.slice(4, -3).includes("--")) fail("Malformed XML comment");
      continue;
    }
    if (token.startsWith("<?xml ") && !elements.length && !roots) continue;
    if (!token.startsWith("<")) {
      if ((!stack.length && token.trim()) || /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token)) fail("Malformed XML text");
      continue;
    }
    const close = /^<\/([A-Za-z_:][\w:.-]*)\s*>$/.exec(token);
    if (close) { if (stack.pop() !== close[1]) fail("Mismatched XML tag"); continue; }
    const open = /^<([A-Za-z_:][\w:.-]*)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*\/?\s*>$/.exec(token);
    if (!open) fail("Malformed XML tag");
    const attrs = {};
    for (const attr of open[2].matchAll(/([A-Za-z_:][\w:.-]*)\s*=\s*["']([^"']*)["']/g)) {
      if (Object.hasOwn(attrs, attr[1]) || /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(attr[2])) fail("Malformed XML attribute");
      attrs[attr[1]] = attr[2];
    }
    if (!stack.length) roots++;
    elements.push({ name: open[1], attrs });
    if (!/\/\s*>$/.test(token)) stack.push(open[1]);
  }
  if (stack.length || roots !== 1) fail("Malformed XML document");
  return elements;
}
function manifest(out) {
  const xml = read("excel/manifest.xml");
  const elements = xmlElements(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml)) fail("Invalid GUID Id");
  const version = JSON.parse(read("excel/package.json")).version;
  if (!xml.includes(`<Version>${version}.0</Version>`)) fail("Version must equal package.json plus .0");
  const ns = elements.find((e) => e.name === "Namespace")?.attrs.resid;
  if (!ns || !elements.some((e) => e.name === "bt:String" && e.attrs.id === ns && e.attrs.DefaultValue === "ODE")) fail("Invalid namespace: expected ODE");
  for (const element of elements) {
    const { resid, DefaultValue } = element.attrs;
    if (resid && !elements.some((e) => e.attrs.id === resid)) fail(`Missing resource ${resid}`);
    const url = element.attrs.SourceLocation ?? (DefaultValue?.startsWith("https:") ? DefaultValue : undefined);
    if (!url) continue;
    if (!url.startsWith("https://localhost:3000/")) fail(`Invalid resource URL ${url}`);
    const path = url.slice("https://localhost:3000/".length);
    const sources = ["excel/src/functions.html", "excel/generated/functions.json", "excel/src/register.js"];
    if (!sources.includes(path) || !existsSync(join(out ?? root, out ? path : path.replace(/\.js$/, ".ts")))) fail(`Missing resource ${path}`);
  }
}
function build(destination) {
  if (!destination) fail("Usage: build <out>");
  manifest();
  functionsJson(true);
  const out = resolve(destination);
  const result = spawnSync("tsc", ["-p", join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", out], { stdio: "inherit" });
  if (result.error || result.status !== 0) fail("tsc build failed");
  for (const path of ["wasm/js/ode.js", "excel/src/functions.html", "excel/generated/functions.json", "excel/manifest.xml"]) {
    mkdirSync(dirname(join(out, path)), { recursive: true });
    copyFileSync(join(root, path), join(out, path));
  }
  const wasm = join(root, "target/wasm/ode.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, join(out, "excel/src/ode.wasm"));
  else console.log("SKIPPED: ode.wasm is not built");
  manifest(out);
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json" && (!argument || argument === "--check")) functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) manifest();
  else if (command === "build") build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
