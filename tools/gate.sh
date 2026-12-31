#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export RICEMATH_REPO_TESTS=1

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    if [ "$target" = "$1" ]; then return; fi
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in qemu-aarch64 aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove \
  python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier R Rscript fpm cobc; do
  require_tool "$tool"
done
command -v gfortran >/dev/null 2>&1 || command -v x86_64-conda-linux-gnu-gfortran >/dev/null 2>&1 || fail "required tool gfortran is not installed"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is not installed"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
# Keep test caches in caller-owned build storage.
export XDG_CACHE_HOME="$PWD/target/gate-cache"
export GOLANGCI_LINT_CACHE="$XDG_CACHE_HOME/golangci"
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "basics: files, one version, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "NOTICE carries the licence texts of the compiled crates, and the copies match the root"
python3 -I tools/third_party_notices.py --check
python3 -I -c 'import filecmp, shutil, sys
for copy, root in (("go/NOTICE", "NOTICE"), ("python/licenses/LICENSE-MIT", "LICENSE-MIT"),
                   ("python/licenses/LICENSE-APACHE", "LICENSE-APACHE")):
    if not filecmp.cmp(root, copy, shallow=False):
        sys.exit(f"NOTICE copies: {copy} differs from {root}")
shutil.copyfile("NOTICE", "python/licenses/NOTICE")
'

step "workflow actions are pinned by full commit hash"
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]-]*uses: ]]; then
      if [[ ! "$line" =~ ^[[:space:]-]*uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[[:xdigit:]]{40}[[:space:]]+\#[[:space:]]+[^[:space:]].*$ ]]; then
        fail "workflow action must use a full commit hash and tag: $workflow: $line"
      fi
    fi
  done < "$workflow"
done

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins; Python version is the crate version"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "wheels workflow: before-script-linux changes the directory only in a subshell"
python3 -I tools/check_before_script_cd.py --self-test
python3 -I tools/check_before_script_cd.py

step "npm workflow: tag npm-v*, publish only on a tag in environment npm, dry run on manual run, pins"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "action pins: no nonexistent publish pin, sha pins are 40 lowercase hex"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import pathlib
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit(f"release files: {message}")


try:
    metadata = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))
    citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
except (OSError, ValueError) as error:
    sys.exit(f"release files: {error}")

# Read the seed's scalar CFF fields without a YAML dependency.
fields = {}
for line in citation.splitlines():
    match = re.fullmatch(r"([a-z][a-z-]*):\s*(.*?)\s*", line)
    if match:
        key, value = match.groups()
        require(key not in fields, f"duplicate CFF field {key}")
        fields[key] = value
require(fields.get("cff-version") == "1.2.0", "CFF version must be 1.2.0")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CFF license differs")
title = fields.get("title", "")
if title.startswith('"') and title.endswith('"'):
    title = title[1:-1]
require(bool(title), "CFF title is missing")
for line in citation.splitlines():
    match = re.match(r"\s*(?:-\s*)?(orcid|doi|date-released):\s*(.*)$", line)
    if match:
        require(match[2].strip() == '""', f"CFF {match[1]} must be empty")
require(isinstance(metadata, dict), "Zenodo metadata must be an object")
require(metadata.get("title") == title, "titles differ")
require(metadata.get("license") == "MIT OR Apache-2.0", "Zenodo license differs")
for key in ("doi", "publication_date"):
    require(metadata.get(key) == "", f"Zenodo {key} must be empty")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), "Zenodo creators are missing")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "",
            "Zenodo creator orcid must be empty")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import fnmatch
import os
import subprocess
import sys
import tarfile
import tempfile

# Extra paths of the Cargo.toml key include that a test reads (none).
EXTRA = ()
FILES = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
         "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
         "CITATION.cff")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    sys.exit(f"crates.io package: {message}")


try:
    root = os.getcwd()
    num_core_patch = ["--config", f"patch.crates-io.ricemath-core.path='{root}/vendor/generated/num-core'"]
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline", *num_core_patch],
                         capture_output=True, text=True, check=False)
