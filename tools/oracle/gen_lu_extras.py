"""Generate determinant and transpose-solve data; run with --date YYYY-MM-DD."""
import argparse
import importlib
import pathlib
import platform

import numpy as np

mp, scipy, linalg = map(importlib.import_module, ("mpmath", "scipy", "scipy.linalg"))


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
    n, pivots, det = len(b), [], a.dtype.type(1)
    for j in range(n):
        p = j + int(np.argmax(np.abs(a[j:, j])))
        pivots.append(p)
        a[[j, p]] = a[[p, j]]
        a[j + 1:, j] /= a[j, j]
        a[j + 1:, j + 1:] -= a[j + 1:, j, None] * a[j, None, j + 1:]
        det = det * a[j, j]
        if p != j:
            det = -det
    for i in range(n):
        b[i] /= a[i, i]
        b[i + 1:] -= a[i, i + 1:] * b[i]
    for i in reversed(range(n)):
        b[:i] -= a[i, :i] * b[i]
    for i, p in reversed(list(enumerate(pivots))):
        b[i], b[p] = b[p], b[i]
    return det, b


def rows(case: tuple, dtype: type) -> list[str]:
    """Check routes O and X and choose bounds from the independent float mirror."""
    name, original, kl, ku = case
    n = len(original)
    a, b = original.astype(dtype), np.arange(1, n + 1, dtype=dtype)
    m, rhs = map(mp.matrix, (a.tolist(), b.tolist()))
    determinant, solution = mp.det(m), list(mp.lu_solve(m.T, rhs))
    det, x = mirror(a, b)
    other = linalg.lu_solve(linalg.lu_factor(a.astype(np.float64)), b.astype(np.float64), trans=1)
    scales = list((m.T**-1).apply(abs) *
                  (m.T.apply(abs) * mp.matrix(solution).apply(abs) + rhs.apply(abs)))
    entries = [("lu_det", 0, determinant, det,
                np.linalg.det(a.astype(np.float64)), abs(determinant))]
    entries += [("lu_solve_transpose", i, o, x[i], other[i], scales[i])
                for i, o in enumerate(solution)]
    if kl:
        entries.append(("band_lu_det", 0, determinant, det, entries[0][4], abs(determinant)))
    head = [name, str(n), str(kl), str(ku), ",".join(map(repr, a.ravel().tolist())),
            ",".join(map(repr, b.tolist()))]
    out = []
    for function, i, o, got, cross, scale in entries:
        worst = abs(float(got) - o) / (float(np.finfo(dtype).eps) * scale)
        k = 2 ** int(mp.ceil(mp.log(max(16, 4 * worst), 2)))
        assert abs(float(cross) - o) <= k * float(np.finfo(dtype).eps) * scale
        out.append("\t".join([function, "-", *head, str(i),
                              repr(float(o)), str(k), repr(float(scale))]))
    return out


@mp.workdps(70)
def main() -> None:
    """Write both precision files with version, date, and bound metadata."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for suffix, dtype in (("", np.float64), ("_f32", np.float32)):
        lines = [f"# generator: tools/oracle/gen_lu_extras.py 1.0; date {date}; 70 digits",
                 (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}"),
                 "# O: mpmath det and transpose solve; X: numpy det and scipy lu_solve(trans=1)",
                 "# bound: k eps scale; k power of two >= max(16, 4 mirror error units)",
                 "# scale: |det| for determinants; |A^-T| (|A^T| |x| + |b|) for solves",
                 "function\tmethod\tcase\tn\tkl\tku\tA\tb\ti\to\tk\tscale"]
        lines.extend(row for case in cases() for row in rows(case, dtype))
        lines.extend("\t".join(["lu_solve_transpose", "-", "zero", str(n), "0", "0",
                                    ",".join(str(int(i == 0 and n == 2)) for i in range(n * n)),
                                    ",".join(["1"] * n), str(n - 1), "SingularMatrix", "-", "-"])
                     for n in (1, 2))
        data = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        (data / f"lu_extras{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
