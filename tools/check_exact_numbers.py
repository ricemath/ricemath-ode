# Rule: in a file of tools/exact_scope.txt a decimal literal of the code (before
# `#[cfg(test)]`) must be exact: an integer, or a fraction with a power of two as
# denominator (0.125, 1e3). Write any other number as a fraction (`1.0 / 3.0`).
# Marks (a `//` comment that starts with the mark, then text):
#   `// cited: <source>`      one line: a measured or fitted number
#   `// cited-begin: <source>` ... `// cited-end`
#   `// exact-ok: <reason>`   one line: a tolerance or a limit
#   `// exact-ok-begin: <reason>` ... `// exact-ok-end`: a table of constants
# Run: python3 -I tools/check_exact_numbers.py [--self-test]
"""Check that decimal literals of the scoped Rust files are exact."""

import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
RAW = re.compile(r'b?r(#*)"')
TOKEN = re.compile(
    r"[A-Za-z_]\w*"
    r"|0[xob][0-9a-fA-F_]+\w*"
    r"|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?[\d_]+)?(?:_?(?:f32|f64|[iu]\w*))?"
)
SUFFIX = re.compile(r"_?(?:f32|f64)$")
MARKS = ("cited-begin:", "cited-end", "cited:", "exact-ok-begin:", "exact-ok-end", "exact-ok:")


def _blank(segment: str) -> str:
    """Replace each character except a newline by a space."""
    return re.sub(r"[^\n]", " ", segment)


def _skip_string(text: str, i: int) -> int:
    """Return the index after the string that opens at i."""
    j = i + 1
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    return min(j + 1, len(text))


def _skip_raw(text: str, m: re.Match[str]) -> int:
    """Return the index after the raw string that the match opens."""
    end = text.find('"' + m.group(1), m.end())
    return len(text) if end < 0 else end + 1 + len(m.group(1))


def _skip_block(text: str, i: int) -> int:
    """Return the index after the nested block comment at i."""
    depth = 0
    while i < len(text):
        if text.startswith("/*", i):
            depth, i = depth + 1, i + 2
        elif text.startswith("*/", i):
            depth, i = depth - 1, i + 2
            if depth == 0:
                return i
        else:
            i += 1
    return len(text)


def _char_end(text: str, i: int) -> int | None:
    """Return the index after a character literal at i, or None for a lifetime."""
    if text[i + 1 : i + 2] == "\\":
        j = text.find("'", i + 3)
        return len(text) if j < 0 else j + 1
    if text[i + 2 : i + 3] == "'" and text[i + 1] != "\n":
        return i + 3
    return None


def _is_ident(ch: str) -> bool:
    """Tell if ch can be inside an identifier."""
    return ch.isalnum() or ch == "_"


def _prefixed_end(text: str, i: int) -> int | None:
    """Return the end of a raw or byte string that starts at i, or None."""
    if i > 0 and _is_ident(text[i - 1]):
        return None
    m = RAW.match(text, i)
    if m:
        return _skip_raw(text, m)
    if text.startswith('b"', i):
        return _skip_string(text, i + 1)
    return None


def _classify(text: str, i: int) -> tuple[int, str]:
    """Return the end of the piece at i and its kind: code, blank or line."""
    ch = text[i]
    if text.startswith("//", i):
        end = text.find("\n", i)
        return (len(text) if end < 0 else end), "line"
    if text.startswith("/*", i):
        return _skip_block(text, i), "blank"
    if ch == '"':
        return _skip_string(text, i), "blank"
    if ch in "rb":
        end = _prefixed_end(text, i)
        if end is not None:
            return end, "blank"
    if ch == "'":
        end = _char_end(text, i)
        if end is not None:
            return end, "blank"
    return i + 1, "code"


