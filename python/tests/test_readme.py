"""Check python/README.md, the PyPI page of the package: example, links and banned text."""

import ast
import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

PYTHON_DIR = Path(__file__).resolve().parent.parent
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
ROOT = PYTHON_DIR.parent
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


@pytest.mark.parametrize(
    ("number", "code", "expected"),
    [
        pytest.param(
            number,
            code,
            blocks[number + 1] if number + 1 < len(blocks) else None,
            id=f"block-{number}",
        )
        for blocks in [FENCE.findall(README)]
        for number, (kind, code) in enumerate(blocks)
        if kind == "python"
    ],
)
def test_example_runs_and_prints_the_documented_output(
    number: int, code: str, expected: tuple[str, str] | None, tmp_path: Path
) -> None:
    """Given each Python example, when it runs, then its output matches the next block."""
    assert expected is not None, f"Example {number} needs an output block"
    assert expected[0] == "text", f"Example {number} needs a text output block"
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    assert out.getvalue() == expected[1]


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Check the readme key, the description length and the project URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert isinstance(project["readme"], str)
    assert len(project["description"]) <= 120
    base = "https://github.com/ricemath/ricemath-ode"
    expected = {
        "Homepage": base,
        "Documentation": base + "/blob/main/docs/python.md",
        "Repository": base,
        "Issues": base + "/issues",
        "Changelog": base + "/blob/main/CHANGELOG.md",
    }
    for key, url in expected.items():
        assert project["urls"][key] == url
    assert project["keywords"]
    for version in ("3.11", "3.12", "3.13", "3.14"):
        assert f"Programming Language :: Python :: {version}" in project["classifiers"]
    assert not any(item.startswith("License ::") for item in project["classifiers"])


def test_every_link_is_absolute() -> None:
    """Given page links, then each is absolute or points to an existing page heading."""
    prose = FENCE.sub("", README)
    prose = re.sub(r"`[^`]*`", "", prose)
    targets = re.findall(r"\]\(([^)]*)\)", prose)
    assert targets
    headings = re.findall(r"^#{1,6} (.*)$", README, re.MULTILINE)
    anchors = {re.sub(r"[^\w -]", "", heading.lower()).replace(" ", "-") for heading in headings}
    for target in targets:
        assert target.startswith(("https://", "#")), target
        if target.startswith("#"):
            assert target[1:] in anchors, target


def test_first_line_and_sections() -> None:
    """Check the first line, the section order and the install command."""
    assert README.splitlines()[0] == "# pyrmathode"
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    assert headings == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathode" in README


def test_no_repository_work_text() -> None:
    """Check that no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert banned not in README


def test_each_public_function_has_a_complete_section() -> None:
    """Given public stubs, then each function has its signature and all required details."""
    stubs = (PYTHON_DIR / "pyrmathode/__init__.pyi").read_text(encoding="utf-8")
    functions = [node for node in ast.parse(stubs).body if isinstance(node, ast.FunctionDef)]
    sections = dict(
        re.findall(r"^### `(\w+)`\n(.*?)(?=^### |^## |\Z)", README, re.MULTILINE | re.DOTALL)
    )
    assert set(sections) == {node.name for node in functions}
    for node in functions:
        body = sections[node.name]
        signature = ast.get_source_segment(stubs, node).removeprefix("def ").removesuffix(": ...")
        assert f"**Call:** `{signature}`" in body
        for label in ("In plain words", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in body, (node.name, label)
        assert "| Name | Type | Unit | Meaning | Limits |" in body
        if re.search(rf"^{node.name}_f32 =", stubs, re.MULTILINE):
            assert f"`{node.name}_f32`" in body
        else:
            assert "Precision independent" in body
            header = (ROOT / "capi/include/ricemath_ode.h").read_text(encoding="utf-8")
            assert f"rm_ode_{node.name}_f32(" not in header
        assert "```python\n" in body


def test_shared_page_text_and_footer() -> None:
    """Given the page, then shared plain words and footer match the page checker."""
    checker = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    assert checker["LANGS"] == README.splitlines()[2]
    assert README.rstrip().endswith(checker["FOOTER"])
    assert checker["run"](ROOT) == []
