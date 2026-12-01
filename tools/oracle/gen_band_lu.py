"""Write tests/data/band_lu.tsv and band_lu_f32.tsv, the oracle data of the banded LU solve.

Run: python -I tools/oracle/gen_band_lu.py --date YYYY-MM-DD (needs mpmath, numpy, scipy).
Route O is mpmath lu_solve of the dense matrix (formulas.py); route X is
scipy.linalg.solve_banded. The float mirror is the dense LU of mirror.py: it does the same
arithmetic as the banded elimination, apart from operations on zeros.
"""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np
import scipy
from scipy.linalg import solve_banded

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")  # also sets the mpmath precision to fo.DPS digits
mi = importlib.import_module("mirror")

VERSION = "1.0"
SIZES = (1, 2, 3, 5, 8, 13)
BANDS = ((0, 0), (1, 0), (0, 1), (1, 1), (2, 1), (1, 3), (3, 2))
DATA = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"


def cases() -> list[tuple]:
    """Return (name, (n, kl, ku), A, b) of every regular and singular case."""
    rng = np.random.default_rng(20261201)
    specs = [(f"{kind}_{n}_{kl}_{ku}", (n, kl, ku), kind, None)
             for n in SIZES for kl, ku in BANDS if max(kl, ku) < n
             for kind in ("pivot", "dominant")]
    specs += [("singular_3_col1", (3, 1, 1), "dominant", 1),
              ("singular_5_col2", (5, 0, 1), "dominant", 2)]
    out = []
    for name, (n, kl, ku), kind, zero in specs:
        full = rng.integers(1, 33, (n, n)) * rng.choice((-1, 1), (n, n)) / 8
        a = np.triu(np.tril(full, ku), -kl)
        if kind == "dominant":
            np.fill_diagonal(a, np.abs(a).sum(axis=1) + 1)
        elif kl:
            np.fill_diagonal(a, a.diagonal() / 64)
        b = rng.integers(-64, 65, n) / 8
        if zero is not None:
            # With kl = 0 a zero diagonal entry is enough; else clear the whole column.
            a[zero if kl == 0 else slice(None), zero] = 0
        out.append((name, (n, kl, ku), a, b))
    return out


def case_rows(case: tuple, dtype: type) -> list[str]:
    """Return the data rows of one case in the float type `dtype`."""
    name, (n, kl, ku), a, b = case
    a, b = a.astype(dtype), b.astype(dtype)
    head = ["band_lu_solve", "-", name, str(n), str(kl), str(ku),
            ",".join(map(repr, a.ravel().tolist())), ",".join(map(repr, b.tolist()))]
    try:
        got = mi.Mirror(dtype).lu_solve([list(row) for row in a], list(b))
    except ZeroDivisionError as err:
        return ["\t".join([*head, str(err).split()[-1], "SingularMatrix", "-", "-"])]
    x = fo.lu_solve(a.tolist(), b.tolist())
    m = mp.matrix(a.tolist())
    inv = m**-1
    w = [mp.fsum(abs(m[i, j] * x[j]) for j in range(n)) + abs(float(b[i])) for i in range(n)]
    scale = [mp.fsum(abs(inv[i, j]) * w[j] for j in range(n)) for i in range(n)]
    eps = float(np.finfo(dtype).eps)
    worst = max(abs(float(g) - o) / (eps * s) if s else mp.mpf(0)
                for g, o, s in zip(got, x, scale, strict=True))
    k = max(16, 2 ** math.ceil(math.log2(max(1.0, 4 * float(worst)))))
    # Route X: diagonal d of A is row ku - d of the scipy band storage.
    ab = np.zeros((kl + ku + 1, n))
    for d in range(-kl, ku + 1):
        ab[ku - d, max(d, 0):n + min(d, 0)] = a.diagonal(d)
    other = solve_banded((kl, ku), ab, b.astype(np.float64))
    eps64 = float(np.finfo(np.float64).eps)
    if any(abs(float(v) - o) > k * eps64 * s for v, o, s in zip(other, x, scale, strict=True)):
        msg = f"route X disagrees with route O in {name}"
        raise ValueError(msg)
    return ["\t".join([*head, str(i), repr(float(o)), str(k), repr(float(s))])
            for i, (o, s) in enumerate(zip(x, scale, strict=True))]


def main() -> None:
    """Write the two data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    DATA.mkdir(exist_ok=True)
    for file, dtype in (("band_lu.tsv", np.float64), ("band_lu_f32.tsv", np.float32)):
        lines = [
            (
                f"# generator: tools/oracle/gen_band_lu.py {VERSION}; "
                f"python {platform.python_version()}; mpmath {mp.__version__}; "
                f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}"
            ),
            (
                f"# route O: mpmath lu_solve of the dense matrix at {fo.DPS} digits; route X: "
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
