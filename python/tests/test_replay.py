"""Replay native fixture calls through the Python package, comparing widened IEEE bits."""

import ctypes as c
import importlib
import inspect
import math
import os
import struct
from collections.abc import Callable, Sequence
from pathlib import Path
from typing import NamedTuple

import pyrmathode as ode
import pytest
from pyrmathode import _functions, _native

# The ctypes error layer: pyrmathode._errors names the pyo3 module when that module is present.
_errors = importlib.import_module("pyrmathode._errors")

TRIG: dict[float, tuple[float, float]] = {}


# Native function numbers and integer argument positions from wasm/src/lib.rs.
# Six functions currently expose the package's ctypes API only.
FUNCTIONS = {
    0: ("error_norm", (2,)),
    1: ("initial_step", (0, 3, 8, 9)),
    2: ("hermite", (3,)),
    3: ("step", (0, 1, 4)),
    5: ("solve", (0, 1, 8, 9)),
    6: ("solve_with", (0, 1, 2, 9, 10)),
    14: ("lu_factor", (0,)),
    15: ("lu_solve", (0,)),
}
FUNCTIONS.update(
    {
        i: (name, ())
        for i, name in enumerate(
            [
                "error_norm",
                "initial_step",
                "hermite",
                "step",
                "work_len",
                "solve",
                "solve_with",
                "solve_dense",
                "solve_integral",
                "solve_event",
                "solve_event_dir",
                "solve_fixed",
                "richardson_work_len",
                "solve_fixed_richardson",
                "lu_factor",
                "lu_solve",
                "band_len",
                "band_lu_factor",
                "band_lu_solve",
                "lu_det",
                "lu_solve_transpose",
                "band_lu_det",
                "matrix_norm1",
                "lu_rcond1",
                "rosenbrock23_work_len",
                "fd_jacobian",
                "rosenbrock23_step",
                "rosenbrock23",
                "rosenbrock23_fd_work_len",
                "rosenbrock23_fd",
            ]
        )
        if i not in FUNCTIONS
    }
)


class Row(NamedTuple):
    """One native call, retaining bit strings rather than decimal approximations."""

    precision: str
    number: int
    label: str
    arguments: str
    results: str
    status: int
    field: str


def read_rows() -> tuple[list[Row], int]:
    """Decode R rows and require a single END count and an explicit results path."""
    path = os.environ.get("RICEMATH_ODE_RESULTS")
    assert path, "RICEMATH_ODE_RESULTS must name the native fixture_results.tsv"
    lines = Path(path).read_text().splitlines()
    for line in lines:
        if line.startswith("T\t"):
            _, t, sin, cos = line.split("\t")
            values = [struct.unpack(">d", bytes.fromhex(v))[0] for v in (t, sin, cos)]
            TRIG[values[0]] = values[1], values[2]
    ends = [int(line.removeprefix("END ")) for line in lines if line.startswith("END ")]
    assert len(ends) == 1, "expected exactly one END count"
    rows = []
    for line in lines:
        if line.startswith("R\t"):
            _, precision, number, label, arguments, results, status, field = line.split("\t")[:8]
            assert precision in ("f32", "f64"), precision
            rows.append(Row(precision, int(number), label, arguments, results, int(status), field))
    return rows, ends[0]


def problem(number: int, suffix: str) -> Callable:
    """Evaluate fixture problems with one rounding per arithmetic operation."""
    scalar = c.c_float if suffix else c.c_double

    def r(value: float) -> float:
        return scalar(value).value

    def rhs(t: float, y: Sequence[float], dy: list[float]) -> None:
        if number == 0:
            dy[0] = -y[0]
        elif number == 1:
            dy[0], dy[1] = y[1], -y[0]
        elif number == 2:
            dy[0] = r(y[0] * r(1 - y[0]))
        elif number == 3:
            dy[0] = r(-r(2 * t) * y[0])
        elif number == 4:
            a, b, u, v = y
            r2 = r(r(a * a) + r(b * b))
            r3 = r(r2 * r(math.sqrt(r2)))
            dy[0], dy[1], dy[2], dy[3] = u, v, r(-a / r3), r(-b / r3)
        elif number == 5:
            a, b = y
            dy[0], dy[1] = r(r(-501 * a) + r(500 * b)), r(r(500 * a) + r(-501 * b))
        else:
            assert number == 6, number
            dy[0] = r(r(-10000 * r(y[0] - r(TRIG[t][0]))) + r(TRIG[t][1]))

    return rhs


