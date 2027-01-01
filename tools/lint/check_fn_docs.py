"""Require Usage, Examples, See also, and Result Errors sections on public functions.

Run with python3 -I tools/lint/check_fn_docs.py. Scan src/**/*.rs relative to this
script's repository root. Restricted pub(crate)/pub(super) functions are internal.
Recognize const/async/unsafe/extern functions as well as plain pub fn items.
"""

from __future__ import annotations

import pathlib
import re

TOKEN = re.compile(
    r'//[^\n]*|/\*|\*/|(?:b|c)?r(?P<hash>\#*)".*?"(?P=hash)'
    r'|(?:b|c)?"(?:\\.|[^"\\])*"|b?\'(?:\\.|[^\'\\\n])\''
    r'|[A-Za-z_][A-Za-z_0-9]*|->|[^\s]',
    re.DOTALL,
)
RESULT = re.compile(r"->(?:(?:core|std)::result::)?Result\b")
HEADINGS = ("# Usage", "# Examples", "# See also")


def block_end(source: str, start: int) -> int:
    """Find the end of a nested block comment without interpreting its contents as code."""
    depth = 1
    for match in re.finditer(r"/\*|\*/", source[start:]):
        depth += 1 if match.group() == "/*" else -1
        if depth == 0:
            return start + match.end()
    return len(source)


def tokens(source: str) -> list[tuple[str, int]]:
    """Tokenize code and outer line docs, skipping literals and nested block comments."""
    result = []
    cursor = 0
    while (match := TOKEN.search(source, cursor)) is not None:
        value = match.group()
        cursor = match.end()
        if value == "/*":
            cursor = block_end(source, cursor)
        elif not value.startswith("//") or (
            value.startswith("///") and not value.startswith("////")
        ):
            result.append((value, match.start()))
    return result


def preceding_docs(items: list[tuple[str, int]], start: int) -> str:
    """Collect the attached /// block, crossing intervening item attributes."""
    docs = []
    cursor = start - 1
    while cursor >= 0:
        value = items[cursor][0]
        if value.startswith("///"):
            docs.append(value[3:].strip())
        elif value == "]":
            depth = 1
            cursor -= 1
            while cursor >= 0 and depth:
                value = items[cursor][0]
                depth += (value == "]") - (value == "[")
                cursor -= 1
            if cursor < 0 or items[cursor][0] != "#":
                break
        else:
            break
        cursor -= 1
    return "\n".join(reversed(docs))


def returns_result(items: list[tuple[str, int]], start: int) -> bool:
    """Read the return type after the function's balanced parameter parentheses."""
    cursor = start
    # Generic bounds can contain Fn(...) before the actual parameter list.
    angles = 0
    while cursor < len(items):
        value = items[cursor][0]
        angles += (value == "<") - (value == ">")
        if value == "(" and angles == 0:
            break
        cursor += 1
    depth = 1
    cursor += 1
    while cursor < len(items) and depth:
        value = items[cursor][0]
        depth += (value == "(") - (value == ")")
        cursor += 1
    tail = "".join(value for value, _ in items[cursor:cursor + 8])
    return RESULT.match(tail) is not None


def check_source(source: str, path: pathlib.Path) -> list[str]:
    """Return location and missing headings for each public function with incomplete docs."""
    items = tokens(source)
    faults = []
    for start, (value, offset) in enumerate(items):
        if value != "pub":
            continue
        cursor = start + 1
        while cursor < len(items) and items[cursor][0] in {"const", "async", "unsafe", "extern"}:
            cursor += 1
            if items[cursor - 1][0] == "extern" and items[cursor][0].startswith('"'):
                cursor += 1
        if cursor >= len(items) or items[cursor][0] != "fn":
            continue
        docs = preceding_docs(items, start)
        # A heading inside an example's fenced code is not a rustdoc section.
        headings = set()
        fenced = False
        for line in docs.splitlines():
            if line.startswith(("```", "~~~")):
                fenced = not fenced
            elif not fenced:
                headings.add(line)
        required = (*HEADINGS, "# Errors") if returns_result(items, cursor + 1) else HEADINGS
        missing = [heading for heading in required if heading not in headings]
        if missing:
            line = source.count("\n", 0, offset) + 1
            faults.append(f"{path}:{line}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check all crate source files, print actionable diagnostics, and return failure status."""
    root = pathlib.Path(__file__).resolve().parents[2]
    faults = []
    for path in sorted((root / "src").rglob("*.rs")):
        # The generator derives number-form docs from the plain function's docs.
        if "generated" in path.relative_to(root / "src").parts[:-1]:
            continue
        faults.extend(check_source(path.read_text(encoding="utf-8"), path.relative_to(root)))
    for fault in faults:
        print(fault)
    if not faults:
        print("public function rustdoc sections: ok")
    return int(bool(faults))


if __name__ == "__main__":
    raise SystemExit(main())
