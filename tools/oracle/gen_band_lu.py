"""Write the oracle data tests/data/band_lu*.tsv: python -I <this file> --date YYYY-MM-DD.

Route O is formulas.lu_solve (mpmath); route X is scipy.linalg.solve_banded; the float mirror is
mirror.py's dense LU (the banded arithmetic plus operations on zeros).
"""

from __future__ import annotations

import argparse
import importlib
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo, mi, gf = map(importlib.import_module, ("formulas", "mirror", "gen_fixtures"))
scipy, linalg = map(importlib.import_module, ("scipy", "scipy.linalg"))


def cases() -> list[tuple]:
    """Return (name, (n, kl, ku), A, b) of every regular and singular case."""
    rng = np.random.default_rng(20261201)
    bands = ((0, 0), (1, 0), (0, 1), (1, 1), (2, 1), (1, 3), (3, 2))
    specs = [(f"{kind}_{n}_{kl}_{ku}", (n, kl, ku), None)
             for n in (1, 2, 3, 5, 8, 13) for kl, ku in bands if max(kl, ku) < n
             for kind in ("pivot", "dominant")]
    specs += [("singular_3_col1", (3, 1, 1), 1), ("singular_5_col2", (5, 0, 1), 2)]
    out = []
    for name, (n, kl, ku), zero in specs:
        full = rng.integers(1, 33, (n, n)) * rng.choice((-1, 1), (n, n)) / 8
        a = np.triu(np.tril(full, ku), -kl)
        if not name.startswith("pivot"):
            np.fill_diagonal(a, np.abs(a).sum(axis=1) + 1)
        elif kl:
            np.fill_diagonal(a, a.diagonal() / 64)
        if zero is not None:
            # With kl = 0 a zero diagonal entry is enough; else clear the whole column.
            a[zero if kl == 0 else slice(None), zero] = 0
        out.append((name, (n, kl, ku), a, rng.integers(-64, 65, n) / 8))
    return out


def scales(a: np.ndarray, b: np.ndarray, x: list) -> list:
    """Return (|A^-1| (|A| |x| + |b|)) of every row."""
    m = mp.matrix(a.tolist())
    w = m.apply(abs) * mp.matrix(x).apply(abs) + mp.matrix(np.abs(b).tolist())
    return list((m**-1).apply(abs) * w)


def route_x(a: np.ndarray, band: tuple, b: np.ndarray) -> np.ndarray:
    """Return the float64 solve_banded values; diagonal d of A is row ku - d of its storage."""
    kl, ku = band
    ab = [np.pad(a.diagonal(d), (max(d, 0), max(-d, 0))) for d in range(ku, -kl - 1, -1)]
    return linalg.solve_banded(band, ab, b.astype(np.float64))


def case_rows(case: tuple, dtype: type) -> list[str]:
    """Return the data rows of one case in the float type `dtype`."""
    name, band, a, b = case
    a, b = a.astype(dtype), b.astype(dtype)
    head = ["band_lu_solve", "-", name, *map(str, band),
            ",".join(map(repr, a.ravel().tolist())), ",".join(map(repr, b.tolist()))]
    try:
        got = mi.Mirror(dtype).lu_solve([list(row) for row in a], list(b))
    except ZeroDivisionError as err:
        return ["\t".join([*head, str(err).split()[-1], "SingularMatrix", "-", "-"])]
    x = fo.lu_solve(a.tolist(), b.tolist())
    scale = scales(a, b, x)
    eps, eps64 = (float(np.finfo(t).eps) for t in (dtype, np.float64))
    worst = max(float(abs(float(g) - o) / (eps * s)) if s else 0.0
                for g, o, s in zip(got, x, scale, strict=True))
    k = int(gf.pow2ceil(max(16.0, 4 * worst)))
    other = route_x(a, band[1:], b)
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
    data = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    data.mkdir(exist_ok=True)
    for file, dtype in (("band_lu.tsv", np.float64), ("band_lu_f32.tsv", np.float32)):
        lines = [
            f"# generator: tools/oracle/gen_band_lu.py 1.0; python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
            f"date {date}",
            f"# route O: mpmath lu_solve of the dense matrix at {fo.DPS} digits; route X: "
            f"scipy.linalg.solve_banded, checked by the generator; type {dtype.__name__}",
            "# bound: |x - o| <= k eps (|A^-1| (|A| |x| + |b|))_i; k: the power of two "
            ">= 4 x the largest error of the numpy float mirror, at least 16; A: dense",
            "function\tmethod\tname\tn\tkl\tku\tA\tb\ti\to\tk\tscale",
        ]
        for case in cases():
            lines += case_rows(case, dtype)
        (data / file).write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"{file}: {len(lines) - 4} rows")


if __name__ == "__main__":
    main()
