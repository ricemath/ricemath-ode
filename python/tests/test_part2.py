"""Exercise both precisions of the linalg and Rosenbrock C bindings."""

import ctypes as c
import struct

import pytest
import ricemath_ode as ode
from ricemath_ode import _native


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("n", [1, 2])
def test_work_lengths(suffix: str, n: int) -> None:
    """Given dimensions, when queried, then the core storage lengths return."""
    assert getattr(ode, "band_len" + suffix)(n, 1, 1) == 4 * n
    assert getattr(ode, "rosenbrock23_work_len" + suffix)(n) == n * n + 9 * n
    assert getattr(ode, "rosenbrock23_fd_work_len" + suffix)(n) == n * n + 12 * n


# Hex bit patterns recorded from one direct Rust core run, for f64 then f32.
EXPECTED = [
    [
        ["4000000000000000"],
        ["4000000000000000"],
        ["4000000000000000"],
        ["4000000000000000"],
        ["4000000000000000"],
        ["3ff0000000000000"],
        ["0", "0", "4000000000000000", "0"],
        ["4000000000000000"],
        ["4000000000000000"],
        ["bff0000000000000", "0"],
        ["3fecf4201a17d889", "3f03717bdc38cdde"],
        ["3fecf4478007ae6f"],
        ["3fecf4478007ae6f"],
    ],
    [
        ["4010000000000000", "4020000000000000", "0", "4000000000000000"],
        ["3ff0000000000000", "3ff0000000000000"],
        ["c020000000000000"],
        ["4010000000000000", "3fe0000000000000"],
        ["4024000000000000"],
        ["3fb1111111111111"],
        ["0", "0", "4010000000000000", "0", "0", "4020000000000000", "4000000000000000", "0"],
        ["3ff0000000000000", "3ff0000000000000"],
        ["c020000000000000"],
        ["bff0000000000000", "0", "0", "bff0000000000000", "0", "0"],
        ["3fecf4201a17d889", "3fecf4201a17d889", "3f03717bdc38cdde", "3f03717bdc38cdde"],
        ["3fecf4478007ae6f", "3fecf4478007ae6f"],
        ["3fecf4478007ae6f", "3fecf4478007ae6f"],
    ],
    [
        ["40000000"],
        ["40000000"],
        ["40000000"],
        ["40000000"],
        ["40000000"],
        ["3f800000"],
        ["0", "0", "40000000", "0"],
        ["40000000"],
        ["40000000"],
        ["bf800000", "0"],
        ["3f67a101", "381b8aab"],
        ["3f67a23c"],
        ["3f67a23c"],
    ],
    [
        ["40800000", "41000000", "0", "40000000"],
        ["3f800000", "3f800000"],
        ["c1000000"],
        ["40800000", "3f000000"],
        ["41200000"],
        ["3d888889"],
        ["0", "0", "40800000", "0", "0", "41000000", "40000000", "0"],
        ["3f800000", "3f800000"],
        ["c1000000"],
        ["bf800000", "0", "0", "bf800000", "0", "0"],
        ["3f67a101", "3f67a101", "381b8aab", "381b8aab"],
        ["3f67a23c", "3f67a23c"],
        ["3f67a23c", "3f67a23c"],
    ],
]


NAMES = (
    "lu_factor",
    "lu_solve",
    "lu_det",
    "lu_solve_transpose",
    "matrix_norm1",
    "lu_rcond1",
    "band_lu_factor",
    "band_lu_solve",
    "band_lu_det",
    "fd_jacobian",
    "rosenbrock23_step",
    "rosenbrock23",
    "rosenbrock23_fd",
)


def rhs(_t: float, y: object, dy: object) -> None:
    """Evaluate the same decay problem as the direct Rust run."""
    dy[:] = [-v for v in y]


def jac(_t: float, y: object, jy: object, jt: object) -> None:
    """Write the row-major analytic decay Jacobian."""
    jy[:] = [-1 if i == j else 0 for i in range(len(y)) for j in range(len(y))]
    jt[:] = [0] * len(y)


