"""Check that no before-script-linux value of a workflow changes the directory outside a subshell.

maturin-action runs before-script-linux and then maturin in one shell. A `cd` at the top level
of that shell leaves the shell in another folder for the rest of the step. A `cd` inside a
subshell `( ... )` is allowed, because the directory change ends with the subshell.

The check is standard library only. It reads each .github/workflows/*.yml file as text, takes
the value of every `before-script-linux` key (inline or block scalar), masks the text inside
parentheses, and rejects a `cd` word that is left. Run with --self-test to check the rule on
a bad and a good text.
"""

import pathlib
import re
import sys

WORKFLOW_DIR = pathlib.Path(".github/workflows")
KEY = re.compile(r"^(\s*)(?:-\s+)?before-script-linux:[ \t]*([>|][-+]?)?[ \t]*(.*)$")
CD_WORD = re.compile(r"(?<![\w./-])cd(?=\s|;|&|\||$)", re.MULTILINE)


def mask_subshells(script: str) -> str:
    """Return the script with every character inside a parenthesis pair (or quotes) blanked."""
    out = []
    depth = 0
    quote = None
    for char in script:
        if quote:
            if char == quote:
                quote = None
            out.append(" " if depth else char)
            continue
        if char in "\"'":
            quote = char
            out.append(" " if depth else char)
            continue
        if char == "(":
            depth += 1
            out.append(" ")
            continue
        if char == ")":
            depth = max(depth - 1, 0)
            out.append(" ")
            continue
        out.append(" " if depth else char)
    return "".join(out)


def script_values(text: str) -> list[tuple[int, str]]:
    """Return (line number, script text) for each before-script-linux key of a workflow text."""
    lines = text.splitlines()
    values = []
    for index, line in enumerate(lines):
        match = KEY.match(line)
        if not match:
            continue
        indent = len(match.group(1))
        parts = [match.group(3)]
        for follower in lines[index + 1 :]:
            if follower.strip() == "":
                continue
            if len(follower) - len(follower.lstrip()) <= indent:
                break
            parts.append(follower.strip())
        values.append((index + 1, " ".join(part for part in parts if part)))
    return values


def check_text(name: str, text: str) -> list[str]:
    """Return error strings, each naming the file and line, for a workflow text."""
    errors = []
    for number, script in script_values(text):
        if CD_WORD.search(mask_subshells(script)):
            errors.append(
                f"{name}:{number}: before-script-linux changes the directory with cd "
                "outside a subshell; wrap the commands in ( ... )"
            )
    return errors


SELF_TEST_BAD = """jobs:
  wheels:
    steps:
      - uses: PyO3/maturin-action@x
        with:
          before-script-linux: >-
            if [ -f pyproject.toml ]; then cd ..; fi &&
            cargo build --release --locked -p ricemath-ode-capi
"""

SELF_TEST_GOOD = """jobs:
  wheels:
    steps:
      - uses: PyO3/maturin-action@x
        with:
          before-script-linux: >-
            ( if [ -f pyproject.toml ]; then cd ..; fi &&
            cargo build --release --locked -p ricemath-ode-capi )
"""


def self_test() -> None:
    """Exit with an error unless a top-level cd is rejected and a subshell cd is accepted."""
    if not check_text("bad.yml", SELF_TEST_BAD):
        sys.exit("check_before_script_cd: self-test: a top-level cd was not rejected")
    if check_text("good.yml", SELF_TEST_GOOD):
        sys.exit("check_before_script_cd: self-test: a cd inside a subshell was rejected")
    print("check_before_script_cd: self-test passed")


def main() -> None:
    """Run the self-test with --self-test, otherwise check every workflow file."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    errors = []
    for workflow in sorted(WORKFLOW_DIR.glob("*.yml")):
        errors.extend(check_text(str(workflow), workflow.read_text(encoding="utf-8")))
    if errors:
        sys.exit("\n".join(errors))
    print("check_before_script_cd: every before-script-linux keeps the directory")


if __name__ == "__main__":
    main()
