"""Check .github/workflows/wheels.yml with plain text rules (standard library only).

The workflow cannot run in the factory, so the gate checks its structure offline:
the py-v* trigger, the job order (publish needs wheels; the jobs sdist and freethreaded upload extra-* only), the id-token permission only on
publish, the version check before the upload, and a 40-hex commit pin with a version
comment on every uses: line. It also checks that python/pyproject.toml has the version of the
root Cargo.toml. Run with --self-test to check that each rule rejects a bad file.
"""

import pathlib
import re
import sys
import tomllib

WORKFLOW = pathlib.Path(".github/workflows/wheels.yml")
ML = re.MULTILINE
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH_ACTION = "pypa/gh-action-pypi-publish@"
Jobs = list[tuple[str, list[str]]]

# Each rule of the publish job: a regular expression that must match, and the error text.
PUBLISH_RULES = (
    (r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", "publish must need wheels"),
    (r"^    runs-on:\s*ubuntu-24\.04\s*$", "publish must run on ubuntu-24.04"),
    (
        r"^    if:\s*startsWith\(github\.ref,\s*'refs/tags/py-v'\)\s*$",
        "publish must run only when github.ref starts with refs/tags/py-v",
    ),
    (r"^    environment:\n      name: pypi\n", "publish must use the environment pypi"),
    (
        r"^      url: https://pypi\.org/p/pyrmathode\s*$",
        "publish environment url must be https://pypi.org/p/pyrmathode",
    ),
    (
        r"^    permissions:\n(?:      [a-z-]+: [a-z]+\n)*      id-token: write\n",
        "publish must have permissions id-token: write",
    ),
    (r"^      contents: read\s*$", "publish must have permissions contents: read"),
)


def split_jobs(lines: list[str]) -> tuple[list[str], Jobs]:
    """Return the top-level lines and an ordered list of (job name, job lines)."""
    top: list[str] = []
    jobs: Jobs = []
    current: tuple[str, list[str]] | None = None
    in_jobs = False
    for line in lines:
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            current = None
            top.append(line)
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            current = (match.group(1), [])
            jobs.append(current)
        elif current is not None:
            current[1].append(line)
        else:
            top.append(line)
    return top, jobs


def check_trigger(top: list[str], errors: list[str]) -> None:
    """Check the on: block and the workflow-level permissions."""
    text = "\n".join(top)
    if not re.search(r"^on:\s*$", text, ML):
        errors.append("no 'on:' block")
    tags = re.findall(r"^    tags:\s*\[(.*)\]\s*$", text, ML)
    if len(tags) != 1:
        errors.append("on.push needs exactly one 'tags: [...]' line")
    else:
        values = [v.strip().strip("\"'") for v in tags[0].split(",") if v.strip()]
        if values != ["py-v*"]:
            errors.append(f"on.push.tags must be exactly py-v*, found {values}")
    if not re.search(r"^  workflow_dispatch:\s*$", text, ML):
        errors.append("workflow_dispatch trigger missing")
    if "id-token" in text:
        errors.append("id-token permission must not be set at workflow level")


def check_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check the job order and the settings of the publish job."""
    names = [name for name, _ in jobs]
    if names != ["wheels", "sdist", "freethreaded", "publish"]:
        errors.append(f"jobs must be wheels, sdist, freethreaded, publish; found {names}")
        return
    if "id-token" in "\n".join("\n".join(lines) for _, lines in jobs[:-1]):
        errors.append("id-token permission must be only on publish")
    check_extra_jobs(jobs, errors)
    publish_lines = jobs[-1][1]
    publish = "\n".join(publish_lines) + "\n"
    errors.extend(message for rule, message in PUBLISH_RULES if not re.search(rule, publish, ML))
    if re.search(r"secrets\.|password:|api-token", publish):
        errors.append("publish must not use a token or a secret")
    check_publish_steps(publish_lines, errors)


def check_extra_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check that sdist and freethreaded upload only artifacts named extra-*.

    The publish job takes wheels-* only, so it needs the wheels job and no other build job.
    """
    for name, lines in jobs[1:3]:
        text = "\n".join(lines)
        names = re.findall(r"^          name:\s*(.+?)\s*$", text, ML)
        if not names or not all(n.startswith("extra-") for n in names):
            errors.append(f"job {name} must upload artifacts named extra-*, found {names}")
    if "extra-" in "\n".join(jobs[-1][1]):
        errors.append("publish must not take the extra-* artifacts")


def step_lines(lines: list[str], number: int) -> list[str]:
    """Return the lines from `number` to the start of the next step."""
    end = number + 1
    while end < len(lines) and not lines[end].startswith("      - "):
        end += 1
    return lines[number:end]


def find_steps(lines: list[str]) -> tuple[int | None, int | None, int | None]:
    """Return the line numbers of the download, version check and upload steps."""
    download = version = upload = None
    for number, line in enumerate(lines):
        if "actions/download-artifact@" in line and download is None:
            download = number
        if "python/pyproject.toml" in line and version is None:
            rest = "\n".join(step_lines(lines, number))
            if "${TAG#py-v}" in rest and "exit 1" in rest:
                version = number
        if PUBLISH_ACTION in line:
            upload = number
    return download, version, upload


def check_publish_steps(lines: list[str], errors: list[str]) -> None:
    """Check the steps of publish: download, version check, then upload."""
    download, version, upload = find_steps(lines)
    text = "\n".join(lines)
    if download is None:
        errors.append("publish must download the wheels with actions/download-artifact")
    settings = ("pattern: wheels-*", "merge-multiple: true", "path: dist")
    errors.extend(f"download-artifact needs '{s}'" for s in settings if s not in text)
    if version is None:
        errors.append("publish needs the version check of python/pyproject.toml against the tag")
    if "pyrmathode-*) ;;" not in text:
        errors.append("publish must check that every file in dist starts with pyrmathode-")
    if upload is None:
        errors.append("publish must run pypa/gh-action-pypi-publish")
    elif "packages-dir: dist" not in "\n".join(lines[upload:]):
        errors.append("pypa/gh-action-pypi-publish needs packages-dir: dist")
    if download is None or version is None or upload is None:
        return
    if not download < version < upload:
        errors.append("publish step order must be download, version check, upload")


def check_pins(lines: list[str], errors: list[str]) -> None:
    """Check that every uses: line pins a 40-hex commit with a version comment."""
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*#", line):
            continue
        if USES.match(line) and not PIN.match(line):
            errors.append(f"line {number}: uses: must pin a 40-hex commit with a version comment")
    if "owner: confirm the SHA" in "\n".join(lines):
        errors.append("remove the 'owner: confirm the SHA' comment")


# macOS runners retired by GitHub: a job on them never starts (macos-13) or stops (macos-14).
RETIRED_RUNNER = re.compile(r"macos-1[34](?![0-9])")


def check_retired_runners(text: str, errors: list[str]) -> None:
    """Reject any runner label of a retired macOS image."""
    for number, line in enumerate(text.splitlines(), 1):
        if RETIRED_RUNNER.search(line):
            errors.append(f"line {number}: retired macOS runner (use macos-15-intel or macos-15)")


def check_all_workflows(errors: list[str]) -> None:
    """Check every workflow file under .github/workflows for retired runners."""
    for path in sorted(pathlib.Path(".github/workflows").glob("*.yml")):
        found: list[str] = []
        check_retired_runners(path.read_text(encoding="utf-8"), found)
        errors.extend(f"{path}: {error}" for error in found)


def check_versions(cargo: str, pyproject: str) -> list[str]:
    """Return an error when the Python package does not have the version of the crate."""
    crate = tomllib.loads(cargo)["package"]["version"]
    python = tomllib.loads(pyproject)["project"]["version"]
    if python == crate:
        return []
    return [f"python/pyproject.toml version {python} differs from Cargo.toml version {crate}"]


def self_test_versions() -> list[str]:
    """Return the failures of the version rule on made-up manifests."""
    cargo = '[package]\nversion = "1.2.3"\n'
    return [
        f"version rule is wrong for Python version {version}"
        for version, rejected in (("1.2.3", False), ("1.2.2", True), ("1.2.30", True))
        if bool(check_versions(cargo, f'[project]\nversion = "{version}"\n')) != rejected
    ]


def check(text: str) -> list[str]:
    """Return the errors of the workflow text (empty when it is correct)."""
    lines = text.splitlines()
    errors: list[str] = []
    top, jobs = split_jobs(lines)
    check_trigger(top, errors)
    check_jobs(jobs, errors)
    check_pins(lines, errors)
    check_retired_runners(text, errors)
    return errors


MUTATIONS = (
    ('tags: ["py-v*"]', 'tags: ["v*"]'),
    ('tags: ["py-v*"]', 'tags: ["py-v*", "v*"]'),
    ("  workflow_dispatch:\n", ""),
    ("    needs: wheels\n", ""),
    ("      id-token: write\n", "      id-token: none\n"),
    ("permissions:\n  contents: read\n", "permissions:\n  contents: read\n  id-token: write\n"),
    ("    if: startsWith(github.ref, 'refs/tags/py-v')\n", ""),
    ("${TAG#py-v}", "${TAG}"),
    ("            exit 1\n", ""),
    ("pyrmathode-*) ;;", "*) ;;"),
    ("pattern: wheels-*", "pattern: wheel"),
    ("packages-dir: dist", "packages-dir: wheelhouse"),
    ("      name: pypi\n", "      name: release\n"),
    ("9000827ccba6bdab643e8b6fd33ac0654aef8333", "v8"),
    ("os: macos-15,", "os: macos-14,"),
    ("os: macos-15-intel,", "os: macos-13,"),
    (" # v7.0.2", ""),
    ("  publish:\n", "  upload:\n"),
    ("name: extra-sdist", "name: wheels-sdist"),
    ("name: extra-freethreaded-", "name: freethreaded-"),
    ("  sdist:\n", "  source:\n"),
)


def self_test(text: str) -> list[str]:
    """Return the failures: the real file must pass and each mutation must fail."""
    failures = []
    if check(text):
        failures.append("the real workflow does not pass")
    for old, new in MUTATIONS:
        if old not in text:
            failures.append(f"mutation source not found: {old!r}")
        elif not check(text.replace(old, new, 1)):
            failures.append(f"mutation not rejected: {old!r} -> {new!r}")
    return failures


def main() -> int:
    """Check the workflow, or run the self-test with --self-test."""
    text = WORKFLOW.read_text(encoding="utf-8")
    if "--self-test" in sys.argv[1:]:
        failures = self_test(text) + self_test_versions()
        for failure in failures:
            print(f"check_wheels_workflow self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print(f"check_wheels_workflow self-test: {len(MUTATIONS)} mutations rejected")
        return 0
    errors = check(text)
    check_all_workflows(errors)
    errors = [f"{WORKFLOW}: {error}" for error in errors]
    errors += check_versions(
        pathlib.Path("Cargo.toml").read_text(encoding="utf-8"),
        pathlib.Path("python/pyproject.toml").read_text(encoding="utf-8"),
    )
    for error in errors:
        print(f"gate: ERROR: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"{WORKFLOW}: trigger, jobs, permissions, version check and pins are correct")
    return 0


if __name__ == "__main__":
    sys.exit(main())
