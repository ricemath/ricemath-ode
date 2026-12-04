import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";

const view = new DataView(new ArrayBuffer(8));
export function fromBits(text: string): number[] {
  if (text === "-") return [];
  return text.split(",").map((hex): number => {
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export function toBits(value: number): string {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_ODE_RESULTS;
  assert.ok(path, "RICEMATH_ODE_RESULTS must name the native results file");
  const lines = (await readFile(path, "utf8")).trimEnd().split("\n");
  const rows = lines
    .filter((line): boolean => line.startsWith("R\t"))
    .map((line): string[] => line.split("\t"));
  const end = lines.find((line): boolean => line.startsWith("END "));
  assert.equal(end, `END ${String(rows.length)}`);
  assert.ok(rows.length > 0, "native results must contain R lines");
  return rows.filter((row): boolean => row[1] === "f64");
}
export async function fixtures(): Promise<Map<string, string[][]>> {
  const files = new Map<string, string[][]>();
  for (const folder of ["fixtures", "data"]) {
    const root = new URL(`../../../tests/${folder}/`, import.meta.url);
    for (const name of await readdir(root)) {
      if (!name.endsWith(".tsv")) continue;
      const text = await readFile(new URL(name, root), "utf8");
      const lines = text
        .split("\n")
        .filter((line): boolean => line !== "" && !line.startsWith("#"));
      files.set(
        name,
        lines.map((line): string[] => line.split("\t")),
      );
    }
  }
  return files;
}
