"""Generate O/X values for the fixed-step Richardson solve (step doubling)."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import formulas as fo
import gen_fixed_tableaus as gt
import numpy as np
from mirror import Mirror

mp = importlib.import_module("mpmath")

NAMES = ("euler", "heun", "rk4", "rk38", "bs23")
PROBLEMS = (("decay", [1.0]), ("oscillator", [1.0, 0.0]), ("logistic", [0.25]))


def exact(problem: str) -> list:
    """Return the exact solution at t = 1 for the initial state of the problem."""
    if problem == "decay":
        return [mp.exp(-1)]
    if problem == "oscillator":
        return [mp.cos(1), -mp.sin(1)]
    return [1 / (1 + 3 * mp.exp(-1))]


def row(head: tuple, at: tuple, val: tuple, bound: tuple) -> str:
    """Return one data row; k is derived from the mirror value."""
    (name, problem, x), (steps, i), (kind, o, m), (eps, sc) = head, at, val, bound
    k = max(8, math.ceil(4 * abs(mp.mpf(float(m)) - o) / (eps * sc)))
    return (f"solve_fixed_richardson\t{name}\t{problem}\t{steps}\t{i}\t{mp.nstr(o, 62)}\t{k}\t"
            f"{mp.nstr(sc, 62)}\t{mp.nstr(x, 20)}\t{kind}")


def generate(date: str, dtype: type) -> str:
    """Return the rows: y and err (kind) with 60-digit O values and mirror-derived k."""
    mirror = Mirror(dtype)
    eps = mp.mpf(float(np.finfo(dtype).eps))
    lines = ["# generator tools/oracle/gen_fixed_richardson.py version 1",
             (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}"),
             f"# date {date}; precision 60 decimal digits; type {dtype.__name__}",
             "# O: y2 + (y2-y1)/(2^p-1) and err=(y2-y1)/(2^p-1) in mpmath; X: exact y(1).",
             "# |got-o| <= k*eps*scale; scale sums the scales of both runs; k from the mirror.",
             "# error rows: kind error, o names the argument.",
             "function\tmethod\tproblem\tsteps\ti\to\tk\tscale\tx\tkind"]
    constants = fo.MpK(mp.sqrt(3))
    for name in NAMES:
        tab = fo.TABLEAUX[name]
        d = mp.mpf(2) ** tab["order"] - 1
        for problem, initial in PROBLEMS:
            xs = exact(problem)
            y0 = [mp.mpf(v) for v in initial]
            for steps in (4, 16, 64):
                y1, s1 = fo.rk_fixed(tab, problem, (mp.mpf(0), mp.mpf(1), steps), y0, constants)
                y2, s2 = fo.rk_fixed(tab, problem, (mp.mpf(0), mp.mpf(1), 2 * steps), y0,
                                     constants)
                m1 = mirror.solve_fixed(name, problem, (dtype(0), dtype(1)), steps,
                                        [dtype(v) for v in initial])
                m2 = mirror.solve_fixed(name, problem, (dtype(0), dtype(1)), 2 * steps,
                                        [dtype(v) for v in initial])
                for i in range(len(initial)):
                    err = (y2[i] - y1[i]) / d
                    sc = s1[i] + s2[i]
                    merr = (m2[i] - m1[i]) / dtype(float(d))
                    my = m2[i] + merr
                    lines.extend(
                        row((name, problem, xs[i]), (steps, i), (kind, o, m), (eps, sc))
                        for kind, o, m in (("y", y2[i] + err, my), ("err", err, merr)))
    lines.extend(f"solve_fixed_richardson\trk4\tdecay\t4\t0\t{what}\t0\t0\t0\terror"
                 for what in ("steps", "tableau", "err", "work"))
    return "\n".join(lines) + "\n"


def main() -> None:
    """Check the tableaux, then write both precisions."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        fo.TABLEAUX.update(gt.TABLEAUX)
        fo.check_tableaux()
        root = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        root.mkdir(parents=True, exist_ok=True)
        for suffix, dtype in (("", np.float64), ("_f32", np.float32)):
            path = root / f"fixed_richardson{suffix}.tsv"
            path.write_text(generate(args.date, dtype), encoding="utf-8")


if __name__ == "__main__":
    main()
