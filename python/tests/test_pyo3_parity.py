"""The pyo3 module pyrmathode._native_pyo3 has every public function of the ctypes layer."""

import ast
import importlib
import inspect
import math
import os
import pathlib
import re
import struct
import subprocess
import sys
from array import array

import pyrmathode
import pytest
from pyrmathode import _functions, _native

# tools/gate.sh builds the pyo3 module and names the folder that holds pyrmathode/_native_pyo3.
PYO3_DIR = os.environ.get("RICEMATH_ODE_PYO3_DIR")
if not PYO3_DIR:
    pytest.skip("RICEMATH_ODE_PYO3_DIR is not set", allow_module_level=True)
pyrmathode.__path__.append(str(pathlib.Path(PYO3_DIR, "pyrmathode")))
native = importlib.import_module("pyrmathode._native_pyo3")
CTYPES = _functions.FUNCTIONS
PACKAGE = pathlib.Path(pyrmathode.__file__).parent
INF = float("inf")
ANY_MESSAGE = r"(?s).*"  # the class, message and fields are compared after the call


def params(fn: object) -> list[tuple[str, object]]:
    """Return the parameter names and defaults of a function."""
    return [(p.name, p.default) for p in inspect.signature(fn).parameters.values()]


def test_every_ctypes_name_has_the_same_signature() -> None:
    """Each public name (f64 and f32 forms) is in both, with equal parameters and defaults."""
    assert len(CTYPES) == 42
    for name, fn in CTYPES.items():
        assert params(getattr(native, name)) == params(fn), name


def stub_params() -> dict[str, list[str]]:
    """Return the parameter names of each function of __init__.pyi, aliases resolved."""
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text())
    funcs = [n for n in tree.body if isinstance(n, ast.FunctionDef)]
    out = {n.name: [a.arg for a in n.args.args] for n in funcs}
    for node in tree.body:
        if isinstance(node, ast.Assign) and isinstance(node.value, ast.Name):
            out[node.targets[0].id] = out[node.value.id]
    return out


def test_every_name_has_a_matching_stub() -> None:
    """The stubs name every public function with the parameter names of the pyo3 module."""
    stubs = stub_params()
    for name in CTYPES:
        assert stubs[name] == [p for p, _ in params(getattr(native, name))], name


def test_no_unsafe_and_no_numpy() -> None:
    """The pyo3 sources have no unsafe block and Cargo.toml has no numpy dependency."""
    root = PACKAGE.parent / "pyo3"
    for path in (root / "src").rglob("*.rs"):
        assert not re.search(r"\bunsafe\b", path.read_text()), path
    assert "numpy" not in (root / "Cargo.toml").read_text()


def kind_name(code: int) -> str:
    """Return the C name of the kind of a status."""
    return _native.LIB.rm_ode_error_kind_name(code).decode()


def test_kind_names_equal_the_c_library() -> None:
    """The kind names in the messages of the pyo3 module are those of rm_ode_error_kind_name."""
    for code in (*range(1, 10), 255, 256 + 3):
        with pytest.raises(native.OdeError) as raised:
            native.testing_raise_status(code, "x", "y")
        assert raised.value.kind_name == kind_name(code)


def options(suffix: str, max_steps: int = 10000) -> object:
    """Return the ctypes options structure of a precision."""
    return _native.TYPES["rm_ode_options" + suffix](1e-6, 1e-9, 0.0, INF, max_steps)


def decay(_t: float, y: tuple, dy: list) -> None:
    """dy/dt = -2 y."""
    dy[0] = -2.0 * y[0]


def decay_jac(_t: float, _y: tuple, a: list, b: list) -> None:
    """Write the Jacobian of decay."""
    a[0], b[0] = -2.0, 0.0


def broken(_t: float, _y: tuple, _dy: list) -> None:
    """Fail as a right-hand side."""
    message = "rhs failed"
    raise ZeroDivisionError(message)


def cases(s: str) -> list[tuple[str, list]]:
    """Return inputs that make each function fail, as (name, arguments).

    The lists are fresh on each call.
    """
    nan = math.nan
    singular = [1.0, 2.0, 2.0, 4.0]
    return [
        ("validate_options", [options(s, 0)]),
        ("error_norm", [[1.0], [], [1.0], 1e-6, 1e-3]),
        ("lu_factor", [singular, 2, [0, 0]]),
        ("lu_factor", [[1.0], 0, [0]]),
        ("lu_solve", [[1.0], 2, [0, 0], [1.0, 1.0]]),
        ("band_lu_factor", [[1.0], 2, 1, 1, [0, 0]]),
        ("band_lu_solve", [[1.0], 2, 1, 1, [0, 0], [1.0, 1.0]]),
        ("lu_det", [[1.0, 0.0, 0.0, 1.0], 2, [5, 0]]),
        ("lu_solve_transpose", [[1.0, 0.0, 0.0, 1.0], 2, [0], [1.0, 1.0]]),
        ("band_lu_det", [[1.0], 2, 1, 1, [0, 0]]),
        ("matrix_norm1", [[1.0], 2]),
        ("lu_rcond1", [[1.0, 0.0, 0.0, 1.0], 2, [0, 1], -1.0, [0.0] * 4]),
        ("fd_jacobian", [decay, nan, [1.0], [0.0], [0.0], [0.0], [0.0] * 8]),
        ("fd_jacobian", [decay, 0.0, [1.0], [0.0], [0.0], [0.0], []]),
        ("rosenbrock23_step", [decay, decay_jac, 0.0, nan, [1.0], [0.0, 0.0], [0.0] * 10, [0]]),
        ("rosenbrock23", [decay, decay_jac, 0.0, nan, [1.0], options(s), [0.0] * 11, [0]]),
        ("rosenbrock23", [decay, decay_jac, 0.0, 1.0, [1.0], options(s, 1), [0.0] * 11, [0]]),
        ("rosenbrock23_fd", [decay, 0.0, 1.0, [1.0], options(s), [], [0]]),
        ("rosenbrock23_fd", [broken, 0.0, 1.0, [1.0], options(s), [0.0] * 20, [0]]),
    ]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("case", range(len(cases(""))))
