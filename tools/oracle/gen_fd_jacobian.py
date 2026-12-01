"""Write tests/data/fd_jacobian.tsv and fd_jacobian_f32.tsv (forward-difference Jacobian rows).

Run from the repository root with the oracle Python (mpmath, numpy, scipy):
    nice -n 10 python -I tools/oracle/gen_fd_jacobian.py --date YYYY-MM-DD
Route O: mpmath.diff of the right-hand side at 70 digits. Route X: scipy.optimize.approx_fprime.
Bound: |d - o| <= k sqrt(eps) max(1, |o|, scale), k a power of two >= 4 times the error of a
numpy float mirror, at least 4.
"""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys
from collections.abc import Callable

import mpmath as mp  # type: ignore[import-not-found]  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy  # type: ignore[import-not-found]  # pyright: ignore[reportMissingImports]
from scipy.optimize import approx_fprime  # type: ignore[import-not-found]  # pyright: ignore[reportMissingImports]

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")

VERSION = "1.0"
OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
PROBLEMS = ["oscillator", "logistic", "kepler", "stiff_linear", "prothero_robinson"]
POINTS = {
    "oscillator": [
        (0.0, [1.0, 0.0]),
        (0.5, [0.3, -0.7]),
        (1.0, [-2.0, 1.5]),
        (2.5, [0.001, 0.002]),
        (-1.0, [10.0, -10.0]),
        (4.0, [0.5, 0.5]),
    ],
    "logistic": [
        (0.0, [0.1]),
        (0.5, [0.5]),
        (1.0, [0.9]),
        (2.0, [-0.3]),
        (3.0, [2.0]),
        (0.25, [0.001]),
    ],
    "kepler": [
        (0.0, [0.5, 0.0, 0.0, math.sqrt(3.0)]),
        (1.0, [0.4, 0.3, -0.5, 1.2]),
        (2.0, [-0.6, 0.2, 0.3, -1.0]),
        (3.0, [1.0, 1.0, 0.1, 0.1]),
        (4.0, [2.0, -1.0, 0.5, 0.5]),
        (0.5, [0.7, -0.1, 0.0, 1.5]),
    ],
    "stiff_linear": [
        (0.0, [2.0, 0.0]),
        (0.1, [1.0, 1.0]),
        (0.5, [0.5, -0.5]),
        (1.0, [1e-3, 2e-3]),
        (2.0, [-3.0, 4.0]),
        (5.0, [10.0, 0.1]),
    ],
    "prothero_robinson": [
        (0.0, [0.0]),
        (0.5, [0.4]),
        (1.0, [0.8]),
        (2.0, [-1.0]),
        (3.0, [0.1]),
        (-1.0, [-0.8]),
    ],
}


def exact(problem: str, t: float, y: list[float]) -> list[list[float]]:
    """Return rows i of [d f_i / d y_0 .. d y_{n-1}, d t] at 70 digits (route O)."""
    k = fo.MpK(math.sqrt(3.0))
    n = len(y)
    args = [mp.mpf(t), *[mp.mpf(v) for v in y]]

    def comp(i: int) -> Callable[..., object]:
        return lambda *a: fo.rhs(problem, a[0], list(a[1:]), k)[i]

    rows = []
    for i in range(n):
        row = []
        for j in range(n + 1):
            order = [0] * (n + 1)
            order[(j + 1) % (n + 1) if j < n else 0] = 1
            row.append(float(mp.diff(comp(i), args, tuple(order))))
        rows.append(row)
    return rows


