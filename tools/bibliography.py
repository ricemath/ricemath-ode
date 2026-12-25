"""Register of sources and methods of every public function (standard library only).

Run `python3 -I tools/bibliography.py --check` to find faults and `--write` to make the generated
files from docs/bibliography/works.toml and docs/bibliography/functions.toml. `--gaps` prints the
incomplete functions as `name<TAB>reason`. The form is in docs/bibliography/README.md.
"""

from __future__ import annotations

import pathlib
import re
import sys
import tomllib

KINDS = (
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
)
ROLES = ("formula", "algorithm", "constants", "range", "see-also")
READS = ("direct", "via", "none")
RANK = {"none": 0, "via": 1, "direct": 2}
PAID = "only a paid standard; closed by the owner's decision of 2026-12-25"
BIB_TYPE = {"paper": "article", "book": "book", "report": "techreport"}
READ_WORDS = {
    "direct": "read by the authors of this library",
    "via": "taken from another work that was read",
    "none": "no one has read it for this library yet",
}
FN_RE = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
TYPE_RE = re.compile(r"^pub (?:struct|enum|trait) (\w+)")


def slug(heading: str) -> str:
    """Return the anchor of a heading in the form of GitHub pages."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def impl_type(line: str) -> str | None:
    """Return the type of an inherent `impl` header line, or None for a trait impl."""
    rest = line[4:].lstrip()
    if rest.startswith("<"):
        depth = 0
        for i, ch in enumerate(rest):
            depth += ch == "<"
            depth -= ch == ">"
            if depth == 0:
                rest = rest[i + 1 :].lstrip()
                break
    head = rest.split("{")[0]
    if " for " in head:
        return None
    m = re.match(r"(\w+)", rest)
    return m.group(1) if m else None


def scan_src(root: pathlib.Path) -> dict[str, tuple[str, int, str]]:
    """Map each public function name to (file relative to root, line index, module)."""
    found: dict[str, tuple[str, int, str]] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        lines = path.read_text().splitlines()
        rel = path.relative_to(root).as_posix()
        pub_types = {m.group(1) for ln in lines if (m := TYPE_RE.match(ln))}
        owner: str | None = None
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith("impl"):
                owner = impl_type(line)
            elif line and not line[0].isspace() and line[0] not in "}/#)":
                owner = None
            m = FN_RE.match(line)
            if not m:
                continue
            if m.group(1) == "":
                name = m.group(2)
            elif len(m.group(1)) == 4 and owner in pub_types:
                name = f"{owner}::{m.group(2)}"
            else:
                continue
            found[name] = (rel, i, path.stem)
    return found


class Register:
    """The two register files, the gap lists and the source scan of one root."""

    def __init__(self, root: pathlib.Path) -> None:
        """Read the register files and scan src/ under `root`."""
        self.root = root
        bib = root / "docs/bibliography"
        self.works = tomllib.loads((bib / "works.toml").read_text())
        self.funcs = tomllib.loads((bib / "functions.toml").read_text())
        self.first = self.names(bib / "first-gaps.txt")
        self.gaps = self.names(root / "docs/missing-citations.txt")
        self.src = scan_src(root)

    @staticmethod
    def names(path: pathlib.Path) -> dict[str, str]:
        """Read `name<TAB>reason` lines (the reason is optional)."""
        out: dict[str, str] = {}
        if path.exists():
            for line in path.read_text().splitlines():
                if line.strip():
                    name, _, reason = line.partition("\t")
                    out[name] = reason
        return out

    def entry(self, name: str) -> dict | None:
        """Return the entry of a function: its own, or the `Type::*` entry."""
        if name in self.funcs:
            return self.funcs[name]
        if "::" in name:
            return self.funcs.get(name.split("::", 1)[0] + "::*")
        return None

    def headings(self, method: str) -> str | None:
        """Return the section text of a `docs/methods/<m>.md#<anchor>` pointer, or None."""
        path, _, anchor = method.partition("#")
        file = self.root / path
        if not file.is_file():
            return None
        text = file.read_text()
        parts = re.split(r"^(#{1,6} .*)$", text, flags=re.MULTILINE)
        for i in range(1, len(parts), 2):
            if slug(parts[i].lstrip("# ")) == anchor:
                return parts[i + 1]
        return None

    def reason(self, name: str, seen: tuple[str, ...] = ()) -> str | None:
        """Return why a function is not complete, or None when it is complete."""
        e = self.entry(name)
        if e is None:
            return "next part"
        kind = e.get("kind")
        if kind == "same-as":
            return self.same_as_reason(e, name, seen)
        if kind in ("definition", "derived"):
            word = "Definition" if kind == "definition" else "Derivation"
            text = self.headings(e.get("method", "")) or ""
            if re.search(rf"\*\*{word}\b", text):
                return None
            return f"the section has no {word.lower()}"
        return self.ref_reason(e.get("refs", []), kind)

    def same_as_reason(self, e: dict, name: str, seen: tuple[str, ...]) -> str | None:
        """Return why a same-as entry is not complete, or None."""
        target = e.get("of", "")
        if target in seen or target not in self.funcs:
            return "same-as target is missing"
        why = self.reason(target, (*seen, name))
        return None if why is None else f"same as {target}, which is not complete"

    def ref_reason(self, refs: list[dict], kind: str | None) -> str | None:
        """Return why the refs do not complete a function of this kind, or None."""
        need = ("constants",) if kind == "constants" else ("formula", "algorithm")
        for r in refs:
            has_loc = r.get("locator") not in ("", "missing", None)
            if r.get("read") in ("direct", "via") and has_loc and r.get("role") in need:
                return None
        kinds = [self.works.get(str(r.get("work")), {}).get("kind") for r in refs]
        if refs and all(k == "standard" for k in kinds):
            return PAID
        if not refs:
            return "no source named"
        return "source not read: " + ", ".join(r.get("work", "?") for r in refs)

    def work_read(self, key: str) -> int:
        """Return the best read rank of a work over all refs."""
        best = 0
        for e in self.funcs.values():
            for r in e.get("refs", []):
                if r.get("work") == key:
                    best = max(best, RANK.get(r.get("read"), 0))
        return best


def check(reg: Register) -> list[str]:
    """Return the faults of the register, each with the name and what to write."""
    errs = [
        f'{n}: no entry; write ["{n}"] in docs/bibliography/functions.toml '
        "or add the name to docs/missing-citations.txt"
        for n in reg.src
        if reg.entry(n) is None and n not in reg.gaps
    ]
    errs += check_entries(reg)
    errs += check_gaps(reg)
    errs += check_specs(reg)
    return errs


def check_entries(reg: Register) -> list[str]:
    """Return the faults of the entries of functions.toml."""
    errs: list[str] = []
    for name, e in reg.funcs.items():
        base = name.split("::", 1)[0]
        exists = name in reg.src or (
            name.endswith("::*") and any(n.startswith(base + "::") for n in reg.src)
        )
        if not exists:
            errs.append(f"{name}: this name does not exist in src/; remove the entry")
            continue
        kind = e.get("kind")
        if kind not in KINDS:
            errs.append(f"{name}: kind must be one of {', '.join(KINDS)}")
        if kind == "same-as":
            if e.get("of") not in reg.funcs:
                errs.append(
                    f"{name}: write `of` with the name of the plain function that has an entry"
                )
            if e.get("refs"):
                errs.append(f"{name}: a same-as entry has no refs; remove them")
        elif not e.get("method") or reg.headings(e["method"]) is None:
            errs.append(
                f"{name}: method heading missing; write the section "
                f"{e.get('method', 'docs/methods/<module>.md#<heading>')}"
            )
        for r in e.get("refs", []):
            check_ref(reg, name, r, errs)
    return errs


def check_gaps(reg: Register) -> list[str]:
    """Return the faults of the gap list against the entries and first-gaps.txt."""
    errs: list[str] = []
    for name in reg.gaps:
        if name not in reg.src and not any(
            k.startswith(name.split("::", 1)[0] + "::") for k in reg.src
        ):
            errs.append(f"{name}: gap name does not exist in src/; remove the line")
        if name not in reg.first:
            errs.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt; "
                "the list only gets shorter, write the entry that closes the gap"
            )
        if name in reg.src and reg.reason(name) is None:
            errs.append(
                f"{name}: complete but still in docs/missing-citations.txt; remove the line"
            )
    errs += [
        f"{n}: not complete ({reg.reason(n)}); add `{n}\\t<reason>` to docs/missing-citations.txt"
        for n in reg.src
        if reg.entry(n) is not None and reg.reason(n) and n not in reg.gaps
    ]
    return errs


def check_ref(reg: Register, name: str, r: dict, errs: list[str]) -> None:
    """Check one ref of a function entry."""
    if r.get("work") not in reg.works:
        errs.append(
            f"{name}: ref names work {r.get('work')!r} that is not in works.toml"
        )
    if r.get("read") not in READS:
        errs.append(f"{name}: ref read must be direct, via or none")
    if r.get("role") not in ROLES:
        errs.append(f"{name}: ref role must be one of {', '.join(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in reg.works:
        errs.append(
            f"{name}: read is via; write `via` with the key of the work that was read"
        )
    loc = r.get("locator")
    if r.get("read") in ("direct", "via") and loc in (None, "", "missing"):
        errs.append(f"{name}: a {r.get('read')} ref needs a locator that was read")
    if r.get("read") == "none" and loc != "missing":
        errs.append(f'{name}: a work that nobody read has locator "missing"')


def check_specs(reg: Register) -> list[str]:
    """Check that a spec citation with `work:` claims no more than the register."""
    errs: list[str] = []
    for path in sorted((reg.root / "spec").glob("*.yaml")):
        text = path.read_text()
        for block in re.split(r"^\s*- source:", text, flags=re.MULTILINE)[1:]:
            w = re.search(r"^\s*work:\s*(\S+)", block, re.MULTILINE)
            if not w:
                continue
            read = re.search(r"^\s*read:\s*(\w+)", block, re.MULTILINE)
            key = w.group(1).strip("\"'")
            if key not in reg.works:
                errs.append(f"{path.name}: citation work {key!r} is not in works.toml")
            elif read and RANK.get(read.group(1), 0) > reg.work_read(key):
                errs.append(
                    f"{path.name}: citation of {key} says read {read.group(1)}, "
                    "more than the register"
                )
    return errs


def author_text(w: dict) -> str:
    """Return the authors of a work in one line."""
    return "; ".join(w.get("authors", []))


def work_line(w: dict) -> str:
    """Return one plain citation line of a work."""
    parts = [
        author_text(w),
        f"({w['year']})" if "year" in w else "(no year)",
        w.get("title", ""),
    ]
    tail = [
        str(w[k])
        for k in ("container", "volume", "issue", "pages", "publisher")
        if k in w
    ]
    line = ". ".join(p.rstrip(".") for p in parts if p)
    if tail:
        line += ". " + ", ".join(tail)
    if "doi" in w:
        line += f". doi:{w['doi']}"
    return line + "."


def render_bib(reg: Register) -> str:
    """Return works.bib."""
    out = []
    for key, w in sorted(reg.works.items()):
        fields = [
            ("author", " and ".join(w.get("authors", []))),
            ("title", "{" + w.get("title", "") + "}"),
            ("year", w.get("year")),
            ("journal", w.get("container")),
            ("volume", w.get("volume")),
            ("number", w.get("issue")),
            ("pages", w.get("pages")),
            ("publisher", w.get("publisher")),
            ("doi", w.get("doi")),
            ("url", w.get("url")),
        ]
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields if v not in (None, ""))
        out.append(f"@{BIB_TYPE.get(w.get('kind'), 'misc')}{{{key},\n{body}\n}}\n")
    return "\n".join(out)


def counts(reg: Register) -> tuple[int, int, int]:
    """Return (public functions, complete, with an entry)."""
    names = list(reg.src)
    return (
        len(names),
        sum(1 for n in names if reg.reason(n) is None),
        sum(1 for n in names if reg.entry(n) is not None),
    )


def ref_words(reg: Register, r: dict) -> str:
    """Return one ref in plain words."""
    w = reg.works.get(str(r.get("work")), {})
    via = f" (via {r['via']})" if r.get("via") else ""
    return (
        f"{work_line(w)} Locator: {r.get('locator')}. Role: {r.get('role')}. "
        f"Read: {r.get('read')}{via}, {READ_WORDS.get(str(r.get('read')), '')}."
    )


def render_page(reg: Register) -> str:
    """Return docs/pages/bibliography.md."""
    total, done, with_entry = counts(reg)
    out = [
        "# Sources of the functions\n",
        (
            f"{total} public functions: {with_entry} have an entry, {done} are complete "
            "(their method is written out or traced to a source that was read).\n"
        ),
        "A work that nobody read is listed, but it does not close a gap.\n",
    ]
    for key, w in sorted(reg.works.items()):
        out.append(f"## {key}\n\n{work_line(w)} Checked: {w.get('checked', 'no')}.\n")
        users = [
            (n, r)
            for n, e in sorted(reg.funcs.items())
            for r in e.get("refs", [])
            if r.get("work") == key
        ]
        for n, r in users:
            out.append(
                f"- `{n}`: locator {r.get('locator')}, {READ_WORDS.get(str(r.get('read')), '')}."
            )
        out.append("")
    return "\n".join(out)


UNDERSCORE_RE = re.compile(r"[\w/]*_[\w/]*(?:\.\w+)*|\b[A-Z][a-z]+[A-Z]\w*")


def tick(line: str) -> str:
    """Put backticks round each name with an underscore, outside existing code spans."""
    parts = line.split("`")
    for i in range(0, len(parts), 2):
        parts[i] = UNDERSCORE_RE.sub(lambda m: f"`{m.group(0)}`", parts[i])
    return "`".join(parts)


def doc_block(reg: Register, name: str, indent: str) -> list[str]:
    """Return the `# References` doc lines of a function."""
    e = reg.entry(name) or {}
    lines = ["# References", ""]
    if e.get("kind") == "same-as":
        lines.append(f"Same method as `{e.get('of')}`; see its entry.")
    else:
        lines.append(f"- Method: `{e.get('method')}`.")
        lines.extend(f"- {ref_words(reg, r)}" for r in e.get("refs", []))
        if not e.get("refs"):
            lines.append(
                "- Defined or derived in the method section; no outside source."
            )
    if reg.reason(name):
        lines.append(f"- Gap: {reg.reason(name)}.")
    return [f"{indent}/// {tick(ln)}".rstrip() for ln in lines]


def rewrite_doc(reg: Register, lines: list[str], idx: int, name: str) -> None:
    """Put the `# References` block at the end of the doc comment of the function on line idx."""
    indent = lines[idx][: len(lines[idx]) - len(lines[idx].lstrip())]
    top = idx
    while top > 0 and lines[top - 1].strip().startswith("#["):
        top -= 1
    start = top
    while start > 0 and lines[start - 1].strip().startswith("///"):
        start -= 1
    doc = lines[start:top]
    if not doc:
        return
    cut = next(
        (j for j, ln in enumerate(doc) if ln.strip() == "/// # References"), len(doc)
    )
    doc = doc[:cut]
    while doc and doc[-1].strip() == "///":
        doc.pop()
    lines[start:top] = [*doc, f"{indent}///", *doc_block(reg, name, indent)]


def render_src(reg: Register) -> dict[str, str]:
    """Return the new text of each src file that has an entry."""
    by_file: dict[str, list[tuple[int, str]]] = {}
    for name, (rel, idx, _) in reg.src.items():
        if reg.entry(name) is not None:
            by_file.setdefault(rel, []).append((idx, name))
    out = {}
    for rel, items in by_file.items():
        lines = (reg.root / rel).read_text().splitlines()
        for idx, name in sorted(items, reverse=True):
            rewrite_doc(reg, lines, idx, name)
        out[rel] = "\n".join(lines) + "\n"
    return out


def sources_line(reg: Register, names: list[str]) -> str:
    """Return the Sources line of one functions.md section."""
    bits = []
    for n in names:
        e = reg.entry(n)
        if e is None:
            continue
        if e.get("kind") == "same-as":
            bits.append(f"`{n}` follows `{e.get('of')}`")
            continue
        works = sorted({r["work"] for r in e.get("refs", [])})
        why = reg.reason(n)
        state = "complete" if why is None else f"not complete yet ({why})"
        src = ", ".join(works) if works else "its own method section"
        bits.append(f"`{n}`: {src}; {state}")
    if not bits:
        return ""
    return "**Sources:** " + "; ".join(bits) + ". See [sources](bibliography.md)."


def render_functions_page(reg: Register) -> str | None:
    """Return docs/pages/functions.md with one Sources line in each section that has entries."""
    path = reg.root / "docs/pages/functions.md"
    if not path.exists():
        return None
    parts = re.split(r"^(### .*)$", path.read_text(), flags=re.MULTILINE)
    out = [parts[0]]
    for i in range(1, len(parts), 2):
        names = re.findall(r"`?([A-Za-z][A-Za-z0-9_:]*)`?", parts[i][4:])
        body: list[str] = []
        for ln in parts[i + 1].split("\n"):
            if ln.startswith("**Sources:**"):
                if body and body[-1] == "":
                    body.pop()
                continue
            body.append(ln)
        line = sources_line(reg, names)
        if line:
            at = next(
                (j for j, ln in enumerate(body) if ln.startswith("**Method:**")), None
            )
            if at is not None:
                body[at + 1 : at + 1] = ["", line]
        out += [parts[i], "\n".join(body)]
    return "".join(out)


def render_readme(reg: Register) -> str:
    """Return README.md with the one counts line."""
    total, done, with_entry = counts(reg)
    line = (
        f"Sources: {with_entry} of {total} public functions have a source entry and {done} are "
        "complete. See [the sources](docs/pages/bibliography.md)."
    )
    text = (reg.root / "README.md").read_text()
    mark = re.compile(r"<!-- bibliography -->.*?<!-- /bibliography -->", re.DOTALL)
    block = f"<!-- bibliography -->\n{line}\n<!-- /bibliography -->"
    if mark.search(text):
        return mark.sub(lambda _: block, text)
    at = text.rfind("\n---\n**[")
    if at >= 0:
        return text[:at].rstrip("\n") + "\n\n" + block + "\n" + text[at:]
    return text.rstrip("\n") + "\n\n" + block + "\n"


def outputs(reg: Register) -> dict[str, str]:
    """Return every generated file as path -> text."""
    out = {
        "docs/bibliography/works.bib": render_bib(reg),
        "docs/pages/bibliography.md": render_page(reg),
        "README.md": render_readme(reg),
    }
    page = render_functions_page(reg)
    if page is not None:
        out["docs/pages/functions.md"] = page
    out.update(render_src(reg))
    return out


def run_check(reg: Register) -> int:
    """Print the faults of the register and of the generated files; return the exit code."""
    errs = check(reg)
    if not errs:
        for rel, text in outputs(reg).items():
            path = reg.root / rel
            if not path.exists() or path.read_text() != text:
                errs.append(
                    f"{rel}: differs from what --write gives; run tools/bibliography.py --write"
                )
    for e in errs:
        print(f"bibliography: {e}", file=sys.stderr)
    return 1 if errs else 0


def main(argv: list[str]) -> int:
    """Run the command line."""
    root = pathlib.Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = pathlib.Path(argv[argv.index("--root") + 1])
    reg = Register(root)
    if "--gaps" in argv:
        for name in reg.src:
            why = reg.reason(name)
            if why:
                print(f"{name}\t{why}")
        return 0
    if "--write" in argv:
        for rel, text in outputs(reg).items():
            (root / rel).write_text(text)
        return 0
    if "--check" in argv:
        return run_check(reg)
    print(
        "usage: bibliography.py --check | --write | --gaps [--root DIR]",
        file=sys.stderr,
    )
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
