"""Generate independent exact, Radau and numpy FD Rosenbrock driver references."""
from __future__ import annotations

import argparse
import importlib
import importlib
import sys
from pathlib import Path
from typing import cast

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from formulas import PROBLEMS, exact
from mirror import Mirror

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
solve_ivp = importlib.import_module("scipy.integrate").solve_ivp

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
solve_ivp = importlib.import_module("scipy.integrate").solve_ivp


def fd_mirror(dtype: type) -> Mirror:
    """Bind the finite-difference step callback to the shared adaptive driver."""
    mirror = Mirror(dtype)

    def fd_step(problem: str, t: np.float32 | np.float64, y: list, h: np.float32 | np.float64,
                f0: list | None = None) -> tuple[list, list, list]:
        """Form difference columns and solve the three published stage equations."""
        tt, n = mirror.t, len(y)
        t, h = tt(t), tt(h)
        f0 = mirror.rhs(problem, t, y) if f0 is None else f0
        columns = []
        for j, base in enumerate([*y, t]):
            delta = np.sqrt(mirror.eps) * max(abs(base), tt(1))
            delta = (base + delta) - base
            shifted = [*y, t]
            shifted[j] += delta
            fp = mirror.rhs(problem, shifted[n], shifted[:n])
            columns.append([(a - b) / delta for a, b in zip(fp, f0, strict=True)])
        hd = h * (tt(1) / (tt(2) + np.sqrt(tt(2))))
        w = [[tt(i == j) - hd * columns[j][i] for j in range(n)] for i in range(n)]
        jt = columns[n]
        k1 = mirror.lu_solve(w, [f0[i] + hd * jt[i] for i in range(n)])
        hh = h * tt(0.5)
        f1 = mirror.rhs(problem, t + hh, [y[i] + hh * k1[i] for i in range(n)])
        k2 = mirror.lu_solve(w, [f1[i] - k1[i] for i in range(n)])
        k2 = [k2[i] + k1[i] for i in range(n)]
        yn = [y[i] + h * k2[i] for i in range(n)]
        f2 = mirror.rhs(problem, t + h, yn)
        e32 = tt(6) + np.sqrt(tt(2))
        k3 = mirror.lu_solve(w, [f2[i] - e32 * (k2[i] - f1[i])
                               - tt(2) * (k1[i] - f0[i]) + hd * jt[i] for i in range(n)])
        return yn, [h / tt(6) * ((k1[i] - tt(2) * k2[i]) + k3[i]) for i in range(n)], f2

    mirror.rosenbrock_step = fd_step
    return mirror

def rows(dtype: type) -> list[str]:
    """Generate three tolerances for four problems, both routes and input errors."""
    mirror, output = fd_mirror(dtype), []
    reference = Mirror(np.float64)
    for problem, end in (("stiff_linear", 1), ("prothero_robinson", 2),
                         ("logistic", 10), ("oscillator", 10)):
        for tolerance in (1e-2, 1e-3, 1e-4):
            rtol, atol = dtype(tolerance), dtype(tolerance / 100)
            y = PROBLEMS[problem]["y0"](mirror.k)
            oracle = exact(problem, list(map(mp.mpf, map(float, y))), mp.mpf(end))
            measured, _ = mirror.rosenbrock(problem, (dtype(0), dtype(end)), y, (rtol, atol))
            coarse = solve_ivp(lambda t, y, p=problem: reference.rhs(p, t, y), (0, end),
                               list(map(float, y)), method="Radau",
                               rtol=float(rtol), atol=float(atol))
            if not coarse.success:
                raise RuntimeError(coarse.message)
            for i, (o, m, x) in enumerate(zip(oracle, measured, coarse.y[:, -1], strict=True)):
                unit = float(atol) + float(rtol) * abs(float(o))
                k = max(1.0, 4 * abs(float(m) - float(o)) / unit)
                if abs(float(x) - float(o)) > 100 * k * unit:
                    message = "Radau exceeds 100 oracle bounds"
                    raise ValueError(message)
                for value, bound in ((o, k), (mp.mpf(float(x)), 100 * k)):
                    output.append(f"rosenbrock23_fd\t-\t{problem}\t{end}\t{float(rtol)}"
                                  f"\t{float(atol)}\t{i}\t{mp.nstr(value, 75)}"
                                  f"\t{bound}\t{abs(float(value))}")
    for name in ("work", "pivots", "rtol", "atol"):
        rt, at = (-1, 1e-6) if name == "rtol" else (1e-3, -1) if name == "atol" else (1e-3, 1e-6)
        output.append(f"rosenbrock23_fd\tE\tlogistic\t1\t{rt}\t{at}\t0\tInvalidInput:{name}\t0\t1")
    return output


def main() -> None:
    """Write versioned data for each float type; no crate code is called."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    header = (f"# generator: tools/oracle/gen_rosenbrock23_fd.py v1; date {date}; "
              f"Python {sys.version.split()[0]}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {scipy.__version__}; dps 70\n"
              "# Bound: |y-o| <= k*(atol+rtol*scale); scale=abs(o).\n"
              "# O: exact solution at 70 digits; k=max(1,4*numpy FD mirror error/unit).\n"
              "# X: following row uses scipy Radau and 100 times the O bound.\n"
              "function\tmethod\tproblem\tt1\trtol\tatol\ti\to\tk\tscale\n")
    for dtype, name in ((np.float64, "rosenbrock23_fd.tsv"),
                        (np.float32, "rosenbrock23_fd_f32.tsv")):
        with mp.workdps(70):
            with mp.workdps(70):
            (root / name).write_text(header + "\n".join(rows(dtype)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
