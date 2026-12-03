"""The Python example, its document block and the C example block must agree."""

import contextlib
import io
import re
import runpy
from pathlib import Path

import pytest
import ricemath_ode as ode

ROOT = Path(__file__).resolve().parents[2]
BLOCK = r"<!-- expected output of {} -->\n```text\n(.*?)```"


def block(document: str, source: str) -> str:
    """Return the text block that follows the marker of a source file."""
    found = re.search(BLOCK.format(re.escape(source)), (ROOT / document).read_text(), re.DOTALL)
    assert found, (document, source)
    return found[1]


def test_example_output_equals_documents() -> None:
    """Given the example, when run, then its output equals both document blocks."""
    expected = block("docs/python.md", "python/examples/example.py")
    assert expected.strip()
    # The lint standard bars a subprocess call here, so the file runs in this process
    # as a main program with its standard output captured.
    captured = io.StringIO()
    with contextlib.redirect_stdout(captured), pytest.raises(SystemExit) as stop:
        runpy.run_path(str(ROOT / "python/examples/example.py"), run_name="__main__")
    assert stop.value.code == 0
    assert captured.getvalue() == expected
    assert expected == block("docs/c-api.md", "capi/examples/example.c")


def test_api_table_names_every_public_name() -> None:
    """Given docs/python.md, when read, then its API section names each public name."""
    text = (ROOT / "docs/python.md").read_text()
    api = text.split("## API")[1].split("## Threads")[0]
    names = getattr(ode, "__all__", None) or [
        n for n in dir(ode) if not n.startswith("_") and callable(getattr(ode, n))
    ]
    assert "lu_factor" in names
    assert "OdeError" in names
    missing = [n for n in names if f"`{n}`" not in api]
    assert not missing, missing
    for heading in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"\n## {heading}\n" in text
