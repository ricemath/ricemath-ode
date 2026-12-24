"""Reference values and exact checks for DOP853 (shares no code with the crate).

Usage from the repository root:

    python3 tools/oracle/gen_dop853.py          # checks, writes tests/data/dop853.tsv
    python3 tools/oracle/gen_dop853.py --check  # checks the coefficients only (standard library)

The coefficients are read as decimal text from docs/sources/dop853_coefficients.py and held as
exact fractions. The check: each row of A sums to c (to 1e-28), and the weights B satisfy the
order conditions of all rooted trees up to order 8, in exact rational arithmetic (to 1e-28, the
digits of the source allow no more). The data file holds mpmath values (40 digits) of the
solutions of the decay and oscillator problems.
"""

from __future__ import annotations

import importlib
import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SRC = ROOT / "docs" / "sources" / "dop853_coefficients.py"
OUT = ROOT / "tests" / "data" / "dop853.tsv"
TOL_C = Fraction(1, 10**28)
TOL_ORDER = Fraction(1, 10**28)
_TREE_MEMO: dict = {}


def read_coefficients() -> tuple[list, list]:
    """Return (C, A) as exact fractions of the decimal text of the source."""
    text = SRC.read_text()
    block = re.search(r"C = np\.array\(\[(.*?)\]\)", text, re.DOTALL).group(1)
    c = [Fraction(x.strip()) for x in block.split(",") if x.strip()]
    a = [[Fraction(0)] * 16 for _ in range(16)]
    for m in re.finditer(r"^A\[(\d+), (\d+)\] = (\S+)$", text, re.MULTILINE):
        a[int(m.group(1))][int(m.group(2))] = Fraction(m.group(3))
    return c, a


def trees(order: int, memo: dict | None = None) -> list:
    """List all rooted trees with `order` nodes, as sorted tuples of child trees."""
    if memo is None:
        memo = _TREE_MEMO
    if order in memo:
        return memo[order]
    found = set()

    def split(rest: int, smallest: int, chosen: tuple) -> None:
        if rest == 0:
            found.add(tuple(sorted(chosen)))
            return
        for size in range(smallest, rest + 1):
            for sub in trees(size):
                split(rest - size, size, (*chosen, sub))

    split(order - 1, 1, ())
    memo[order] = sorted(found)
    return memo[order]


def density(tree: tuple) -> int:
    """Return the density gamma of a rooted tree."""
    total = 1
    size = 1
    for child in tree:
        size += tree_size(child)
        total *= density(child)
    return size * total


def tree_size(tree: tuple) -> int:
    """Return the number of nodes of a rooted tree."""
    return 1 + sum(tree_size(c) for c in tree)


def weights(tree: tuple, a: list, stages: int) -> list:
    """Return the elementary weight vector of a tree for the stages 0 .. stages-1."""
    out = [Fraction(1)] * stages
    for child in tree:
        sub = weights(child, a, stages)
        for i in range(stages):
            out[i] *= sum(a[i][j] * sub[j] for j in range(stages))
    return out


def check() -> None:
    """Fail when a row sum or an order condition is not met."""
    c, a = read_coefficients()
    worst = Fraction(0)
    for i in range(16):
        worst = max(worst, abs(sum(a[i]) - c[i]))
    assert worst <= TOL_C, f"row sums of A differ from c by {float(worst):.3e}"
    print(f"row sums of A equal c: max residual {float(worst):.3e}")
    b = a[12][:12]
    worst = Fraction(0)
    count = 0
    for order in range(1, 9):
        for tree in trees(order):
            phi = weights(tree, a, 12)
            total = sum(bi * pi for bi, pi in zip(b, phi, strict=True))
            resid = abs(total - Fraction(1, density(tree)))
            worst = max(worst, resid)
            count += 1
    assert worst <= TOL_ORDER, f"order conditions fail by {float(worst):.3e}"
    print(f"{count} order conditions up to order 8: max residual {float(worst):.3e}")


def write_data() -> None:
    """Write the mpmath reference values."""
    mp = importlib.import_module("mpmath")

    mp.mp.dps = 40
    rows = []
    for t in ("0.25", "0.5", "1", "2", "3.5", "5"):
        x = mp.mpf(t)
        rows.append(("decay", t, 0, mp.exp(-x)))
        rows.append(("oscillator", t, 0, mp.cos(x)))
        rows.append(("oscillator", t, 1, -mp.sin(x)))
    lines = [
        "# generator: tools/oracle/gen_dop853.py (mpmath " + mp.__version__ + ", 40 digits)",
        "function\tmethod\tproblem\tt\tindex\tvalue",
    ]
    for name, t, idx, v in rows:
        lines.append("dop853\tdop853\t" + name + "\t" + t + "\t" + str(idx) + "\t" + mp.nstr(v, 35))
    OUT.write_text("\n".join(lines) + "\n")
    print("wrote", OUT.relative_to(ROOT), len(rows), "rows")


if __name__ == "__main__":
    check()
    if "--check" not in sys.argv:
        write_data()