def invoke_public(call: Callable, values: dict) -> None:
    """Call a public package function with lists; copy the lists and result back to C storage."""
    params = list(inspect.signature(call).parameters)
    args = []
    for key in params:
        value = values.get("py_" + key, values.get(key))
        args.append(list(value) if isinstance(value, c.Array) else value)
    result = call(*args)
    for key, value in zip(params, args, strict=True):
        if isinstance(values.get(key), c.Array):
            values[key][:] = value
    out = values.get("out")
    if result is None or out is None:
        return
    if isinstance(out, c.Structure):
        for field in out._fields_:
            setattr(out, field[0], getattr(result, field[0]))
    else:
        out.value = result


def invoke(name: str, suffix: str, values: dict) -> object:
    """Call the package function, else the C declaration, raising the package exception.

    A function of the public package API runs through ``pyrmathode`` (the pyo3 module
    ``pyrmathode._native_pyo3`` when it is present); the other functions run through ctypes.
    """
    public = getattr(ode, name + suffix, None)
    if public is not None:
        invoke_public(public, values)
        return values.get("out")
    detail = _native.TYPES["rm_ode_error_detail"]()
    fields = next(v[1] for v in _native.PROTOTYPES if v[0] == "rm_ode_" + name + suffix)
    code = getattr(_native.LIB, "rm_ode_" + name + suffix)(
        *(detail if key == "detail" else values[key] for key, _ in fields)
    )
    assert code == detail.code
    _errors.check(code, detail)
    return values.get("out")


def run_call(row: Row) -> list[float]:
    """Run one decoded call with fresh buffers; suitable for concurrent replay imports."""
    name, integers = FUNCTIONS[row.number]
    args = (
        []
        if row.arguments == "-"
        else [struct.unpack(">d", bytes.fromhex(v))[0] for v in row.arguments.split(",")]
    )
    for index in integers:
        assert args[index].is_integer(), (row.label, index)
        args[index] = int(args[index])
    suffix = "_f32" if row.precision == "f32" else ""
    scalar = c.c_float if suffix else c.c_double

    def array(values: Sequence[float]) -> c.Array:
        return (scalar * len(values))(*values)

    if row.number not in (0, 1, 2, 3, 5, 6, 14, 15):
        return extended_call(name, suffix, args, array)
    if name in ("lu_factor", "lu_solve"):
        n = int(args[0])
        a = args[1 : 1 + n * n]
        tail = args[1 + n * n :]
        pivots = [0] * n if name == "lu_factor" else [int(v) for v in tail[:n]]
        call = getattr(ode, name + suffix)
        if name == "lu_factor":
            call(a, n, pivots)
            return a + pivots
        b = tail[n:]
        call(a, n, pivots, b)
        return b
    if name == "error_norm":
        atol, rtol = args[:2]
        n = int(args[2])
        out = scalar()
        invoke(
            name,
            suffix,
            {
                "err": array(args[3 : 3 + n]),
                "y0": array(args[3 + n : 3 + 2 * n]),
                "y1": array(args[3 + 2 * n :]),
                "n": n,
                "atol": atol,
                "rtol": rtol,
                "out": out,
            },
        )
        return [out.value]
    if name == "hermite":
        t, t0, t1 = args[:3]
        n = int(args[3])
        y0, y1, f0, f1 = [array(args[4 + i * n : 4 + (i + 1) * n]) for i in range(4)]
        accepted = _native.TYPES["rm_ode_accepted" + suffix](t0, t1, y0, y1, f0, f1, n)
        out = array([0] * n)
        invoke(name, suffix, {"step": accepted, "t": t, "out": out, "out_len": n})
        return list(out)
    return run_solver(name, suffix, args, array)


