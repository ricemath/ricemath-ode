"""Check the PyPI page documents: install guide, wheel notes and Python notes."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

PYTHON_DIR = Path(__file__).resolve().parent.parent
ROOT = PYTHON_DIR.parent
BASE = "https://github.com/ricemath/ricemath-ode/blob/main/"
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
DOCS = {name: ROOT / "docs" / name for name in NAMES}
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)
LINK = re.compile(r"\]\(([^)]*)\)")


def text_of(path: Path) -> str:
    """Return the text of a file."""
    return path.read_text(encoding="utf-8")


def python_blocks(name: str) -> list[str]:
    """Return the python code blocks of a document that the test must run."""
    blocks = [code for kind, code in FENCE.findall(text_of(DOCS[name])) if kind == "python"]
    return [code for code in blocks if not code.startswith("# not run")]


@pytest.mark.parametrize("name", NAMES)
def test_document_exists_and_starts_with_a_title(name: str) -> None:
    """Given each document, when it is read, then it exists and starts with a title line."""
    assert DOCS[name].is_file()
    assert text_of(DOCS[name]).startswith("# ")


@pytest.mark.parametrize("name", NAMES)
def test_relative_links_point_to_files(name: str) -> None:
    """Given each document, when its links are read, then each relative link has a file."""
    for target in LINK.findall(text_of(DOCS[name])):
        if not target.startswith(("https://", "#")):
            assert (DOCS[name].parent / target.split("#")[0]).is_file(), target


def test_pyproject_has_the_url_keys() -> None:
    """Given pyproject.toml, when the URLs are read, then the page keys are absolute."""
    urls = tomllib.loads(text_of(PYTHON_DIR / "pyproject.toml"))["project"]["urls"]
    expected = {
        "Install": BASE + "docs/python-install.md",
        "Wheels": BASE + "docs/python-wheels.md",
        "Python notes": BASE + "docs/python-notes.md",
    }
    if (ROOT / "CHANGELOG.md").is_file():
        expected["Changelog"] = BASE + "CHANGELOG.md"
    for key, url in expected.items():
        assert urls[key] == url
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert urls[key].startswith("https://")


def test_readme_links_the_documents() -> None:
    """Given the readme, when its links are read, then it links the three documents."""
    targets = LINK.findall(text_of(PYTHON_DIR / "README.md"))
    for name in NAMES:
        assert BASE + "docs/" + name in targets


@pytest.mark.parametrize("name", NAMES)
def test_no_work_text(name: str) -> None:
    """Given each document, when it is read, then no text about work on the repository is in it."""
    content = text_of(DOCS[name])
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert banned not in content


def test_install_and_notes_have_python_examples() -> None:
    """Given the install guide and the notes, then each has at least one python block."""
    assert python_blocks("python-install.md")
    assert len(python_blocks("python-notes.md")) >= 5


@pytest.mark.parametrize("name", ["python-install.md", "python-notes.md"])
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given each python block, when it runs, then it ends without an error."""
    for number, code in enumerate(python_blocks(name)):
        script = tmp_path / f"block_{number}.py"
        script.write_text(code, encoding="utf-8")
        with contextlib.redirect_stdout(io.StringIO()):
            runpy.run_path(str(script))


def test_documented_outputs_are_true(tmp_path: Path) -> None:
    """Given the check example of the install guide, when it runs, then it prints -6.0."""
    script = tmp_path / "check.py"
    script.write_text(python_blocks("python-install.md")[0], encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    assert out.getvalue() == "-6.0\n"
