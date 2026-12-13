#!/usr/bin/env python3
"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Run: python3 -I tools/check_pages.py [--self-test]
"""
import re
import sys
from pathlib import Path

MARK = "<!-- user-page -->"
LANGS = (
    "**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)"
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.\n\n"
    + MARK
)
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap")
TECH = "## Technical notes"
SOURCE_PAGES = ("functions.md", "under-construction.md")
HEAD = re.compile(r"^#{2,4}\s+`?([A-Za-z_][A-Za-z0-9_]*)`?(?:\(\))?\s*$")


def norm(name):
    return name.replace("_", "").lower()


def crate_functions(lib_text):
    """Root re-exports of lowercase names (functions) from `pub use` items of src/lib.rs."""
    names = set()
    for item in re.findall(r"^pub use [^;]*;", lib_text, re.M | re.S):
        for word in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", re.sub(r"\b[a-z_0-9]+::", "", item)):
            if word[0].islower() and word not in ("pub", "use", "crate"):
                names.add(word)
    return names


def sections(text):
    """Map normalised header name -> list of section bodies (text up to the next header)."""
    out, cur, body = {}, None, []
    for line in text.splitlines() + ["## end"]:
        m = HEAD.match(line)
        if line.startswith("#"):
            if cur is not None:
                out.setdefault(cur, []).append("\n".join(body))
            cur, body = (norm(m.group(1)) if m else ""), []
        else:
            body.append(line)
    return out


def plain(body):
    m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", body, re.S)
    return " ".join(m.group(1).split()) if m else None


def plain_map(text, funcs):
    keys = {norm(f): f for f in funcs}
    out = {}
    for key, bodies in sections(text).items():
        k = key if key in keys else (key[3:] if key.startswith("new") and key[3:] in keys else None)
        if k:
            out[k] = plain(bodies[0])
    return out


def check_functions(text, funcs):
    errs, found = [], plain_map(text, funcs)
    for f in sorted(funcs):
        if norm(f) not in found:
            errs.append(f"no ### header for {f}")
        elif not found[norm(f)]:
            errs.append(f"no 'In plain words' paragraph for {f}")
    return errs


def check_page(name, text, funcs, ref):
    """Return the faults of one page. A page without the user-page line is not checked."""
    if MARK not in text:
        return []
    errs, base = [], Path(name).name
    if LANGS not in text:
        errs.append("the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append("the footer text is missing or changed")
    if base not in SOURCE_PAGES and "## Release notes" not in text:
        errs.append("## Release notes is missing")
    head = text.rsplit(TECH, 1)[0] if TECH in text else text
    for word in (b for b in BANNED if b in head):
        errs.append(f"banned text {word!r}")
    if base in SOURCE_PAGES:
        return errs
    left = {norm(f) for f in re.findall(r"Not in this language:\s*([^\n]*)", text)
            for f in re.split(r"[,\s]+", f.replace("`", "")) if f}
    mine = plain_map(text, funcs)
    for f in sorted(funcs):
        k = norm(f)
        if k not in mine:
            if k not in left:
                errs.append(f"function {f} has no section and no 'Not in this language' line")
        elif mine[k] != ref.get(k):
            errs.append(f"the 'In plain words' paragraph of {f} differs from functions.md")
    return errs


def run(root):
    funcs = crate_functions((root / "src/lib.rs").read_text())
    fpath = root / "docs/pages/functions.md"
    ftext = fpath.read_text()
    errs = [f"docs/pages/functions.md: {e}" for e in check_functions(ftext, funcs)]
    ref = plain_map(ftext, funcs)
    pages = [root / p for p in ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")]
    pages += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for p in pages:
        if p.is_file():
            errs += [f"{p.relative_to(root)}: {e}" for e in check_page(p.name, p.read_text(), funcs, ref)]
    return errs


def self_test():
    funcs = {"rafter_length", "roof_pitch"}
    fn = "# t\n\n## G\n\n### rafter_length\n\n**In plain words:** Cuts a rafter.\n\n**Inputs:** x\n\n### roof_pitch\n\n**In plain words:** Gives a pitch.\n"
    assert check_functions(fn, funcs) == []
    assert any("roof_pitch" in e for e in check_functions(fn.replace("### roof_pitch", "### other"), funcs))
    assert any("plain words" in e for e in check_functions(fn.replace("**In plain words:** Gives a pitch.", "x"), funcs))
    ref = plain_map(fn, funcs)
    page = ("# P\n" + LANGS + "\n\n## Docs\n\n### RafterLength\n\n**In plain words:** Cuts a rafter.\n\n"
            "Not in this language: roof_pitch\n\n## Release notes\n\nNew.\n\n" + FOOTER + "\n")
    def bad(text, word):
        return any(word in e for e in check_page("P.md", text, funcs, ref))
    assert check_page("P.md", page, funcs, ref) == []
    assert check_page("P.md", page.replace(MARK, ""), funcs, ref) == []
    assert bad(page.replace("Not in this language: roof_pitch", ""), "roof_pitch")
    assert bad(page.replace("Cuts a rafter.", "Cuts a beam."), "differs")
    assert bad(page.replace("justanyone.com", "example.org"), "footer")
    assert bad(page.replace(LANGS, "**Languages:** none"), "Languages")
    assert bad(page.replace("## Release notes", "## News"), "Release notes")
    assert bad(page.replace("New.", "See PLAN.md."), "banned")
    assert not bad(page.replace(FOOTER, "## Technical notes\n\nPLAN.md\n\n" + FOOTER), "banned")
    assert not bad(page.replace("RafterLength", "NewRafterLength"), "RafterLength")
    lib = "pub mod a;\npub use x::{Foo, bar_baz,\n    qux};\npub use y::run;\npub const VERSION: u8 = 1;"
    assert crate_functions(lib) == {"bar_baz", "qux", "run"}
    print("check_pages self-test: ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    problems = run(Path(__file__).resolve().parent.parent)
    for p in problems:
        print("check_pages:", p, file=sys.stderr)
    if problems:
        sys.exit(1)
    print("check_pages: ok")
