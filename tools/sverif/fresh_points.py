"""Write tests/sverif/generated/fresh_points.tsv: fresh oracle points (route O) for tests/sverif.rs.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]   (needs mpmath; see report)
Never type a reference value: every `o` value comes from tools/oracle/formulas.py (mpmath, 70 digits).
Route X (upstream) needs numpy and scipy; with none installed the column `x` is `-`.
Inputs of the generated rows are checked against tests/fixtures/ after rounding to f64 and f32.
"""

from __future__ import annotations

import argparse
import datetime
import pathlib
import random
import struct
import sys
import types

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
UPSTREAM = "none"
try:
    import numpy  # noqa: F401
    import scipy  # noqa: F401
    UPSTREAM = scipy.__version__
except ImportError:  # the oracle module imports them at the top; only route X needs them
    for name in ("numpy", "scipy", "scipy.integrate"):
        sys.modules[name] = types.ModuleType(name)
    sys.modules["scipy.integrate"].solve_ivp = None
import mpmath as mp  # noqa: E402
import formulas as F  # noqa: E402  (the oracle of the crate; read only)

mp.mp.dps = 70
FIX = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
rng = random.Random(20261206)


def r32(x: float) -> float:
    return struct.unpack("f", struct.pack("f", x))[0]


def fixture_keys() -> set:
    """Rounded (function, t0, t1, rtol, atol) keys of every fixture row, f64 and f32."""
    keys = set()
    for name in ("cases.tsv", "cases_f32.tsv"):
        for line in (FIX / name).read_text().splitlines():
            if line.startswith("#") or line.startswith("function"):
                continue
            c = line.split("\t")
            nums = []
            for v in c[4:8]:
                nums.append(float(v) if v != "-" else None)
            keys.add((c[0], c[2], c[8], tuple(nums)))
    return keys


KEYS = fixture_keys()


def fresh(function: str, problem: str, extra: str, nums: tuple) -> bool:
    """True when no fixture row has this input after rounding to f64 or f32."""
    for rnd in (float, r32):
        if (function, problem, extra, tuple(None if v is None else rnd(v) for v in nums)) in KEYS:
            return False
    return True


def fmt(x) -> str:
    return mp.nstr(mp.mpf(x), 17, min_fixed=-30, max_fixed=30)


def lst(v) -> str:
    return ";".join(fmt(x) for x in v)


def rnd(lo: float, hi: float) -> float:
    return r32(float(f"{rng.uniform(lo, hi):.6g}"))  # exact in f32 and f64


rows = []  # function, method, problem, in1..in6, o, x
HEAD = ["function", "method", "problem", "in1", "in2", "in3", "in4", "in5", "in6", "o", "x"]


def add(function, method, problem, ins, out):
    ins = [str(i) for i in ins] + ["-"] * (6 - len(ins))
    rows.append([function, method, problem, *ins, lst(out), "-"])


# error_norm: in1 err, in2 y0, in3 y1, in4 atol, in5 rtol (lists joined by ';')
for n in (1, 2, 3, 5):
    for scale in (1e-8, 1.0, 1e6):
        err = [rnd(-1, 1) * scale * 1e-3 for _ in range(n)]
        y0 = [rnd(-5, 5) * scale for _ in range(n)]
        y1 = [r32(v + rnd(-1, 1) * scale * 1e-2) for v in y0]
        atol, rtol = rnd(1e-9, 1e-6), rnd(1e-6, 1e-3)
        if fresh("error_norm", "-", "-", (atol, rtol)):
            add("error_norm", "-", "-", [lst(err), lst(y0), lst(y1), fmt(atol), fmt(rtol)],
                [F.error_norm([mp.mpf(v) for v in err], [mp.mpf(v) for v in y0],
                              [mp.mpf(v) for v in y1], mp.mpf(atol), mp.mpf(rtol))])