def run_solver(name: str, suffix: str, args: list[float], array: Callable) -> list[float]:
    """Translate callback and solver layouts into the package's C declarations."""
    offset = 0 if name == "initial_step" else 1
    f = _functions.callback(
        problem(int(args[offset]), suffix), _native.TYPES["rm_ode_rhs" + suffix], []
    )
    if name == "step":
        method, _, t, h = args[:4]
        n = int(args[4])
        y, k = array(args[5 : 5 + n]), array(args[5 + n :])
        out, err = array([0] * n), array([0] * n)
        invoke(
            name,
            suffix,
            {
                "method": method,
                "f": f,
                "ctx": None,
                "t": t,
                "h": h,
                "n": n,
                "y": y,
                "k": k,
                "k_len": len(k),
                "y_new": out,
                "err": err,
                "out": out,
            },
        )
        return list(out) + list(err)
    with_observer = name == "solve_with"
    start = 4
    if name == "initial_step":
        _, t0, t1 = args[:3]
    else:
        start = 5 if with_observer else 4
        t0, t1 = args[start - 2 : start]
    options = _native.TYPES["rm_ode_options" + suffix](*args[start : start + 5])
    n = int(args[start + 5])
    y = array(args[start + 6 : start + 6 + n])
    work = array([0] * ((2 if name == "initial_step" else (4, 7, 6, 6, 4)[int(args[0])] + 2) * n))
    values = {
        "f": f,
        "ctx": None,
        "t0": t0,
        "t1": t1,
        "y": y,
        "n": n,
        "options": options,
        "work": work,
        "work_len": len(work),
    }
    if name == "initial_step":
        out = (c.c_float if suffix else c.c_double)()
        values.update(q=int(args[3]), f0=array(args[start + 6 + n :]), out=out)
        invoke(name, suffix, values)
        return [out.value]
    stats = _native.TYPES["rm_ode_stats"]()
    values.update(method=args[0], out=stats)
    if with_observer:
        values["observe"] = _native.TYPES["rm_ode_observer" + suffix](lambda *_: 0)
    invoke(name, suffix, values)
    return list(y) + [getattr(stats, key) for key, _ in stats._fields_]


class ReplayCall:
    """A cursor and caller-owned C storage for one supplementary replay call."""

    def __init__(self, name: str, suffix: str, args: list[float], array: Callable) -> None:
        """Keep each call's cursor, precision and workspace independent."""
        self.name, self.suffix, self.args, self.array = name, suffix, list(args), array
        self.scalar = c.c_float if suffix else c.c_double
        self.values: dict = {"ctx": None}

    def take(self) -> float:
        """Read the next packed number."""
        return self.args.pop(0)

    def count(self) -> int:
        """Read an integer slot."""
        return int(self.take())

    def vec(self, n: int) -> c.Array:
        """Read a precision-selected vector."""
        return self.array([self.take() for _ in range(n)])

    def indexes(self, n: int) -> c.Array:
        """Read pivot indices without rounding through the selected precision."""
        return (c.c_size_t * n)(*[self.count() for _ in range(n)])


def extended_call(name: str, suffix: str, args: list[float], array: Callable) -> list[float]:
    """Translate supplementary layouts into binding declarations."""
    ctx = ReplayCall(name, suffix, args, array)
    values, count = ctx.values, ctx.count
    if name in (
        "work_len",
        "richardson_work_len",
        "band_len",
        "rosenbrock23_work_len",
        "rosenbrock23_fd_work_len",
    ):
        keys = (
            ("n", "kl", "ku")
            if name == "band_len"
            else ("stages", "n")
            if name in ("work_len", "richardson_work_len")
            else ("n",)
        )
        values.update({key: count() for key in keys})
        values["out"] = c.c_size_t()
        invoke(
            name,
            "" if name in ("work_len", "richardson_work_len", "rosenbrock23_work_len") else suffix,
            values,
        )
        return [values["out"].value]
    if name.startswith(("lu_", "band_lu_", "matrix_norm")):
        return extended_linalg(ctx)
    return extended_solver(ctx)


def extended_linalg(ctx: ReplayCall) -> list[float]:
    """Replay a linear algebra layout with caller-owned buffers."""
    name, suffix, values = ctx.name, ctx.suffix, ctx.values
    take, count, vec = ctx.take, ctx.count, ctx.vec
    indexes, scalar, array = ctx.indexes, ctx.scalar, ctx.array
    n = count()
    kl, ku = (count(), count()) if name.startswith("band_") else (0, 0)
    if name == "lu_rcond1":
        values["anorm"] = take()
    key = "ab" if name.startswith("band_") else "a"
    values.update(n=n, kl=kl, ku=ku)
    values[key] = vec(n * (2 * kl + ku + 1) if key == "ab" else n * n)
    values[key + "_len"] = len(values[key])
    if "factor" in name:
        values["pivots"] = (c.c_size_t * n)()
    elif name != "matrix_norm1":
        values["pivots"] = indexes(n)
    values["pivots_len"] = n
    if "solve" in name:
        values["b"], values["b_len"] = vec(n), n
    values["work"], values["work_len"] = array([0] * (2 * n)), 2 * n
    values["out"] = scalar()
    invoke(name, suffix, values)
    if "factor" in name:
        return list(values[key]) + list(values["pivots"])
    return list(values["b"]) if "solve" in name else [values["out"].value]


