import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/ode.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as ode from "../src/functions.ts";

export async function example(path: string): Promise<string> {
  setEngine(await load(await readFile(path)));
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const rows: [string, () => number | number[][]][] = [
    [
      "=ODE.ERROR_NORM({0.1},{1},{1},1,0)",
      (): number => ode.error_norm([[0.1]], [[1]], [[1]], 1, 0),
    ],
    [
      "=ODE.HERMITE({0;1;0;1;0;3},0.5,{0})",
      (): number[][] => ode.hermite([[0], [1], [0], [1], [0], [3]], 0.5, [[0]]),
    ],
    ["=ODE.LU_SOLVE({2},1,{0},{6})", (): number[][] => ode.lu_solve([[2]], 1, [[0]], [[6]])],
    ["=ODE.BAND_LEN(3,1,1)", (): number => ode.band_len(3, 1, 1)],
    ["=ODE.ROSENBROCK23_WORK_LEN(2)", (): number => ode.rosenbrock23_work_len(2)],
    ["=ODE.DOP853_WORK_LEN(2)", (): number => ode.dop853_work_len(2)],
    ["=ODE.RADAU5_WORK_LEN(2)", (): number => ode.radau5_work_len(2)],
    ["=ODE.BDF_INTERP(0,1,1,{2;0.5})", (): number[][] => ode.bdf_interp(0, 1, 1, [[2], [0.5]])],
    ["=ODE.WORK_LEN(-1,2)", (): number => ode.work_len(-1, 2)],
    ["=ODE.LU_FACTOR({0},1,{0})", (): number[][] => ode.lu_factor([[0]], 1, [[0]])],
  ];
  const lines = ["Formula | Result (12 significant digits)"];
  for (const [formula, evaluate] of rows) {
    let result: string;
    try {
      const value = evaluate();
      result = (typeof value === "number" ? [value] : value.flat())
        .map((number: number): string => number.toPrecision(12))
        .join("; ");
    } catch (error) {
      if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
      result = error.message.startsWith("#VALUE!") ? "#VALUE!" : error.message;
    }
    lines.push(`${formula} | ${result}`);
  }
  return lines.join("\n") + "\n";
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: example.ts <wasm module>");
  process.stdout.write(await example(path));
}
