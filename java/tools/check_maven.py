"""Check java/pom.xml and .github/workflows/maven.yml offline (standard library only).

Run from the repository root: python3 -I java/tools/check_maven.py
"""

import pathlib
import re
import sys
import xml.etree.ElementTree as ET
from xml.parsers import expat

PINNED = re.compile(
    r"^\s*(-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[\w./-]+)?@[0-9a-f]{40}\s+#\s+\S"
)
NS = "{http://maven.apache.org/POM/4.0.0}"


def cargo_version(text: str) -> str:
    """Return the version of the first `version = "..."` line of a Cargo.toml text."""
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    return match.group(1) if match else ""


def _parse_xml(text: str) -> ET.Element:
    """Parse XML text with expat into an element tree (names as `{namespace}local`)."""
    builder = ET.TreeBuilder()
    parser = expat.ParserCreate(namespace_separator=" ")

    def qualify(name: str) -> str:
        uri, _, local = name.rpartition(" ")
        return f"{{{uri}}}{local}" if uri else local

    handlers = {
        "StartElementHandler": lambda name, attrs: builder.start(qualify(name), attrs),
        "EndElementHandler": lambda name: builder.end(qualify(name)),
        "CharacterDataHandler": builder.data,
    }
    for attr, handler in handlers.items():
        setattr(parser, attr, handler)
    final = True
    parser.Parse(text, final)
    return builder.close()


def _find(root: ET.Element, path: str) -> str:
    """Text of the element at the slash path under root, or an empty string."""
    node = root.find("/".join(NS + part for part in path.split("/")))
    return node.text.strip() if node is not None and node.text else ""


def _check_pom_fields(root: ET.Element, version: str) -> list[str]:
    """Check the identity and the required text fields of the pom."""
    errors = []
    expected = {"groupId": "com.ricemath", "artifactId": "ricemath-ode", "version": version}
    errors.extend(
        f"pom {field} is '{_find(root, field)}', expected '{value}'"
        for field, value in expected.items()
        if _find(root, field) != value
    )
    required = (
        "name",
        "description",
        "url",
        "scm/url",
        "scm/connection",
        "developers/developer/name",
    )
    errors.extend(f"pom field {field} is missing" for field in required if not _find(root, field))
    if _find(root, "url") != "https://ricemath.com":
        errors.append("pom url is not https://ricemath.com")
    return errors


def check_pom(pom_text: str, version: str) -> list[str]:
    """Return the errors found in the text of java/pom.xml."""
    root = _parse_xml(pom_text)
    errors = _check_pom_fields(root, version)
    names = [n.text or "" for n in root.findall(f"{NS}licenses/{NS}license/{NS}name")]
    if not any("MIT" in n for n in names) or not any("Apache" in n for n in names):
        errors.append("pom must list the MIT and Apache-2.0 licences")
    if root.find(f"{NS}dependencies") is not None:
        errors.append("pom must have no dependency")
    errors.extend(
        f"pom lacks {plugin}"
        for plugin in ("maven-source-plugin", "maven-javadoc-plugin")
        if plugin not in pom_text
    )
    return errors


def check_workflow(text: str) -> list[str]:
    """Return the errors found in the text of .github/workflows/maven.yml."""
    errors = []
    lines = text.splitlines()
    on_block = text.split("jobs:", 1)[0]
    if "tags: ['v*']" not in on_block or "workflow_dispatch" not in on_block:
        errors.append("workflow must start on a v* tag and by hand")
    uses = [line for line in lines if re.match(r"^\s*(-\s+)?uses:", line)]
    for line in uses:
        if not PINNED.match(line):
            errors.append(f"action not pinned to a full commit id: {line.strip()}")
        if "ricemath/" in line or line.strip().startswith("uses: ./"):
            errors.append(f"uses line names a workflow of a repository: {line.strip()}")
    publish = text.split("\n  publish:", 1)
    if len(publish) != 2:
        errors.append("workflow has no publish job")
    else:
        job = publish[1]
        on_tag = "startsWith(github.ref, 'refs/tags/v')" in job
        if not on_tag or "github.event_name == 'push'" not in job:
            errors.append("publish job must run only on a v* tag push")
        if "environment: maven-central" not in job:
            errors.append("publish job must use the maven-central environment")
        if "already on Maven Central" not in job:
            errors.append("publish job must skip a version that is already published")
        if "deploy" in publish[0]:
            errors.append("only the publish job may deploy")
    return errors


def main() -> int:
    """Run the checks and the self-test; return the exit code."""
    version = cargo_version(pathlib.Path("Cargo.toml").read_text())
    errors = check_pom(pathlib.Path("java/pom.xml").read_text(), version)
    errors += check_workflow(pathlib.Path(".github/workflows/maven.yml").read_text())
    # Self-test: each rule must reject a bad text.
    if not check_pom(pathlib.Path("java/pom.xml").read_text(), "0.0.0-bad"):
        errors.append("self-test: a wrong version was accepted")
    bad_workflow = (
        "on:\n  push:\n    branches: [main]\njobs:\n  a:\n    steps:\n      - uses: x/y@v1\n"
    )
    if not check_workflow(bad_workflow):
        errors.append("self-test: a bad workflow was accepted")
    for error in errors:
        print(f"ERROR: {error}", file=sys.stderr)
    if not errors:
        print(f"Maven: pom and workflow checks passed for version {version}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
