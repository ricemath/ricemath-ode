import assert from "node:assert/strict";
import {
  chmodSync,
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
  "qemu-aarch64",
  "aarch64-linux-gnu-gcc",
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
  "R",
  "Rscript",
  "fpm",
  "cobc",
];
const targets = [
  "aarch64-unknown-linux-gnu",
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
  Rscript)
    if [ "$STUB_FAILURE" = testthat ]; then exit 9; fi ;;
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
    writeFileSync(join(bin, "gfortran"), stub, { mode: 0o755 });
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
  ["testthat", "required R package testthat is missing"],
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

function checkReleaseFiles(citation, zenodo) {
  const root = mkdtempSync(join(tmpdir(), "ode-release-"));
  try {
    writeFileSync(join(root, "CITATION.cff"), citation);
    writeFileSync(join(root, ".zenodo.json"), zenodo);
    const source = readFileSync(gate, "utf8");
    const block = source.match(
      /step "release files: CITATION\.cff and \.zenodo\.json"\npython3 -I - <<'PY'\n([\s\S]*?)\nPY/,
    );
    assert.ok(block, "gate must validate release files with isolated Python");
    return spawnSync("python3", ["-I", "-c", block[1]], {
      cwd: root,
      encoding: "utf8",
      timeout: 1000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

const citation = readFileSync(
  new URL("../../CITATION.cff", import.meta.url),
  "utf8",
);
const zenodoPath = new URL("../../.zenodo.json", import.meta.url);

// Given release metadata, when the actual gate check runs, then only blank owner fields pass.
for (const [label, cff, patch, success] of [
  ["real files", citation, {}, true],
  ["CFF DOI", `${citation}\ndoi: "10.1234/example"\n`, {}, false],
  ["Zenodo DOI", citation, { doi: "10.1234/example" }, false],
  [
    "CFF blank fields",
    `${citation}\ndoi: ""\ndate-released: ""\n  orcid: ""\n`,
    {},
    true,
  ],
  ["CFF ORCID", `${citation}\n  orcid: "filled"\n`, {}, false],
  ["CFF date", `${citation}\ndate-released: "2026-12-04"\n`, {}, false],
  [
    "Zenodo ORCID",
    citation,
    { creators: [{ name: "Rice, Kevin J.", orcid: "filled" }] },
    false,
  ],
  ["Zenodo date", citation, { publication_date: "2026-12-04" }, false],
  ["different titles", citation, { title: "other" }, false],
  ["different license", citation, { license: "MIT" }, false],
  ["wrong CFF version", citation.replace("1.2.0", "1.1.0"), {}, false],
]) {
  test(`release files: ${label}`, () => {
    const metadata = JSON.parse(readFileSync(zenodoPath, "utf8"));
    const result = checkReleaseFiles(
      cff,
      JSON.stringify({ ...metadata, ...patch }),
    );
    assert.ifError(result.error);
    assert.equal(result.status, success ? 0 : 1, result.stdout + result.stderr);
    if (!success) assert.match(result.stderr, /release files:/);
  });
}

test("release files: malformed JSON fails", () => {
  const result = checkReleaseFiles(citation, "{");
  assert.ifError(result.error);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /release files:/);
});

// Given the release workflow, when inspected, then both events run setup, tests, and the gate.
test("release workflow runs the gate on pushes and pull requests", () => {
  const workflow = readFileSync(new URL("ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(
    workflow,
    /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:$/m,
  );
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04\n/m);
  const runs = [...workflow.matchAll(/^      - run: (.+)$/gm)].map(
    (match) => match[1],
  );
  assert.deepEqual(runs, [
    'git config --global --add safe.directory "$GITHUB_WORKSPACE"',
    "bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs",
    "nice -n 10 tools/gate.sh",
  ]);
  assert.doesNotMatch(workflow, /dtolnay|setup-node|setup-go|rustup|apt-get/);
  assert.doesNotMatch(workflow, /^ {6,}- run: [^\n]*(?:npm|pip|go install)/m);
  const result = runGate({ workflow });
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(
    result.stdout,
    /workflow actions are pinned by full commit hash/,
  );
  assert.match(result.stderr, /unexpected cargo invocation/);
});

// The crates.io package step runs in a temporary folder with a stub cargo that prints `list`.
function checkPackage(list, exitCode = 0) {
  const root = mkdtempSync(join(tmpdir(), "ode-package-"));
  try {
    const bin = join(root, "bin");
    mkdirSync(bin);
    writeFileSync(join(root, "list.txt"), list.join("\n") + "\n");
    writeFileSync(
      join(bin, "cargo"),
      `#!/bin/bash\ncat "${join(root, "list.txt")}"\nexit ${exitCode}\n`,
    );
    chmodSync(join(bin, "cargo"), 0o755);
    const source = readFileSync(gate, "utf8");
    const block = source.match(
      /step "crates\.io package: file list and size"\npython3 -I - <<'PY'\n([\s\S]*?)\nPY/,
    );
    assert.ok(
      block,
      "gate must check the crates.io package with isolated Python",
    );
    return spawnSync("python3", ["-I", "-c", block[1]], {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function repositoryList() {
  const result = spawnSync(
    "cargo",
    ["package", "--list", "--allow-dirty", "--offline"],
    {
      cwd: new URL("../..", import.meta.url),
      encoding: "utf8",
      timeout: 50000,
      env: {
        ...process.env,
        PATH: `${process.env.HOME}/.cargo/bin:${process.env.PATH}`,
      },
    },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split("\n").filter((line) => line.trim() !== "");
}

// Given the file list of this repository, when the package step runs, then it passes.
test("crates.io package: list of this repository passes", () => {
  const list = repositoryList();
  const result = checkPackage(list);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(
    result.stdout,
    new RegExp(
      `^crates\\.io package: ${list.length} files, archive \\d+ bytes$`,
      "m",
    ),
  );
});

// Given an extra, a missing or a failing list, when the package step runs, then it fails.
test("crates.io package: extra path tools/gate.sh fails", () => {
  const result = checkPackage([...repositoryList(), "tools/gate.sh"]);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(
    result.stderr,
    /crates\.io package: path tools\/gate\.sh is not allowed/,
  );
});

test("crates.io package: missing LICENSE-MIT fails", () => {
  const list = repositoryList().filter((path) => path !== "LICENSE-MIT");
  const result = checkPackage(list);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: required path LICENSE-MIT/);
});

test("crates.io package: failing cargo fails", () => {
  const result = checkPackage(["Cargo.toml"], 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(
    result.stderr,
    /crates\.io package: cargo package --list failed/,
  );
});

// Given the gate job, when read, then it runs in the shared image pinned by sha256 digest.
test("gate job uses the shared image by sha256 digest", () => {
  const workflow = readFileSync(new URL("ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}\n    steps:$/m,
  );
  assert.match(
    workflow,
    /^      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046$/m,
  );
  assert.doesNotMatch(workflow, /ricemath-gate:[^@\s]*$/m);
});

// Given the gate checkout, when read, then it is full and the workspace is marked safe.
test("gate checkout has fetch-depth 0 and marks the workspace safe", () => {
  const workflow = readFileSync(new URL("ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /^      - uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/m,
  );
  assert.match(
    workflow,
    /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m,
  );
});

// Given the gate job, when it is changed to drop the image, then the digest test refuses it.
test("gate job without the image is refused", () => {
  const workflow = readFileSync(new URL("ci.yml", import.meta.url), "utf8");
  const changed = workflow.replace(/^    container:\n.*\n/m, "");
  assert.notEqual(changed, workflow);
  assert.doesNotMatch(
    changed,
    /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}\n/m,
  );
});

// Given the release workflow, when read, then it publishes a pushed tag with trusted publishing.
test("release workflow publishes a tag with trusted publishing only", () => {
  const text = readFileSync(new URL("release.yml", import.meta.url), "utf8");
  assert.match(text, /^name: release$/m);
  assert.match(
    text,
    /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m,
  );
  assert.equal(text.match(/^on:/gm).length, 1);
  assert.doesNotMatch(text, /secrets\./);
  assert.match(text, /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  assert.match(text, /^# Publishes to crates\.io when a v\* tag is pushed\./m);
  const [check, publish] = text.split(/^  publish-crate:$/m);
  assert.ok(publish, "job publish-crate is missing");
  assert.match(check, /^  check:\n    runs-on: ubuntu-24\.04$/m);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^      contents: read\n      id-token: write$/m);
  assert.match(publish, /https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@[0-9a-f]{40} # v/);
  for (const line of text.match(/^\s*-?\s*uses: .*$/gm)) {
    assert.match(line, /@[0-9a-f]{40} # \S/, line);
  }
});

// Given a copy with the id-token permission removed, when checked, then the trusted publishing test fails.
test("release workflow check rejects a publish job without id-token", () => {
  const text = readFileSync(new URL("release.yml", import.meta.url), "utf8");
  const [, publish] = text.split(/^  publish-crate:$/m);
  assert.match(publish, /id-token: write/);
  const noIdToken = text.replace("      id-token: write\n", "");
  const [, publishNoId] = noIdToken.split(/^  publish-crate:$/m);
  assert.doesNotMatch(publishNoId, /id-token: write/);
});

// Given setup, when it runs, then every gate dependency and lockfile is provisioned.
function setupCommands(source) {
  const root = mkdtempSync(join(tmpdir(), "ode-setup-"));
  try {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, ".github/workflows"), { recursive: true });
    writeFileSync(join(root, ".github/workflows/gate-setup.sh"), source);
    for (const name of ["sudo", "rustup", "npm", "python3", "go", "cargo"]) {
      writeFileSync(
        join(bin, name),
        '#!/bin/bash\nprintf "%s" "${0##*/}"\nprintf " <%s>" "$@"\nprintf "\\n"\n',
        { mode: 0o755 },
      );
    }
    const locks = spawnSync(
      "git",
      ["ls-files", "-z", "--", "Cargo.lock", "**/Cargo.lock"],
      {
        cwd: new URL("../..", import.meta.url),
        encoding: "utf8",
      },
    );
    assert.ifError(locks.error);
    assert.equal(locks.status, 0, locks.stderr);
    const paths = locks.stdout.split("\0").filter(Boolean);
    // A new independent crate must need no setup edit. Ignore build output locks.
    paths.push("extra crate/Cargo.lock", "target/ignored/Cargo.lock");
    for (const path of paths) {
      mkdirSync(join(root, path, ".."), { recursive: true });
      writeFileSync(join(root, path), "");
    }
    // The setup lists tracked locks with git ls-files, so the copy is a repository.
    // Build output is left untracked, as in a clone.
    const tracked = paths.filter((path) => !path.startsWith("target/"));
    for (const args of [["init", "-q"], ["add", "--", ...tracked]]) {
      const added = spawnSync("git", args, { cwd: root, encoding: "utf8" });
      assert.equal(added.status, 0, added.stderr);
    }
    const result = spawnSync(
      "/bin/bash",
      [join(root, ".github/workflows/gate-setup.sh")],
      {
        encoding: "utf8",
        timeout: 3000,
        env: { ...process.env, PATH: `${bin}:/usr/bin:/bin` },
      },
    );
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    return {
      commands: result.stdout,
      paths: paths.filter((path) => !path.startsWith("target/")),
    };
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function checkSetup(source) {
  const { commands, paths } = setupCommands(source);
  for (const path of paths) {
    const manifest = path.replace(/Cargo\.lock$/, "Cargo.toml");
    // The script passes "$folder/Cargo.toml", so the root crate is "./Cargo.toml".
    const argument = path.includes("/") ? manifest : `./${manifest}`;
    assert.ok(
      commands.includes(
        `cargo <fetch> <--locked> <--manifest-path> <${argument}>`,
      ),
      `setup must fetch ${manifest}`,
    );
  }
  assert.ok(
    !commands.includes("target/ignored"),
    "setup must ignore build output",
  );
  // The image provides the tools: setup runs cargo fetch and nothing else.
  for (const line of commands.split("\n").filter(Boolean)) {
    assert.ok(line.startsWith("cargo "), `setup must install no tool: ${line}`);
  }
}

const setupSource = readFileSync(
  new URL("gate-setup.sh", import.meta.url),
  "utf8",
);
// Given setup, when it runs, then it fetches every lockfile and installs no tool.
test("setup fetches all repository lockfiles and installs no tool", () => {
  checkSetup(setupSource);
});

// Given a tool installation added to setup, when checked, then the setup is refused.
for (const line of [
  "sudo apt-get install -y clang-tidy",
  "rustup target add wasm32-unknown-unknown",
  "sudo npm install --global typescript@5.9.3",
  "python3 -m pip install --user ruff==0.17.6",
  "go install mvdan.cc/gofumpt@v0.8.0",
]) {
  test(`setup refuses tool installation: ${line}`, () => {
    assert.throws(() => checkSetup(`${setupSource}\n${line}\n`), {
      message: /setup must install no tool/,
    });
  });
}

// Given the setup script, when read, then it has no tool installation.
test("setup script has no tool installation command", () => {
  assert.doesNotMatch(
    setupSource,
    /\b(apt-get|apt|rustup|npm|pip|go install|sudo|curl|wget)\b/,
  );
});

// Given a new gate tool, when setup coverage runs, then it needs an inventory entry.
test("setup inventory covers every required gate tool", () => {
  const source = readFileSync(gate, "utf8");
  const required = source.match(/for tool in ([\s\S]*?); do\n  require_tool/);
  assert.ok(required, "gate must declare required tools");
  assert.deepEqual(
    required[1].replaceAll("\\", "").trim().split(/\s+/).sort(),
    [...tools].sort(),
  );
  const requiredTargets = source.match(/for target in ([^;]+); do/);
  assert.ok(requiredTargets, "gate must declare required targets");
  assert.deepEqual(
    requiredTargets[1].trim().split(/\s+/).sort(),
    [...targets].sort(),
  );
});

// Given only the workspace fetch, when checked, then the independent crate is named.
test("setup rejects a missing independent lockfile fetch", () => {
  const workspaceOnly = setupSource.replace(
    /while IFS= read -r -d '' lock; do[\s\S]*?done < <\(git ls-files -z '\*Cargo\.lock'\)/,
    "cargo fetch --locked --manifest-path ./Cargo.toml",
  );
  assert.notEqual(workspaceOnly, setupSource);
  assert.throws(() => checkSetup(workspaceOnly), {
    message: "setup must fetch python/pyo3/Cargo.toml",
  });
});

// Lists what a wheel workflow lacks: each job with "maturin build" stages the licence files in the
// same step before the build, checks its wheels after the build and before the upload, and the
// source package job does not stage them.
function wheelLicenceProblems(text) {
  const lines = text.split("\n");
  const problems = [];
  const jobStarts = [];
  let inJobs = false;
  lines.forEach((line, index) => {
    if (line === "jobs:") inJobs = true;
    else if (inJobs && /^  [a-z][\w-]*:\s*$/.test(line)) jobStarts.push(index);
  });
  jobStarts.forEach((start, j) => {
    const job = lines.slice(start, j + 1 < jobStarts.length ? jobStarts[j + 1] : lines.length);
    const name = job[0].trim().slice(0, -1);
    const stepStarts = job.flatMap((line, index) => (/^      - /.test(line) ? [index] : []));
    const steps = stepStarts.map((s, k) =>
      job.slice(s, k + 1 < stepStarts.length ? stepStarts[k + 1] : job.length),
    );
    const hasLine = (step, needle) => step.findIndex((line) => line.includes(needle));
    const stepIndex = (needle) => steps.findIndex((step) => hasLine(step, needle) >= 0);
    if (stepIndex("maturin sdist") >= 0 && stepIndex("stage_licences.sh") >= 0) {
      problems.push(`${name}: the source package job must not stage the licence files`);
    }
    const build = stepIndex("maturin build");
    if (build < 0) return;
    const stageLine = hasLine(steps[build], "stage_licences.sh");
    const buildLine = hasLine(steps[build], "maturin build");
    if (stageLine < 0 || stageLine > buildLine || !steps[build][stageLine].includes("bash tools/python/stage_licences.sh")) {
      problems.push(`${name}: the step with maturin build does not stage the licence files first`);
    }
    const check = stepIndex("check_wheel_licences.py");
    const upload = stepIndex("upload-artifact");
    if (check < build || (upload >= 0 && check > upload)) {
      problems.push(`${name}: the wheels are not checked after the build and before the upload`);
    }
  });
  return problems;
}

const wheelsWorkflow = new URL("./wheels.yml", import.meta.url);
const wheelsText = readFileSync(wheelsWorkflow, "utf8");

test("wheel jobs stage the licence files and check their wheels", () => {
  assert.deepEqual(wheelLicenceProblems(wheelsText), []);
});

test("a changed wheels workflow without the staging call is refused", () => {
  const changed = wheelsText.replace(/^.*bash tools\/python\/stage_licences\.sh\n/m, "");
  assert.notEqual(changed, wheelsText);
  assert.notDeepEqual(wheelLicenceProblems(changed), []);
});

test("a changed wheels workflow without the wheel check is refused", () => {
  const changed = wheelsText.replace(/^.*check_wheel_licences\.py wheelhouse.*\n/gm, "");
  assert.notEqual(changed, wheelsText);
  assert.notDeepEqual(wheelLicenceProblems(changed), []);
});