except OSError as error:
    fail(f"cannot run cargo: {error}")
if run.returncode != 0:
    fail(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    allowed = (path in FILES or path.startswith(("src/", "tests/", "examples/", "benches/"))
               or any(fnmatch.fnmatchcase(path, pattern) for pattern in EXTRA))
    if not allowed:
        fail(f"path {path} is not allowed in the package")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path {path} is not in the package")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: unpack it and run its tests with no python3, node or git"
python3 -I - <<'PY'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

LINKED = ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar")
STUBBED = ("python3", "node", "git")


def fail(message):
    sys.exit(f"package test: {message}")


def run(command, **kwargs):
    return subprocess.run(command, capture_output=True, text=True, check=False, **kwargs)


root = os.getcwd()
target = os.path.join(root, "target", "package-test")
for old in glob.glob(os.path.join(root, "target", "package", "ricemath-ode-*.crate")):
    os.remove(old)
num_core_patch = ["--config", f"patch.crates-io.ricemath-core.path='{root}/vendor/generated/num-core'"]
packed = run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", *num_core_patch])
if packed.returncode != 0:
    fail(f"cargo package failed: {packed.stderr.strip()}")
crates = glob.glob(os.path.join(root, "target", "package", "ricemath-ode-*.crate"))
if len(crates) != 1:
    fail(f"expected exactly one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="ode-package-test-")
try:
    unpacked = os.path.join(work, "unpacked")
    bin_dir = os.path.join(work, "bin")
    os.makedirs(unpacked)
    os.makedirs(bin_dir)
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(unpacked, filter="data")
    folders = glob.glob(os.path.join(unpacked, "ricemath-ode-*"))
    if len(folders) != 1:
        fail("the .crate file does not hold exactly one folder")
    for name in LINKED:
        found = shutil.which(name)
        if found is None:
            fail(f"tool {name} is not on the PATH of the gate")
        os.symlink(found, os.path.join(bin_dir, name))
    for name in STUBBED:
        path = os.path.join(bin_dir, name)
        with open(path, "w", encoding="utf-8") as stub:
            stub.write(f"#!/bin/sh\necho '{name} is not available in the package test' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bin_dir
    env["CARGO_TARGET_DIR"] = target
    # The file times in a .crate are fixed, so cargo would reuse a test program built in an older
    # temporary folder, with that folder baked into CARGO_MANIFEST_DIR. Drop the old build first.
    cleaned = run(["cargo", "clean", "--offline", "-p", "ricemath-ode", *num_core_patch], cwd=folders[0], env=env)
    if cleaned.returncode != 0:
        fail(f"cargo clean failed: {cleaned.stderr.strip()}")
    test = run(["cargo", "test", "--offline", *num_core_patch], cwd=folders[0], env=env)
    if test.returncode != 0:
        print(test.stdout)
        print(test.stderr)
        fail(f"cargo test in the unpacked package failed (exit {test.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        fail("no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public item is in a spec, each spec names a module (standard-library check)"
python3 -I tools/check_specs.py

step "user text: no plan rows, no task names in pages, spec citations or doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "user pages have plain words, footer and no banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "sources and methods register of the public functions"
python3 -I tools/bibliography.py --check
python3 -I tests/bibliography/run.py

step "public functions have required rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=""
if [ -d capi ]; then C_FILES=$(find capi -name '*.c' | sort); fi
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_DIRS=""
for d in wasm js tools; do if [ -d "$d" ]; then JS_DIRS="$JS_DIRS $d"; fi; done
JS_FILES=$(find $JS_DIRS \( -name '*.js' -o -name '*.mjs' \) | sort)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else for f in $JS_FILES; do node --check "$f"; done; fi
if [ -d wasm/js ] && [ -n "$(find wasm/js -name '*.js')" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  echo "old Python name prefix: rename to pyrmath" >&2
  exit 1
fi

step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "SIMD: optional feature and forced scalar bits"
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "ARM64 SIMD: clippy and batch bits under NEON"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --all-targets -- -D warnings
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "Python: every public name has a complete type (pyright --verifytypes)"
command -v pyright >/dev/null 2>&1 || fail "pyright is missing: install it to check the Python types (the step is not skipped)"
types_out=$(PYTHONPATH=python pyright --verifytypes pyrmathode --ignoreexternal 2>&1) || { printf '%s\n' "$types_out"; fail "pyright --verifytypes reports an incomplete type"; }
printf '%s\n' "$types_out" | grep -q 'Type completeness score: 100%' || { printf '%s\n' "$types_out"; fail "pyright --verifytypes completeness is below 100 percent"; }

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-ode-capi
mkdir -p target/capi

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_ode_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "R: build and install the package (r/), testthat: fixture replay and error tests"
bash tools/r_check.sh

step "Fortran: fpm build and test (fortran/), fixture replay, error tests, example"
bash tools/fortran_check.sh

step "COBOL: build and run all tests of cobol/ (cobc against the C library)"
bash tools/cobol_check.sh

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-ode-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_ode_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_ode_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_ode_capi -lm -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { marker = 1; next }
     marker && /^```text$/ { block = 1; marker = 0; next }
     block && /^```$/ { exit }
     block { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "C library: parts list (SBOM) and pkg-config file of the C archive"
SBOM_DIR=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-ode-capi "$SBOM_DIR/capi.cdx.json"
test -s "$SBOM_DIR/capi.cdx.json"
PC_DIR=$(mktemp -d)
mkdir -p "$PC_DIR/include" "$PC_DIR/lib"
cp capi/include/*.h "$PC_DIR/include/"
cp target/release/libricemath_ode_capi.so "$PC_DIR/lib/"
python3 -I tools/c_pkg_config.py "$PC_DIR" ricemath_ode_capi
PKG_CONFIG_PATH="$PC_DIR/lib/pkgconfig" pkg-config --cflags --libs ricemath_ode_capi
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(PKG_CONFIG_PATH="$PC_DIR/lib/pkgconfig" pkg-config --cflags --libs ricemath_ode_capi) -o "$PC_DIR/example"
LD_LIBRARY_PATH="$PC_DIR/lib" "$PC_DIR/example" > "$PC_DIR/example.actual"
diff -u target/capi/example.expected "$PC_DIR/example.actual"

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath RICEMATH_REPO_TESTS=1
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for file in tests/fixtures/* go/testdata/fixtures/*; do
  source="tests/fixtures/${file##*/}"
  copy="go/testdata/fixtures/${file##*/}"
  cmp -s "$source" "$copy" || fail "fixture files differ: $source and $copy"
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
mkdir -p "$XDG_CACHE_HOME"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
(
  tmp=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$tmp"' EXIT
  git archive --format=tar -o "$tmp/module.tar" HEAD go
  tar -xf "$tmp/module.tar" -C "$tmp"
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/ode
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
step "Ada: gate regression tests"
node --input-type=module - <<'ADA_TESTS'
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";
const gate = readFileSync("tools/gate.sh", "utf8");
const checks = gate.split("# BEGIN ADA CHECKS\n")[1].split("# END ADA CHECKS")[0];
const skipped = "SKIPPED" + ": ";
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "gprls"];
function run({ missing = [], failure = "", artifact = false, noAunit = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), "ode-ada-gate-"));
  try {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, "ada"));
    if (artifact) writeFileSync(join(root, "ada", "unexpected.o"), "");
    for (const name of ["find", "cat"]) symlinkSync(`/usr/bin/${name}`, join(bin, name));
    for (const tool of tools) {
      if (!missing.includes(tool)) {
        writeFileSync(join(bin, tool), `#!/bin/bash\necho "RUN: ${tool} $*"\n[ "${tool}" != "$FAILURE" ]\n`, { mode: 0o755 });
      }
    }
    mkdirSync(join(root, "target/ada"), { recursive: true });
    if (!missing.includes("gprbuild")) {
      writeFileSync(join(bin, "gprbuild"), `#!/bin/bash\necho "RUN: gprbuild $*"\n[ "gprbuild" != "$FAILURE" ] || exit 1\nif [ "$RICEMATH_ODE_ADA_TESTS" = true ]; then printf '#!/bin/bash\\necho "RUN: AUnit"\\necho "Total Tests Run:   3"\\n[ "$FAILURE" != AUnit ]\\n' > "$RICEMATH_ODE_ADA_OBJ/test_runner"; chmod +x "$RICEMATH_ODE_ADA_OBJ/test_runner"; fi\n`, { mode: 0o755 });
    }
    if (noAunit) writeFileSync(join(bin, "gprls"), "#!/bin/bash\nexit 1\n", { mode: 0o755 });
    for (const name of ["rm", "mkdir", "tee", "grep", "chmod"]) symlinkSync(`/usr/bin/${name}`, join(bin, name));
    return spawnSync("/bin/bash", ["-c", checks], {
      cwd: root,
      env: { PATH: bin, FAILURE: failure },
      encoding: "utf8",
      timeout: 30000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
for (const [label, options, skips, fails, message] of [
  ["no tools", { missing: tools }, [], true, /the Ada tests need gprbuild/],
  ["no AUnit project", { noAunit: true }, [], true, /the Ada tests need AUnit/],
  ["all tools", {}, [], false],
  ["no gprbuild", { missing: ["gprbuild"] }, [], true, /the Ada tests need gprbuild/],
  ["artifact", { artifact: true }, [], true],
  ...[...tools.slice(0, 4), "AUnit"].map((failure) => [failure, { failure }, [], true]),
]) {
  test(`Given ${label}, when Ada checks run, then skips and status agree`, () => {
    const result = run(options);
    assert.ifError(result.error);
    assert.equal(result.status !== 0, fails, result.stdout + result.stderr);
    if (options.artifact) assert.match(result.stderr, /the Ada build left a file under ada/);
    else if (message) assert.match(result.stderr, message);
    else if (fails) assert.ok(result.stdout.includes(`RUN: ${options.failure}`));
    else {
      assert.deepEqual(result.stdout.match(new RegExp(skipped + ".+", "g")) ?? [], skips.map((name) => skipped + name));
      for (const tool of [...tools.slice(0, 4), "AUnit"].filter((name) => !skips.includes(name))) assert.ok(result.stdout.includes(`RUN: ${tool}`));
      assert.match(result.stdout, /Total Tests Run: +3/);
    }
  });
}
ADA_TESTS
(
# BEGIN ADA CHECKS
set -euo pipefail
for gpr_dir in /usr/share/gpr /usr/local/share/gpr "${HOME:-/nonexistent}/.local/share/gpr"; do
  GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}$gpr_dir"
done
export GPR_PROJECT_PATH
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
ada_skip() { printf '%s: %s\n' SKIPPED "$1"; }
export RICEMATH_ODE_ADA_OBJ="$PWD/target/ada"
GNATCHECK_BIN="${HOME:-/nonexistent}/.local/opt/gnatcheck/gate-bin"
if [ -d "$GNATCHECK_BIN" ]; then PATH="$GNATCHECK_BIN:$PATH"; export PATH; fi
step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -j2 -P ada/ricemath_ode.gpr -p -q
else ada_skip gprbuild; fi
step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  RICEMATH_ODE_ADA_TESTS=true gnatformat --check -P ada/ricemath_ode.gpr
else ada_skip gnatformat; fi
step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  gnatcheck_status=0
  gnatcheck -P ada/ricemath_ode.gpr -rules -from="$PWD/ada/gnatcheck.rules" || gnatcheck_status=$?
  if [ "$gnatcheck_status" -ne 0 ]; then
    for gnatcheck_out in "$RICEMATH_ODE_ADA_OBJ"/lib/gnatcheck.out "$RICEMATH_ODE_ADA_OBJ"/gnatcheck.out; do
      if [ -f "$gnatcheck_out" ]; then cat "$gnatcheck_out"; fi
    done
    fail "gnatcheck exited with status $gnatcheck_status"
  fi
else ada_skip gnatcheck; fi
step "Ada: gnatprove level 2, silver, on the SPARK units"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_ode.gpr --level=2 --mode=silver --warnings=error -q
else ada_skip gnatprove; fi
step "Ada: AUnit tests for Float and Long_Float"
command -v gprbuild >/dev/null 2>&1 || fail "the Ada tests need gprbuild, which is not installed"
TESTS_OBJ="$PWD/target/ada-tests"
rm -rf "$TESTS_OBJ"
mkdir -p "$TESTS_OBJ" "$TESTS_OBJ/bin" "$TESTS_OBJ/lib" "$RICEMATH_ODE_ADA_OBJ"
cat > "$TESTS_OBJ/tests.gpr" <<'ADA_PROJECT'
with "aunit";
project Tests extends "../../ada/ricemath_ode.gpr" is
end Tests;
ADA_PROJECT
RICEMATH_ODE_ADA_OBJ="$TESTS_OBJ" RICEMATH_ODE_ADA_TESTS=true gprls -P "$TESTS_OBJ/tests.gpr" >/dev/null 2>&1 || fail "the Ada tests need AUnit (aunit.gpr was not found on GPR_PROJECT_PATH)"
RICEMATH_ODE_ADA_OBJ="$TESTS_OBJ" RICEMATH_ODE_ADA_TESTS=true gprbuild -j2 -P "$TESTS_OBJ/tests.gpr" -p -q
"$TESTS_OBJ/test_runner" | tee "$TESTS_OBJ/run.txt"
grep -Eq 'Total Tests Run: *[1-9]' "$TESTS_OBJ/run.txt" || fail "the Ada test run did not report a count of tests"
step "Ada: the build left no file under ada/"
test -z "$(find ada -type f \( -name '*.o' -o -name '*.ali' -o -name '*.bexch' -o -name '*.a' -o -name 'b__*' \) -print -quit)" || fail "the Ada build left a file under ada/"
# END ADA CHECKS
)

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
WASM_TARGET=wasm32-unknown-unknown
cargo build --offline --locked $J --release --target "$WASM_TARGET" -p ricemath-ode-wasm
mkdir -p target/wasm
cp "target/$WASM_TARGET/release/ricemath_ode_wasm.wasm" target/wasm/ode.wasm
node wasm/tests/check-types.mjs target/wasm/ode.wasm
cargo run --offline --locked $J --quiet -p ricemath-ode-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ode.wasm target/wasm/fixture_results.tsv
RICEMATH_ODE_WASM="$PWD/target/wasm/ode.wasm" node --test wasm/tests/stiff.mjs

step "SVERIF: wasm callback failures preserve the thrown error"
node --input-type=module - target/wasm/ode.wasm <<'JS'
import assert from 'node:assert/strict';
import { load } from './wasm/js/ode.js';
import { readFileSync } from 'node:fs';
const module = await load(readFileSync(process.argv[2]));
for (const api of [module.f64, module.f32]) {
  const failure = new Error('SVERIF callback failure');
  const fail = () => { throw failure; };
  const rhs = (_t, io) => { io[2] = -io[1]; };
  const options = [1e-3, 1e-6, 0, Infinity, 100000];
  for (const call of [
    () => api.solve(0, fail, 0, 1, ...options, 1, [1]),
    () => api.solveEvent(0, rhs, fail, 0, 1, ...options, 1, [1]),
    () => api.rosenbrock23(rhs, fail, 0, 1, ...options, 1, [1]),
  ]) {
    assert.throws(call, (error) => error === failure);
    // A failed callback must release the instance for the next independent call.
    assert.equal(api.workLen(4, 1), 6);
  }
}
console.log('SVERIF: f/g/jac throws preserved in both precisions; instance reusable');
JS

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ode.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marker = 1; next }
     marker && /^```text$/ { block = 1; marker = 0; next }
     block && /^```$/ { exit }
     block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "WebAssembly: README of the npm package, example and links"
node --test wasm/tests/readme.mjs

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 module pyrmathode._native_pyo3 (own Cargo.lock), clippy, build and error tests"
# python/pyo3 is outside the root workspace: its own lock file, lint tables and format check.
PYO3=(--offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3)
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy "${PYO3[@]}" --all-targets -- -D warnings
cargo build "${PYO3[@]}" --release
cargo build --offline --locked $J --release -p ricemath-ode-capi
mkdir -p target/pyo3/module/pyrmathode
cp target/pyo3/release/lib_native_pyo3.so target/pyo3/module/pyrmathode/_native_pyo3.abi3.so
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ODE_LIB="$PWD/target/release/libricemath_ode_capi.so" RICEMATH_ODE_PYO3_DIR="$PWD/target/pyo3/module" python3 -m pytest -q -p no:cacheprovider --durations=3 python/tests/test_pyo3_errors.py

step "Python: first-steps notebook is up to date and its stored outputs agree with the package"
python3 -I tools/gen_notebook.py --check
python3 -I tools/check_notebook.py

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-ode-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ODE_LIB="$PWD/target/release/libricemath_ode_capi.so" RICEMATH_ODE_RESULTS="$PWD/target/python/fixture_results.tsv" RICEMATH_ODE_PYO3_DIR="$PWD/target/pyo3/module" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: maturin wheel (pyo3 module and ctypes layer), install and replay through pyo3"
bash tools/python_wheel.sh

step "Python: keep.rs lists every C function; free-threaded build check; source package install without a C library"
python3 -I tools/gen_keep.py --check
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --no-default-features --features free-threaded
python3 -I -c 'import pathlib, shutil; p = pathlib.Path("target/sdist"); shutil.rmtree(p, ignore_errors=True); p.mkdir(parents=True)'
(cd python && maturin sdist --out ../target/sdist)
python3 -I - target/sdist <<'PY'
import pathlib
import sys
import tarfile

(archive,) = pathlib.Path(sys.argv[1]).glob("pyrmathode-*.tar.gz")
with tarfile.open(archive) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
for forbidden in (".so", ".dylib", ".dll", ".a", ".lib", ".pyd"):
    assert not [n for n in names if n.endswith(forbidden)], (forbidden, names)
for crate in ("src", "capi/src", "python/pyo3/src"):
    assert any(n.startswith(crate + "/") and n.endswith(".rs") for n in names), crate
for need in ("Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE",
             "licenses/LICENSE-MIT", "licenses/LICENSE-APACHE", "python/pyo3/src/keep.rs"):
    assert need in names, need
PY
SDIST_START=$SECONDS
bash tools/python/sdist_install_check.sh target/sdist target/python/fixture_results.tsv
test $((SECONDS - SDIST_START)) -lt 120 || fail "the source package check took 2 minutes or more"

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
  case "$f" in
    *.pm)
      if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
        printf '%s\n' "$out"; exit 1
      fi
      if printf '%s\n' "$out" | grep -E '\*\*\* (ERROR|WARNING)'; then exit 1; fi
      ;;
  esac
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Reject unnamed or unexplained suppressions.
for f in $PERL_FILES; do
  awk '/##[[:space:]]*no[[:space:]]+critic/ &&
       $0 !~ /## no critic \([A-Za-z][A-Za-z0-9_]*::[A-Za-z0-9_:]+(, *[A-Za-z][A-Za-z0-9_]*::[A-Za-z0-9_:]+)*\) -- [^[:space:]]/ {
         print FILENAME ":" FNR ": lint exception requires named policies and a reason"; bad = 1
       }
       END { exit bad }' "$f"
done
perlcritic --profile perl/.perlcriticrc $PERL_FILES

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-ode-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-ode-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_ODE_LIB="$PWD/target/release/libricemath_ode_capi.so" RICEMATH_ODE_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone tarball smoke test outside the repository"
PERL_REPO=$PWD
PERL_TMP_A=$(mktemp -d)
PERL_TMP_B=$(mktemp -d)
cp -R perl/. "$PERL_TMP_A/"
(cd "$PERL_TMP_A" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_TMP_A/Math-RiceMath-Ode-v0.1.2.tar.gz" -C "$PERL_TMP_B"
(cd "$PERL_TMP_B/Math-RiceMath-Ode-v0.1.2" && perl Makefile.PL && RICEMATH_ODE_LIB="$PERL_REPO/target/release/libricemath_ode_capi.so" make test)

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for f in $(find matlab -name '*.m' | sort); do
  awk '/mh:ignore_style/ && $0 !~ /mh:ignore_style -- [^[:space:]]/ { bad=1 }
       /pragma Justify/ && $0 !~ /pragma Justify\([^,]+, *"[^"]+", *"[^"[:space:]][^"]*"\);/ { bad=1 }
       END { if (bad) print FILENAME ": lint exception requires a reason"; exit bad }' "$f"
done
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- --ci; then "$tool" --single --ci matlab/
  else "$tool" --single --brief matlab/; fi
done
step "MATLAB: MEX gateway C lint"
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
OCTAVE_INC=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$OCTAVE_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$OCTAVE_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC -I"$OCTAVE_INC" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-ode-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ode_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_ode_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-ode-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ODE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
# Reject unnamed or unexplained suppressions.
while IFS= read -r f; do
  awk '/eslint-disable/ &&
       $0 !~ /\/\/ eslint-disable-next-line [@A-Za-z][@A-Za-z0-9_\/-]* -- [^[:space:]]/ {
         print FILENAME ":" FNR ": lint exception requires a named rule and a reason"; bad = 1
       }
       END { exit bad }' "$f"
done < <(find excel -type f \( -name '*.ts' -o -name '*.js' -o -name '*.mjs' \) | sort)
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: excel/manifest.xml is not present"; fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_ODE_WASM="$PWD/target/wasm/ode.wasm" RICEMATH_ODE_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi

step "Java: release 22, strict lint, replay, callbacks, four threads, and user example"
for tool in javac java javadoc; do require_tool "$tool"; done
cargo build --offline --locked $J --release -p ricemath-ode-capi
mkdir -p target/java/classes target/java/javadoc
javac --release 22 -parameters -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/ode/*.java java/src/test/java/com/ricemath/ode/*.java
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java/javadoc java/src/main/java/com/ricemath/ode/*.java
cargo run --offline --locked $J --quiet -p ricemath-ode-wasm --example fixture_results > target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib="$PWD/target/release/libricemath_ode_capi.so" -cp target/java/classes com.ricemath.ode.BindingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib="$PWD/target/release/libricemath_ode_capi.so" -cp target/java/classes com.ricemath.ode.ReplayTest target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib="$PWD/target/release/libricemath_ode_capi.so" -cp target/java/classes com.ricemath.ode.BehaviorTest
java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib="$PWD/target/release/libricemath_ode_capi.so" -cp target/java/classes com.ricemath.ode.Dop853Test
java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib="$PWD/target/release/libricemath_ode_capi.so" -cp target/java/classes com.ricemath.ode.StiffTest
java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib="$PWD/target/release/libricemath_ode_capi.so" -cp target/java/classes com.ricemath.ode.DaeTest
java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib="$PWD/target/release/libricemath_ode_capi.so" -cp target/java/classes com.ricemath.ode.PageTest
java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib="$PWD/target/release/libricemath_ode_capi.so" -cp target/java/classes com.ricemath.ode.LoaderTest

step "Java: jar with the native library, replay from the jar, pom and maven.yml checks"
require_tool jar
python3 -I java/tools/check_maven.py
case "$(uname -s)" in Linux) JAVA_OS=linux ;; Darwin) JAVA_OS=macos ;; *) JAVA_OS=windows ;; esac
case "$(uname -m)" in x86_64|amd64) JAVA_ARCH=x86_64 ;; *) JAVA_ARCH=aarch64 ;; esac
JAVA_LIB=libricemath_ode_capi.so
[ "$JAVA_OS" = macos ] && JAVA_LIB=libricemath_ode_capi.dylib
[ "$JAVA_OS" = windows ] && JAVA_LIB=ricemath_ode_capi.dll
mkdir -p "target/java/jar-classes" "target/java/jar-stage/native/$JAVA_OS-$JAVA_ARCH" target/java/jar-tests
javac --release 22 -parameters -Xlint:all -Werror -d target/java/jar-classes java/src/main/java/com/ricemath/ode/*.java
cp "target/release/$JAVA_LIB" "target/java/jar-stage/native/$JAVA_OS-$JAVA_ARCH/$JAVA_LIB"
jar --create --file target/java/ricemath-ode.jar -C target/java/jar-classes . -C target/java/jar-stage native
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-ode.jar -d target/java/jar-tests java/src/test/java/com/ricemath/ode/*.java
# No library property, no environment variable and no library path: the loader must use the jar.
env -u RICEMATH_ODE_LIB java --enable-native-access=ALL-UNNAMED -cp target/java/ricemath-ode.jar:target/java/jar-tests com.ricemath.ode.BindingTest
env -u RICEMATH_ODE_LIB java --enable-native-access=ALL-UNNAMED -cp target/java/ricemath-ode.jar:target/java/jar-tests com.ricemath.ode.ReplayTest target/java/fixture_results.tsv

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-ode-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
# --color never: a colored native-static-libs line glues a reset sequence onto -lsynchronization and the link fails.
NATIVE=$(cargo rustc --color never --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-ode-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
# Static libgcc: the shared XLL otherwise imports libgcc_s_seh-1.dll, which Wine does not
# search for, and LoadLibrary then fails with module-not-found (126).
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "target/$XLL_TARGET/release/libricemath_ode_capi.a" $NATIVE -o target/xll/ricemath_ode.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "target/$XLL_TARGET/release/libricemath_ode_capi.a" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-ode-wasm --example fixture_results > target/xll/fixture_results.tsv
XLL_START=$SECONDS
# LoadLibraryW in the Windows harness needs Windows directory separators.
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe 'target\xll\ricemath_ode.xll' target/xll/fixture_results.tsv tests/fixtures
echo "XLL: wine harness $((SECONDS - XLL_START)) seconds"


step "C#: build with no package source, format check, replay, errors, callbacks, four threads"
require_tool dotnet
cargo build --offline --locked $J --release -p ricemath-ode-capi
mkdir -p target/csharp/empty-feed
for proj in csharp/src/RiceMath.Ode.csproj csharp/tests/RiceMath.Ode.Tests.csproj; do
  dotnet restore "$proj" --source target/csharp/empty-feed
  dotnet build "$proj" --no-restore -warnaserror
  dotnet format "$proj" --verify-no-changes --no-restore
done
cargo run --offline --locked $J --quiet -p ricemath-ode-wasm --example fixture_results > target/csharp/fixture_results.tsv
RICEMATH_ODE_LIB="$PWD/target/release/libricemath_ode_capi.so" dotnet target/csharp/bin/RiceMath.Ode.Tests/debug/RiceMath.Ode.Tests.dll target/csharp/fixture_results.tsv capi/include/ricemath_ode.h csharp/README.md
step "C#: pack the package, check it, and replay the fixtures from the package"
bash csharp/pack.sh
if git ls-files csharp | grep -E '(^|/)(obj|bin)/'; then fail "files of an obj or bin folder are tracked"; fi
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