def mask(text: str) -> tuple[str, dict[int, str]]:
    """Blank comments and strings; return the code and the `//` comments by line."""
    out: list[str] = []
    comments: dict[int, str] = {}
    i = 0
    while i < len(text):
        end, kind = _classify(text, i)
        piece = text[i:end]
        if kind == "line":
            comments[text.count("\n", 0, i) + 1] = piece[2:].strip()
            piece = _blank(piece)
        elif kind == "blank":
            piece = _blank(piece)
        out.append(piece)
        i = end
    return "".join(out), comments


def literals(code_line: str) -> list[str]:
    """Return the decimal literals of one masked line."""
    found = []
    for m in TOKEN.finditer(code_line):
        tok = m.group(0)
        if not tok[0].isdigit() or re.match(r"0[xob]", tok):
            continue
        before = code_line[max(0, m.start() - 2) : m.start()]
        if before.endswith(".") and not before.endswith(".."):
            continue
        if "." in tok or re.search(r"[eE]", tok) or SUFFIX.search(tok):
            found.append(tok)
    return found


def is_exact(tok: str) -> bool:
    """Tell if the decimal literal has an integer value or a power of two as denominator."""
    value = Fraction(SUFFIX.sub("", tok).replace("_", ""))
    den = value.denominator
    return den & (den - 1) == 0


def _mark_state(comment: str, state: dict[str, bool], where: str, errors: list[str]) -> bool:
    """Update the block state from a comment; return True when the line has a one-line mark."""
    for mark in MARKS:
        if not comment.startswith(mark):
            continue
        if mark.endswith(":") and not comment[len(mark) :].strip():
            errors.append(f"{where}: mark {mark} has no text")
        kind = "cited" if mark.startswith("cited") else "ok"
        if mark.endswith("-begin:"):
            state[kind] = True
        elif mark.endswith("-end"):
            state[kind] = False
        else:
            return True
        return False
    return False


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the Rust text."""
    code, comments = mask(text)
    errors: list[str] = []
    state = {"cited": False, "ok": False}
    for n, line in enumerate(code.split("\n"), 1):
        if line.strip() == "#[cfg(test)]":
            break
        one = _mark_state(comments.get(n, ""), state, f"{name}:{n}", errors)
        if one or state["cited"] or state["ok"]:
            continue
        errors.extend(
            f"{name}:{n}: literal {tok} is not exact; use a fraction or mark"
            for tok in literals(line)
            if not is_exact(tok)
        )
    if state["cited"] or state["ok"]:
        errors.append(f"{name}: a begin mark has no end mark")
    return errors


PASSING = [
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 0xFF 0b1 0o7 1_000",
    "pair.0 + pair.1.0 1..2 1.max(2) 3u8",
    'let s = "0.1"; // 0.1\n/* a /* 0.1 */ 0.2 */ r#"0.3"#',
    "3f64 + 2_f32 + 1_000.5",
    "fn f() {}\n#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
]
FAILING = [
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n// cited-end",
    "// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> list[str]:
    """Run the in-memory cases; return the failures."""
    bad = [f"should pass: {t!r}" for t in PASSING if check_text("t.rs", t)]
    bad += [f"should fail: {t!r}" for t in FAILING if not check_text("t.rs", t)]
    msg = check_text("t.rs", "let a = 1;\nlet b = 0.3333333333333333;")
    if msg != ["t.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        bad.append(f"bad message: {msg}")
    return bad


def check_scope() -> list[str]:
    """Check each file of the scope list."""
    errors: list[str] = []
    for line in Path(SCOPE).read_text(encoding="utf-8").splitlines():
        path = line.strip()
        if not path:
            continue
        if not Path(path).is_file():
            return [f"{SCOPE}: {path} is not a file"]
        errors += check_text(path, Path(path).read_text(encoding="utf-8"))
    return errors


def main(argv: list[str]) -> int:
    """Run the self-test or the check; return the exit code."""
    selftest = "--self-test" in argv
    errors = self_test() if selftest else check_scope()
    for e in errors:
        print(e)
    if errors:
        return 1
    print("check_exact_numbers self-test: ok" if selftest else "check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
