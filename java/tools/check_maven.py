"""Check java/pom.xml and .github/workflows/maven.yml offline (standard library only).

Run from the repository root: python3 -I java/tools/check_maven.py
"""

import pathlib
import re
import sys
import xml.etree.ElementTree as ET

NS = "{http://maven.apache.org/POM/4.0.0}"


def cargo_version(text: str) -> str:
    match = re.search(r'^version = "([^"]+)"', text, re.M)
    return match.group(1) if match else ""


def check_pom(pom_text: str, version: str) -> list[str]:
    errors = []
    root = ET.fromstring(pom_text)

    def find(path: str):
        node = root.find("/".join(NS + part for part in path.split("/")))
        return node.text.strip() if node is not None and node.text else ""

    expected = {"groupId": "com.ricemath", "artifactId": "ricemath-ode", "version": version}
    for field, value in expected.items():
        if find(field) != value:
            errors.append(f"pom {field} is '{find(field)}', expected '{value}'")
    for field in ("name", "description", "url", "scm/url", "scm/connection", "developers/developer/name"):
        if not find(field):
            errors.append(f"pom field {field} is missing")
    if find("url") != "https://ricemath.com":
        errors.append("pom url is not https://ricemath.com")
    names = [n.text or "" for n in root.findall(f"{NS}licenses/{NS}license/{NS}name")]
    if not any("MIT" in n for n in names) or not any("Apache" in n for n in names):
        errors.append("pom must list the MIT and Apache-2.0 licences")
    if root.find(f"{NS}dependencies") is not None:
        errors.append("pom must have no dependency")
    for plugin in ("maven-source-plugin", "maven-javadoc-plugin"):
        if plugin not in pom_text:
            errors.append(f"pom lacks {plugin}")
    return errors


def check_workflow(text: str) -> list[str]:
    errors = []
    lines = text.splitlines()
    on_block = text.split("jobs:", 1)[0]
    if "tags: ['v*']" not in on_block or "workflow_dispatch" not in on_block:
        errors.append("workflow must start on a v* tag and by hand")
    uses = [line for line in lines if re.match(r"^\s*(-\s+)?uses:", line)]
    for line in uses:
        if not re.match(r"^\s*(-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[\w./-]+)?@[0-9a-f]{40}\s+#\s+\S", line):
            errors.append(f"action not pinned to a full commit id: {line.strip()}")
        if "ricemath/" in line or line.strip().startswith("uses: ./"):
            errors.append(f"uses line names a workflow of a repository: {line.strip()}")
    publish = text.split("\n  publish:", 1)
    if len(publish) != 2:
        errors.append("workflow has no publish job")
    else:
        job = publish[1]
        if "startsWith(github.ref, 'refs/tags/v')" not in job or "github.event_name == 'push'" not in job:
            errors.append("publish job must run only on a v* tag push")
        if "environment: maven-central" not in job:
            errors.append("publish job must use the maven-central environment")
        if "already on Maven Central" not in job:
            errors.append("publish job must skip a version that is already published")
        if "deploy" in publish[0]:
            errors.append("only the publish job may deploy")
    return errors


def main() -> int:
    version = cargo_version(pathlib.Path("Cargo.toml").read_text())
    errors = check_pom(pathlib.Path("java/pom.xml").read_text(), version)
    errors += check_workflow(pathlib.Path(".github/workflows/maven.yml").read_text())
    # Self-test: each rule must reject a bad text.
    if not check_pom(pathlib.Path("java/pom.xml").read_text(), "0.0.0-bad"):
        errors.append("self-test: a wrong version was accepted")
    if not check_workflow("on:\n  push:\n    branches: [main]\njobs:\n  a:\n    steps:\n      - uses: x/y@v1\n"):
        errors.append("self-test: a bad workflow was accepted")
    for error in errors:
        print(f"ERROR: {error}", file=sys.stderr)
    if not errors:
        print(f"Maven: pom and workflow checks passed for version {version}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
