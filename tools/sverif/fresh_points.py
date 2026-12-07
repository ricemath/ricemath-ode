"""Write tests/sverif/generated/fresh_points.tsv: fresh oracle points (route O) for tests/sverif.rs.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]   (needs mpmath)
Never type a reference value: every `o` value comes from tools/oracle/formulas.py (mpmath, 70
digits). Route X (upstream) needs numpy and scipy; with none installed the column `x` is `-`.
Inputs of the rows are checked against tests/fixtures/ after rounding to f64 and f32.
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import importlib.metadata
import importlib.util
import struct
import sys
import types
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    import numpy as np
    from numpy.typing import NDArray

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
UPSTREAM = "none"
if importlib.util.find_spec("scipy") and importlib.util.find_spec("numpy"):
    UPSTREAM = importlib.metadata.version("scipy")
else:  # the oracle module imports them at the top; only route X needs them
    for _name in ("numpy", "scipy", "scipy.integrate"):
        sys.modules[_name] = types.ModuleType(_name)
    sys.modules["scipy.integrate"].solve_ivp = None  # type: ignore[attr-defined]
oracle = importlib.import_module("formulas")  # the oracle of the crate; read only

mp.mp.dps = 70
FIX = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
HEAD = ["function", "method", "problem", "in1", "in2", "in3", "in4", "in5", "in6", "o", "x"]


class Lcg:
    """A fixed pseudo-random sequence (64-bit linear congruential generator)."""

    def __init__(self, seed: int) -> None:
        """Start the sequence at `seed`."""
        self.state = seed

    def uniform(self, lo: float, hi: float) -> float:
        """Return the next value in [lo, hi)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return lo + (hi - lo) * (self.state >> 11) / 2**53


RNG = Lcg(20261206)


def r32(x: float) -> float:
    """Round to the nearest float32 (the result is exact in float64)."""
    return float(struct.unpack("f", struct.pack("f", x))[0])


def fixture_keys() -> set:
    """Return the (function, problem, extra, numbers) key of every fixture row."""
    keys = set()
    for name in ("cases.tsv", "cases_f32.tsv"):
        for line in (FIX / name).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            c = line.split("\t")
            keys.add((c[0], c[2], c[8], tuple(None if v == "-" else float(v) for v in c[4:8])))
    return keys


KEYS = fixture_keys()


def fresh(function: str, problem: str, nums: tuple) -> bool:
    """Return True when no fixture row has this input after rounding to f64 or f32."""
    for rnd in (float, r32):
        key = (function, problem, "-", tuple(None if v is None else rnd(v) for v in nums))
        if key in KEYS:
            return False
    return True


def fmt(x: object) -> str:
    """Return the text of a number with 17 significant digits."""
    return mp.nstr(mp.mpf(x), 17, min_fixed=-30, max_fixed=30)


def lst(v: list) -> str:
    """Return a list as numbers joined by `;`."""
    return ";".join(fmt(x) for x in v)


def rnd(lo: float, hi: float) -> float:
    """Return a value in [lo, hi) with 6 digits, exact in f32 and f64."""
    return r32(float(f"{RNG.uniform(lo, hi):.6g}"))


def mpl(v: list) -> list:
    """Return the list as mpmath numbers."""
    return [mp.mpf(x) for x in v]


rows: list[list[str]] = []


def check_cramer(a: list, b: list, out: list) -> None:
    """Check route O independently with determinants, at 70 digits."""
    matrix = mp.matrix([[mp.mpf(v) for v in row] for row in a])
    determinant = mp.det(matrix)
    for column, expected in enumerate(out):
        replaced = matrix.copy()
        for row, entry in enumerate(b):
            replaced[row, column] = mp.mpf(entry)
        assert mp.almosteq(mp.det(replaced) / determinant, expected)


def add(function: str, method: str, problem: str, ins: list, out: list) -> None:
    """Add oracle and independent upstream values for the same rounded inputs."""
    cols = [str(i) for i in ins] + ["-"] * (6 - len(ins))
    upstream = "-"
    if UPSTREAM != "none":
        np = importlib.import_module("numpy")
        integrate = importlib.import_module("scipy.integrate")

        def parse(value: object) -> NDArray[np.float64]:
            """Read one TSV input vector as upstream float64 values."""
            return np.array([float(v) for v in str(value).split(";")])

        if function == "error_norm":
            err, y0, y1 = (parse(v) for v in ins[:3])
            scaled = err / (float(ins[3]) + float(ins[4]) * np.maximum(abs(y0), abs(y1)))
            value = [np.sqrt(np.mean(scaled**2))]
        elif function == "hermite":
            t0, t1 = float(ins[0]), float(ins[1])
            y, f = parse(ins[2]), parse(ins[3])
            h = t1 - t0
            # Solve the endpoint constraints for the polynomial in normalized time.
            matrix = np.array([[1, 0, 0, 0], [1, 1, 1, 1], [0, 1, 0, 0], [0, 1, 2, 3]])
            coef = np.linalg.solve(matrix, [y[0], y[1], h * f[0], h * f[1]])
            value = [np.polynomial.polynomial.polyval((float(ins[4]) - t0) / h, coef)]
        elif function == "lu_solve":
            n = int(ins[0])
            a, b = parse(ins[1]).reshape(n, n), parse(ins[2])
            value = np.linalg.solve(a, b)
            check_cramer(a.tolist(), b.tolist(), out)
        else:

            def rhs(_t: float, y: NDArray[np.float64]) -> NDArray[np.float64]:
                if problem == "decay":
                    return -y
                if problem == "oscillator":
                    return np.array([y[1], -y[0]])
                return y * (1 - y)

            result = integrate.solve_ivp(
                rhs,
                (0, float(ins[0])),
                parse(ins[3]),
                method="RK23" if method == "bs23" else "RK45",
                rtol=float(ins[1]),
                atol=float(ins[2]),
            )
            assert result.success, result.message
            value = result.y[:, -1]
        upstream = lst([float(v) for v in value])
    rows.append([function, method, problem, *cols, lst(out), upstream])


