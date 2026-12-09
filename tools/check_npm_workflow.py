"""Check .github/workflows/npm.yml with plain text rules (standard library only).

The workflow cannot publish from the factory, so the gate checks its structure offline:
a publish command without --dry-run must sit in a job that runs only on a tag npm-v*;
that publish job must name the environment npm; the tag pattern must be npm-v*; the
workflow must compare the tag with npm-v plus the version of wasm/js/package.json; the
npm version must be 11.5.1 or later; and every uses: line must pin a 40-hex commit with
a version comment.

Usage: check_npm_workflow.py FILE        check one workflow file
       check_npm_workflow.py --self-test  check that each rule rejects a bad file
"""

import pathlib
import re
import sys

PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
NPM_VERSION = re.compile(r"npm@(\d+)\.(\d+)\.(\d+)")
NPM_PUBLISH = re.compile(r"\bnpm publish\b")
TAG_RULE = re.compile(r'^\s+tags:\s*\[\s*"npm-v\*"\s*\]\s*$')
TAG_CHECK = re.compile(r"npm-v\$\(node -p .*package\.json.*\)")
TAG_TRIGGER_GATE = "github.ref_type == 'tag'"
TAG_REF_GATE = "startsWith(github.ref, 'refs/tags/npm-v')"
ENVIRONMENT = re.compile(r"^    environment:\s*(?:npm\s*|\{?\s*name:\s*npm\s*\}?)$")
MINIMUM_NPM = (11, 5, 1)


def job_spans(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return (job name, first line index, end index) for each job under jobs:."""
    starts = []
    in_jobs = False
    for index, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
        elif in_jobs and (match := JOB.match(line)) is not None:
            starts.append((match.group(1), index))
    spans = []
    for position, (name, start) in enumerate(starts):
        end = starts[position + 1][1] if position + 1 < len(starts) else len(lines)
        spans.append((name, start, end))
    return spans


def job_of(spans: list[tuple[str, int, int]], index: int) -> tuple[str, int, int] | None:
    """Return the job span that holds line index, or None."""
    for span in spans:
        if span[1] <= index < span[2]:
            return span
    return None


def job_header(lines: list[str], start: int, end: int) -> str:
    """Return the job-level if: line, or an empty string."""
    """Return the job-level if: condition text, if one is written."""
    for index in range(start + 1, end):
        if lines[index].startswith("    if:"):
            return lines[index]
    return ""


def check_trigger(lines: list[str], errors: list[str]) -> None:
    """Reject a tags: pattern other than npm-v*."""
    tag_lines = [number for number, line in enumerate(lines, 1) if TAG_RULE.match(line)]
    if not tag_lines:
        errors.append('line 1: the tag pattern must be npm-v* (tags: ["npm-v*"])')
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s+tags:", line) and not TAG_RULE.match(line):
            errors.append(f'line {number}: the tag pattern is not npm-v* (tags: ["npm-v*"])')


def check_publish_commands(lines: list[str], errors: list[str]) -> None:
    """Reject an npm publish without --dry-run outside a tag job."""
    spans = job_spans(lines)
    for number, line in enumerate(lines, 1):
        if not NPM_PUBLISH.search(line) or "--dry-run" in line:
            continue
        span = job_of(spans, number - 1)
        condition = job_header(lines, span[1], span[2]) if span else ""
        if TAG_TRIGGER_GATE not in condition or TAG_REF_GATE not in condition:
            errors.append(
                f"line {number}: npm publish without --dry-run can run on workflow_dispatch; "
                "its job must run only on a tag npm-v*"
            )


def check_environment(lines: list[str], errors: list[str]) -> None:
    """Reject an npm publish job without environment: npm."""
    spans = job_spans(lines)
    for number, line in enumerate(lines, 1):
        if not NPM_PUBLISH.search(line) or "--dry-run" in line:
            continue
        span = job_of(spans, number - 1)
        if span is None:
            continue
        body = lines[span[1] : span[2]]
        if not any(ENVIRONMENT.match(item) for item in body):
            errors.append(f"line {number}: the npm publish job has no environment: npm")


def check_tag_version(text: str, errors: list[str]) -> None:
    """Reject a workflow without the tag/version check."""
    if not any(TAG_CHECK.search(line) for line in text.splitlines()):
        errors.append(
            "line 1: the tag/version check is missing (npm-v + version of wasm/js/package.json)"
        )


def check_npm_version(lines: list[str], errors: list[str]) -> None:
    """Reject an npm install below 11.5.1."""
    for number, line in enumerate(lines, 1):
        if "npm install -g npm" not in line:
            continue
        match = NPM_VERSION.search(line)
        if match is None or tuple(int(part) for part in match.groups()) < MINIMUM_NPM:
            errors.append(f"line {number}: npm must be a fixed version 11.5.1 or later")


def check_pins(lines: list[str], errors: list[str]) -> None:
    """Reject a uses: line not pinned by a 40-character sha."""
    for number, line in enumerate(lines, 1):
        if USES.match(line) and not PIN.match(line):
            errors.append(f"line {number}: action must be pinned by a 40-character commit sha")


def check(text: str) -> list[str]:
    """Return every rule error of a workflow text."""
    lines = text.splitlines()
    errors: list[str] = []
    check_trigger(lines, errors)
    check_publish_commands(lines, errors)
    check_environment(lines, errors)
    check_tag_version(text, errors)
    check_npm_version(lines, errors)
    check_pins(lines, errors)
    return errors


def self_test(good: str) -> list[str]:
    """Return problems of the self-test: each bad variant must be rejected."""
    """Each rule must reject its bad variant of the good file, and the good file must pass."""
    problems = []
    if check(good):
        problems.append(f"good file rejected: {check(good)}")
    cases = {
        "publish on dispatch": good.replace(
            "        run: npm publish --dry-run --access public",
            "        run: npm publish --access public",
            1,
        ),
        "no environment": good.replace("    environment: npm\n", "", 1),
        "wrong tag pattern": good.replace('tags: ["npm-v*"]', 'tags: ["v*"]', 1),
        "no tag check": good.replace("npm-v$(node -p", "npm-x$(node -p", 1),
        "unpinned action": good.replace(
            "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
            "actions/checkout@v4",
            1,
        ),
    }
    for name, bad in cases.items():
        if bad == good:
            problems.append(f"self-test case {name} did not change the file")
        elif not check(bad):
            problems.append(f"self-test case {name} was not rejected")
    return problems


def main(argv: list[str]) -> int:
    """Run the self-test or check one file; return the exit code."""
    if argv == ["--self-test"]:
        problems = self_test(pathlib.Path(".github/workflows/npm.yml").read_text(encoding="utf-8"))
        for problem in problems:
            print(f"check_npm_workflow self-test: {problem}", file=sys.stderr)
        if problems:
            return 1
        print("check_npm_workflow self-test: all cases rejected as expected")
        return 0
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    errors = check(pathlib.Path(argv[0]).read_text(encoding="utf-8"))
    for error in errors:
        print(f"{argv[0]}: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
