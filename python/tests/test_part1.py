"""Validate ctypes signatures, Rust result bits, native errors and callback lifetimes."""

import ast
import ctypes as c
import inspect
import os
import re
import struct
import subprocess
import sys
from dataclasses import FrozenInstanceError, astuple
from pathlib import Path

import pytest
import ricemath_ode as ode
from ricemath_ode import _errors, _native

# Hex output from one native Rust core run with constant RHS dy=1 and cases 1 and 2.
# f32 comparisons pack through struct.pack("<f", value) before widening to f64.
REFERENCES = """error_norm f64 1 400aaaaaaaaaaaab
initial_step f64 1 3f96119a6ca7439a
hermite f64 1 3ff8000000000000
step f64 1 4000000000000000,bc70000000000000
work_len f64 1 4018000000000000
richardson_work_len f64 1 4020000000000000
solve f64 1 4000000000000000,4008000000000000,4008000000000000,0000000000000000,\
4026000000000000,0000000000000000
solve_with f64 1 4000000000000000,4008000000000000,4008000000000000,0000000000000000,\
4026000000000000,0000000000000000
solve_dense f64 1 4000000000000000,4000000000000000,4008000000000000,4008000000000000,\
0000000000000000,4026000000000000,0000000000000000
solve_integral f64 1 4000000000000000,3ff8000000000000,4008000000000000,4008000000000000,\
0000000000000000,4026000000000000,0000000000000000
solve_event f64 1 3ff7fffffffffffe,3fdffffffffffffc,3ff0000000000000,4008000000000000,\
4008000000000000,0000000000000000,4026000000000000,0000000000000000
solve_event_dir f64 1 3ff7fffffffffffe,3fdffffffffffffc,3ff0000000000000,4008000000000000,\
4008000000000000,0000000000000000,4026000000000000,0000000000000000
solve_fixed f64 1 4000000000000000,4000000000000000,4000000000000000,0000000000000000,\
4020000000000000,0000000000000000
solve_fixed_richardson f64 1 4000000000000000,0000000000000000,4018000000000000,\
4018000000000000,0000000000000000,4038000000000000,0000000000000000
error_norm f64 2 4000000000000000
initial_step f64 2 3f9bccde60ebc3a0
hermite f64 2 4008000000000000
step f64 2 4010000000000000,bc80000000000000
work_len f64 2 4028000000000000
richardson_work_len f64 2 4030000000000000
solve f64 2 4010000000000000,4008000000000000,4008000000000000,0000000000000000,\
4026000000000000,0000000000000000
solve_with f64 2 4010000000000000,4008000000000000,4008000000000000,0000000000000000,\
4026000000000000,0000000000000000
solve_dense f64 2 4010000000000000,4010000000000000,4008000000000000,4008000000000000,\
0000000000000000,4026000000000000,0000000000000000
solve_integral f64 2 4010000000000000,4018000000000000,4008000000000000,4008000000000000,\
0000000000000000,4026000000000000,0000000000000000
solve_event f64 2 4010000000000000,4000000000000000,0000000000000000,4008000000000000,\
4008000000000000,0000000000000000,4026000000000000,0000000000000000
solve_event_dir f64 2 4010000000000000,4000000000000000,0000000000000000,4008000000000000,\
4008000000000000,0000000000000000,4026000000000000,0000000000000000
solve_fixed f64 2 4010000000000000,4010000000000000,4010000000000000,0000000000000000,\
4030000000000000,0000000000000000
solve_fixed_richardson f64 2 4010000000000000,0000000000000000,4028000000000000,\
4028000000000000,0000000000000000,4048000000000000,0000000000000000
error_norm f32 1 400aaaaac0000000
initial_step f32 1 3f96119a40000000
hermite f32 1 3ff8000000000000
step f32 1 4000000000000000,0000000000000000
work_len f32 1 4018000000000000
richardson_work_len f32 1 4020000000000000
solve f32 1 4000000000000000,4008000000000000,4008000000000000,0000000000000000,\
4026000000000000,0000000000000000
solve_with f32 1 4000000000000000,4008000000000000,4008000000000000,0000000000000000,\
4026000000000000,0000000000000000
solve_dense f32 1 4000000000000000,4000000000000000,4008000000000000,4008000000000000,\
0000000000000000,4026000000000000,0000000000000000
solve_integral f32 1 4000000000000000,3ff8000000000000,4008000000000000,4008000000000000,\
0000000000000000,4026000000000000,0000000000000000
solve_event f32 1 3ff7ffffe0000000,3fdfffff80000000,3ff0000000000000,4008000000000000,\
4008000000000000,0000000000000000,4026000000000000,0000000000000000
solve_event_dir f32 1 3ff7ffffe0000000,3fdfffff80000000,3ff0000000000000,4008000000000000,\
4008000000000000,0000000000000000,4026000000000000,0000000000000000
solve_fixed f32 1 4000000000000000,4000000000000000,4000000000000000,0000000000000000,\
4020000000000000,0000000000000000
solve_fixed_richardson f32 1 4000000000000000,0000000000000000,4018000000000000,\
4018000000000000,0000000000000000,4038000000000000,0000000000000000
error_norm f32 2 4000000020000000
initial_step f32 2 3f9bccde40000000
hermite f32 2 4008000000000000
step f32 2 4010000000000000,0000000000000000
work_len f32 2 4028000000000000
richardson_work_len f32 2 4030000000000000
solve f32 2 4010000000000000,4008000000000000,4008000000000000,0000000000000000,\
4026000000000000,0000000000000000
solve_with f32 2 4010000000000000,4008000000000000,4008000000000000,0000000000000000,\
4026000000000000,0000000000000000
solve_dense f32 2 4010000000000000,4010000000000000,4008000000000000,4008000000000000,\
0000000000000000,4026000000000000,0000000000000000
solve_integral f32 2 4010000000000000,4017ffffe0000000,4008000000000000,4008000000000000,\
0000000000000000,4026000000000000,0000000000000000
solve_event f32 2 4010000000000000,4000000000000000,0000000000000000,4008000000000000,\
4008000000000000,0000000000000000,4026000000000000,0000000000000000
solve_event_dir f32 2 4010000000000000,4000000000000000,0000000000000000,4008000000000000,\
4008000000000000,0000000000000000,4026000000000000,0000000000000000
solve_fixed f32 2 4010000000000000,4010000000000000,4010000000000000,0000000000000000,\
4030000000000000,0000000000000000
solve_fixed_richardson f32 2 4010000000000000,0000000000000000,4028000000000000,\
4028000000000000,0000000000000000,4048000000000000,0000000000000000""".splitlines()


