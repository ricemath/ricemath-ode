"""Replay native fixture calls through the Python package, comparing widened IEEE bits."""

import os
from pathlib import Path

FUNCTIONS = {}


def read_rows() -> tuple[list[list[str]], int]:
    """Decode R rows and require a single END count and an explicit results path."""
    path = os.environ.get("RICEMATH_ODE_RESULTS")
    assert path, "RICEMATH_ODE_RESULTS must name the native fixture_results.tsv"
    lines = Path(path).read_text().splitlines()
    ends = [int(line.removeprefix("END ")) for line in lines if line.startswith("END ")]
    assert len(ends) == 1, "expected exactly one END count"
    return [line.split("\t") for line in lines if line.startswith("R\t")], ends[0]


def test_every_function_covered() -> None:
    """Given native rows, when decoded, then each function has an adapter and END agrees."""
    rows, count = read_rows()
    assert rows and len(rows) == count
    assert {int(row[2]) for row in rows} <= FUNCTIONS.keys()