def run(name: str, suffix: str, n: int, f: object = rhs, j: object = jac) -> list:
    """Run one wrapper with its caller-owned buffers and return observable output."""
    call = getattr(ode, name + suffix)
    a, b, pivots = ([2] if n == 1 else [0, 2, 4, 8]), ([4] if n == 1 else [2, 12]), [0] * n
    ab = [0, 0, 2, 0] if n == 1 else [0, 0, 0, 4, 0, 2, 8, 0]
    y, work, out, jy, jt = [1] * n, [0] * (n * n + 12 * n), [0] * (2 * n), [0] * (n * n), [0] * n
    options = _native.TYPES["rm_ode_options" + suffix]()
    detail = _native.TYPES["rm_ode_error_detail"]()
    assert getattr(_native.LIB, "rm_ode_default_options" + suffix)(options, detail) == 0
    if name.startswith("lu_") and name != "lu_factor":
        getattr(ode, "lu_factor" + suffix)(a, n, pivots)
    if name in ("band_lu_solve", "band_lu_det"):
        getattr(ode, "band_lu_factor" + suffix)(ab, n, 1, 1, pivots)
    arguments = {
        "lu_factor": (a, n, pivots),
        "lu_solve": (a, n, pivots, b),
        "lu_det": (a, n, pivots),
        "lu_solve_transpose": (a, n, pivots, b),
        "matrix_norm1": (a, n),
        "lu_rcond1": (a, n, pivots, 2 if n == 1 else 10, work),
        "band_lu_factor": (ab, n, 1, 1, pivots),
        "band_lu_solve": (ab, n, 1, 1, pivots, b),
        "band_lu_det": (ab, n, 1, 1, pivots),
        "fd_jacobian": (f, 0, y, [-1] * n, jy, jt, work),
        "rosenbrock23_step": (f, j, 0, 0.1, y, out, work, pivots),
        "rosenbrock23": (f, j, 0, 0.1, y, options, work, pivots),
        "rosenbrock23_fd": (f, 0, 0.1, y, options, work, pivots),
    }
    result = call(*arguments[name])
    outputs = {
        "lu_factor": a,
        "band_lu_factor": ab,
        "lu_solve": b,
        "band_lu_solve": b,
        "lu_solve_transpose": b,
        "fd_jacobian": jy + jt,
        "rosenbrock23_step": out,
        "rosenbrock23": y,
        "rosenbrock23_fd": y,
    }
    return outputs.get(name, [result])


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("n", [1, 2])
def test_core_bits(name: str, suffix: str, n: int) -> None:
    """Given two valid inputs, when each wrapper runs, then direct Rust bits match."""
    code = "f" if suffix else "d"
    actual = [
        format(int.from_bytes(struct.pack("<" + code, v), "little"), "x")
        for v in run(name, suffix, n)
    ]
    assert actual == EXPECTED[(2 if suffix else 0) + n - 1][NAMES.index(name)]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    "name", ["fd_jacobian", "rosenbrock23_step", "rosenbrock23", "rosenbrock23_fd"]
)
@pytest.mark.parametrize("which", ["f", "jac"])
def test_callback_exception(name: str, suffix: str, which: str) -> None:
    """Given a failing callback, when C returns, then the same exception is raised."""
    if which == "jac" and name in ("fd_jacobian", "rosenbrock23_fd"):
        return
    error = RuntimeError("callback failed")

    def fail(*_args: object) -> None:
        raise error

    with pytest.raises(RuntimeError) as caught:
        run(name, suffix, 1, fail if which == "f" else rhs, fail if which == "jac" else jac)
    assert caught.value is error


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid module inputs, when called, then C status and detail survive."""
    with pytest.raises(ode.InvalidInputError) as caught:
        getattr(ode, "lu_factor" + suffix)([], 0, [])
    assert (caught.value.status, caught.value.name, caught.value.position) == (769, "n", 2)
    assert caught.value.reason == "must be positive"
    scalar = c.c_float if suffix else c.c_double
    detail = _native.TYPES["rm_ode_error_detail"]()
    buffer, pivots = (scalar * 1)(1), (c.c_size_t * 1)()
    fn = _native.TYPES["rm_ode_rhs" + suffix](lambda *_: None)
    jn = _native.TYPES["rm_ode_jac" + suffix](lambda *_: None)
    code = getattr(_native.LIB, "rm_ode_rosenbrock23_step" + suffix)(
        fn, jn, None, float("nan"), 0.1, buffer, 1, buffer, 0, buffer, 0, pivots, 1, detail
    )
    with pytest.raises(ode.InvalidInputError) as caught:
        getattr(ode, "rosenbrock23_step" + suffix)(rhs, jac, float("nan"), 0.1, [1], [], [], [0])
    assert (caught.value.status, caught.value.name, caught.value.reason, caught.value.position) == (
        code,
        detail.field.decode(),
        detail.reason.decode(),
        3,
    )
