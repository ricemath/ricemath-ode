"""Reference values for Radau IIA (shares no code with the crate).

Usage from the repository root:

    python3 tools/oracle/gen_radau5.py           # checks, writes tests/data/radau5.tsv
    python3 tools/oracle/gen_radau5.py --check   # checks the coefficients only

Check: the nodes are derived from the zeros of the right Radau polynomial
P3(2x - 1) - P2(2x - 1) (mpmath, 40 digits); the matrix A solves the collocation conditions
sum_j A_ij c_j^(k-1) = c_i^k / k (k = 1..3) by a linear solve. The data file holds the nodes,
the matrix, and mpmath values of: a stiff linear system (matrix exponential), a linear
system for the measured order, an index 1 system (closed form), and the Robertson problem at a
short time (mpmath Taylor series). Van der Pol with mu = 1000 and Robertson at long time use scipy
(route X, float64, coarse).
"""

from __future__ import annotations

import importlib
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data" / "radau5.tsv"


def coefficients(mp: ModuleType) -> tuple[list, object]:
    """Return (c, A) derived from the zeros of the Radau polynomial."""
    poly = [a - b for a, b in zip(_shifted_legendre(mp, 3), _shifted_legendre(mp, 2), strict=True)]
    zeros = sorted(mp.polyroots(poly[::-1], maxsteps=200, extraprec=200), key=mp.re)
    c = [mp.re(z) for z in zeros]
    vand = mp.matrix(3, 3)
    rhs = mp.matrix(3, 3)
    for j in range(3):
        for k in range(3):
            vand[k, j] = c[j] ** k
    for i in range(3):
        for k in range(3):
            rhs[k, i] = c[i] ** (k + 1) / (k + 1)
    a = mp.matrix(3, 3)
    sol = mp.inverse(vand) * rhs  # columns: row i of A
    for i in range(3):
        for j in range(3):
            a[i, j] = sol[j, i]
    return c, a


def _shifted_legendre(mp: ModuleType, n: int) -> list:
    """Coefficients (ascending) of P_n(2x - 1), padded to length 4."""
    x = mp.mpf(0)
    coeffs = mp.taylor(lambda s: mp.legendre(n, 2 * s - 1), x, 3)
    return [mp.mpf(v) for v in coeffs]


def check(mp: ModuleType) -> None:
    """Fail when the derived nodes or matrix break the stated properties."""
    c, a = coefficients(mp)
    assert abs(c[2] - 1) < mp.mpf(10) ** -35
    s6 = mp.sqrt(6)
    assert abs(c[0] - (4 - s6) / 10) < mp.mpf(10) ** -35
    assert abs(c[1] - (4 + s6) / 10) < mp.mpf(10) ** -35
    for i in range(3):
        assert abs(sum(a[i, j] for j in range(3)) - c[i]) < mp.mpf(10) ** -35
    for k in range(1, 6):
        total = sum(a[2, j] * c[j] ** (k - 1) for j in range(3))
        assert abs(total - mp.mpf(1) / k) < mp.mpf(10) ** -35
    print("nodes, row sums and B(5) hold to 1e-35")


def expm_rows(mp: ModuleType, rows: list) -> None:
    """Stiff linear system y' = L y, y(0) = (1, 1): matrix exponential values."""
    lmat = mp.matrix([[-1000, 1], [1, -2]])
    for t in ("0.01", "0.1", "1", "3"):
        y = mp.expm(lmat * mp.mpf(t)) * mp.matrix([1, 1])
        rows.extend(("stiff_linear", t, i, y[i]) for i in range(2))
    lmat = mp.matrix([[-1, 1], [1, -3]])
    y = mp.expm(lmat) * mp.matrix([1, 0])
    rows.extend(("order_linear", "1", i, y[i]) for i in range(2))


def index1_rows(mp: ModuleType, rows: list) -> None:
    """y0' = -y0 + y1, 0 = y0 + 2 y1, y0(0) = 1: y0 = exp(-1.5 t), y1 = -y0 / 2."""
    for t in ("0.5", "2", "5"):
        v = mp.exp(-mp.mpf(3) / 2 * mp.mpf(t))
        rows.append(("index1", t, 0, v))
        rows.append(("index1", t, 1, -v / 2))


