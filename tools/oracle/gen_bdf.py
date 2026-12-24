"""Reference values for BDF of variable order (shares no code with the crate).

Usage from the repository root:

    python3 tools/oracle/gen_bdf.py           # checks, writes tests/data/bdf_reference.tab
    python3 tools/oracle/gen_bdf.py --check   # checks the coefficients only

Check: the coefficients of BDF of order k are derived from the interpolation polynomial. The
polynomial through the points t = 0, -1, ..., -k (step 1) with the values y_0, y_1, ..., y_k is
differentiated at t = 0: p'(0) = sum_j alpha_j y_j with alpha_j = L_j'(0) for the Lagrange basis
L_j. The generator compares alpha_j with the form of the backward differences
(sum_{i=1..k} nabla^i / i) in exact rational arithmetic, and writes gamma_k = sum 1/i.
The data file holds the coefficients, the matrix exponential of a linear system on a grid
(measured order), the closed form of a semi-discrete heat equation with a tridiagonal Jacobian,
a Taylor series solution of Robertson at t = 0.4 (mpmath) and scipy Radau references at tight
tolerance (route X: Robertson at t = 40, Van der Pol with mu = 1000 at t = 500).
"""

from __future__ import annotations

import importlib
import sys
from fractions import Fraction
from math import comb
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data" / "bdf_reference.tab"
NPOINTS = 20


def lagrange_derivatives(k: int) -> list[Fraction]:
    """alpha_j = L_j'(0) for the nodes 0, -1, ..., -k (exact)."""
    nodes = [Fraction(-j) for j in range(k + 1)]
    alphas = []
    for j in range(k + 1):
        if j == 0:
            alphas.append(
                sum(
                    (Fraction(1) / (nodes[0] - nodes[m]) for m in range(1, k + 1)),
                    Fraction(0),
                )
            )
            continue
        num = Fraction(1)
        for m in range(1, k + 1):
            if m != j:
                num *= nodes[0] - nodes[m]
        den = Fraction(1)
        for m in range(k + 1):
            if m != j:
                den *= nodes[j] - nodes[m]
        alphas.append(num / den)
    return alphas


def difference_form(k: int) -> list[Fraction]:
    """Return the coefficients of y_j in sum_{i=1..k} (1/i) nabla^i y_0."""
    out = [Fraction(0)] * (k + 1)
    for i in range(1, k + 1):
        for j in range(i + 1):
            out[j] += Fraction((-1) ** j * comb(i, j), i)
    return out


def check() -> None:
    """Fail when the derived coefficients differ from the backward difference form."""
    for k in range(1, 6):
        a, b = lagrange_derivatives(k), difference_form(k)
        if a != b:
            msg = f"order {k}: {a} != {b}"
            raise SystemExit(msg)
        if a[0] != sum(Fraction(1, i) for i in range(1, k + 1)):
            msg = f"order {k}: gamma"
            raise SystemExit(msg)


def coefficient_rows(rows: list) -> None:
    """gamma_k and alpha_j for the orders 1 to 5."""
    for k in range(1, 6):
        for j, a in enumerate(lagrange_derivatives(k)):
            rows.append(("alpha", str(k), j, a.numerator / a.denominator, a))


def linear_rows(mp: ModuleType, rows: list) -> None:
    """Write the linear system y' = A y, y(0) = (1, 2), on the grid t = i / 32, i = 0 .. 64 (matrix exponential)."""
    a = mp.matrix([[-1, 1], [mp.mpf(1) / 2, -2]])
    y0 = mp.matrix([1, 2])
    for i in range(65):
        t = mp.mpf(i) / 32
        y = mp.expm(a * t) * y0
        rows.append(("linear", mp.nstr(t, 12), 0, y[0], None))
        rows.append(("linear", mp.nstr(t, 12), 1, y[1], None))


def heat_rows(mp: ModuleType, rows: list) -> None:
    """y_i' = (y_{i-1} - 2 y_i + y_{i+1}) / dx^2, y_i(0) = sin(pi x_i): closed form at t = 0.1."""
    dx = mp.mpf(1) / (NPOINTS + 1)
    lam = (2 - 2 * mp.cos(mp.pi * dx)) / dx**2
    for i in range(NPOINTS):
        x = (i + 1) * dx
        rows.append(("heat", "0.1", i, mp.exp(-lam / 10) * mp.sin(mp.pi * x), None))


def index_rows(mp: ModuleType, rows: list) -> None:
    """Robertson at t = 0.4 by an mpmath Taylor series."""
    mp.mp.dps = 25
    k1, k2, k3 = mp.mpf("0.04"), mp.mpf(10) ** 4, 3 * mp.mpf(10) ** 7

    def rob(_t: float, y: list) -> list:
        r1, r2, r3 = k1 * y[0], k2 * y[1] * y[2], k3 * y[1] ** 2
        return [-r1 + r2, r1 - r2 - r3, r3]

    sol = mp.odefun(rob, 0, [1, 0, 0], tol=mp.mpf(10) ** -18)
    rows.extend(
        ("robertson", "0.4", i, v, None) for i, v in enumerate(sol(mp.mpf("0.4")))
    )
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
        rob,
        (0, 40),
        [1, 0, 0],
        method="Radau",
        jac=rob_jac,
        rtol=1e-12,
        atol=1e-14,
        t_eval=[40.0],
    )
    rows.extend(("robertson_x", "40", i, s.y[i][0], None) for i in range(3))
    mu = 1000.0

    def vdp(_t: float, y: list) -> list:
        return [y[1], mu * (1 - y[0] ** 2) * y[1] - y[0]]

    def vdp_jac(_t: float, y: list) -> object:
        return np.array([[0.0, 1.0], [-2 * mu * y[0] * y[1] - 1, mu * (1 - y[0] ** 2)]])

    s = ivp.solve_ivp(
        vdp,
        (0, 500),
        [2, 0],
        method="Radau",
        jac=vdp_jac,
        rtol=1e-12,
        atol=1e-12,
        t_eval=[500.0],
    )
    rows.extend(("vdp1000_x", "500", i, s.y[i][0], None) for i in range(2))


def write_data(mp: ModuleType) -> None:
    """Write the reference values."""
    mp.mp.dps = 40
    rows: list = []
    coefficient_rows(rows)
    linear_rows(mp, rows)
    heat_rows(mp, rows)
    index_rows(mp, rows)
    scipy_rows(rows)
    lines = [
        "# generator: tools/oracle/gen_bdf.py (mpmath "
        + mp.__version__
        + ", 40 digits)",
        "function\tmethod\tproblem\tt\tindex\tvalue",
    ]
    for name, t, idx, v, _exact in rows:
        text = mp.nstr(v, 35) if hasattr(v, "_mpf_") else repr(float(v))
        lines.append("bdf\tbdf\t" + name + "\t" + t + "\t" + str(idx) + "\t" + text)
    OUT.write_text("\n".join(lines) + "\n")
    print("wrote", OUT.relative_to(ROOT), len(rows), "rows")


if __name__ == "__main__":
    mpmath = importlib.import_module("mpmath")
    mpmath.mp.dps = 40
    check()
    if "--check" not in sys.argv:
        write_data(mpmath)
