"""Check GitHub workflow action pins offline (standard library only).

Two rules, applied to every .github/workflows/*.yml file:

1. The old pypa/gh-action-pypi-publish pin (commit aef6c9b6...) does not exist upstream,
   so no workflow may use it.
2. A `uses: owner/repo@<ref>` line whose ref looks like a commit sha (hex characters only)
   must have exactly 40 lowercase hex characters. Short or upper-case shas are rejected.

The gate has no network, so the commit is not looked up. Run with --self-test to check
that each rule rejects a bad text and accepts a correct one.
"""

import pathlib
import re
import sys

WORKFLOW_DIR = pathlib.Path(".github/workflows")
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s+([A-Za-z0-9_.-]+/[^\s@]+)@(\S+)")
HEX_LIKE = re.compile(r"^[0-9a-fA-F]+$")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of error strings, each naming the file and line."""
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            errors.append(f"{name}:{number}: pins the nonexistent commit {BAD_PYPI_PIN}")
        match = USES.match(line)
        if match:
            ref = match.group(2).split("#", 1)[0]
            if HEX_LIKE.match(ref) and not FULL_SHA.match(ref):
                errors.append(f"{name}:{number}: sha '{ref}' is not 40 lowercase hex characters")
    return errors


GOOD_PYPI_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"


def self_test() -> int:
    """Each rule must reject its bad case and accept the correct file."""
    bad_pin = (
        "jobs:\n  publish:\n    steps:\n"
        f"      - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    )
    short_sha = (
        "jobs:\n  build:\n    steps:\n"
        "      - uses: actions/checkout@7245906 # v4\n"
    )
    good = (
        "jobs:\n  publish:\n    steps:\n"
        f"      - uses: {GOOD_PYPI_PIN} # v1.14.3\n"
        "      - uses: actions/checkout@v4\n"
    )
    failures = []
    if not check_text("bad_pin.yml", bad_pin):
        failures.append("the old pypi pin was not rejected")
    if not check_text("short_sha.yml", short_sha):
        failures.append("a short sha was not rejected")
    if check_text("good.yml", good):
        failures.append("a correct file was rejected")
    for failure in failures:
        print(f"self-test failed: {failure}", file=sys.stderr)
    return 1 if failures else 0


def main() -> int:
    """Check every workflow file and return the exit status."""
    if "--self-test" in sys.argv[1:]:
        status = self_test()
        if status == 0:
            print("check_action_pins self-test ok")
        return status
    errors = []
    for path in sorted(WORKFLOW_DIR.glob("*.yml")):
        errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
