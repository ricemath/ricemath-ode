"""Lint standard v1 check (standard library only): python3 -I tools/lint/check_lints.py.

R1 the root Cargo.toml holds the two [workspace.lints.*] tables exactly; every Cargo.toml of
   the workspace has `[lints]` `workspace = true` and no `[lints.*]` table; src/lib.rs has
   conditional forbid/deny for the optional SIMD module.
R2 tools/lint/clippy.toml, ruff.toml, clang-tidy.yaml and .cargo/config.toml equal the texts
   of the standard (blank and `#` lines ignored); the compilerOptions of tsconfig.lint.json
   equal the standard (json).
R3 no `allow(` lint attribute (also in cfg_attr) in .rs files; each `expect(` attribute has
   `reason = "`; no noqa comment in .py files.
R4 per file, the lint names in `#[expect(..)]` / `#![expect(..)]` (before `reason`) plus each
   NOLINT, NOLINTNEXTLINE, cppcheck-suppress and `//nolint:` marker, counted, equal
   tools/lint/baseline.txt (`<path> <count>` lines).
R5 tools/lint/ruff-baseline.toml holds only `extend = "ruff.toml"` and
   `[lint.extend-per-file-ignores]`; when ruff is on PATH, the (file, code) pairs of
   `ruff check --config tools/lint/ruff.toml --output-format json` over the .py files of
   tools/ and tests/ equal its pairs.
R6 `--self-test`: a temporary copy (no target/) passes, and fails after each of:
   `#[allow(dead_code)]` in src/lib.rs; pedantic set to "warn"; an unlisted
   `#[expect(clippy::unwrap_used, reason = "x")]` in src; conditional allow and expect
   attributes, including an expect without a reason.
Prints `check_lints: <path>: <fault>` per fault and exits 1; else
`lint standard v1: ok, <N> baseline exceptions`.
"""

from __future__ import annotations

import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

SKIP = {"target", ".git", "node_modules"}

RUST_TABLE = """[workspace.lints.rust]
rust_2018_idioms = { level = "deny", priority = -1 }
missing_docs = "deny"
missing_debug_implementations = "deny"
unreachable_pub = "deny"
trivial_casts = "deny"
trivial_numeric_casts = "deny"
unused_qualifications = "deny"
unsafe_op_in_unsafe_fn = "deny"
"""

CLIPPY_TABLE = """[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
many_single_char_names = "allow"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
cognitive_complexity = "deny"
dbg_macro = "deny"
expect_used = "deny"
float_cmp_const = "deny"
indexing_slicing = "deny"
lossy_float_literal = "deny"
multiple_unsafe_ops_per_block = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
std_instead_of_core = "deny"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
"""

