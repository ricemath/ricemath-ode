"""Generate determinant and transpose-solve data; run with --date YYYY-MM-DD."""
from __future__ import annotations

import argparse
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy import linalg


def cases() -> list:
    """Return fixed-seed dense, ill-conditioned, permutation, and band matrices."""
    rng = np.random.default_rng(20261201)
    out = [(f"random_{n}", rng.integers(-32, 33, (n, n)) / 8, 0, 0)
           for n in range(1, 9)]
    out += [(f"hilbert_{n}", np.array([[1 / (i + j + 1) for j in range(n)]
                                     for i in range(n)]), 0, 0) for n in (4, 6)]
    out += [(f"permutation_{n}", np.roll(np.eye(n), 1, axis=0), 0, 0) for n in (3, 4)]
    for n, k in ((5, 1), (8, 2)):
        a = rng.integers(-16, 17, (n, n)) / 8
        a = np.triu(np.tril(a, k), -k)
        np.fill_diagonal(a, 0.125)
        out.append((f"band_{n}", a, k, k))
    return out


def mirror(a: np.ndarray, b: np.ndarray) -> tuple:
    """Factor and evaluate using explicitly rounded numpy scalar operations."""
    a, b = a.copy(), b.copy()
    n, dtype = len(b), a.dtype.type
    pivots, det = [], dtype(1)
    for j in range(n):
        p = j + int(np.argmax(np.abs(a[j:, j])))
        pivots.append(p)
        a[[j, p]] = a[[p, j]]
        for r in range(j + 1, n):
            a[r, j] = a[r, j] / a[j, j]
            for c in range(j + 1, n):
                a[r, c] = a[r, c] - a[r, j] * a[j, c]
        det = det * a[j, j]
        if p != j:
            det = -det
    for i in range(n):
        for j in range(i):
            b[i] = b[i] - a[j, i] * b[j]
        b[i] = b[i] / a[i, i]
    for i in reversed(range(n)):
        for j in range(i + 1, n):
            b[i] = b[i] - a[j, i] * b[j]
    for i in reversed(range(n)):
        p = pivots[i]
        b[i], b[p] = b[p], b[i]
    return det, b


def rows(case: tuple, dtype: type) -> list[str]:
    """Check routes O and X and choose bounds from the independent float mirror."""
    name, original, kl, ku = case
    a = original.astype(dtype)
    n = len(a)
    b = np.arange(1, n + 1, dtype=dtype)
    m, rhs = mp.matrix(a.tolist()), mp.matrix(b.tolist())
    determinant, solution = mp.det(m), list(mp.lu_solve(m.T, rhs))
    det, x = mirror(a, b)
    other = linalg.lu_solve(linalg.lu_factor(a.astype(np.float64)), b.astype(np.float64), trans=1)
    inv = (m.T**-1).apply(abs)
    scales = list(inv * (m.T.apply(abs) * mp.matrix(solution).apply(abs) + rhs.apply(abs)))
    scale_det = max(abs(determinant), mp.mpf("1e-30"))
    entries = [("lu_det", 0, determinant, det, np.linalg.det(a.astype(np.float64)), scale_det)]
    entries += [("lu_solve_transpose", i, o, x[i], other[i], scales[i])
                for i, o in enumerate(solution)]
    if kl:
        entries.append(("band_lu_det", 0, determinant, det, entries[0][4], scale_det))
    head = [name, str(n), str(kl), str(ku), ",".join(map(repr, a.ravel().tolist())),
            ",".join(map(repr, b.tolist()))]
    out = []
    for function, i, o, got, cross, scale in entries:
        worst = max(abs(float(got) - o) / (float(np.finfo(dtype).eps) * scale),
                    abs(float(cross) - o) / (float(np.finfo(np.float64).eps) * scale))
        k = 2 ** int(mp.ceil(mp.log(max(16, 4 * worst), 2)))
        out.append("\t".join([function, "-", *head, str(i),
                              repr(float(o)), str(k), repr(float(scale))]))
    return out


def main() -> None:
    """Write both precision files with version, date, and bound metadata."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 70
    for suffix, dtype in (("", np.float64), ("_f32", np.float32)):
        lines = [f"# generator: tools/oracle/gen_lu_extras.py 1.0; date {date}; precision 70",
                 (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}"),
                 "# O: mpmath det and transpose solve; X: numpy det and scipy lu_solve(trans=1)",
                 "# bound: k eps scale; k power of two >= max(16, 4 mirror/X error units)",
                 "# scale: |det| for determinants; |A^-T| (|A^T| |x| + |b|) for solves",
                 "function\tmethod\tcase\tn\tkl\tku\tA\tb\ti\to\tk\tscale"]
        for case in cases():
            lines += rows(case, dtype)
        for n in (1, 2):
            lines.append("\t".join(["lu_solve_transpose", "-", "zero", str(n), "0", "0",
                                    ",".join(["0"] * (n * n)), ",".join(["1"] * n),
                                    "0", "SingularMatrix", "-", "-"]))
        data = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        path = data / f"lu_extras{suffix}.tsv"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
