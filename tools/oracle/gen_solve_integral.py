"""Generate solution integrals with independent exact, float mirror and scipy routes."""
from __future__ import annotations

import argparse
import importlib
import math
import platform
import sys
from itertools import groupby, product
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mirror import Mirror

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
solve_ivp = importlib.import_module("scipy.integrate").solve_ivp


class IntegralMirror(Mirror):
    """Extend the reference problem catalog with a cubic solution."""

    def rhs(self, problem: str, t: object, y: list) -> list:
        """Evaluate the polynomial RHS or an existing catalog problem."""
        return [self.t(3) * t * t] if problem == "cubic" else super().rhs(problem, t, y)


def measured(mirror: Mirror, case: tuple, y: list, tol: tuple) -> tuple:
    """Sum exact Hermite integrals in the float mirror."""
    tt = mirror.t
    total = [tt(0) for _ in y]
    def observe(step: tuple) -> bool:
        h = step[1] - step[0]
        for i, (a, b, fa, fb) in enumerate(zip(*step[2:], strict=True)):
            total[i] += tt(0.5) * h * (a + b) + (h * h / tt(12)) * (fa - fb)
        return False
    method, problem, end = case
    _, stats = mirror.drive(method, problem, ((tt(0), tt(end)), y, tol), observe)
    return total, stats["steps"]


def rows(dtype: type) -> list[str]:
    """Generate both pairs, four problems, three spans and two tolerances."""
    mirror = IntegralMirror(dtype)
    coarse = IntegralMirror(np.float64)
    output = []
    for method, problem, end, rt in product(("bs23", "dopri5"),
                                          ("decay", "oscillator", "cubic", "logistic"),
                                          (0.5, 2, -1), (1e-6, 1e-9)):
        y = list(map(dtype, [1, 0] if problem == "oscillator" else
                     [0] if problem == "cubic" else [0.1] if problem == "logistic" else [1]))
        tol = (dtype(rt), dtype(rt / 100))
        a = mp.mpf(float(y[0]))
        oracle = ([1 - mp.exp(-end)] if problem == "decay" else
                  [mp.sin(end), mp.cos(end) - 1] if problem == "oscillator" else
                  [mp.mpf(end) ** 4 / 4] if problem == "cubic" else
                  [mp.log(1 - a + a * mp.exp(end))])
        result, steps = measured(mirror, (method, problem, end), y, tol)
        n = len(y)
        x = solve_ivp(lambda t, z, problem=problem, n=n: [*coarse.rhs(problem, t, z[:n]), *z[:n]],
                      (0, end), [*map(float, y), *([0] * n)], method="DOP853",
                      rtol=1e-12, atol=1e-14).y[n:, -1]
        k = [max(1, 4 * abs(float(m) - float(o)) / (float(tol[1]) + float(tol[0]) *
             abs(float(o)))) for m, o in zip(result, oracle, strict=True)]
        vectors = [",".join(mp.nstr(v, 75) for v in values) for values in (oracle, k, x)]
        output.append("\t".join(map(str, ["solve_integral", method, problem, "-", end,
                                       *map(float, tol), *vectors, steps])))
    output.extend(f"solve_integral\tbs23\tdecay\t{v}\t1\t1e-6\t1e-8\t0\t1\t0\t0"
                  for v in ("t0", "t1", "empty", "nonfinite", "integral", "rtol", "work", "steps"))
    worst = {}
    for row in output[:48]:
        c = row.split("\t")
        worst[c[1]] = max(worst.get(c[1], 1), *map(float, c[8].split(",")))
    for i, row in enumerate(output[:48]):
        c = row.split("\t")
        c[8] = ",".join([str(2 ** math.ceil(math.log2(worst[c[1]])))] * len(c[8].split(",")))
        output[i] = "\t".join(c)
    grouped = []
    for _, group in groupby(output, key=lambda row: row.split("\t")[:3]):
        columns = list(zip(*(row.split("\t") for row in group), strict=True))
        grouped.append("\t".join(c[0] if i < 3 else ";".join(c)
                                 for i, c in enumerate(columns)))
    return grouped


@mp.workdps(70)
def main() -> None:
    """Check the Hermite antiderivative and write versioned references."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for h, a, b, fa, fb in ((mp.mpf(-2), 1, 3, 4, -5), (mp.mpf("0.3"), -2, 7, 9, 1)):
        quad = h * mp.quad(lambda u, a=a, b=b, h=h, fa=fa, fb=fb:
                           (2*u**3-3*u**2+1)*a + (-2*u**3+3*u**2)*b +
                           h*((u**3-2*u**2+u)*fa + (u**3-u**2)*fb), [0, 1])
        assert mp.almosteq(quad, h*(a+b)/2 + h*h*(fa-fb)/12)
    header = (f"# gen_solve_integral.py v1; date {args.date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; "
              f"scipy {scipy.__version__}; dps 70\n"
              "# Bound: k*(atol+rtol*abs(o)); scale=1.\n"
              "# k=pow2ceil(max(1,4*worst_mirror_error/unit)), grouped by method/type.\n"
              "# Fields after problem: semicolon-separated runs; comma-separated components.\n"
              "# O: exact integrals; X: augmented DOP853; steps within max(3,steps/5).\n"
              "function\tmethod\tproblem\tvariant\tt1\trtol\tatol\to\tk\tx\tsteps\n")
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        (root / f"solve_integral{suffix}.tsv").write_text(header + "\n".join(rows(dtype)) + "\n")


if __name__ == "__main__":
    main()
