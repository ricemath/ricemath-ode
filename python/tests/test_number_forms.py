"""Number-type dispatch preserves the backend and rejects lossy integer inputs."""

import csv
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathode as ode
import pytest
from pyrmathode._number_forms import _FORMS


def test_large_integer_is_refused() -> None:
    """Given an inexact integer, when passed as real input, then conversion fails."""
    with pytest.raises(ValueError, match="exact"):
        ode.matrix_norm1([2**53 + 1], 1)


def test_bool_is_refused() -> None:
    """Given bool in a real argument, when called, then it is refused."""
    with pytest.raises(TypeError, match="bool"):
        ode.matrix_norm1([True], 1)


def test_fraction_without_exact_form() -> None:
    """Given no ratio form, when a fraction is passed, then the plain result remains."""
    assert ode.matrix_norm1([Fraction(1, 2)], 1) == 0.5
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)


def test_float32_selects_existing_form() -> None:
    """Given only float32 real inputs, when called, then the f32 backend is selected."""
    np = pytest.importorskip("numpy")
    a = [np.float32(1), np.float32(0), np.float32(2**-24), np.float32(0)]
    assert ode.matrix_norm1(a, 2) == ode.matrix_norm1_f32(a, 2)
    assert ode.matrix_norm1(a, 2) != ode.matrix_norm1([float(v) for v in a], 2)


def test_above_float32_range_uses_plain_precision() -> None:
    """Given a finite f64 outside f32 range, then plain dispatch retains its value."""
    assert ode.matrix_norm1([1e40], 1) == 1e40
    assert ode.matrix_norm1_f32([1e40], 1) == float("inf")


def test_table_coverage_and_generator() -> None:
    """Given every listed form, then dispatch exists or the page gives a reason."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text(encoding="utf-8")
    missing = page.split("<!-- number-forms-unavailable:start -->")[1].split(
        "<!-- number-forms-unavailable:end -->"
    )[0]
    with (root / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    for row in rows:
        for form in ("f64", "f32", "uncertain", "ratio", "integer"):
            if row[form] == "-":
                continue
            name = row["function"]
            if name in _FORMS and form in ("f64", "f32"):
                assert callable(getattr(ode, name))
                assert form != "f32" or callable(getattr(ode, _FORMS[name][0]))
            else:
                line = next(line for line in missing.splitlines() if f"Unavailable {form}" in line)
                assert f"`{name}`" in line
                assert "binding" in line
    subprocess.run(
        [sys.executable, "-I", "tools/gen_python_number_forms.py", "--check"],
        cwd=root,
        check=True,
    )
