"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt lists unwritten functions, one sorted name per line.
Each list only becomes shorter: --write changes only languages whose gaps change,
removes empty files, and creates the folder with the current gaps when it is absent.
--exports compares the header with the names in the compiled C library.
"""

import re
import shutil
import subprocess
import sys
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
GAP_HEADER = (
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n"
)
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        for word in {path.stem, *WORD.findall(path.read_text(encoding="utf-8", errors="replace"))}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {(x, n) for x, there in have.items() for n in all_names if not spellings(n) & there}


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def read_gaps(path: Path) -> set[tuple[str, str]]:
    """Return the per-language gaps, rejecting legacy lists and unknown filenames."""
    if path.with_suffix(".txt").exists():
        msg = (
            "tools/language_gaps.txt is obsolete: take the version of the base "
            "(when the base does not have the file, git rm tools/language_gaps.txt), "
            "then run python3 -I tools/check_language_functions.py --write"
        )
        raise ValueError(msg)
    gaps: set[tuple[str, str]] = set()
    for file in sorted(path.iterdir()) if path.exists() else []:
        if file.name != f"{file.stem}.txt" or file.stem not in LANGUAGES or not file.is_file():
            msg = f"{file}: unknown language gap file"
            raise ValueError(msg)
        for line in file.read_text(encoding="utf-8").splitlines():
            if line and not line.startswith("#"):
                if not WORD.fullmatch(line):
                    msg = f"{file}: invalid function name: {line}"
                    raise ValueError(msg)
                gaps.add((file.stem, line))
    return gaps


def write_gaps(path: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Shrink existing language lists, writing only files whose function set changes."""
    previous = read_gaps(path)
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    if path.exists():
        now &= previous
    path.mkdir(parents=True, exist_ok=True)
    for language in sorted(LANGUAGES):
        before = {n for x, n in previous if x == language}
        after = {n for x, n in now if x == language}
        file = path / f"{language}.txt"
        if before == after:
            if not after and file.is_file():
                file.unlink()
            continue
        if after:
            file.write_text(GAP_HEADER + "".join(n + "\n" for n in sorted(after)), encoding="utf-8")
        else:
            file.unlink()


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    return out


def self_test_gap_files() -> None:
    """Given two languages, keep independent, shrinking files when writing gaps."""
    with TemporaryDirectory() as directory:
        path = Path(directory) / "tools/language_gaps"
        original = {("go", "solve"), ("java", "solve"), ("java", "step")}
        write_gaps(path, original, [])
        assert {p.name for p in path.iterdir()} == {"go.txt", "java.txt"}
        assert read_gaps(path) == original
        assert (path / "java.txt").read_text(encoding="utf-8") == GAP_HEADER + "solve\nstep\n"
        other = path / "java.txt"
        content, modified = other.read_bytes(), other.stat().st_mtime_ns
        assert "go: solve is there: run --write" in check(
            original - {("go", "solve")}, [], read_gaps(path)
        )
        write_gaps(path, original - {("go", "solve")}, [])
        assert not (path / "go.txt").exists()
        assert other.read_bytes() == content
        assert other.stat().st_mtime_ns == modified
        write_gaps(path, original | {("java", "new_function")}, [])
        assert read_gaps(path) == original - {("go", "solve")}
        write_gaps(path, {("java", "solve")}, [])
        assert other.read_text(encoding="utf-8").endswith("\nsolve\n")
        write_gaps(path, {("java", "solve")}, [("java", "solve", "outside the ABI")])
        assert not list(path.iterdir())
        (path / "python.txt").write_text(GAP_HEADER, encoding="utf-8")
        write_gaps(path, set(), [])
        assert not list(path.iterdir())
        write_gaps(path, original, [])
        assert not list(path.iterdir())


def self_test_gap_errors() -> None:
    """Given a wrong filename or the old list, reject it with migration guidance."""
    with TemporaryDirectory() as directory:
        path = Path(directory) / "tools/language_gaps"
        path.mkdir(parents=True)
        for name in ("unknown.txt", "go.csv"):
            wrong = path / name
            wrong.touch()
            try:
                read_gaps(path)
            except ValueError as error:
                message = str(error)
            else:
                raise AssertionError(name)
            assert name in message
            wrong.unlink()
        old = path.with_suffix(".txt")
        old.write_text("solve: go java\n", encoding="utf-8")
        for operation in (lambda: read_gaps(path), lambda: write_gaps(path, set(), [])):
            try:
                operation()
            except ValueError as error:
                message = str(error)
            else:
                message = "old gap file was accepted"
                raise AssertionError(message)
            assert "git rm tools/language_gaps.txt" in message
            assert "python3 -I tools/check_language_functions.py --write" in message


def self_test_gap_merge() -> None:
    """Given separate language completions, merging their deletions has no conflict."""
    git = shutil.which("git")
    if git is None:
        print("SKIPPED: language gap merge test: git is absent")
        return
    with TemporaryDirectory() as directory:
        root = Path(directory)
        path = root / "tools/language_gaps"
        original = {("go", "solve"), ("java", "solve"), ("go", "step"), ("java", "step")}
        write_gaps(path, original, [])

        def run(phase: str, head: str = "") -> str:
            """Run fixed git test commands in an isolated temporary repository."""
            return subprocess.run(
                [
                    "/bin/sh",
                    "-eu",
                    "-c",
                    """
                test_git() {
                    "$GAP_TEST_GIT" -c user.name=Test -c user.email=test@invalid \
                        -c commit.gpgSign=false -c core.hooksPath=/dev/null "$@"
                }
                case "$GAP_TEST_PHASE" in
                    initial)
                        test_git init --quiet
                        test_git add tools
                        test_git commit --quiet -m "initial gaps"
                        ;;
                    first)
                        test_git commit --quiet -am "complete Go solve"
                        test_git rev-parse HEAD
                        test_git checkout --quiet --detach HEAD^
                        ;;
                    second)
                        test_git commit --quiet -am "complete Java solve"
                        test_git -c merge.gpgSign=false merge --quiet --no-edit "$GAP_TEST_HEAD"
                        ;;
                esac
                """,
                ],
                cwd=root,
                check=True,
                capture_output=True,
                text=True,
                timeout=10,
                env={
                    "PATH": "/usr/bin:/bin",
                    "GIT_CONFIG_NOSYSTEM": "1",
                    "GIT_CONFIG_GLOBAL": "/dev/null",
                    "GAP_TEST_GIT": git,
                    "GAP_TEST_PHASE": phase,
                    "GAP_TEST_HEAD": head,
                },
            ).stdout.strip()

        run("initial")
        write_gaps(path, original - {("go", "solve")}, [])
        completed = run("first")
        write_gaps(path, original - {("java", "solve")}, [])
        run("second", completed)
        assert read_gaps(path) == {("go", "step"), ("java", "step")}


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    done = subprocess.run(
        ["/bin/sh", "-c", 'nm --dynamic --defined-only --format=posix "$LIBRARY"'],
        capture_output=True,
        text=True,
        check=True,
        env={"LIBRARY": library, "PATH": "/usr/bin:/bin"},
    )
    there = {x.split()[0] for x in done.stdout.splitlines() if x.startswith("rm_")}
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        self_test_gap_files()
        self_test_gap_errors()
        self_test_gap_merge()
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        if mode == "--write":
            write_gaps(gap_file, lost, rows)
        errors = check(lost, rows, read_gaps(gap_file))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    try:
        main()
    except ValueError as error:
        sys.exit(str(error))