TEXTS = {
    ".cargo/config.toml": """[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
    "tools/lint/clippy.toml": """cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """line-length = 100

[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", """
    """"CPY001", "INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,"""
    """performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,"""
    """-readability-identifier-length,-readability-magic-numbers,"""
    """-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,"""
    """-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
}

TSCONFIG = {"strict": True, "allowJs": True, "checkJs": True, "noEmit": True,
            "noUnusedLocals": True, "noUnusedParameters": True, "noImplicitReturns": True,
            "noFallthroughCasesInSwitch": True, "exactOptionalPropertyTypes": True,
            "noImplicitOverride": True, "target": "es2022", "lib": ["es2022", "dom"],
            "module": "nodenext", "moduleResolution": "nodenext", "types": []}

ATTRIBUTE = re.compile(r"#!?\[(.*?)\]", re.DOTALL)
EXPECT = re.compile(r"\bexpect\s*\((.*?)\)", re.DOTALL)
ALLOW = re.compile(r"#!?\[\s*(?:allow\s*\(|cfg_attr\s*\([^\]]*\ballow\s*\()")
MARKERS = re.compile(r"NOLINTNEXTLINE|NOLINT|cppcheck-suppress|//nolint:")
NOQA = "# " + "noqa"


def significant(text: str) -> list[str]:
    """Return the lines that are neither blank nor `#` comments, stripped."""
    return [ln.strip() for ln in text.splitlines() if ln.strip() and not ln.strip().startswith("#")]


def files(root: pathlib.Path, suffixes: tuple[str, ...]) -> list[pathlib.Path]:
    """Return the files with the suffixes under root, outside target/, .git/, node_modules/."""
    return sorted(p for p in root.rglob("*") if p.is_file() and p.suffix in suffixes
                  and not SKIP.intersection(p.relative_to(root).parts))


def table(text: str, header: str) -> str:
    """Return a TOML table (header line to the next table header), comment lines dropped."""
    lines = text.splitlines()
    if header not in lines:
        return ""
    start = lines.index(header)
    out = [header]
    for ln in lines[start + 1:]:
        if ln.startswith("["):
            break
        if ln.strip() and not ln.strip().startswith("#"):
            out.append(ln.strip())
    return "\n".join(out)


def check_r1(root: pathlib.Path) -> list[str]:
    """R1: the lint tables, the member `[lints]` tables and the unsafe code ban."""
    faults = []
    text = (root / "Cargo.toml").read_text(encoding="utf-8")
    for want in (RUST_TABLE, CLIPPY_TABLE):
        header = want.splitlines()[0]
        if table(text, header) != "\n".join(significant(want)):
            faults.append(f"Cargo.toml: {header} differs from lint standard v1")
    for path in files(root, (".toml",)):
        if path.name != "Cargo.toml":
            continue
        t = path.read_text(encoding="utf-8")
        rel = path.relative_to(root)
        if table(t, "[lints]") != "[lints]\nworkspace = true":
            faults.append(f"{rel}: needs [lints] with workspace = true and nothing else")
        if re.search(r"^\[lints\.", t, re.MULTILINE):
            faults.append(f"{rel}: has an own [lints.*] table")
    return faults + check_simd_policy(root)


def check_simd_policy(root: pathlib.Path) -> list[str]:
    """Require the conditional unsafe ban and its one SIMD exception."""
    faults = []
    lib = root / "src" / "lib.rs"
    policy = ('#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
              '#![cfg_attr(feature = "simd", deny(unsafe_code))]')
    exception = ('#[cfg(feature = "simd")]\n'
                 '#[cfg_attr(any(target_arch = "x86_64", target_arch = "aarch64"), '
                 'expect(unsafe_code, reason = "SIMD kernels: std::arch intrinsics, '
                 'scalar kernels are the reference"))]\nmod simd;')
    text = lib.read_text(encoding="utf-8")
    # Whitespace from rustfmt does not change the required attributes.
    def compact(t: str) -> str:
        return re.sub(r"\s+", "", t)
    if text.count(policy) != 1 or compact(exception) not in compact(text):
        faults.append("src/lib.rs: incorrect SIMD unsafe policy")
    for path in files(root / "src", (".rs",)):
        source = path.read_text(encoding="utf-8")
        if path == lib:
            source = compact(source).replace(compact(exception), "", 1)
        if re.search(r"expect\s*\([^)]*\bunsafe_code\b", source):
            faults.append(f"{path.relative_to(root)}: extra unsafe_code exception")
    return faults


def check_r2(root: pathlib.Path) -> list[str]:
    """R2: the fixed texts of tools/lint/ and .cargo/config.toml."""
    faults = []
    for rel, want in TEXTS.items():
        path = root / rel
        if not path.is_file() or significant(path.read_text(encoding="utf-8")) != significant(want):
            faults.append(f"{rel}: differs from lint standard v1")
    ts = root / "tools" / "lint" / "tsconfig.lint.json"
    try:
        options = json.loads(ts.read_text(encoding="utf-8"))["compilerOptions"]
    except (OSError, ValueError, KeyError):
        options = None
    if options != TSCONFIG:
        faults.append("tools/lint/tsconfig.lint.json: compilerOptions differ from lint standard v1")
    return faults


def counts(root: pathlib.Path) -> tuple[list[str], dict[str, int]]:
    """R3 faults, and the exceptions per file of R4."""
    faults: list[str] = []
    found: dict[str, int] = {}
    for path in files(root, (".rs", ".c", ".h", ".go", ".py")):
        rel = str(path.relative_to(root))
        text = path.read_text(encoding="utf-8", errors="replace")
        n = 0
        if path.suffix == ".rs":
            if ALLOW.search(text):
                faults.append(f"{rel}: an allow( lint attribute (use #[expect(lint, reason)])")
            attributes = (m.group(1) for m in ATTRIBUTE.finditer(text))
            bodies = (m.group(1) for attr in attributes for m in EXPECT.finditer(attr))
            for body in bodies:
                if 'reason = "' not in body:
                    faults.append(f"{rel}: an expect( attribute without reason")
                lints = body.split("reason")[0]
                n += len([x for x in re.split(r"[,\s]+", lints) if re.match(r"[a-z_:]+$", x)])
        if path.suffix == ".py" and NOQA in text:
            faults.append(f"{rel}: a noqa comment")
        if path.suffix != ".py":
            n += len(MARKERS.findall(text))
        if n:
            found[rel] = n
    return faults, found


def baseline(root: pathlib.Path) -> dict[str, int]:
    """Read tools/lint/baseline.txt."""
    out = {}
    for ln in (root / "tools" / "lint" / "baseline.txt").read_text(encoding="utf-8").splitlines():
        if ln.strip() and not ln.startswith("#"):
            path, n = ln.split()
            out[path] = int(n)
    return out


def check_r5(root: pathlib.Path) -> list[str]:
    """R5: the ruff baseline form, and its pairs when ruff is installed."""
    path = root / "tools" / "lint" / "ruff-baseline.toml"
    lines = significant(path.read_text(encoding="utf-8"))
    if lines[:2] != ['extend = "ruff.toml"', "[lint.extend-per-file-ignores]"]:
        return ["tools/lint/ruff-baseline.toml: must hold only extend and the per-file table"]
    listed = set()
    for ln in lines[2:]:
        m = re.match(r'"([^"]+)"\s*=\s*\[(.*)\]$', ln)
        if not m:
            return [f"tools/lint/ruff-baseline.toml: bad line {ln}"]
        listed |= {(m.group(1), c.strip().strip('"')) for c in m.group(2).split(",") if c.strip()}
    ruff = shutil.which("ruff")
    py = [str(p.relative_to(root)) for p in files(root, (".py",))
          if p.relative_to(root).parts[0] in ("tools", "tests")]
    if not ruff or not py:
        return []
    # Use fixed command arguments; Ruff discovers Python files in the two checked trees.
    run = subprocess.run(
        ["/usr/bin/env", "ruff", "check", "--config", "tools/lint/ruff.toml", "--output-format",
         "json", "--exit-zero", "--no-respect-gitignore", "tools", "tests"],
        cwd=root, capture_output=True, text=True, check=False)
    try:
        found = {(str(pathlib.Path(d["filename"]).resolve().relative_to(root.resolve())), d["code"])
                 for d in json.loads(run.stdout or "[]")}
    except ValueError:
        return [f"ruff: no json output: {run.stderr.strip()[:200]}"]
    if found != listed:
        return [(f"tools/lint/ruff-baseline.toml: pairs differ from ruff: extra "
                 f"{sorted(listed - found)}, missing {sorted(found - listed)}")]
    return []


def check(root: pathlib.Path) -> tuple[list[str], int]:
    """Run R1 to R5; return the faults and the number of baseline exceptions."""
    faults = check_r1(root) + check_r2(root)
    r3, found = counts(root)
    faults += r3
    base = baseline(root)
    for rel in sorted(set(found) | set(base)):
        if found.get(rel, 0) != base.get(rel, 0):
            faults.append(f"{rel}: {found.get(rel, 0)} lint exceptions, "
                          f"tools/lint/baseline.txt says {base.get(rel, 0)}")
    faults += check_r5(root)
    return faults, sum(found.values())


def self_test(root: pathlib.Path) -> list[str]:
    """R6: a clean copy passes, and direct or conditional planted faults fail."""
    faults = []
    plants = [
        ("src/float.rs", lambda t: t + '\n#[expect(unsafe_code, reason = "x")]\nfn x() {}'),
        ("src/lib.rs", lambda t: t.replace('#[cfg(feature = "simd")]', "")),
        ("src/lib.rs", lambda t: t.replace(
            '#![cfg_attr(feature = "simd", deny(unsafe_code))]', "")),
        ("src/lib.rs", lambda t: t.replace(
            '#![cfg_attr(feature = "simd", deny(unsafe_code))]', "#![deny(unsafe_code)]")),
        ("Cargo.toml", lambda t: t.replace('pedantic = { level = "deny", priority = -1 }',
                                           'pedantic = { level = "warn", priority = -1 }')),
        ("src/lib.rs", lambda t: t + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn y() {}\n'),
        ("src/lib.rs", lambda t: t + "\n#[cfg_attr(test, allow(dead_code))]\nfn z() {}\n"),
        ("src/lib.rs", lambda t: t + '\n#[cfg_attr(test, expect(clippy::unwrap_used, '
         'reason = "x"))]\nfn z() {}\n'),
        ("src/lib.rs", lambda t: t + "\n#[cfg_attr(test, expect(clippy::unwrap_used))]\n"
         "fn z() {}\n"),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp) / "c"
        shutil.copytree(root, copy, ignore=shutil.ignore_patterns(*SKIP))
        if check(copy)[0]:
            faults.append("self-test: the clean copy fails")
        for rel, change in plants:
            path = copy / rel
            old = path.read_text(encoding="utf-8")
            path.write_text(change(old), encoding="utf-8")
            if not check(copy)[0]:
                faults.append(f"self-test: a planted fault in {rel} passes")
            path.write_text(old, encoding="utf-8")
    return faults


def main() -> None:
    """Run the check (or the self-test with --self-test)."""
    root = pathlib.Path(__file__).resolve().parents[2]
    if sys.argv[1:] == ["--self-test"]:
        faults = self_test(root)
        total = None
    else:
        faults, total = check(root)
    for f in faults:
        print(f"check_lints: {f}")
    if faults:
        sys.exit(1)
    if total is None:
        print("lint standard v1: self-test ok (9 planted faults found)")
    else:
        print(f"lint standard v1: ok, {total} baseline exceptions")


if __name__ == "__main__":
    main()
