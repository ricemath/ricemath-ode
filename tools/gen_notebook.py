"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md (standard library only).

The text file has paragraphs and ```python blocks. Each block is a code cell; the text between
blocks is a markdown cell. The code cells run one after the other in one namespace; the printed
text and the value of the last expression are stored as the outputs. A line that starts with `%`
is not run. Run: python3 -I tools/gen_notebook.py [--check]
"""

from __future__ import annotations

import ast
import code
import contextlib
import io
import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"
FENCE = "```"


def parse(text: str) -> list[tuple[str, str]]:
    """Return a list of (kind, text) cells: kind is markdown or code."""
    cells, buffer, code = [], [], None
    for line in text.splitlines():
        if code is None and line.strip() == FENCE + "python":
            _flush(cells, buffer)
            buffer, code = [], []
        elif code is not None and line.strip() == FENCE:
            cells.append(("code", "\n".join(code)))
            code = None
        elif code is not None:
            code.append(line)
        else:
            buffer.append(line)
    _flush(cells, buffer)
    return cells


def _flush(cells: list[tuple[str, str]], buffer: list[str]) -> None:
    text = "\n".join(buffer).strip("\n")
    if text.strip():
        cells.append(("markdown", text))
    buffer.clear()


def setup_path() -> None:
    """Make the package of the gate importable: python/ and the C library."""
    sys.path.insert(0, str(ROOT / "python"))
    default = ROOT / "target" / "release" / "libricemath_ode_capi.so"
    if "RICEMATH_ODE_LIB" not in os.environ and default.exists():
        os.environ["RICEMATH_ODE_LIB"] = str(default)
    os.environ["MPLBACKEND"] = "Agg"


class Runner(code.InteractiveInterpreter):
    """Run code objects in one namespace and raise at the first error."""

    def showtraceback(self) -> None:
        """Raise the error again, so that a failing cell stops the run."""
        raise sys.exception()  # the error that runcode caught


LAST = "_last_value_of_the_cell"


def run_code(runner: Runner, source: str) -> tuple[str, str | None]:
    """Run one code cell. Return (printed text, repr of the last expression or None)."""
    lines = [line for line in source.splitlines() if not line.startswith("%")]
    tree = ast.parse("\n".join(lines))
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        last = tree.body[-1]
        tree.body[-1] = ast.copy_location(
            ast.Assign(targets=[ast.Name(id=LAST, ctx=ast.Store())], value=last.value), last
        )
    ast.fix_missing_locations(tree)
    stream = io.StringIO()
    with contextlib.redirect_stdout(stream):
        runner.runcode(compile(tree, "<cell>", "exec"))
    result = runner.locals.pop(LAST, None)
    return stream.getvalue(), None if result is None else repr(result)


def run_cells(cells: list[tuple[str, str]]) -> list[tuple[str, str | None]]:
    """Run all code cells in one namespace; return one (text, value) pair for each code cell."""
    setup_path()
    runner = Runner({"__name__": "__main__"})
    return [run_code(runner, text) for kind, text in cells if kind == "code"]


def source_lines(text: str) -> list[str]:
    """Split text in the lines of a notebook source field."""
    lines = text.split("\n")
    return [line + "\n" for line in lines[:-1]] + [lines[-1]]


def build(cells: list[tuple[str, str]]) -> dict:
    """Return the notebook as a dict."""
    results = iter(run_cells(cells))
    out, count = [], 0
    for number, (kind, text) in enumerate(cells, 1):
        cell = {"cell_type": kind, "id": f"cell-{number:02d}", "metadata": {}}
        if kind == "code":
            count += 1
            printed, value = next(results)
            outputs = []
            if printed:
                outputs.append(
                    {
                        "name": "stdout",
                        "output_type": "stream",
                        "text": printed.splitlines(keepends=True),
                    }
                )
            if value is not None:
                outputs.append(
                    {
                        "data": {"text/plain": source_lines(value)},
                        "execution_count": count,
                        "metadata": {},
                        "output_type": "execute_result",
                    }
                )
            cell.update({"execution_count": count, "outputs": outputs})
        cell["source"] = source_lines(text)
        out.append(cell)
    meta = {
        "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
        "language_info": {"name": "python"},
    }
    return {"cells": out, "metadata": meta, "nbformat": 4, "nbformat_minor": 5}


def render(notebook: dict) -> bytes:
    """Return the bytes of the notebook: the same input gives the same bytes."""
    return (json.dumps(notebook, indent=1, sort_keys=True, ensure_ascii=False) + "\n").encode()


def main(argv: list[str]) -> int:
    """Write the notebook, or with --check compare it with the file."""
    data = render(build(parse(SOURCE.read_text(encoding="utf-8"))))
    if "--check" in argv:
        if not TARGET.exists() or TARGET.read_bytes() != data:
            sys.stderr.write(
                "notebooks/first_steps.ipynb is not up to date: run tools/gen_notebook.py\n"
            )
            return 1
        return 0
    TARGET.write_bytes(data)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