def robertson_rows(mp: ModuleType, rows: list) -> None:
    """Robertson at t = 0.4 by an mpmath Taylor series; at t = 40 and Van der Pol by scipy."""
    mp.mp.dps = 25
    k1, k2, k3 = mp.mpf("0.04"), mp.mpf(10) ** 4, 3 * mp.mpf(10) ** 7

    def rob(_t: float, y: list) -> list:
        r1, r2, r3 = k1 * y[0], k2 * y[1] * y[2], k3 * y[1] ** 2
        return [-r1 + r2, r1 - r2 - r3, r3]

    sol = mp.odefun(rob, 0, [1, 0, 0], tol=mp.mpf(10) ** -18)
    for i, v in enumerate(sol(mp.mpf("0.4"))):
        rows.append(("robertson", "0.4", i, v))
    mp.mp.dps = 40


def scipy_rows(rows: list) -> None:
    """Route X: scipy Radau at tight tolerance (float64)."""
    np = importlib.import_module("numpy")
    ivp = importlib.import_module("scipy.integrate")

    def rob(_t: float, y: list) -> list:
        r1, r2, r3 = 0.04 * y[0], 1e4 * y[1] * y[2], 3e7 * y[1] ** 2
        return [-r1 + r2, r1 - r2 - r3, r3]

    def rob_jac(_t: float, y: list) -> object:
        return np.array(
            [
                [-0.04, 1e4 * y[2], 1e4 * y[1]],
                [0.04, -1e4 * y[2] - 6e7 * y[1], -1e4 * y[1]],
                [0.0, 6e7 * y[1], 0.0],
            ]
        )

    s = ivp.solve_ivp(
        rob, (0, 40), [1, 0, 0], method="Radau", jac=rob_jac, rtol=1e-12, atol=1e-14, t_eval=[40.0]
    )
    rows.extend(("robertson_x", "40", i, s.y[i][0]) for i in range(3))
    mu = 1000.0

    def vdp(_t: float, y: list) -> list:
        return [y[1], mu * (1 - y[0] ** 2) * y[1] - y[0]]

    def vdp_jac(_t: float, y: list) -> object:
        return np.array([[0.0, 1.0], [-2 * mu * y[0] * y[1] - 1, mu * (1 - y[0] ** 2)]])

    s = ivp.solve_ivp(
        vdp, (0, 500), [2, 0], method="Radau", jac=vdp_jac, rtol=1e-12, atol=1e-12, t_eval=[500.0]
    )
    rows.extend(("vdp1000_x", "500", i, s.y[i][0]) for i in range(2))


def write_data(mp: ModuleType) -> None:
    """Write the reference values."""
    mp.mp.dps = 40
    c, a = coefficients(mp)
    rows = []
    for i in range(3):
        rows.append(("node", str(i), 0, c[i]))
        rows.extend(("matrix", str(i), j, a[i, j]) for j in range(3))
    expm_rows(mp, rows)
    index1_rows(mp, rows)
    robertson_rows(mp, rows)
    scipy_rows(rows)
    lines = [
        "# generator: tools/oracle/gen_radau5.py (mpmath " + mp.__version__ + ", 40 digits)",
        "function\tmethod\tproblem\tt\tindex\tvalue",
    ]
    for name, t, idx, v in rows:
        text = mp.nstr(v, 35) if hasattr(v, "_mpf_") else repr(float(v))
        lines.append("radau5\tradau5\t" + name + "\t" + t + "\t" + str(idx) + "\t" + text)
    OUT.write_text("\n".join(lines) + "\n")
    print("wrote", OUT.relative_to(ROOT), len(rows), "rows")


if __name__ == "__main__":
    mpmath = importlib.import_module("mpmath")
    mpmath.mp.dps = 40
    check(mpmath)
    if "--check" not in sys.argv:
        write_data(mpmath)
