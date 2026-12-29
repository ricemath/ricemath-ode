"""Run notebooks/first_steps.ipynb in plain Python and compare each stored output.

Texts must be equal. Numbers agree to 1e-12 relative. The step table is also compared with
the rows of tests/fixtures/cases.tsv (tolerance k * eps * scale of the row).
Run: python3 -I tools/check_notebook.py [--notebook FILE] [--fixtures FILE]
The package and the C library are the ones of the gate (python/ and target/release).
"""

from __future__ import annotations

import importlib.util
import json
import re
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
NUMBER = re.compile(
    r"[-+]?(?:\d+\.?\d*(?:[eE][-+]?\d+)?|\.\d+(?:[eE][-+]?\d+)?|(?<![A-Za-z])(?:inf|nan)(?![A-Za-z]))"
)
STEP = re.compile(r"^step h=(\S+) y=(\S+) err=(\S+)$", re.MULTILINE)
EPS = 2.0**-52
REL = 1e-12


def load_generator() -> ModuleType:
    """Import tools/gen_notebook.py by path (the script runs with -I)."""
    spec = importlib.util.spec_from_file_location(
        "gen_notebook", ROOT / "tools" / "gen_notebook.py"
    )
    if spec is None or spec.loader is None:
        message = "cannot load tools/gen_notebook.py"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def same_text(stored: str, fresh: str) -> bool:
    """Return True when the texts are equal and their numbers agree to 1e-12 relative."""
    if NUMBER.sub("#", stored) != NUMBER.sub("#", fresh):
        return False
    pairs = zip(NUMBER.findall(stored), NUMBER.findall(fresh), strict=True)
    for a, b in pairs:
        x, y = float(a), float(b)
        if x != y and not abs(x - y) <= REL * max(abs(x), abs(y)):
            return False
    return True


def stored_text(cell: dict) -> str:
    """Return the stored output of a code cell as one text (stream text, then result)."""
    parts = []
    for item in cell.get("outputs", []):
        if item["output_type"] == "stream":
            parts.append("".join(item["text"]))
        elif item["output_type"] == "execute_result":
            parts.append("".join(item["data"]["text/plain"]))
    return "".join(parts)


def fresh_text(result: tuple[str, str | None]) -> str:
    """Return the fresh output: printed text, then the value of the last expression."""
    return result[0] + (result[1] or "")


def read_fixture_steps(path: str | Path) -> dict:
    """Return the decay rows of the step fixture: {(variant, h): (value, tolerance)}."""
    rows = {}
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        cols = line.split("\t")
        if line.startswith("#") or len(cols) < 15:
            continue
        if (
            cols[:3] == ["rosenbrock23_step", "rosenbrock23", "decay"]
            and cols[9] == "0"
            and cols[4] == "0.0"
        ):
            rows[(cols[3], float(cols[5]))] = (
                float(cols[11]),
                float(cols[14]) * float(cols[15]) * EPS,
            )
    return rows


def check(notebook_path: str | Path, fixture_path: str | Path) -> list[str]:
    """Return a list of error lines; empty when the notebook agrees."""
    gen = load_generator()
    notebook = json.loads(Path(notebook_path).read_text(encoding="utf-8"))
    cells = [(c["cell_type"], "".join(c["source"])) for c in notebook["cells"]]
    results = iter(gen.run_cells(cells))
    errors, fresh_all = [], []
    for number, (cell, (kind, _)) in enumerate(zip(notebook["cells"], cells, strict=True), 1):
        if kind != "code":
            continue
        fresh = fresh_text(next(results))
        fresh_all.append(fresh)
        if not same_text(stored_text(cell), fresh):
            errors.append(
                f"cell {number} ({cell['id']}): stored output differs: "
                f"stored {stored_text(cell)!r}, run {fresh!r}"
            )
    fixtures = read_fixture_steps(fixture_path)
    compared = 0
    for h, y, err in STEP.findall("\n".join(fresh_all)):
        for variant, text in (("y", y), ("err", err)):
            row = fixtures.get((variant, float(h)))
            if row is None:
                continue
            compared += 1
            if abs(float(text) - row[0]) > row[1]:
                errors.append(
                    f"step table h={h} {variant}: {text} differs from the fixture {row[0]!r}"
                )
    if compared < 5:
        errors.append(f"only {compared} results compared with the fixture rows; 5 needed")
    return errors


def main(argv: list[str]) -> int:
    """Check the notebook; print each error and return 1 when there is one."""
    notebook = ROOT / "notebooks" / "first_steps.ipynb"
    fixtures = ROOT / "tests" / "fixtures" / "cases.tsv"
    if "--notebook" in argv:
        notebook = Path(argv[argv.index("--notebook") + 1])
    if "--fixtures" in argv:
        fixtures = Path(argv[argv.index("--fixtures") + 1])
    errors = check(notebook, fixtures)
    for line in errors:
        sys.stderr.write(line + "\n")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