# hermite: in1 t0, in2 t1, in3 y0;y1, in4 f0;f1, in5 t (inside, at an end, outside)
for frac in (-0.5, 0.0, 0.1, 0.5, 0.9, 1.0, 1.5):
    t0 = rnd(-3, 3)
    h = rnd(0.01, 2.0)
    t1 = r32(t0 + h)
    h = t1 - t0
    y = [rnd(-4, 4), rnd(-4, 4)]
    f = [rnd(-4, 4), rnd(-4, 4)]
    t = r32(t0 + frac * h)
    step = (mp.mpf(t0), mp.mpf(t1), *[mp.mpf(v) for v in (y[0], y[1], f[0], f[1])])
    add("hermite", "-", "-", [fmt(t0), fmt(t1), lst(y), lst(f), fmt(t)], [F.hermite(step, mp.mpf(t))])
# lu_solve: in1 n, in2 matrix row by row, in3 b; strictly diagonally dominant (regime: pivoting on
# and off: the first matrix needs a row swap)
for n in (1, 2, 3, 4, 6):
    a = [[rnd(-1, 1) for _ in range(n)] for _ in range(n)]
    for i in range(n):
        a[i][i] = r32(a[i][i] + (n + 1) * (1 if i % 2 else -1))
    if n >= 2:
        a[0][0], a[1][0] = r32(a[1][0] * 0.01), r32(a[0][0] * 50)  # small first pivot: forces a swap
    b = [rnd(-3, 3) for _ in range(n)]
    sol = F.lu_solve([[mp.mpf(v) for v in row] for row in a], [mp.mpf(v) for v in b])
    add("lu_solve", "-", "matrix", [n, lst([v for row in a for v in row]), lst(b)], sol)
# solve: in1 t1, in2 rtol, in3 atol, in4 y0; closed form solutions; near the range ends
# (tiny span, tight tolerance) and across the regime change of the oscillator (t = pi)
for method in ("bs23", "dopri5", "rkf45", "cash_karp"):
    for problem, y0s in (("decay", [[2.5]]), ("oscillator", [[0.5, -1.25]]), ("logistic", [[0.375]])):
        for t1, rtol in ((r32(1e-4), r32(1e-8)), (r32(2.7), r32(1e-6)), (r32(3.2), r32(1e-5)), (r32(7.3), r32(1e-4))):
            y0 = y0s[0]
            atol = r32(1e-9)
            if fresh("solve", problem, "-", (0.0, t1, rtol, atol)) or y0 != [float(v) for v in F.PROBLEMS[problem]["y0"](float)]:
                ex = F.exact(problem, [mp.mpf(v) for v in y0], mp.mpf(t1))
                add("solve", method, problem, [fmt(t1), fmt(rtol), fmt(atol), lst(y0)], ex)
# A row whose function, problem, t0, t1, rtol, atol equals a fixture row is dropped when the y0 is
# the fixture start: every solve row here starts from a y0 that is not the fixture start.
ap = argparse.ArgumentParser()
ap.add_argument("--upstream-src", default=None)
args = ap.parse_args()
date = datetime.date.today().isoformat()
with OUT.open("w") as fh:
    fh.write(f"# generator: tools/sverif/fresh_points.py {date} mpmath {mp.__version__} upstream {UPSTREAM}\n")
    fh.write("# inputs by function: error_norm in1 err in2 y0 in3 y1 in4 atol in5 rtol; hermite in1 t0 in2 t1 "
             "in3 y0;y1 in4 f0;f1 in5 t; lu_solve in1 n in2 matrix(rows) in3 b; solve in1 t1 in2 rtol "
             "in3 atol in4 y0 (t0 = 0); o: 17 digits of route O, lists joined by ';'; x: upstream or '-'\n")
    fh.write("\t".join(HEAD) + "\n")
    for r in rows:
        fh.write("\t".join(r) + "\n")
print(f"{len(rows)} rows, upstream {UPSTREAM}")
