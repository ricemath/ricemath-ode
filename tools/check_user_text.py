#!/usr/bin/env python3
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
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

PLAN_ROW = re.compile(r"plan rows?", re.IGNORECASE)
TASK_NAME = re.compile(r"\bODE-(?:[A-Z0-9]+-){2}[A-Z0-9]+")
TASK_REF = re.compile(r"\b(?:Row|row|task|Task)\s+`?ODE-")
CITATION_FIELD = re.compile(r"^\s*-?\s*(source|via|read|locator|note):\s*(.*)$")
DOC_COMMENT = re.compile(r"^\s*//[!/]")
FENCE = re.compile(r"^\s*(```|~~~)")


def problems_in_line(text):
    """Return the list of (kind, matched text) problems in one line of text."""
    found = []
    for m in PLAN_ROW.finditer(text):
        found.append(("plan row", m.group(0)))
    for m in TASK_NAME.finditer(text):
        found.append(("task name", m.group(0)))
    for m in TASK_REF.finditer(text):
        found.append(("task reference", m.group(0)))
    return found


def check_lines(name, lines, check_fence, check_line_filter=None):
    """Yield (file, line number, kind, text) for each problem in lines."""
    in_fence = False
    for number, line in enumerate(lines, start=1):
        if check_fence and FENCE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        candidate = line
        if check_line_filter is not None:
            candidate = check_line_filter(line)
            if candidate is None:
                continue
        for kind, found in problems_in_line(candidate):
            yield name, number, kind, found


def citation_text(line):
    m = CITATION_FIELD.match(line)
    if m is None:
        return None
    return m.group(2)


def comment_text(line):
    if DOC_COMMENT.match(line):
        return line
    return None


def user_files(root):
    """Return the list of (path, kind) to check; kind is 'page', 'spec' or 'src'."""
    files = []
    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            files.append((root / name, "page"))
    for path in sorted(root.glob("*/README.md")):
        if path.parts[len(root.parts)] == "cobol":
            continue
        files.append((path, "page"))
    for path in sorted((root / "docs").glob("*.md")):
        files.append((path, "page"))
    for sub in ("pages", "guide", "validation"):
        for path in sorted((root / "docs" / sub).rglob("*.md")):
            files.append((path, "page"))
    for path in sorted((root / "spec").glob("*.yaml")):
        files.append((path, "spec"))
    for path in sorted((root / "src").rglob("*.rs")):
        files.append((path, "src"))
    return files


def check_repository(root):
    problems = []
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


def self_test():
    failures = []

    def expect(label, text, want_fail):
        got = bool(problems_in_line(text))
        if got != want_fail:
            failures.append(label)

    expect("plan row fails", "see the plan row for this function", True)
    expect("plan rows fails", "the plan rows name the codes", True)
    expect("task name fails", "work ODE-PAGES-SAY-WHAT-NOW", True)
    expect("Row before ODE name fails", "Row `ODE-DOP853-RS` writes it", True)
    expect("task before ODE name fails", "the task ODE-X-Y-Z", True)
    expect("COBOL name RM-ODE-OK passes", "status RM-ODE-OK means all went well", False)
    expect("COBOL name RMODE-ACCEPTED-F32 passes", "copy RMODE-ACCEPTED-F32", False)
    expect("plain text passes", "Hairer, E. (book; not on this machine)", False)
    expect("citation line with work words fails", "- source: (the plan row X names)", True)
    if failures:
        for label in failures:
            print(f"check_user_text self-test FAILED: {label}", file=sys.stderr)
        return 1
    print("check_user_text self-test: ok")
    return 0


def main(argv):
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
