"""Print the lines of capi/examples/example.c, calling the C library through the package.

The public functions of the package cover the LU and Rosenbrock rows. The adaptive
solvers of this example are reached through the package's C bindings, `_native`.
Run: PYTHONPATH=python python3 python/examples/example.py
"""

from __future__ import annotations

import sys

from ricemath_ode import _native

DOPRI5, BS23, RK4 = 1, 0, 4
T = _native.TYPES
LIB = _native.LIB


def _oscillator(
    t: float,
    y: _native.c._Pointer[_native.c.c_double] | _native.c._Pointer[_native.c.c_float],
    dy: _native.c._Pointer[_native.c.c_double] | _native.c._Pointer[_native.c.c_float],
    n: int,
    ctx: int | None,
) -> None:
    """Harmonic oscillator body, shared by the f64 and f32 callbacks."""
    del t, n, ctx
    dy[0], dy[1] = y[1], -y[0]


oscillator = T["rm_ode_rhs"](_oscillator)
oscillator_f32 = T["rm_ode_rhs_f32"](_oscillator)


@T["rm_ode_rhs"]
def decay(
    t: float,
    y: _native.c._Pointer[_native.c.c_double],
    dy: _native.c._Pointer[_native.c.c_double],
    n: int,
    ctx: int | None,
) -> None:
    """Exponential decay."""
    del t, n, ctx
    dy[0] = -y[0]


@T["rm_ode_event_fn"]
def half(t: float, y: _native.c._Pointer[_native.c.c_double], n: int, ctx: int | None) -> float:
    """Event function: zero when the state is one half."""
    del t, n, ctx
    return y[0] - 0.5


def set_fields(target: _native.c.Structure, **fields: float) -> None:
    """Set the named fields of a ctypes struct."""
    for name, value in fields.items():
        setattr(target, name, value)


def main() -> int:
    """Run the five calls of the C example and write one line for each."""
    options, options_f32 = T["rm_ode_options"](), T["rm_ode_options_f32"]()
    stats, event, detail = T["rm_ode_stats"](), T["rm_ode_event"](), T["rm_ode_error_detail"]()
    stages, length = T["size_t"](), T["size_t"]()
    y, work = (T["double"] * 2)(1, 0), (T["double"] * 20)()
    times, samples = (T["double"] * 3)(1, 2, 3), (T["double"] * 6)()
    y_f32, work_f32 = (T["float"] * 2)(1, 0), (T["float"] * 18)()
    codes = (
        LIB.rm_ode_default_options(options, None),
        LIB.rm_ode_default_options_f32(options_f32, None),
        LIB.rm_ode_method_stages(DOPRI5, stages, None),
        LIB.rm_ode_work_len(stages, 2, length, None),
    )
    ok = not any(codes) and length.value <= 18
    if not ok:
        return 1
    n = length.value
    set_fields(options, rtol=1e-8, atol=1e-10)
    if LIB.rm_ode_solve(DOPRI5, oscillator, None, 0, 10, y, 2, options, work, n, stats, None):
        return 1
    counts = (stats.steps, stats.accepted, stats.rejected, stats.evaluations, stats.jacobians)
    sys.stdout.write(
        f"solve: {y[0]:.15g} {y[1]:.15g} steps={counts[0]} accepted={counts[1]} "
        f"rejected={counts[2]} evaluations={counts[3]} jacobians={counts[4]}\n"
    )
    y[0], y[1] = 1, 0
    if LIB.rm_ode_solve_dense(
        BS23, oscillator, None, 0, y, 2, times, 3, samples, 6, options, work, n, stats, None
    ):
        return 1
    sys.stdout.write("dense: " + " ".join(f"{v:.15g}" for v in samples) + "\n")
    y[0] = 1
    if LIB.rm_ode_solve_event(
        DOPRI5, decay, half, None, 0, 2, y, 1, options, work, n + 1, event, None
    ):
        return 1
    sys.stdout.write(f"event: found={event.found} t={event.t:.15g}\n")
    set_fields(options_f32, rtol=1e-5, atol=1e-7)
    if LIB.rm_ode_solve_f32(
        DOPRI5, oscillator_f32, None, 0, 10, y_f32, 2, options_f32, work_f32, n, stats, None
    ):
        return 1
    sys.stdout.write(f"solve_f32: {y_f32[0]:.6g} {y_f32[1]:.6g}\n")
    code = LIB.rm_ode_solve(RK4, oscillator, None, 0, 10, y, 2, options, work, n, stats, detail)
    sys.stdout.write(
        f"rk4: code={code} kind={LIB.rm_ode_error_kind(code)} "
        f"name={LIB.rm_ode_error_kind_name(code).decode()} argument={code // 256 - 1} "
        f"field={detail.field.decode()} reason={detail.reason.decode()}\n"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
