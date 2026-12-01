"""Write tests/data/band_lu.tsv and band_lu_f32.tsv, the oracle data of the banded LU solve.

Run: python -I tools/oracle/gen_band_lu.py --date YYYY-MM-DD (needs mpmath, numpy, scipy).
Route O is mpmath lu_solve of the dense matrix; route X is scipy.linalg.solve_banded.
"""

from __future__ import annotations

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy.linalg import solve_banded

DPS = 70
VERSION = "1.0"
SIZES = (1, 2, 3, 5, 8, 13)
BANDS = ((0, 0), (1, 0), (0, 1), (1, 1), (2, 1), (1, 3), (3, 2))
DATA = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"


def matrix(rng: np.random.Generator, shape: tuple[int, int, int], kind: str) -> np.ndarray:
    """Return a dense banded matrix of eighths; `shape` is (n, kl, ku)."""
    n, kl, ku = shape
    a = np.zeros((n, n))
    for i in range(n):
        for j in range(max(0, i - kl), min(n, i + ku + 1)):
            a[i, j] = int(rng.integers(1, 33)) * int(rng.choice((-1, 1))) / 8
    for i in range(n):
        if kind == "dominant":
            a[i, i] = np.abs(a[i]).sum() + 1
        elif kl:
            a[i, i] /= 64
    return a


def cases() -> list[tuple]:
    """Return (name, (n, kl, ku), A, b) of every regular and singular case."""
    rng = np.random.default_rng(20261201)
    out = []
    for n in SIZES:
        for kl, ku in BANDS:
            if kl >= n or ku >= n:
                continue
            for kind in ("pivot", "dominant"):
                a = matrix(rng, (n, kl, ku), kind)
                b = rng.integers(-64, 65, n) / 8
                out.append((f"{kind}_{n}_{kl}_{ku}", (n, kl, ku), a, b))
    for shape, col in (((3, 1, 1), 1), ((5, 0, 1), 2)):
        a = matrix(rng, shape, "dominant")
        if shape[1]:
            a[:, col] = 0
        else:
            a[col, col] = 0
        out.append((f"singular_{shape[0]}_col{col}", shape, a, np.ones(shape[0])))
    return out


def mirror(shape: tuple[int, int, int], a: np.ndarray, b: np.ndarray) -> np.ndarray | int:
    """Run the banded elimination in the float type of `a`; an int is a zero pivot column."""
    n, kl, ku = shape
    a, b = a.copy(), b.copy()
    for j in range(n):
        rows = min(n, j + kl + 1)
        last = min(n, j + kl + ku + 1)
        p = j + int(np.argmax(np.abs(a[j:rows, j])))
        if a[p, j] == 0:
            return j
        a[[j, p], j:last] = a[[p, j], j:last]
        b[[j, p]] = b[[p, j]]
        for r in range(j + 1, rows):
            factor = a[r, j] / a[j, j]
            for c in range(j + 1, last):
                a[r, c] = a[r, c] - factor * a[j, c]
            b[r] = b[r] - factor * b[j]
    for i in reversed(range(n)):
        s = b[i]
        for c in range(i + 1, min(n, i + kl + ku + 1)):
            s = s - a[i, c] * b[c]
        b[i] = s / a[i, i]
    return b


def oracle(a: np.ndarray, b: np.ndarray) -> tuple[list, list]:
    """Route O: return x and (|A^-1| (|A| |x| + |b|)) at 70 digits."""
    n = len(b)
    m = mp.matrix([[mp.mpf(float(v)) for v in row] for row in a])
    rhs = mp.matrix([mp.mpf(float(v)) for v in b])
    x = mp.lu_solve(m, rhs)
    inv = m**-1
    w = [mp.fsum(abs(m[i, j] * x[j]) for j in range(n)) + abs(rhs[i]) for i in range(n)]
    scale = [mp.fsum(abs(inv[i, j]) * w[j] for j in range(n)) for i in range(n)]
    return [x[i] for i in range(n)], scale


def route_x(shape: tuple[int, int, int], a: np.ndarray, b: np.ndarray) -> np.ndarray:
    """Route X: scipy.linalg.solve_banded in float64."""
    n, kl, ku = shape
    ab = np.zeros((kl + ku + 1, n))
    for i in range(n):
        for j in range(max(0, i - kl), min(n, i + ku + 1)):
            ab[ku + i - j, j] = a[i, j]
    return solve_banded((kl, ku), ab, b.astype(np.float64))


def join(values: np.ndarray) -> str:
    """Return a comma list that reads back to the same floats."""
    return ",".join(repr(float(v)) for v in np.ravel(values))


def case_rows(case: tuple, dtype: type) -> list[str]:
    """Return the data rows of one case in the float type `dtype`."""
    name, shape, a, b = case
    a, b = a.astype(dtype), b.astype(dtype)
    head = ["band_lu_solve", "-", name, *map(str, shape), join(a), join(b)]
    got = mirror(shape, a, b)
    if isinstance(got, int):
        return ["\t".join([*head, str(got), "SingularMatrix", "-", "-"])]
    x, scale = oracle(a, b)
    eps = mp.mpf(float(np.finfo(dtype).eps))
    worst = max(abs(mp.mpf(float(g)) - o) / (eps * s) if s else mp.mpf(0)
                for g, o, s in zip(got, x, scale, strict=True))
    k = max(16, 2 ** math.ceil(math.log2(max(1.0, 4 * float(worst)))))
    eps64 = mp.mpf(float(np.finfo(np.float64).eps))
    for v, o, s in zip(route_x(shape, a, b), x, scale, strict=True):
        if abs(mp.mpf(float(v)) - o) > k * eps64 * s:
            msg = f"route X disagrees with route O in {name}"
            raise ValueError(msg)
    return ["\t".join([*head, str(i), repr(float(o)), str(k), repr(float(s))])
            for i, (o, s) in enumerate(zip(x, scale, strict=True))]


def main() -> None:
    """Write the two data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = DPS
    DATA.mkdir(exist_ok=True)
    for file, dtype in (("band_lu.tsv", np.float64), ("band_lu_f32.tsv", np.float32)):
        lines = [
            (
                f"# generator: tools/oracle/gen_band_lu.py {VERSION}; "
                f"python {platform.python_version()}; mpmath {mp.__version__}; "
                f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}"
            ),
            (
                f"# route O: mpmath lu_solve of the dense matrix at {DPS} digits; route X: "
                f"scipy.linalg.solve_banded, checked by the generator; type {dtype.__name__}"
            ),
            (
                "# bound: |x - o| <= k eps (|A^-1| (|A| |x| + |b|))_i; k: the power of two "
                ">= 4 x the largest error of the numpy float mirror, at least 16; A: dense"
            ),
            "function\tmethod\tname\tn\tkl\tku\tA\tb\ti\to\tk\tscale",
        ]
        for case in cases():
            lines += case_rows(case, dtype)
        (DATA / file).write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"{file}: {len(lines) - 4} rows")


if __name__ == "__main__":
    main()
