import assert from "node:assert/strict";
import {
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = new URL("../../tools/gate.sh", import.meta.url);
const tools = [
  "c++",
  "cargo",
  "cc",
  "clang-tidy",
  "cppcheck",
  "g++",
  "gcc",
  "go",
  "gofumpt",
  "goimports",
  "golangci-lint",
  "mh_lint",
  "mh_metric",
  "mh_style",
  "mkoctfile",
  "node",
  "octave",
  "perl",
  "perlcritic",
  "perltidy",
  "prove",
  "python3",
  "ruff",
  "rustup",
  "staticcheck",
  "tsc",
  "wine",
  "x86_64-w64-mingw32-gcc",
  "eslint",
  "prettier",
];
const targets = [
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
];
const packages = ["@types/node", "typescript-eslint"];
const stub = `#!/bin/bash
case "\${0##*/}" in
  rustup)
    if [ "$STUB_FAILURE" = rustup ]; then exit 9; fi
    printf '%s\\n' "$STUB_TARGETS" ;;
  cargo)
    if [ "$2" = --version ]; then
      if [ "$STUB_FAILURE" = "$1" ]; then exit 9; fi
    else
      echo 'unexpected cargo invocation' >&2; exit 73
    fi ;;
  perl)
    if [ "$STUB_FAILURE" = "$1" ]; then exit 9; fi ;;
  python3)
    if [ "$1" = -c ] && [ "$STUB_FAILURE" = pytest ]; then exit 9; fi ;;
esac
`;

function runGate({
  missing,
  failure = "",
  installed = targets,
  workflow,
} = {}) {
  const root = mkdtempSync(join(tmpdir(), "ode-gate-"));
  try {
    const bin = join(root, "bin");
    const prefix = join(root, "js-tools");
    mkdirSync(bin);
    mkdirSync(join(root, "tools"));
    copyFileSync(gate, join(root, "tools/gate.sh"));
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    for (const tool of tools) {
      if (tool !== missing)
        writeFileSync(join(bin, tool), stub, { mode: 0o755 });
    }
    for (const name of packages) {
      if (name !== missing)
        mkdirSync(join(prefix, "node_modules", name), { recursive: true });
    }
    if (workflow !== undefined) {
      mkdirSync(join(root, ".github/workflows"), { recursive: true });
      writeFileSync(join(root, ".github/workflows/ci.yml"), workflow);
    }
    return spawnSync("/bin/bash", [join(root, "tools/gate.sh")], {
      encoding: "utf8",
      timeout: 3000,
      env: {
        HOME: root,
        PATH: bin,
        RICEMATH_JS_TOOLS: prefix,
        STUB_FAILURE: failure,
        STUB_TARGETS: installed.join("\n"),
      },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function failsEarly(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before builds`, () => {
    failsEarly(
      runGate({ missing: tool }),
      `required tool ${tool} is not installed`,
    );
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before builds`, () => {
    failsEarly(
      runGate({ installed: targets.filter((name) => name !== target) }),
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}
test("failed rustup cannot silently skip targets", () => {
  failsEarly(
    runGate({ failure: "rustup" }),
    "cannot list installed Rust targets",
  );
});
for (const [failure, message] of [
  ["-MFFI::Platypus", "required Perl module FFI::Platypus is missing"],
  ["-MTest2::V0", "required Perl module Test2::V0 is missing"],
  ["pytest", "required Python module pytest is missing"],
  ["fmt", "required Rust component rustfmt is not installed"],
  ["clippy", "required Rust component clippy is not installed"],
]) {
  test(`missing module or component ${failure} fails before builds`, () => {
    failsEarly(runGate({ failure }), message);
  });
}
for (const name of packages) {
  test(`missing Office.js package ${name} fails before builds`, () => {
    failsEarly(
      runGate({ missing: name }),
      `required JavaScript package ${name} is not installed`,
    );
  });
}
for (const uses of [
  "actions/checkout@v4",
  "actions/checkout@1234",
  "./local",
  "docker://image:tag",
  `actions/checkout@${"a".repeat(40)}`,
]) {
  test(`workflow rejects unpinned action ${uses}`, () => {
    failsEarly(
      runGate({ workflow: `steps:\n  - uses: ${uses}\n` }),
      "workflow action must use a full commit hash and tag",
    );
  });
}
for (const workflow of [
  undefined,
  `steps:\n  - uses: actions/checkout@${"a".repeat(40)} # v4\n`,
  `steps:\n  - uses: owner/repo/path@${"A1".repeat(20)} # v1.2\n`,
]) {
  test(`workflow accepts ${workflow ?? "no workflows"}`, () => {
    const result = runGate({ workflow });
    assert.ifError(result.error);
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(
      result.stdout,
      /workflow actions are pinned by full commit hash/,
    );
    assert.match(result.stderr, /unexpected cargo invocation/);
  });
}
test("only repository-file guards can skip checks", () => {
  const source = readFileSync(gate, "utf8");
  for (const line of source
    .split("\n")
    .filter((line) => line.includes("SKIPPED:"))) {
    assert.match(
      line,
      /SKIPPED: (no C files|no JavaScript files|excel\/(manifest\.xml|tools\/addin\.mjs) is not present)/,
    );
  }
  assert.doesNotMatch(
    source,
    /(?:^|\n)\s*(?:if|elif)\s+[^\n]*\b(?:have|have_go)\b|(?:^|\n)(?:have|have_go)\(\)|xll_ready|rustc --print sysroot/,
  );
});

test("XLL loader receives a Windows path to the built library", () => {
  const source = readFileSync(gate, "utf8");
  const invocation = source
    .split("\n")
    .find((line) => line.includes("wine target/xll/harness.exe"));
  assert.ok(invocation);
  const result = spawnSync(
    "/bin/bash",
    [
      "-euo",
      "pipefail",
      "-c",
      `
    wine() {
      [ "$1" = target/xll/harness.exe ]
      [ "$2" = 'target\\xll\\ricemath_ode.xll' ]
      [ "$3" = target/xll/fixture_results.tsv ]
      [ "$4" = tests/fixtures ]
    }
    ${invocation}
  `,
    ],
    { encoding: "utf8" },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
