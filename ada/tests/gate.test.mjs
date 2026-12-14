import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const script = new URL("../check.sh", import.meta.url);
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "gprls"];
function run({ missing = [], failure = "", artifact = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), "ode-ada-gate-"));
  try {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, "ada"));
    if (artifact) writeFileSync(join(root, "ada", "unexpected.o"), "");
    symlinkSync("/usr/bin/find", join(bin, "find"));
    for (const tool of tools) {
      if (!missing.includes(tool)) {
        writeFileSync(join(bin, tool), `#!/bin/bash\necho "RUN: ${tool} $*"\n[ "${tool}" != "$FAILURE" ]\n`, { mode: 0o755 });
      }
    }
    mkdirSync(join(root, "target/ada/bin"), { recursive: true });
    writeFileSync(join(root, "target/ada/bin/test_runner"), '#!/bin/bash\necho "RUN: AUnit"\n[ "$FAILURE" != AUnit ]\n', { mode: 0o755 });
    return spawnSync("/bin/bash", [script.pathname], {
      cwd: root,
      env: { PATH: bin, FAILURE: failure },
      encoding: "utf8",
      timeout: 1000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test("Given no Ada tools, when checks run, then all five steps skip", () => {
  const result = run({ missing: tools });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.deepEqual(result.stdout.match(/SKIPPED: .+/g), [
    "SKIPPED: gprbuild", "SKIPPED: gnatformat", "SKIPPED: gnatcheck",
    "SKIPPED: gnatprove", "SKIPPED: AUnit",
  ]);
});

test("Given all tools, when checks run, then build, lint, proof and tests run", () => {
  const result = run();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const tool of [...tools.filter((tool) => tool !== "gprls"), "AUnit"]) assert.ok(result.stdout.includes(`RUN: ${tool}`));
  assert.doesNotMatch(result.stdout, /SKIPPED:/);
});

for (const tool of ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "AUnit"]) {
  test(`Given failing ${tool}, when checks run, then the gate fails`, () => {
    const result = run({ failure: tool });
    assert.ifError(result.error);
    assert.ok(result.stdout.includes(`RUN: ${tool}`), result.stdout);
    assert.notEqual(result.status, 0, result.stdout + result.stderr);
  });
}

test("Given no gprbuild, when checks run, then build and AUnit skip", () => {
  const result = run({ missing: ["gprbuild"] });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.deepEqual(result.stdout.match(/SKIPPED: .+/g), [
    "SKIPPED: gprbuild", "SKIPPED: AUnit",
  ]);
});

test("Given a build artifact under ada, when checks run, then the gate fails", () => {
  const result = run({ artifact: true });
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /the Ada build left a file under ada/);
});
