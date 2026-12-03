"""Print the lines of capi/examples/example.c, calling the C library through the package.

The public functions of the package cover the LU and Rosenbrock rows. The adaptive
solvers of this example are reached through the package's C bindings, `_native`.
Run: PYTHONPATH=python python3 python/examples/example.py
"""

import sys

from ricemath_ode import _native

DOPRI5, BS23, RK4 = 1, 0, 4
T = _native.TYPES
LIB = _native.LIB


@T["rm_ode_rhs"]
def oscillator(t, y, dy, n, ctx):
    dy[0], dy[1] = y[1], -y[0]


@T["rm_ode_rhs_f32"]
def oscillator_f32(t, y, dy, n, ctx):
    dy[0], dy[1] = y[1], -y[0]


@T["rm_ode_rhs"]
def decay(t, y, dy, n, ctx):
    dy[0] = -y[0]


@T["rm_ode_event_fn"]
def half(t, y, n, ctx):
    return y[0] - 0.5


def main() -> int:
    """Run the five calls of the C example and write one line for each."""
    options, options_f32 = T["rm_ode_options"](), T["rm_ode_options_f32"]()
    stats, event, detail = T["rm_ode_stats"](), T["rm_ode_event"](), T["rm_ode_error_detail"]()
    stages, length = T["size_t"](), T["size_t"]()
    y, work = (T["double"] * 2)(1, 0), (T["double"] * 20)()
    times, samples = (T["double"] * 3)(1, 2, 3), (T["double"] * 6)()
    y_f32, work_f32 = (T["float"] * 2)(1, 0), (T["float"] * 18)()
    ok = (
        LIB.rm_ode_default_options(options, None) == 0
        and LIB.rm_ode_default_options_f32(options_f32, None) == 0
        and LIB.rm_ode_method_stages(DOPRI5, stages, None) == 0
        and LIB.rm_ode_work_len(stages, 2, length, None) == 0
        and length.value <= 18
    )
    if not ok:
        return 1
    n = length.value
    options.rtol, options.atol = 1e-8, 1e-10
    if LIB.rm_ode_solve(DOPRI5, oscillator, None, 0, 10, y, 2, options, work, n, stats, None):
        return 1
    sys.stdout.write(
        "solve: %.15g %.15g steps=%d accepted=%d rejected=%d evaluations=%d jacobians=%d\n"
        % (y[0], y[1], stats.steps, stats.accepted, stats.rejected, stats.evaluations, stats.jacobians)
    )
    y[0], y[1] = 1, 0
    if LIB.rm_ode_solve_dense(
        BS23, oscillator, None, 0, y, 2, times, 3, samples, 6, options, work, n, stats, None
    ):
        return 1
    sys.stdout.write("dense: " + " ".join("%.15g" % v for v in samples) + "\n")
    y[0] = 1
    if LIB.rm_ode_solve_event(DOPRI5, decay, half, None, 0, 2, y, 1, options, work, n + 1, event, None):
        return 1
    sys.stdout.write("event: found=%d t=%.15g\n" % (event.found, event.t))
    options_f32.rtol, options_f32.atol = 1e-5, 1e-7
    if LIB.rm_ode_solve_f32(
        DOPRI5, oscillator_f32, None, 0, 10, y_f32, 2, options_f32, work_f32, n, stats, None
    ):
        return 1
    sys.stdout.write("solve_f32: %.6g %.6g\n" % (y_f32[0], y_f32[1]))
    code = LIB.rm_ode_solve(RK4, oscillator, None, 0, 10, y, 2, options, work, n, stats, detail)
    sys.stdout.write(
        "rk4: code=%d kind=%d name=%s argument=%d field=%s reason=%s\n"
        % (
            code,
            LIB.rm_ode_error_kind(code),
            LIB.rm_ode_error_kind_name(code).decode(),
            code // 256 - 1,
            detail.field.decode(),
            detail.reason.decode(),
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
