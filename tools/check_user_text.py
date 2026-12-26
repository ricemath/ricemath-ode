"""Check the text that a user reads for words from the work on the library.

Standard library only. It fails, with file and line, on:
- `plan row` and `plan rows`;
- a task name: `ODE-` followed by at least three more words in capitals, joined by `-`;
- `Row ` or `task ` before a word that starts with `ODE-`.

It reads the user pages (README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/,
docs/guide/, docs/validation/), the citation fields of spec/ (source, via, read, locator, note)
and the doc comments of src/. It skips code blocks. It does not read cobol/, PROVENANCE.md,
PLAN.md, docs/planning/, docs/expansion/ and docs/sources/: names such as RM-...-OK are real
COBOL names there.

Run `python3 -I tools/check_user_text.py --self-test` to test the rules, and
`python3 -I tools/check_user_text.py` to check the repository.
"""

import re
import sys
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

PLAN_ROW = re.compile(r"plan rows?", re.IGNORECASE)
TASK_NAME = re.compile(r"\bODE-(?:[A-Z0-9]+-){2}[A-Z0-9]+")
TASK_REF = re.compile(r"\b(?:Row|row|task|Task)\s+`?ODE-")
CITATION_FIELD = re.compile(r"^\s*-?\s*(source|via|read|locator|note):\s*(.*)$")
DOC_COMMENT = re.compile(r"^\s*//[!/]")
FENCE = re.compile(r"^\s*(```|~~~)")


def problems_in_line(text: str) -> list[tuple[str, str]]:
    """Return the list of (kind, matched text) problems in one line of text."""
    kinds = (("plan row", PLAN_ROW), ("task name", TASK_NAME), ("task reference", TASK_REF))
    return [(kind, m.group(0)) for kind, pattern in kinds for m in pattern.finditer(text)]


def check_lines(
    name: str,
    lines: list[str],
    *,
    check_fence: bool,
    check_line_filter: Callable[[str], str | None] | None = None,
) -> list[tuple[str, int, str, str]]:
    """Return (file, line number, kind, text) for each problem in lines."""
    found: list[tuple[str, int, str, str]] = []
    in_fence = False
    for number, line in enumerate(lines, start=1):
        if check_fence and FENCE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        candidate: str | None = line
        if check_line_filter is not None:
            candidate = check_line_filter(line)
            if candidate is None:
                continue
        for kind, text in problems_in_line(candidate):
            found.append((name, number, kind, text))
    return found


def citation_text(line: str) -> str | None:
    """Return the value of a citation field line, or None for any other line."""
    m = CITATION_FIELD.match(line)
    if m is None:
        return None
    return m.group(2)


def comment_text(line: str) -> str | None:
    """Return the line when it is a doc comment, or None otherwise."""
    if DOC_COMMENT.match(line):
        return line
    return None


def page_files(root: Path) -> list[Path]:
    """Return the user pages under root, skipping the cobol/ folder."""
    names = [root / "README.md", root / "CHANGELOG.md"]
    names += [p for p in sorted(root.glob("*/README.md")) if p.parent.name != "cobol"]
    names += sorted((root / "docs").glob("*.md"))
    for sub in ("pages", "guide", "validation"):
        names += sorted((root / "docs" / sub).rglob("*.md"))
    return [p for p in names if p.is_file()]


def user_files(root: Path) -> list[tuple[Path, str]]:
    """Return the list of (path, kind) to check; kind is 'page', 'spec' or 'src'."""
    pages = [(p, "page") for p in page_files(root)]
    specs = [(p, "spec") for p in sorted((root / "spec").glob("*.yaml"))]
    sources = [(p, "src") for p in sorted((root / "src").rglob("*.rs"))]
    return pages + specs + sources


def check_repository(root: Path) -> list[tuple[str, int, str, str]]:
    """Return every problem found in the user text of the repository at root."""
    problems: list[tuple[str, int, str, str]] = []
    for path, kind in user_files(root):
        rel = path.relative_to(root).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        if kind == "page":
            found = check_lines(rel, lines, check_fence=True)
        elif kind == "spec":
            found = check_lines(rel, lines, check_fence=False, check_line_filter=citation_text)
        else:
            found = check_lines(rel, lines, check_fence=False, check_line_filter=comment_text)
        problems.extend(found)
    return problems


def self_test() -> int:
    """Test the rules on known lines. Return 0 when all pass, 1 otherwise."""
    failures: list[str] = []

    def expect(label: str, text: str, *, want_fail: bool) -> None:
        got = bool(problems_in_line(text))
        if got != want_fail:
            failures.append(label)

    expect("plan row fails", "see the plan row for this function", want_fail=True)
    expect("plan rows fails", "the plan rows name the codes", want_fail=True)
    expect("task name fails", "work ODE-PAGES-SAY-WHAT-NOW", want_fail=True)
    expect("Row before ODE name fails", "Row `ODE-DOP853-RS` writes it", want_fail=True)
    expect("task before ODE name fails", "the task ODE-X-Y-Z", want_fail=True)
    expect("COBOL name RM-ODE-OK passes", "status RM-ODE-OK means all went well", want_fail=False)
    expect("COBOL name RMODE-ACCEPTED-F32 passes", "copy RMODE-ACCEPTED-F32", want_fail=False)
    expect("plain text passes", "Hairer, E. (book; not on this machine)", want_fail=False)
    expect(
        "citation line with work words fails",
        "- source: (the plan row X names)",
        want_fail=True,
    )
    if failures:
        for label in failures:
            print(f"check_user_text self-test FAILED: {label}", file=sys.stderr)
        return 1
    print("check_user_text self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test with --self-test, otherwise check the repository."""
    if "--self-test" in argv:
        return self_test()
    problems = check_repository(ROOT)
    for rel, number, kind, text in problems:
        print(f"{rel}:{number}: {kind}: {text}", file=sys.stderr)
    if problems:
        print(f"check_user_text: {len(problems)} problem(s) in user text", file=sys.stderr)
        return 1
    print("check_user_text: user text is plain")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