def test_errors_equal_the_ctypes_layer(suffix: str, case: int) -> None:
    """A failing call raises the same class name, message and fields, and writes the same lists."""
    name, want_args = cases(suffix)[case]
    got_args = cases(suffix)[case][1]
    with pytest.raises(Exception, match=ANY_MESSAGE) as want:
        CTYPES[name + suffix](*want_args)
    with pytest.raises(Exception, match=ANY_MESSAGE) as got:
        getattr(native, name + suffix)(*got_args)
    assert type(got.value).__name__ == type(want.value).__name__
    assert [c.__name__ for c in type(got.value).__mro__] == [
        c.__name__ for c in type(want.value).__mro__
    ]
    assert (str(got.value), vars(got.value)) == (str(want.value), vars(want.value))
    lists = [repr(a) for a in got_args if isinstance(a, list)]
    assert lists == [repr(a) for a in want_args if isinstance(a, list)]


def bits(values: object, code: str) -> bytes:
    """Return the packed bits of a sequence of floats in the given precision."""
    values = list(values)
    return struct.pack(f"{len(values)}{code}", *values)


@pytest.mark.parametrize(("suffix", "code"), [("", "d"), ("_f32", "f")])
def test_buffers_equal_the_ctypes_lists_bit_for_bit(suffix: str, code: str) -> None:
    """array.array and memoryview inputs give the results of the ctypes layer on lists."""
    matrix = [4.0, 1.0, 0.5, 2.0, 3.0, 1.0, 0.25, 1.0, 5.0]
    a_list, p_list, b_list = list(matrix), [0, 0, 0], [1.0, 2.0, 3.0]
    CTYPES["lu_factor" + suffix](a_list, 3, p_list)
    CTYPES["lu_solve" + suffix](a_list, 3, p_list, b_list)
    a_buf, p_buf, b_buf = array(code, matrix), array("Q", [0, 0, 0]), array(code, [1.0, 2.0, 3.0])
    getattr(native, "lu_factor" + suffix)(a_buf, 3, memoryview(p_buf))
    getattr(native, "lu_solve" + suffix)(memoryview(a_buf), 3, p_buf, memoryview(b_buf))
    assert (bits(a_buf, code), list(p_buf)) == (bits(a_list, code), p_list)
    assert bits(b_buf, code) == bits(b_list, code)
    det = getattr(native, "lu_det" + suffix)(a_buf, 3, p_buf)
    assert bits([det], code) == bits([CTYPES["lu_det" + suffix](a_list, 3, p_list)], code)
    y_list, w_list, piv = [1.0], [0.0] * 11, [0]
    solve = CTYPES["rosenbrock23" + suffix]
    want = solve(decay, decay_jac, 0.0, 1.0, y_list, options(suffix), w_list, piv)
    y_buf, w_buf = array(code, [1.0]), array(code, [0.0] * 11)
    got = getattr(native, "rosenbrock23" + suffix)(
        decay, decay_jac, 0.0, 1.0, y_buf, options(suffix), w_buf, array("Q", [0])
    )
    assert bits(y_buf, code) == bits(y_list, code)
    fields = ("steps", "accepted", "rejected", "evaluations", "jacobians")
    assert [getattr(got, f) for f in fields] == [getattr(want, f) for f in fields]


SWITCH = """import importlib.util, sys
import os
path = os.environ["PYRMATHODE_SO"]
if path:
    spec = importlib.util.spec_from_file_location("pyrmathode._native_pyo3", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    sys.modules["pyrmathode._native_pyo3"] = module
else:
    sys.modules["pyrmathode._native_pyo3"] = None
import pyrmathode
print(pyrmathode.lu_factor.__module__ or "", pyrmathode.OdeError.__module__,
      pyrmathode.band_len_f32.__name__)
"""


@pytest.mark.parametrize("present", [True, False])
def test_import_switch(*, present: bool) -> None:
    """Check that import pyrmathode takes the pyo3 module when present, else the ctypes layer."""
    so = next(pathlib.Path(PYO3_DIR, "pyrmathode").glob("_native_pyo3*")) if present else ""
    env = {**os.environ, "PYTHONPATH": str(PACKAGE.parent), "PYTHONDONTWRITEBYTECODE": "1"}
    env["PYRMATHODE_SO"] = str(so)
    out = subprocess.run(
        [sys.executable, "-"], input=SWITCH, env=env, capture_output=True, text=True, check=True
    ).stdout.split()
    if present:
        assert out == ["pyrmathode._native_pyo3", "pyrmathode._native_pyo3", "band_len_f32"]
    else:
        assert out == ["pyrmathode._functions", "pyrmathode._errors", "call"]


@pytest.mark.parametrize("method", [-1, 11, 1000])
def test_method_stages_errors_equal_c(method: int) -> None:
    """Unknown methods keep the C status, argument position, reason and numeric fields."""
    method_stages = CTYPES["method_stages"]
    assert callable(method_stages)
    with pytest.raises(Exception, match=ANY_MESSAGE) as want:
        method_stages(method)
    with pytest.raises(Exception, match=ANY_MESSAGE) as got:
        native.method_stages(method)
    assert (str(got.value), vars(got.value)) == (str(want.value), vars(want.value))
