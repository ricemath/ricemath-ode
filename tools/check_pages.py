"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Run: python3 -I tools/check_pages.py [--self-test]
"""

import re
import sys
from pathlib import Path

MARK = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-ode/blob/main/"
_ITEMS = (
    "Rust=README.md|Go=go/README.md|Python=python/README.md|"
    "JavaScript and TypeScript=wasm/js/README.md|C=docs/c-api.md|R=r/README.md|"
    "Perl=docs/perl.md|Java=java/README.md|Ada=docs/ada.md|"
    "Kotlin=kotlin/README.md|Fortran=fortran/README.md|COBOL=cobol/README.md|"
    "MATLAB and Octave=docs/matlab.md|C# and .NET=csharp/README.md|"
    "Excel=docs/excel.md|PHP=php/README.md|Swift=swift/README.md|Visual Basic=vb/README.md"
)
_PAIRS = [i.split("=") for i in _ITEMS.split("|")]
LANGS = "**Languages:** " + " | ".join(
    f"[{n}]({BASE}{p})" for n, p in _PAIRS
)
_LIC = BASE + "LICENSE-"
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({_LIC}MIT) "
    f"or the [Apache Licence 2.0]({_LIC}APACHE), at your option.\n\n" + MARK
)
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture")
BANNED += ("route O", "route X", "not yet published", "names no overlap")
TECH = "## Technical notes"
STRICT_PAGES = ("csharp/README.md",)  # pages checked against every function of functions.md
PREP = "<!-- package: in preparation -->"  # page of a package not yet written
SOURCE_PAGES = ("functions.md", "under-construction.md")
HEAD = re.compile(r"^#{2,4}\s+`?([A-Za-z_][A-Za-z0-9_]*)`?(?:\(\))?\s*$")
REGISTRY_ABSENT = re.compile(
    r"\b(?:not on|not yet on|not in)\b[^\n]*\b(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def crate_functions(lib_text: str) -> set[str]:
    """Return the lowercase names that src/lib.rs re-exports with `pub use`."""
    names: set[str] = set()
    for item in re.findall(r"^pub use [^;]*;", lib_text, re.MULTILINE | re.DOTALL):
        words = re.findall(r"[A-Za-z_][A-Za-z0-9_]*", re.sub(r"\b[a-z_0-9]+::", "", item))
        names.update(w for w in words if w[0].islower() and w not in ("pub", "use", "crate"))
    return names


def heading_functions(text: str) -> set[str]:
    """Return the function names in the ### headings of functions.md."""
    names: set[str] = set()
    for m in re.finditer(r"^###\s+(.+)$", text, re.MULTILINE):
        names.update(re.findall(r"`?([a-z][a-z0-9_]*)`?", m.group(1)))
    return names


def sections(text: str) -> dict[str, list[str]]:
    """Map the normalised header name to the bodies of its sections."""
    out: dict[str, list[str]] = {}
    cur: str | None = None
    body: list[str] = []
    for line in [*text.splitlines(), "## end"]:
        if not line.startswith("#"):
            body.append(line)
            continue
        if cur is not None:
            out.setdefault(cur, []).append("\n".join(body))
        m = HEAD.match(line)
        cur, body = (norm(m.group(1)) if m else ""), []
    return out


def plain(body: str) -> str | None:
    """Return the 'In plain words' paragraph of a section, or None."""
    m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
    return " ".join(m.group(1).split()) if m else None


def plain_map(text: str, funcs: set[str]) -> dict[str, str | None]:
    """Map each documented function (normalised) to its plain-words paragraph."""
    keys = {norm(f) for f in funcs}
    out: dict[str, str | None] = {}
    for key, bodies in sections(text).items():
        k = key if key in keys else key[3:] if key.startswith("new") else ""
        if k in keys:
            out[k] = plain(bodies[0])
    return out


def check_functions(text: str, funcs: set[str]) -> list[str]:
    """Check that each function has a header and a plain-words paragraph."""
    errs: list[str] = []
    found = plain_map(text, funcs)
    for f in sorted(funcs):
        if norm(f) not in found:
            errs.append(f"no ### header for {f}")
        elif not found[norm(f)]:
            errs.append(f"no 'In plain words' paragraph for {f}")
    return errs


def check_functions_on_page(text: str, funcs: set[str], ref: dict[str, str | None]) -> list[str]:
    """Check the functions that a language page documents or leaves out."""
    errs: list[str] = []
    words = re.split(r"[,\s]+", " ".join(re.findall(r"Not in this language:([^\n]*)", text)))
    left = {norm(w) for w in words if w}
    mine = plain_map(text, funcs)
    for f in sorted(funcs):
        k = norm(f)
        if k not in mine and k not in left:
            errs.append(f"function {f} has no section and no 'Not in this language' line")
        elif k in mine and k in ref and mine[k] != ref[k]:
            errs.append(f"the 'In plain words' paragraph of {f} differs from functions.md")
    return errs


