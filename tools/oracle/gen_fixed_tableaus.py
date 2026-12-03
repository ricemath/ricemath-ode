"""Generate independent fixed-tableau O/X values and mirror-derived rounding bounds."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import formulas as fo
import numpy as np
from mirror import Mirror

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
solve_ivp = importlib.import_module("scipy.integrate").solve_ivp

TABLEAUX = {
    "euler": fo.tableau("euler", ["0"], [], (["1"], None), (1, 0)),
    "midpoint": fo.tableau("midpoint", ["0", "1/2"], [["1/2"]], (["0", "1"], None), (2, 0)),
    "heun": fo.tableau("heun", ["0", "1"], [["1"]], (["1/2", "1/2"], None), (2, 0)),
    "ralston": fo.tableau("ralston", ["0", "2/3"], [["2/3"]], (["1/4", "3/4"], None), (2, 0)),
    "ssprk3": fo.tableau("ssprk3", ["0", "1", "1/2"], [["1"], ["1/4", "1/4"]],
                         (["1/6", "1/6", "2/3"], None), (3, 0)),
    "rk38": fo.tableau("rk38", ["0", "1/3", "2/3", "1"],
                       [["1/3"], ["-1/3", "1"], ["1", "-1", "1"]],
                       (["1/8", "3/8", "3/8", "1/8"], None), (4, 0)),
}


def generate(date: str, dtype: type) -> str:
    """Return rows: O is the discrete method, X the continuous endpoint (global error)."""
    mirror = Mirror(dtype)
    eps = mp.mpf(float(np.finfo(dtype).eps))
    lines = ["# generator tools/oracle/gen_fixed_tableaus.py version 1",
             (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
             f"numpy {np.__version__}; scipy {scipy.__version__}"),
             f"# date {date}; precision 70 decimal digits; type {dtype.__name__}",
             "# O: exact rational tableau in mpmath; X: DOP853 rtol=1e-13 atol=1e-15",
             "# |y-o| <= k*eps*scale; scale accumulates |y|+|h|*sum|b*k|.",
             "# k=max(4,ceil(4*|mirror-o|/(eps*scale))); X compares global errors.",
             "function\tmethod\tproblem\tsteps\ti\to\tk\tscale\tx"]
    constants = fo.MpK(mp.sqrt(3))
    for name, tab in TABLEAUX.items():
        for problem, initial in (("decay", [1.0]), ("oscillator", [1.0, 0.0]),
                                 ("logistic", [0.25])):
            x = solve_ivp(lambda t, y, p=problem: fo.rhs(p, t, y, float),
                          (0, 1), initial, method="DOP853", rtol=1e-13, atol=1e-15).y[:, -1]
            for steps in (8, 16, 32, 64):
                oracle, scale = fo.rk_fixed(tab, problem, (mp.mpf(0), mp.mpf(1), steps),
                                            [mp.mpf(v) for v in initial], constants)
                mirrored = mirror.solve_fixed(name, problem, (dtype(0), dtype(1)), steps,
                                              [dtype(v) for v in initial])
                for i, (o, sc, m, xx) in enumerate(zip(oracle, scale, mirrored, x, strict=True)):
                    k = max(4, math.ceil(4 * abs(mp.mpf(float(m)) - o) / (eps * sc)))
                    lines.append(f"solve_fixed\t{name}\t{problem}\t{steps}\t{i}\t"
                                 f"{mp.nstr(o, 73)}\t{k}\t{mp.nstr(sc, 73)}\t{xx!s}")
    return "\n".join(lines) + "\n"


def main() -> None:
    """Check exact order conditions before generating either precision's data."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(70):
        fo.TABLEAUX.update(TABLEAUX)
        fo.check_tableaux()
        root = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        root.mkdir(parents=True, exist_ok=True)
        for suffix, dtype in (("", np.float64), ("_f32", np.float32)):
            path = root / f"fixed_tableaus{suffix}.tsv"
            path.write_text(generate(args.date, dtype), encoding="utf-8")


if __name__ == "__main__":
    main()