def rhs(t: float, y: tuple[float, ...], dy: object) -> None:
    """Use an exact constant derivative in both precisions."""
    del t, y
    dy[0] = 1


def guard(t: float, y: tuple[float, ...]) -> float:
    """Locate the same rising state crossing as the native run."""
    del t
    return y[0] - 1.5


def observe(step: object) -> bool:
    """Continue while checking that observers receive immutable copies."""
    assert isinstance(step, ode.Accepted)
    return False


def arguments(name: str, case: int) -> tuple[list[object], list[float], list[float]]:
    """Build the two exact inputs of the native run, with disjoint buffers."""
    t = float(case)
    y, out, work, options = [t], [0.0], [0.0] * 8, ode.Options()
    prefix = [ode.Method.BS23, rhs, 0.0, t]
    calls = {
        "error_norm": [[0.1], y, y, 0.01, 0.02],
        "initial_step": [rhs, 0.0, t, y, [1.0], 2, options, work],
        "hermite": [ode.Accepted(0.0, t, (t,), (t + t,), (1.0,), (1.0,)), t / 2, out],
        "step": [ode.Method.BS23, rhs, 0.0, t, y, [1.0] * 4, out, [0.0]],
        "work_len": [4, case],
        "richardson_work_len": [4, case],
        "solve": [*prefix, y, options, work],
        "solve_with": [*prefix, y, options, work, observe],
        "solve_dense": [ode.Method.BS23, rhs, 0.0, y, [t], out, options, work],
        "solve_integral": [*prefix, y, out, options, work],
        "solve_event": [ode.Method.BS23, rhs, guard, 0.0, t, y, options, work],
        "solve_event_dir": [
            ode.Method.BS23,
            rhs,
            guard,
            0.0,
            t,
            y,
            ode.EventOptions(options, 1),
            work,
        ],
        "solve_fixed": [*prefix, case * 2, y, work],
        "solve_fixed_richardson": [*prefix, case * 2, y, out, work],
    }
    return calls[name], y, out


def run(name: str, suffix: str, case: int) -> list[float]:
    """Flatten the Rust-shaped return value and updated outputs in native order."""
    args, y, out = arguments(name, case)
    value = getattr(ode, name + suffix)(*args)
    if name == "hermite":
        return out
    if name == "step":
        return [*out, *args[-1]]
    if isinstance(value, ode.Event):
        return [*y, value.t, float(value.found), *astuple(value.stats)]
    if isinstance(value, ode.Stats):
        extra = out if name in ("solve_dense", "solve_integral", "solve_fixed_richardson") else []
        return [*y, *extra, *astuple(value)]
    return [value]


@pytest.mark.parametrize("reference", REFERENCES)
def test_native_bits(reference: str) -> None:
    """Given each precision and two inputs, when called, then Rust result bits match."""
    name, precision, case, expected = reference.split()
    actual = run(name, "_f32" if precision == "f32" else "", int(case))
    rounded = (
        [struct.unpack("<f", struct.pack("<f", x))[0] for x in actual]
        if precision == "f32"
        else actual
    )
    assert ",".join(struct.pack(">d", v).hex() for v in rounded) == expected


@pytest.mark.parametrize("name", ode.__all__)
def test_stub_signatures(name: str) -> None:
    """Given each public function, when inspected, then its stub has identical names."""
    tree = ast.parse(Path(ode.__file__).with_suffix(".pyi").read_text())
    stub = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == name)
    assert [p.arg for p in stub.args.args] == list(inspect.signature(getattr(ode, name)).parameters)
    assert getattr(ode, name).__name__ == name
    assert getattr(ode, name).__doc__