def check_page(name: str, text: str, funcs: set[str], ref: dict[str, str | None]) -> list[str]:
    """Return the faults of one page. A page without the user-page line is not checked."""
    if MARK not in text:
        return []
    errs: list[str] = []
    base = Path(name).name
    if LANGS not in text:
        errs.append("the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append("the footer text is missing or changed")
    if base not in SOURCE_PAGES and "## Release notes" not in text:
        errs.append("## Release notes is missing")
    head = text.rsplit(TECH, 1)[0]
    errs.extend(f"banned text {word!r}" for word in BANNED if word in head)
    errs.extend(
        f"registry absence text in {name}: {line.strip()}"
        for line in head.splitlines()
        if not line.lstrip().startswith("|") and REGISTRY_ABSENT.search(line)
    )
    if base not in SOURCE_PAGES and PREP not in text:
        errs.extend(check_functions_on_page(text, funcs, ref))
    return errs


def run(root: Path) -> list[str]:
    """Check functions.md and every user page under root."""
    ftext = (root / "docs/pages/functions.md").read_text()
    funcs = crate_functions((root / "src/lib.rs").read_text())
    every = funcs | heading_functions(ftext)
    errs = [f"docs/pages/functions.md: {e}" for e in check_functions(ftext, funcs)]
    ref = plain_map(ftext, funcs)
    ref_all = plain_map(ftext, every)
    names = (
        "README.md", "java/README.md", "python/README.md", "wasm/js/README.md",
        "go/README.md", "r/README.md", "csharp/README.md",
        "fortran/README.md", "cobol/README.md", "kotlin/README.md", "php/README.md",
        "swift/README.md", "vb/README.md",
    )
    pages = [root / p for p in names]
    pages += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for p in pages:
        if p.is_file():
            strict = p.relative_to(root).as_posix() in STRICT_PAGES
            names = every if strict else funcs
            refs = ref_all if strict else ref
            found = check_page(p.name, p.read_text(), names, refs)
            errs.extend(f"{p.relative_to(root)}: {e}" for e in found)
    return errs


def self_test() -> None:
    """Check the checker: a good page passes and each fault is found."""
    funcs = {"rafter_length", "roof_pitch"}
    fn = (
        "# t\n\n## G\n\n### rafter_length\n\n**In plain words:** Cuts a rafter.\n\n"
        "**Inputs:** x\n\n### roof_pitch\n\n**In plain words:** Gives a pitch.\n"
    )
    assert check_functions(fn, funcs) == []
    no_header = fn.replace("### roof_pitch", "### other")
    assert any("roof_pitch" in e for e in check_functions(no_header, funcs))
    no_plain = fn.replace("**In plain words:** Gives a pitch.", "x")
    assert any("plain words" in e for e in check_functions(no_plain, funcs))
    ref = plain_map(fn, funcs)
    page = (
        f"# P\n{LANGS}\n\n## Docs\n\n### RafterLength\n\n**In plain words:** Cuts a rafter.\n\n"
        f"Not in this language: roof_pitch\n\n## Release notes\n\nNew.\n\n{FOOTER}\n"
    )

    def bad(text: str, word: str) -> bool:
        return any(word in e for e in check_page("P.md", text, funcs, ref))

    assert check_page("P.md", page, funcs, ref) == []
    assert check_page("P.md", page.replace(MARK, ""), funcs, ref) == []
    prep = f"# K\n{LANGS}\n\n{PREP}\n\n## Release notes\n\nNo release yet.\n\n{FOOTER}\n"
    assert not check_page("README.md", prep, funcs, ref)
    assert bad(prep.replace(PREP + "\n\n", ""), "no section")
    assert bad(page.replace("Not in this language: roof_pitch", ""), "roof_pitch")
    assert bad(page.replace("Cuts a rafter.", "Cuts a beam."), "differs")
    assert bad(page.replace("justanyone.com", "example.org"), "footer")
    assert bad(page.replace(LANGS, "**Languages:** none"), "Languages")
    assert bad(page.replace("## Release notes", "## News"), "Release notes")
    assert bad(page.replace("New.", "See PLAN.md."), "banned")
    assert bad(page.replace("New.", "The package is not on NuGet yet."), "P.md")
    assert not bad(page.replace("New.", "| x | not on PyPI yet |"), "P.md")
    assert not bad(page.replace(FOOTER, f"{TECH}\n\nPLAN.md\n\n{FOOTER}"), "banned")
    assert not bad(page.replace("RafterLength", "NewRafterLength"), "RafterLength")
    lib = "pub mod a;\npub use x::{Foo, bar_baz,\n    qux};\npub use y::run;\npub const V: u8 = 1;"
    assert crate_functions(lib) == {"bar_baz", "qux", "run"}
    heads = "### a_b\n\n### `c_d`\n\n### e, f_g\n\n## Not\n\n#### H x\n"
    assert heading_functions(heads) == {"a_b", "c_d", "e", "f_g"}
    print("check_pages self-test: ok")


def main() -> int:
    """Run the self-test or the check of the repository."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    problems = run(Path(__file__).resolve().parent.parent)
    for p in problems:
        print("check_pages:", p, file=sys.stderr)
    print("check_pages:", "failed" if problems else "ok")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
