"""Number-type dispatch preserves the backend and rejects lossy integer inputs."""

import ast
import csv
import ctypes
import inspect
import re
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path
from typing import cast

import pyrmathode as ode
import pytest
from pyrmathode import _FUNCTIONS, _native
from pyrmathode._number_dispatch import _options
from pyrmathode._number_forms import _FORMS

ROOT = Path(__file__).resolve().parents[2]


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
    tree = ast.parse((root / "python/pyrmathode/__init__.pyi").read_text(encoding="utf-8"))
    listed = {row["function"] for row in rows}
    helpers = {node.name for node in tree.body if isinstance(node, ast.FunctionDef)} - listed
    assert "default_options" in helpers
    assert helpers.isdisjoint(_FORMS)
    for name in helpers:
        assert callable(getattr(ode, name))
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


def _decay(_t: float, y: tuple, dy: list) -> None:
    """Provide one callback shared by all the solver form examples."""
    dy[0] = -y[0]


def _jacobian(_t: float, _y: tuple, jy: list, jt: list) -> None:
    """Provide the exact derivative of the decay callback."""
    jy[0], jt[0] = -1.0, 0.0


def _example(name: str) -> tuple:
    """Use the table example when present, otherwise a one-state binding example."""
    with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
        row = next(row for row in csv.DictReader(stream, delimiter="\t") if row["function"] == name)
    if row["example"].strip():
        text = re.sub(
            r"&mut \[([^;]+); (\d+)\]", lambda m: repr([float(m[1])] * int(m[2])), row["example"]
        )
        return ast.literal_eval("(" + text.replace("&", "").replace("_f64", "") + ",)")
    values = {
        "a": [2.0],
        "ab": [2.0],
        "n": 1,
        "kl": 0,
        "ku": 0,
        "pivots": [0],
        "b": [1.0],
        "f": _decay,
        "jac": _jacobian,
        "t": 0.0,
        "t0": 0.0,
        "t1": 0.1,
        "h": 0.1,
        "y": [1.0],
        "f0": [-1.0],
        "jy": [0.0],
        "jt": [0.0],
        "out": [0.0, 0.0],
        "work": [0.0] * 64,
        "options": _native.TYPES["rm_ode_options"](1e-4, 1e-6, 0.0, float("inf"), 10000),
    }
    return tuple(values[key] for key in inspect.signature(getattr(ode, name)).parameters)


def _snapshot(result: object, args: tuple) -> object:
    """Compare all mutable outputs and real return values by their widened bits."""

    def bits(value: object) -> object:
        if isinstance(value, list):
            return [bits(item) for item in value]
        if isinstance(value, float) or type(value).__module__ == "numpy":
            return struct.pack("d", float(cast("float | int", value)))
        if isinstance(value, ctypes.Structure):
            return tuple(getattr(value, field[0]) for field in value._fields_)
        return value

    return bits(result), [bits(arg) for arg in args if isinstance(arg, list)]


@pytest.mark.parametrize("name", _FORMS)
@pytest.mark.parametrize("form", ["plain", "f32"])
def test_each_binding_form_matches_backend(name: str, form: str) -> None:
    """Given each available form's example, then native result and output bits match."""
    args, expected = _example(name), _example(name)
    single, inputs = _FORMS[name]
    if form == "f32":
        np = pytest.importorskip("numpy")
        params = inspect.signature(getattr(ode, name)).parameters
        args, expected = (
            tuple(
                [np.float32(v) for v in arg]
                if key in inputs and isinstance(arg, list)
                else np.float32(arg)
                if key in inputs
                else arg
                for key, arg in zip(params, values, strict=True)
            )
            for values in (args, expected)
        )
        expected = tuple(_options(arg) for arg in expected)
    backend = _FUNCTIONS[single if form == "f32" else name]
    want = _snapshot(backend(*expected), expected)
    got = _snapshot(getattr(ode, name)(*args), args)
    assert got == want


def test_import_does_not_load_numpy() -> None:
    """Given a fresh interpreter, when the package loads, then numpy stays unloaded."""
    subprocess.run(
        [sys.executable, "-c", "import sys; import pyrmathode; assert 'numpy' not in sys.modules"],
        check=True,
    )


def test_mixed_real_types_and_keyword_arguments() -> None:
    """Given mixed real types and keywords, then dispatch uses the checked plain form."""
    np = pytest.importorskip("numpy")
    a = [np.float32(1), 0.0, 2**-24, 0]
    assert ode.matrix_norm1(n=2, a=a) == _FUNCTIONS["matrix_norm1"](a, 2)
    assert ode.matrix_norm1([Fraction(1, 2), 0.0, 1, 0.0], 2) == 1.5
    with pytest.raises(ValueError, match="exact"):
        ode.matrix_norm1([1.0, 0.0, 2**53 + 1, 0.0], 2)


@pytest.mark.parametrize("name", _FORMS)
@pytest.mark.parametrize("invalid", [True, 2**53 + 1, 2**1024])
def test_each_binding_checks_real_inputs(name: str, invalid: int) -> None:
    """Given bool or a lossy integer in any binding, then dispatch refuses it."""
    args = list(_example(name))
    params = list(inspect.signature(getattr(ode, name)).parameters)
    key = _FORMS[name][1][0]
    position = params.index(key)
    if isinstance(args[position], list):
        args[position][0] = invalid
    else:
        args[position] = invalid
    error = TypeError if isinstance(invalid, bool) else ValueError
    with pytest.raises(error):
        getattr(ode, name)(*args)


def test_numpy_array_selects_float32_backend() -> None:
    """Given a float32 buffer accepted by pyo3, then its elements select f32."""
    np = pytest.importorskip("numpy")
    if _FUNCTIONS["matrix_norm1"].__module__ != "pyrmathode._native_pyo3":
        pytest.skip("the ctypes backend accepts lists rather than numpy buffers")
    a = np.array([1, 0, 2**-24, 0], dtype=np.float32)
    assert ode.matrix_norm1(a, 2) == _FUNCTIONS["matrix_norm1_f32"](a, 2)
