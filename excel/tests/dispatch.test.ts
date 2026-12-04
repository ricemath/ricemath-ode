import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, OdeError, STATUS } from "../../wasm/js/ode.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { error_norm, hermite, work_len, richardson_work_len } from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_ODE_WASM;
assert.ok(path, "RICEMATH_ODE_WASM must name the wasm module");
const ode = await load(await readFile(path));
setEngine(ode);

await test("four functions equal f64 wrapper results, including ranges and endpoints", (): void => {
  assert.equal(engine(), ode);
  const err = [
    [1e-6, -2e-6],
    [0, 3e-6],
  ];
  const y0 = [
    [1, -2],
    [3, 4],
  ];
  const y1 = [
    [0.5, -1],
    [2, 3],
  ];
  assert.equal(
    error_norm(err, y0, y1, 1e-6, 1e-3),
    ode.f64.errorNorm(1e-6, 1e-3, 4, err.flat(), y0.flat(), y1.flat()),
  );
  assert.equal(error_norm([], [], [], 1, 0), ode.f64.errorNorm(1, 0, 0, [], [], []));
  for (const stages of [0, 1, 4, 7, 16777216]) {
    for (const n of [0, 1, 5]) {
      assert.equal(work_len(stages, n), ode.f64.workLen(stages, n));
      assert.equal(richardson_work_len(stages, n), ode.f64.richardsonWorkLen(stages, n));
    }
  }
  assert.equal(
    error_norm([[1]], [[2, 99]], [[3, 99]], 1, 0),
    ode.f64.errorNorm(1, 0, 1, [1], [2], [3]),
  );
  const step = [[0], [1], [0, 2], [1, 3], [0, 1], [3, -1]];
  for (const t of [0, 0.25, 1, 2]) {
    assert.deepEqual(
      hermite(step, t, [[0, 0]]),
      ode.f64
        .hermite(t, 0, 1, 2, [0, 2], [1, 3], [0, 1], [3, -1])
        .map((v: number): number[] => [v]),
    );
  }
});

await test("invalid inputs name the input and map to NUM", (): void => {
  for (const value of [-1, 0.5, NaN, Infinity, 16777217, 2 ** 32]) {
    assert.throws((): unknown => work_len(value, 1), /#NUM!.*stages/);
    assert.throws((): unknown => richardson_work_len(4, value), /#NUM!.*n/);
  }
  assert.throws((): unknown => error_norm([[1, 2]], [[1]], [[1]], 1, 0), /#NUM!/);
  assert.throws((): unknown => hermite([], 0, [[0]]), /#NUM!.*step/);
});

await test("error factory maps OdeError and preserves other exceptions", (): void => {
  const factory = (code: string, message: string): Error => new Error(`${code}: ${message}`);
  setErrorFactory(factory);
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new OdeError(STATUS.INVALID_INPUT, "invalid_input", "atol", "negative");
      }),
    /#NUM!.*atol/,
  );
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new OdeError(STATUS.NON_FINITE_VALUE, "non_finite_value", "t", "nonfinite");
      }),
    /#NUM!.*t/,
  );
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new OdeError(STATUS.SINGULAR_MATRIX, "singular_matrix", "a", "singular");
      }),
    /#VALUE!/,
  );
  const original = new Error("callback failure");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
});

await test("Excel gate requires tools and checks lint exception rules and reasons", async (): Promise<void> => {
  const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const section = gate.slice(
    gate.indexOf('step "Excel: functions.json'),
    gate.lastIndexOf("printf '\\nGATE GREEN\\n'"),
  );
  assert.ok(section.startsWith('step "Excel: functions.json'));
  const helpers = gate.slice(gate.indexOf("fail()"), gate.indexOf("for tool in"));
  for (const tool of ["tsc", "eslint", "prettier", "node"]) {
    const required = spawnSync(
      "/bin/bash",
      ["-euo", "pipefail", "-c", helpers + `PATH=; require_tool ${tool}`],
      { encoding: "utf8" },
    );
    assert.equal(required.status, 1, required.stdout + required.stderr);
    assert.ok(required.stderr.includes(`gate: ERROR: required tool ${tool} is not installed`));
    assert.doesNotMatch(required.stdout + required.stderr, /SKIPPED|GATE GREEN/);
  }
  const guard = /awk '([\s\S]*?)' "\$f"/.exec(section)?.[1];
  assert.ok(guard);
  const directive = ["eslint", "disable"].join("-");
  for (const suffix of ["", "-next-line", "-next-line no-console", " -- reason"]) {
    const rejected: SpawnSyncReturns<string> = spawnSync("awk", [guard, "-"], {
      input: `// ${directive}${suffix}\n`,
      encoding: "utf8",
    });
    assert.equal(rejected.status, 1, rejected.stderr);
    assert.match(rejected.stdout, /-:1:/);
  }
  const accepted = spawnSync("awk", [guard, "-"], {
    input: `// ${directive}-next-line no-console -- documented reason\n`,
    encoding: "utf8",
  });
  assert.equal(accepted.status, 0, accepted.stderr);
});
