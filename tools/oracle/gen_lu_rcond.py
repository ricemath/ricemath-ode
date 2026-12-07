"""Generate LU condition estimates; run with --date YYYY-MM-DD."""
import argparse
import importlib
import pathlib
import platform
import sys
from collections.abc import Callable, Sized
from typing import Any, TypeVar, cast

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
mp, scipy, mirror, extras = map(importlib.import_module,
                              ("mpmath", "scipy", "mirror", "gen_lu_extras"))
Scalar = TypeVar("Scalar")


def estimate(a: Sized, solve: Callable[..., Any], scalar: Callable[[int], Scalar]) -> Scalar:
    """Apply the stated five-round method with first-maximum tie breaking."""
    # Arithmetic follows the runtime scalar backend (mpmath or numpy).
    number: Callable[[int], Any] = scalar
    n, previous, est = len(a), None, number(0)
    for round_ in range(5):
        x = [number(1) / number(n) if previous is None else number(i == previous)
             for i in range(n)]
        y = solve(a, x, trans=False)
        est = sum((abs(v) for v in y), number(0))
        z = solve(a, [number(1 if v >= 0 else -1) for v in y], trans=True)
        j = max(range(n), key=lambda i: abs(z[i]))
        dot = sum(z, number(0)) / number(n) if previous is None else z[previous]
        if round_ > 0 and abs(z[j]) <= dot:
            break
        previous = j
    return cast("Scalar", est)


def cases() -> list:
    """Cover dimensions one through six and several matrix structures."""
    rng = np.random.default_rng(20261201)
    out = []
    for n in range(1, 7):
        for name, a in (("identity", np.eye(n)), ("diagonal", np.diag(2.0**np.arange(n))),
                        ("random", rng.integers(-8, 9, (n, n)) + 32 * np.eye(n)),
                        ("triangular", np.triu(np.ones((n, n))) + np.eye(n))):
            out.append((f"{name}_{n}", a))
    out += [(f"hilbert_{n}", np.array([[1 / (i + j + 1) for j in range(n)]
                                      for i in range(n)])) for n in range(3, 7)]
    return [*out, ("ill", np.array([[1, 1], [1, 1 + 2**-16]])),
            ("stiff_W", np.array([[2, -1], [-1, 2]]) * 100 + np.eye(2))]


def rows(name: str, original: np.ndarray, dtype: type) -> str:
    """Check S and X independently; set k from the rounded mirror by D12."""
    a = original.astype(dtype)
    m = mp.matrix(a.tolist())
    exact = max(sum(abs(v) for v in col) for col in (m**-1).T.tolist())
    def high(a: Sized, x: list, *, trans: bool) -> list:
        matrix = mp.matrix(a)
        return list(mp.lu_solve(matrix.T if trans else matrix, mp.matrix(x)))
    def low(a: np.ndarray, x: list, *, trans: bool) -> list:
        return (extras.mirror(a, np.array(x, dtype=dtype))[1] if trans
                else mirror.Mirror(dtype).lu_solve(list(a), x))
    est = estimate(m.tolist(), high, mp.mpf)
    rounded = estimate(a, low, dtype)
    norm = max(sum(abs(v) for v in col) for col in m.T.tolist())
    if np.equal(a, np.trunc(a)).all():
        assert float(norm) == np.linalg.norm(a.astype(np.float64), 1)
    o, x = 1 / (norm * est), 1 / np.linalg.cond(a.astype(np.float64), 1)
    rounded_norm = max(sum((abs(v) for v in col), dtype(0)) for col in a.T)
    got = dtype(1) / (rounded_norm * rounded)
    scale = abs(o)
    worst = abs(float(got) - o) / (float(np.finfo(dtype).eps) * scale)
    k = 2 ** int(mp.ceil(mp.log(max(16, 4 * worst), 2)))
    assert est <= exact * (1 + mp.mpf("1e-55"))
    assert abs(x - 1 / (norm * exact)) <= 256 * np.finfo(np.float64).eps
    return "\t".join(["lu_rcond1", "-", name, str(len(a)),
                      ",".join(map(repr, a.ravel().tolist())), repr(float(norm)),
                      repr(float(o)), repr(float(x)), str(k), repr(float(scale))])


@mp.workdps(60)
def main() -> None:
    """Write deterministic f64 and f32 tables with provenance and bounds."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for suffix, dtype in (("", np.float64), ("_f32", np.float32)):
        lines = [(f"# generator: tools/oracle/gen_lu_rcond.py 1.0; date {date}; 60 digits; "
                  f"Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}; "
                  "O: Hager; S: inverse norm; X: numpy cond; bound: k eps scale; "
                  "scale=abs(o); k=pow2ceil(max(16,4*mirror_error/(eps*scale)))"),
                 "function\tmethod\tcase\tn\tA\tanorm\to\tx\tk\tscale"]
        lines.extend(rows(name, a, dtype) for name, a in cases())
        lines.extend(f"lu_rcond1\t-\t{error}\t{n}\t1.0\t{norm}\t{error}\t-\t-\t-"
                     for error, n, norm in (("n", 0, 1), ("work", 1, 1),
                                            ("pivots", 1, 1), ("anorm", 1, -1)))
        path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        (path / f"lu_rcond{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
