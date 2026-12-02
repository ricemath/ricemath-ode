"""Generate independent exact, Radau and numpy FD Rosenbrock driver references."""
from __future__ import annotations

import argparse
import importlib
import sys
from pathlib import Path
from typing import cast
from unittest.mock import patch

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from formulas import PROBLEMS, NpK, exact, rhs
from mirror import Mirror

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
solve_ivp = importlib.import_module("scipy.integrate").solve_ivp


def fd_jacobian(problem: str, t: object, y: list, k: NpK) -> tuple[list, list]:
    """Supply forward differences to the existing mirror stages and adaptive loop."""
    t = cast("np.float32 | np.float64", t)
    f0 = [k.dtype(v) for v in rhs(problem, t, y, k)]
    columns = []
    for j, base in enumerate([*y, t]):
        delta = np.sqrt(k.dtype(np.finfo(k.dtype).eps)) * max(abs(base), k(1))
        delta = (base + delta) - base
        shifted = [*y, t]
        shifted[j] += delta
        fp = [k.dtype(v) for v in rhs(problem, shifted[-1], shifted[:-1], k)]
        columns.append([(a - b) / delta for a, b in zip(fp, f0, strict=True)])
    return [v for row in zip(*columns[:-1], strict=True) for v in row], columns[-1]


def rows(dtype: type) -> list[str]:
    """Generate three tolerances for four problems, both routes and input errors."""
    mirror, output = Mirror(dtype), []
    reference = Mirror(np.float64)
    for problem, end in (("stiff_linear", 1), ("prothero_robinson", 2),
                         ("logistic", 10), ("oscillator", 10)):
        for tolerance in (1e-2, 1e-3, 1e-4):
            rtol, atol = dtype(tolerance), dtype(tolerance / 100)
            y = PROBLEMS[problem]["y0"](mirror.k)
            oracle = exact(problem, list(map(mp.mpf, map(float, y))), mp.mpf(end))
            with patch("mirror.jacobian", fd_jacobian):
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
            (root / name).write_text(header + "\n".join(rows(dtype)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