def mirror(dtype: type, problem: str, t: float, y: list[float]) -> list[list[float]]:
    """Return the forward-difference Jacobian in numpy floats (the crate formula)."""
    k = fo.NpK(dtype, float(np.sqrt(3.0)))
    eps = np.sqrt(dtype(np.finfo(dtype).eps))
    ty, yy = dtype(t), [dtype(v) for v in y]
    f0 = [dtype(v) for v in fo.rhs(problem, ty, yy, k)]
    cols = []
    for j in range(len(y) + 1):
        base = ty if j == len(y) else yy[j]
        h = eps * max(abs(base), dtype(1.0))
        h = (base + h) - base
        t2, y2 = (
            (ty + h, yy) if j == len(y) else (ty, [*yy[:j], yy[j] + h, *yy[j + 1 :]])
        )
        f1 = [dtype(v) for v in fo.rhs(problem, t2, y2, k)]
        cols.append([(a - b) / h for a, b in zip(f1, f0, strict=True)])
    return [[cols[j][i] for j in range(len(cols))] for i in range(len(f0))]


def row_x(problem: str, t: float, y: list[float], i: int) -> list[float]:
    """Return scipy's forward-difference row i (route X, float64)."""
    k = fo.NpK(np.float64, float(np.sqrt(3.0)))

    def f(v: np.ndarray) -> float:
        return float(fo.rhs(problem, v[0], list(v[1:]), k)[i])

    return list(approx_fprime(np.array([t, *y]), f))


def build(dtype: type, date: str) -> list[str]:
    """Return the lines of one data file."""
    name = np.dtype(dtype).name
    eps = float(np.sqrt(np.finfo(dtype).eps))
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}"
    )
    rule = (
        "# bound: |d - o| <= k sqrt(eps) max(1, |o|, scale); scale = max |f| / max(1, |y_j|); "
        "k = power of two >= 4 x the error of a numpy float mirror, at least 4"
    )
    lines = [
        f"# generator: tools/oracle/gen_fd_jacobian.py {VERSION}; {versions}; date {date}; type {name}",
        rule,
        "# route O: mpmath.diff at 70 digits; route X: scipy.optimize.approx_fprime (j = n: df/dt)",
        "function\troute\tproblem\tt\ty\ti\tj\to\tk\tscale",
    ]
    for problem in PROBLEMS:
        for t, y in POINTS[problem]:
            n = len(y)
            ex = exact(problem, t, y)
            mi = mirror(dtype, problem, t, y)
            fmax = max(
                abs(float(v))
                for v in fo.rhs(
                    problem, mp.mpf(t), [mp.mpf(v) for v in y], fo.MpK(math.sqrt(3.0))
                )
            )
            ys = ";".join(repr(v) for v in y)
            for i in range(n):
                for j in range(n + 1):
                    o = ex[i][j]
                    scale = fmax / max(1.0, abs(y[j] if j < n else 1.0))
                    unit = eps * max(1.0, abs(o), scale)
                    kk = 4.0
                    while kk * unit < 4.0 * abs(mi[i][j] - o):
                        kk *= 2.0
                    lines.append(
                        f"fd_jacobian\tO\t{problem}\t{t!r}\t{ys}\t{i}\t{j}\t{o!r}\t{kk!r}\t{scale!r}"
                    )
                    if dtype is np.float64:
                        x = row_x(problem, t, y, i)[(j + 1) % (n + 1) if j < n else 0]
                        kx = 4.0
                        while kx * unit < 4.0 * abs(x - o):
                            kx *= 2.0
                        lines.append(
                            f"fd_jacobian\tX\t{problem}\t{t!r}\t{ys}\t{i}\t{j}\t{o!r}\t{kx!r}\t{scale!r}"
                        )
    lines.append("fd_jacobian\tE\t-\t0.0\t1.0\t0\t0\tInvalidInput:f0\t0.0\t0.0")
    return lines


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    day = ap.parse_args().date
    OUT.mkdir(parents=True, exist_ok=True)
    with mp.workdps(fo.DPS):
        for dt, fname in (
            (np.float64, "fd_jacobian.tsv"),
            (np.float32, "fd_jacobian_f32.tsv"),
        ):
            (OUT / fname).write_text("\n".join(build(dt, day)) + "\n")