def test_version_and_missing_library() -> None:
    """Given a missing override, when imported, then loading fails with both paths."""
    root = Path(__file__).resolve().parents[2]
    version = re.search(r'^version = "([^"]+)"', (root / "Cargo.toml").read_text(), re.MULTILINE)
    assert ode.__version__ == version[1]
    env = {**os.environ, "RICEMATH_ODE_LIB": str(root / "target/no-such-library")}
    child = subprocess.run(
        [sys.executable, "-c", "import ricemath_ode"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert child.returncode != 0
    assert "LibraryNotFoundError" in child.stderr
    assert "no-such-library" in child.stderr
    assert "repository library=" in child.stderr


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    "case",
    [
        ("initial_step", "t0", float("nan"), "t0", 2),
        ("step", "t", float("nan"), "t", 3),
        ("solve", "t0", float("nan"), "t0", 3),
        ("solve_dense", "t0", float("nan"), "t0", 3),
        ("solve_event", "t0", float("nan"), "t0", 4),
        ("solve_fixed", "steps", 0, "steps", 5),
    ],
)
def test_input_details(suffix: str, case: tuple[str, str, float, str, int]) -> None:
    """Given invalid input per module, when called, then C status and details survive."""
    name, parameter, invalid, field, position = case
    args, _, _ = arguments(name, 1)
    fn = getattr(ode, name + suffix)
    args[list(inspect.signature(fn).parameters).index(parameter)] = invalid
    with pytest.raises(ode.InvalidInputError) as caught:
        fn(*args)
    error = caught.value
    assert (error.status, error.kind, error.kind_name, error.name, error.position) == (
        1 + 256 * (position + 1),
        1,
        "invalid_input",
        field,
        position,
    )
    assert error.reason == ("must be at least one" if field == "steps" else "must be finite")
    assert not hasattr(error, "found_value")


@pytest.mark.parametrize("name", ["error_norm", "hermite"])
def test_infallible_core_null_details(name: str) -> None:
    """Given a null C pointer, when checked, then infallible core adapters retain details."""
    detail = _native.TYPES["rm_ode_error_detail"]()
    fn = getattr(_native.LIB, "rm_ode_" + name)
    args = [None, 0.0, None, 0] if name == "hermite" else [None, None, None, 0, 0.0, 0.0, None]
    code = fn(*args, detail)
    with pytest.raises(ode.NullPointerError) as caught:
        _errors.check(code, detail)
    assert (caught.value.status, caught.value.position) == (262, 0)
    assert caught.value.name == ("step" if name == "hermite" else "err")
    assert caught.value.reason == "the pointer is null"


@pytest.mark.parametrize(
    "name",
    [
        "initial_step",
        "step",
        "solve",
        "solve_with",
        "solve_dense",
        "solve_integral",
        "solve_event",
        "solve_event_dir",
        "solve_fixed",
        "solve_fixed_richardson",
    ],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_callback_exception_identity(name: str, suffix: str) -> None:
    """Given callback failure, when C returns, then the identical exception is raised."""
    marker = RuntimeError("callback marker")

    def fail(*args: object) -> None:
        del args
        raise marker

    args, _, _ = arguments(name, 1)
    fn = getattr(ode, name + suffix)
    args[list(inspect.signature(fn).parameters).index("f")] = fail
    with pytest.raises(RuntimeError) as caught:
        fn(*args)
    assert caught.value is marker


def test_frozen_result_and_detail_layout() -> None:
    """Given results and detail mirrors, when inspected, then immutability and ABI size hold."""
    assert c.sizeof(_native.TYPES["rm_ode_error_detail"]) == 208
    stats = ode.Stats(0, 0, 0, 0, 0)
    with pytest.raises(FrozenInstanceError):
        stats.steps = 1


@pytest.mark.parametrize(
    ("name", "role"), [("solve_with", "observe"), ("solve_event", "g"), ("solve_event_dir", "g")]
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_other_callback_errors(name: str, role: str, suffix: str) -> None:
    """Given observer or event failures, when C returns, then exception identity survives."""
    marker = KeyboardInterrupt("callback marker")

    def fail(*args: object) -> None:
        del args
        raise marker

    args, _, _ = arguments(name, 1)
    fn = getattr(ode, name + suffix)
    args[list(inspect.signature(fn).parameters).index(role)] = fail
    with pytest.raises(KeyboardInterrupt) as caught:
        fn(*args)
    assert caught.value is marker


def test_numeric_error_details() -> None:
    """Given present numeric detail fields, when checked, then only marked fields are copied."""
    detail = _native.TYPES["rm_ode_error_detail"]()
    detail.set, detail.found_value = 16, 2.5
    with pytest.raises(ode.TooManyStepsError) as caught:
        _errors.check(3, detail)
    assert caught.value.found_value == 2.5
    assert caught.value.position is None
    assert not hasattr(caught.value, "index")
