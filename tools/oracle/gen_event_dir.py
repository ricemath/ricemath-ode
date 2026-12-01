"""Generate directional event references without calling the Rust implementation."""
from __future__ import annotations

import argparse
import platform
import sys
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy.integrate import solve_ivp

sys.path.insert(0, str(Path(__file__).resolve().parent))
from formulas import PROBLEMS, exact, rhs  # noqa: E402
from mirror import Mirror  # noqa: E402


def value(problem: str, y: list) -> object:
    """Evaluate the event function, including Kepler vertical position."""
    if problem == "decay":
        return y[0] - 0.5
    return y[1] if problem == "kepler" else y[0]


def mirrored(mirror: Mirror, case: tuple, y: list, tol: tuple) -> list:
    """Find the requested crossing with the independent numpy driver."""
    method, problem, direction, end = case
    tt = mirror.t
    previous = value(problem, y)
    hit: list = []

    def observe(step: tuple) -> bool:
        nonlocal previous
        ga, gb = previous, value(problem, step[3])
        previous = gb
        crossing = (ga < 0 <= gb if direction == 1 else
                    ga > 0 >= gb if direction == -1 else ga != 0 and ga * gb <= 0)
        if not crossing:
            return False
        lo, hi, glo = step[0], step[1], ga
        if gb == 0:
            hit.extend([1, hi, *step[3]])
            return True
        for _ in range(200):
            mid = lo + (hi - lo) / tt(2)
            if mid in (lo, hi):
                break
            gm = value(problem, mirror.hermite(step, mid))
            if (gm < 0) == (glo < 0):
                lo, glo = mid, gm
            else:
                hi = mid
        hit.extend([1, lo, *mirror.hermite(step, lo)])
        return True

    final, _ = mirror.drive(method, problem, (tt(0), tt(end)), y, tol, observe)
    return hit or [0, end, *final]


def reference(case: tuple, y: list) -> list:
    """Evaluate the first permitted exact root and state at 70 digits."""
    _, problem, direction, end = case
    if problem == "decay":
        guess = mp.log(2) if direction != 1 else mp.inf
    elif problem == "oscillator":
        guess = 3 * mp.pi / 2 if direction == 1 else mp.pi / 2
    else:
        a = -1 / (mp.mpf(y[3]) ** 2 - 2 / mp.mpf(y[0]))
        guess = (2 if direction == 1 else 1) * mp.pi * a ** mp.mpf("1.5")
    found = guess <= end
    root = mp.findroot(lambda t: value(problem, exact(problem, y, t)), guess) if found else end
    return [int(found), root, *exact(problem, y, root)]


def coarse(mirror: Mirror, case: tuple, y: list, tol: tuple) -> list:
    """Call scipy with a directed terminal event, ignoring the initial zero."""
    method, problem, direction, end = case

    def event(t: float, state: list) -> float:
        result = float(value(problem, state))
        return 1e-100 if t == 0 and result == 0 else result

    event.terminal = True
    event.direction = direction
    result = solve_ivp(lambda t, state: rhs(problem, t, state, mirror.k), (0, end),
                       [float(v) for v in y], method="RK23" if method == "bs23" else "RK45",
                       rtol=float(tol[0]), atol=float(tol[1]), events=event)
    return [int(bool(len(result.t_events[0]))), result.t[-1], *result.y[:, -1]]


def rows(dtype: type) -> list[str]:
    """Generate every method, problem, direction, span and tolerance combination."""
    mirror = Mirror(dtype)
    output = []
    for method in ("bs23", "dopri5"):
        for problem in ("decay", "oscillator", "kepler"):
            for direction in (-1, 0, 1):
                for end in (2, 7):
                    for tolerance in ((1e-3, 1e-5) if dtype == np.float32 else (1e-5, 1e-8)):
                        tol = (dtype(tolerance), dtype(tolerance / 100))
                        case = (method, problem, direction, end)
                        y = PROBLEMS[problem]["y0"](mirror.k)
                        oracle = reference(case, [float(v) for v in y])
                        measured = mirrored(mirror, case, y, tol)
                        x = coarse(mirror, case, y, tol)
                        for i, (o, m, xv) in enumerate(zip(oracle, measured, x, strict=True)):
                            unit = float(tol[1]) + float(tol[0]) * abs(float(o))
                            k = max(1.0, 4 * abs(float(m) - float(o)) / unit)
                            variant = "found" if i == 0 else "t" if i == 1 else "y"
                            fields = ["solve_event_dir", method, problem, direction, variant, "-",
                                      0, end, float(tol[0]), float(tol[1]), max(0, i - 2),
                                      mp.nstr(o, 75), k, 1, float(xv)]
                            output.append("\t".join(map(str, fields)))
        for direction in (2, -2):
            output.append(f"solve_event_dir\t{method}\tdecay\t{direction}\terror\tInvalidInput:direction"
                          "\t0\t2\t0.001\t0.00001\t0\t0\t1\t1\t0")
    return output


def main() -> None:
    """Write reproducible, versioned reference files for both float types."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 70
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    root.mkdir(exist_ok=True)
    header = (f"# gen_event_dir.py v1; date {args.date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; dps 70\n"
              "# Bound: k*(atol+rtol*abs(o))*scale; k=max(1,4*mirror_error/unit).\n"
              "# O: exact state and mpmath.findroot; X: scipy terminal directed event.\n"
              "function\tmethod\tproblem\tdirection\tvariant\terror\tt0\tt1\trtol\tatol\tindex\to\tk\tscale\tx\n")
    for dtype, name in ((np.float64, "event_dir.tsv"), (np.float32, "event_dir_f32.tsv")):
        (root / name).write_text(header + "\n".join(rows(dtype)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
