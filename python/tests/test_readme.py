"""Check python/README.md, the PyPI page of the package: example, links and banned text."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

PYTHON_DIR = Path(__file__).resolve().parent.parent
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


def example_pairs() -> list[tuple[str, str]]:
    """Return each Python block that a text block follows, with that text block."""
    blocks = FENCE.findall(README)
    return [
        (blocks[i][1], blocks[i + 1][1])
        for i in range(len(blocks) - 1)
        if blocks[i][0] == "python" and blocks[i + 1][0] == "text"
    ]


def public_functions() -> list[str]:
    """Return the names of the public functions in the type stub, without the _f32 names."""
    stub = (PYTHON_DIR / "pyrmathode" / "__init__.pyi").read_text(encoding="utf-8")
    return re.findall(r"^def (\w+)\(", stub, re.MULTILINE)


def test_every_example_runs_and_prints_the_documented_output(tmp_path: Path) -> None:
    """Run each README example and compare its output with the output block after it."""
    pairs = example_pairs()
    assert len(pairs) >= 2 + len(public_functions())
    for number, (code, expected) in enumerate(pairs):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            runpy.run_path(str(script))
        assert out.getvalue() == expected, code


def test_each_function_has_its_own_section() -> None:
    """Check the parts of the section of each public function and its stub signature."""
    stub = (PYTHON_DIR / "pyrmathode" / "__init__.pyi").read_text(encoding="utf-8")
    names = public_functions()
    assert len(names) == 16
    for name in names:
        pattern = rf"^#### `{name}`\n(.*?)(?=^#{{2,4}} )"
        match = re.search(pattern, README, re.DOTALL | re.MULTILINE)
        assert match, name
        body = match.group(1)
        signature = re.search(rf"^def ({name}\(.*\) -> .*): \.\.\.$", stub, re.MULTILINE)
        assert signature, name
        assert f"- **Call:** `{signature.group(1)}`" in body
        for part in ("In plain words", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"- **{part}:**" in body, (name, part)
        assert f"`{name}_f32`" in body


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Check the readme key, the description length and the project URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert isinstance(project["readme"], str)
    assert len(project["description"]) <= 120
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert project["urls"][key].startswith("https://")


def test_every_link_is_absolute() -> None:
    """Check that every link is absolute or points to a heading of the page."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    assert targets
    assert all(target.startswith(("https://", "#")) for target in targets)
    anchors = {
        re.sub(r"[^a-z0-9_ -]", "", head.lower()).replace(" ", "-")
        for head in re.findall(r"^#{1,4} (.*)$", README, re.MULTILINE)
    }
    assert all(t[1:] in anchors for t in targets if t.startswith("#"))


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