def draw_error_norm() -> None:
    """Rows of error_norm: in1 err, in2 y0, in3 y1, in4 atol, in5 rtol."""
    for n in (1, 2, 3, 5):
        for scale in (1e-8, 1.0, 1e6):
            err = [rnd(-1, 1) * scale * 1e-3 for _ in range(n)]
            y0 = [rnd(-5, 5) * scale for _ in range(n)]
            y1 = [r32(v + rnd(-1, 1) * scale * 1e-2) for v in y0]
            atol, rtol = rnd(1e-9, 1e-6), rnd(1e-6, 1e-3)
            if fresh("error_norm", "-", (atol, rtol)):
                value = oracle.error_norm(mpl(err), mpl(y0), mpl(y1), mp.mpf(atol), mp.mpf(rtol))
                add(
                    "error_norm",
                    "-",
                    "-",
                    [lst(err), lst(y0), lst(y1), fmt(atol), fmt(rtol)],
                    [value],
                )


def draw_hermite() -> None:
    """Rows of hermite: in1 t0, in2 t1, in3 y0;y1, in4 f0;f1, in5 t (inside, ends, outside)."""
    for frac in (-0.5, 0.0, 0.1, 0.5, 0.9, 1.0, 1.5):
        t0 = rnd(-3, 3)
        t1 = r32(t0 + rnd(0.01, 2.0))
        h = t1 - t0
        y = [rnd(-4, 4), rnd(-4, 4)]
        f = [rnd(-4, 4), rnd(-4, 4)]
        t = r32(t0 + frac * h)
        step = (mp.mpf(t0), mp.mpf(t1), *mpl([y[0], y[1], f[0], f[1]]))
        expected = oracle.hermite(step, mp.mpf(t))
        assert mp.almosteq(expected, oracle.hermite_s(step, mp.mpf(t)))
        add(
            "hermite",
            "-",
            "-",
            [fmt(t0), fmt(t1), lst(y), lst(f), fmt(t)],
            [expected],
        )


def draw_lu_solve() -> None:
    """Rows of lu_solve: in1 n, in2 matrix by rows, in3 b; the first pivot is small (a swap)."""
    for n in (1, 2, 3, 4, 6):
        a = [[rnd(-1, 1) for _ in range(n)] for _ in range(n)]
        for i in range(n):
            a[i][i] = r32(a[i][i] + (n + 1) * (1 if i % 2 else -1))
        if n >= 2:
            a[0][0], a[1][0] = r32(a[1][0] * 0.01), r32(a[0][0] * 50)
        b = [rnd(-3, 3) for _ in range(n)]
        sol = oracle.lu_solve([mpl(row) for row in a], mpl(b))
        add("lu_solve", "-", "matrix", [n, lst([v for row in a for v in row]), lst(b)], sol)


def draw_solve() -> None:
    """Rows of solve: in1 t1, in2 rtol, in3 atol, in4 y0 (t0 = 0); tiny span, tight rtol, pi."""
    starts = (("decay", [2.5]), ("oscillator", [0.5, -1.25]), ("logistic", [0.375]))
    spans = [(r32(a), r32(b)) for a, b in ((1e-4, 1e-8), (2.7, 1e-6), (3.2, 1e-5), (7.3, 1e-4))]
    atol = r32(1e-9)
    for method in ("bs23", "dopri5", "rkf45", "cash_karp"):
        for problem, y0 in starts:
            for t1, rtol in spans:
                same = y0 == [float(v) for v in oracle.PROBLEMS[problem]["y0"](float)]
                if same and not fresh("solve", problem, (0.0, t1, rtol, atol)):
                    continue
                ex = oracle.exact(problem, mpl(y0), mp.mpf(t1))
                add("solve", method, problem, [fmt(t1), fmt(rtol), fmt(atol), lst(y0)], ex)


def main() -> None:
    """Draw every row and write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.parse_args()
    date = dt.datetime.now(tz=dt.UTC).date().isoformat()
    draw_error_norm()
    draw_hermite()
    draw_lu_solve()
    draw_solve()
    note = (
        "# inputs: error_norm in1 err in2 y0 in3 y1 in4 atol in5 rtol; hermite in1 t0 in2 t1 "
        "in3 y0;y1 in4 f0;f1 in5 t; lu_solve in1 n in2 matrix(rows) in3 b; solve in1 t1 in2 rtol "
        "in3 atol in4 y0 (t0 = 0); o: 17 digits of route O; x: upstream value or '-'\n"
    )
    with OUT.open("w") as fh:
        fh.write(
            f"# generator: tools/sverif/fresh_points.py {date} mpmath {mp.__version__} "
            f"scipy {UPSTREAM} upstream {UPSTREAM} precision 70 digits\n"
        )
        fh.write(note)
        fh.write("\t".join(HEAD) + "\n")
        fh.writelines("\t".join(r) + "\n" for r in rows)
    sys.stdout.write(f"{len(rows)} rows, upstream {UPSTREAM}\n")


main()