def solver_callbacks(ctx: ReplayCall) -> None:
    """Build analytic Jacobian and event callbacks for the replay."""
    name, suffix, values = ctx.name, ctx.suffix, ctx.values
    count, scalar = ctx.count, ctx.scalar
    analytic = name in ("rosenbrock23", "rosenbrock23_step")
    event = name in ("solve_event", "solve_event_dir")
    if analytic:
        jp = count()

        def jac(t: float, y: Sequence[float], jy: c.Array, jt: c.Array) -> None:
            def r(v: float) -> float:
                return scalar(v).value

            data = (
                [-1, 0]
                if jp == 0
                else [0, 1, -1, 0, 0, 0]
                if jp == 1
                else [r(1 - r(2 * y[0])), 0]
                if jp == 2
                else [r(-2 * t), r(-2 * y[0])]
                if jp == 3
                else [-501, 500, 500, -501, 0, 0]
                if jp == 5
                else [-10000, r(r(10000 * r(TRIG[t][1])) - r(TRIG[t][0]))]
            )
            for i, v in enumerate(data[: len(jy)]):
                jy[i] = v
            for i, v in enumerate(data[len(jy) :]):
                jt[i] = v

        values["jac"] = _functions.callback(jac, _native.TYPES["rm_ode_jac" + suffix], [])
        values["py_jac"] = jac
    if event:
        gp = count()

        def guard(_t: float, y: c.Array, _n: int, _ctx: object) -> float:
            return scalar(y[0] - scalar(0.5).value).value if gp == 0 else y[1 if gp == 4 else 0]

        values["g"] = _native.TYPES["rm_ode_event_fn" + suffix](guard)


def solver_times(ctx: ReplayCall) -> None:
    """Decode times, tolerances and direction in native order."""
    name, suffix, values = ctx.name, ctx.suffix, ctx.values
    take, count = ctx.take, ctx.count
    fixed = name in ("solve_fixed", "solve_fixed_richardson")
    if name == "fd_jacobian":
        values["t"] = take()
    elif name == "rosenbrock23_step":
        values["t"], values["h"] = take(), take()
    else:
        values["t0"] = take()
        if name != "solve_dense":
            values["t1"] = take()
        if fixed:
            values["steps"] = count()
        else:
            o = [take() for _ in range(5)]
            o[-1] = int(o[-1])
            values["options"] = _native.TYPES["rm_ode_options" + suffix](*o)
        if name == "solve_event_dir":
            values["direction"] = int(take())


def solver_buffers(ctx: ReplayCall) -> int:
    """Allocate output and workspace storage for a decoded call."""
    name, suffix, values = ctx.name, ctx.suffix, ctx.values
    count, vec, array = ctx.count, ctx.vec, ctx.array
    event = name in ("solve_event", "solve_event_dir")
    n = count()
    times = count() if name == "solve_dense" else 0
    values["n"], values["y"] = n, vec(n)
    if name == "solve_dense":
        values["t_out"], values["t_out_len"] = vec(times), times
        values["y_out"], values["y_out_len"] = array([0] * (n * times)), n * times
    if name == "fd_jacobian":
        values["f0"], values["f0_len"] = vec(n), n
        values["jy"], values["jy_len"] = array([0] * (n * n)), n * n
        values["jt"], values["jt_len"] = array([0] * n), n
    if name == "solve_integral":
        values["integral"], values["integral_len"] = vec(n), n
    if name == "solve_fixed_richardson":
        values["err"], values["err_len"] = array([0] * n), n
    values["pivots"], values["pivots_len"] = (c.c_size_t * n)(), n
    work_len = (
        n * n + 12 * n
        if name.startswith("rosenbrock")
        else 2 * n
        if name == "fd_jacobian"
        else 16 * n
    )
    values["work"], values["work_len"] = array([0] * work_len), work_len
    if name == "rosenbrock23_step":
        values["out"], values["out_len"] = array([0] * (2 * n)), 2 * n
    else:
        values["out"] = _native.TYPES["rm_ode_event" + suffix if event else "rm_ode_stats"]()
    return n


