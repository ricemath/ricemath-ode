"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a module of src/lib.rs, has the keys below, a `read:` value for each citation,
the routes O, X and P each with a test file, and a fixture `<file> <function> [<method>]` that
has rows in that file. Each public item (`pub fn`, `pub const fn`, `pub const`) at the start
of a line of a spec module is in the `items` list of that spec, and each function of the
fixture file is the fixture key of a spec. A spec has status `implemented` exactly when all
its items exist (a part is an error), and then its test files exist.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
KEYS = ["name", "module", "status", "row", "items", "signatures", "summary", "fixture", "formula",
        "range_note", "citations", "validation", "types"]
READ = {"direct", "via", "none"}
ITEM = re.compile(r"^pub (?:const fn|fn|const) (\w+)", re.MULTILINE)


def fixture_keys(name: str) -> set[tuple[str, str]] | None:
    """Return the (function, method) pairs of a fixture file, or None when it is missing."""
    path = ROOT / "tests" / "fixtures" / name
    if not path.is_file():
        return None
    rows = [line.split("\t") for line in path.read_text(encoding="utf-8").splitlines()
            if not line.startswith("#")]
    return {(r[0], r[1]) for r in rows[1:]}


def check_spec(spec: pathlib.Path, lib: str, owner: dict, keys_used: set) -> list[str]:
    """Return the faults of one spec file."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = spec.relative_to(ROOT)
    missing = [k for k in KEYS if k not in top]
    if missing:
        return [f"{where}: missing keys {missing}"]
    errors = []
    name, mod, status = top["name"], top["module"], top["status"]
    path = ROOT / "src" / f"{mod}.rs"
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if not path.is_file() or f"mod {mod};" not in lib:
        return [*errors, f"{where}: src/{mod}.rs missing or not a module of src/lib.rs"]
    present = set(ITEM.findall(path.read_text(encoding="utf-8")))
    listed = [f.strip() for f in top["items"].strip("[]").split(",") if f.strip()]
    for f in listed:
        if f in owner:
            errors.append(f"{where}: {f} is also in {owner[f]}")
        owner[f] = (where, mod)
        if f"pub fn {f}" not in text and f"pub const {f}" not in text \
                and f"pub const fn {f}" not in text:
            errors.append(f"{where}: signatures do not name {f}")
    parts = top["fixture"].split()
    keys = fixture_keys(parts[0]) if parts else None
    if keys is None or len(parts) not in (2, 3):
        errors.append(f"{where}: fixture must be '<file> <function> [<method>]' of a present file")
    else:
        want = (parts[1], parts[2] if len(parts) == 3 else "-")
        if want not in keys:
            errors.append(f"{where}: fixture {want} has no rows in {parts[0]}")
        keys_used.add(parts[1])
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    errors += check_sources(where, text)
    return errors + check_status(where, status, mod, [f in present for f in listed], tests)


def check_sources(where: pathlib.Path, text: str) -> list[str]:
    """Return the faults of the citations and the validation routes of a spec."""
    errors = []
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    vias = re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)
    if len(vias) != len(re.findall(r"^\s+via:", text, re.MULTILINE)):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    return errors


def check_status(where: pathlib.Path, status: str, mod: str, exist: list[bool],
                 tests: list[str]) -> list[str]:
    """Return the faults of the status of a spec against the items that exist."""
    if status not in ("planned", "implemented"):
        return [f"{where}: status must be planned or implemented"]
    if any(exist) and not all(exist):
        return [f"{where}: only some of the items exist in src/{mod}.rs"]
    if all(exist) != (status == "implemented"):
        return [f"{where}: status {status}, but the items of src/{mod}.rs exist: {all(exist)}"]
    if status == "implemented":
        return [f"{where}: test file {t} missing" for t in set(tests) if not (ROOT / t).is_file()]
    return []


def main() -> None:
    """Check every spec; print the faults and exit 1, or print a summary."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    owner: dict = {}
    keys_used: set = set()
    errors = []
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        errors += check_spec(spec, lib, owner, keys_used)
    modules = {mod for _, mod in owner.values()}
    for mod in sorted(modules):
        for item in ITEM.findall((ROOT / "src" / f"{mod}.rs").read_text(encoding="utf-8")):
            if item not in owner:
                errors.append(f"src/{mod}.rs: pub item {item} is in no spec")
    functions = {f for f, _ in fixture_keys("cases.tsv") or set()}
    errors += [f"tests/fixtures: function {f} is the fixture key of no spec"
               for f in sorted(functions - keys_used)
               if f not in owner and f != "solve_with"]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    done = sum(1 for spec in specs if "status: implemented" in spec.read_text(encoding="utf-8"))
    print(f"check_specs: {len(specs)} specs ({done} implemented), {len(owner)} items, "
          "all consistent")


if __name__ == "__main__":
    main()