def extended_solver(ctx: ReplayCall) -> list[float]:
    """Replay the callback solver layouts."""
    name, suffix, values = ctx.name, ctx.suffix, ctx.values
    count = ctx.count
    event = name in ("solve_event", "solve_event_dir")
    if name.startswith("solve"):
        values["method"] = count()
    p = count()
    values["py_f"] = problem(p, suffix)
    values["f"] = _functions.callback(values["py_f"], _native.TYPES["rm_ode_rhs" + suffix], [])
    solver_callbacks(ctx)
    solver_times(ctx)
    solver_buffers(ctx)
    invoke(name, suffix, values)
    if name == "fd_jacobian":
        return list(values["jy"]) + list(values["jt"])
    if name == "rosenbrock23_step":
        return list(values["out"])
    out = list(values["y_out"]) if name == "solve_dense" else []
    out += list(values["y"])
    for key in ("integral", "err"):
        if key in values:
            out += list(values[key])
    stats = values["out"]
    if event:
        out += [stats.found, stats.t]
        stats = stats.stats
    return out + [getattr(stats, key) for key, _ in stats._fields_]


def compare_call(row: Row) -> str | None:
    """Compare one call's bits, exception status and name; return a diagnostic on mismatch."""
    name, _ = FUNCTIONS[row.number]
    expected_status = row.status
    # The native stream has no C argument positions. Add the C position to its
    # expected InvalidInput status, while still comparing the entire Python status.
    if row.status == 1:
        field = (
            "options"
            if row.field in ("rtol", "atol", "first_step", "max_step", "max_steps")
            else row.field
        )
        field = "method" if field == "tableau" else field
        fields = next(v[1] for v in _native.PROTOTYPES if v[0] == "rm_ode_" + name)
        positions = [key for key, _ in fields]
        if field in positions:
            expected_status += 256 * (positions.index(field) + 1)
    try:
        bits = ",".join(struct.pack(">d", v).hex() for v in run_call(row)) or "-"
        actual = (0, "-", bits)
    except (ode.OdeError, _errors.OdeError) as error:
        actual = (error.status, error.name or "-", "-")
    expected = (expected_status, row.field, row.results)
    return (
        None
        if actual == expected
        else f"{row.label} {row.precision} {name}: Python {actual}, native {expected}"
    )


def test_fixture_rows_replay() -> None:
    """Given native rows, when Python replays each call, then bits, status and field agree."""
    rows, _ = read_rows()
    differences = [difference for row in rows if (difference := compare_call(row)) is not None]
    assert not differences, f"{len(differences)} differences:\n" + "\n".join(differences[:10])

    success = next(row for row in rows if row.status == 0 and row.results != "-")
    failure = next(row for row in rows if row.status != 0)
    bits = success.results.split(",")
    bits[0] = f"{int(bits[0], 16) ^ 1:016x}"
    assert compare_call(success._replace(results=",".join(bits))) is not None
    assert compare_call(failure._replace(status=0)) is not None
    assert compare_call(failure._replace(field="wrong_field")) is not None


def test_every_function_covered() -> None:
    """Given native rows, when decoded, then each function has an adapter and END agrees."""
    rows, count = read_rows()
    assert rows
    assert len(rows) == count
    assert {row.number for row in rows} <= FUNCTIONS.keys()
    for name, _ in FUNCTIONS.values():
        for suffix in ("", "_f32"):
            assert callable(
                getattr(
                    _native.LIB,
                    "rm_ode_"
                    + name
                    + (
                        ""
                        if name in ("work_len", "richardson_work_len", "rosenbrock23_work_len")
                        else suffix
                    ),
                )
            )


def test_replay_runs_through_pyo3() -> None:
    """Given RICEMATH_ODE_EXPECT_PYO3=1, when pyrmathode loads, then the pyo3 module is in use."""
    if os.environ.get("RICEMATH_ODE_EXPECT_PYO3") != "1":
        pytest.skip("RICEMATH_ODE_EXPECT_PYO3 is not 1")
    native_pyo3 = importlib.import_module("pyrmathode._native_pyo3")
    assert ode.OdeError is native_pyo3.OdeError
    routed = {name for name, _ in FUNCTIONS.values() if hasattr(ode, name)}
    assert {"lu_factor", "lu_solve", "rosenbrock23", "fd_jacobian"} <= routed
    for name in routed:
        for suffix in ("", "_f32"):
            call = getattr(ode, name + suffix, None)
            assert call is None or call.__module__ == "pyrmathode._native_pyo3", name


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when loading rows, then failure names the variable."""
    monkeypatch.delenv("RICEMATH_ODE_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_ODE_RESULTS"):
        read_rows()
