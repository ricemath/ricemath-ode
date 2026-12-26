"""Reference values for the implicit-equation solver `dae` (shares no code with the crate).

Usage from the repository root:

    python3 tools/oracle/gen_dae.py           # writes tests/data/dae_reference.tab

Robertson kinetics: the three differential equations are solved at 30 digits with the 3-stage
Radau IIA collocation method (order 5, coefficients from the collocation integrals of the Lagrange
basis at the Radau nodes), on geometric step grids, Newton with the exact Jacobian. The result is
checked against a second grid with half the step ratio; the generator stops when they differ by
more than 1e-9 relative. The other rows are closed forms: y1 = exp(-t), y2 = sin(t);
y = sqrt(1 + t^2); the repaired start values of a Robertson start with a wrong algebraic value.
"""

from __future__ import annotations

import importlib
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data" / "dae_reference.tab"
Num = Any  # mpmath numbers have no static type
TIMES = ("0.4", "40", "40000")


def radau_tableau(mp: ModuleType) -> tuple[list, list]:
    """Nodes c and matrix A of Radau IIA with 3 stages from the collocation integrals."""

    def poly(c: Num) -> Num:
        return mp.legendre(3, 2 * c - 1) - mp.legendre(2, 2 * c - 1)

    guesses = ("0.155051025721682", "0.644948974278318")
    nodes = [mp.findroot(poly, mp.mpf(g)) for g in guesses] + [mp.mpf(1)]
    a = []
    for ci in nodes:
        row = []
        for j in range(3):
            # integral of the Lagrange basis polynomial j over [0, ci]
            coeffs = [mp.mpf(1)]
            den = mp.mpf(1)
            for m in range(3):
                if m != j:
                    new = [mp.mpf(0)] * (len(coeffs) + 1)
                    for idx, cf in enumerate(coeffs):
                        new[idx] += cf * (-nodes[m])
                        new[idx + 1] += cf
                    coeffs = new
                    den *= nodes[j] - nodes[m]
            row.append(
                sum(cf * ci ** (idx + 1) / (idx + 1) for idx, cf in enumerate(coeffs))
                / den
            )
        a.append(row)
    return nodes, a


def rob(mp: ModuleType, y: list) -> list:
    """Right side of the three Robertson equations."""
    k2, k3 = mp.mpf(10) ** 4, 3 * mp.mpf(10) ** 7
    r1, r2, r3 = mp.mpf("0.04") * y[0], k2 * y[1] * y[2], k3 * y[1] ** 2
    return [-r1 + r2, r1 - r2 - r3, r3]


def rob_jac(mp: ModuleType, y: list) -> Num:
    """Jacobian of the right side."""
    k2, k3 = mp.mpf(10) ** 4, 3 * mp.mpf(10) ** 7
    return mp.matrix(
        [
            [-mp.mpf("0.04"), k2 * y[2], k2 * y[1]],
            [mp.mpf("0.04"), -k2 * y[2] - 2 * k3 * y[1], -k2 * y[1]],
            [0, 2 * k3 * y[1], 0],
        ]
    )


def stage_system(mp: ModuleType, a: list, y: list, z: list, h: Num) -> tuple:
    """Residual and Jacobian of the nine stage equations."""
    res = mp.matrix(9, 1)
    jac = mp.matrix(9, 9)
    fs = [rob(mp, [y[k] + z[i][k] for k in range(3)]) for i in range(3)]
    for i in range(3):
        for k in range(3):
            res[3 * i + k] = z[i][k] - h * sum(a[i][j] * fs[j][k] for j in range(3))
        jm = rob_jac(mp, [y[k] + z[i][k] for k in range(3)])
        for j in range(3):
            for k in range(3):
                for m in range(3):
                    jac[3 * j + k, 3 * i + m] -= h * a[j][i] * jm[k, m]
    for q in range(9):
        jac[q, q] += 1
    return res, jac


def radau_step(mp: ModuleType, tab: tuple, y: list, h: Num) -> list:
    """Take one step of Radau IIA (stiffly accurate: the last stage is the new value)."""
    a = tab[1]
    z = [[mp.mpf(0)] * 3 for _ in range(3)]
    for _ in range(30):
        res, jac = stage_system(mp, a, y, z, h)
        dz = mp.lu_solve(jac, -res)
        for i in range(3):
            for k in range(3):
                z[i][k] += dz[3 * i + k]
        if max(abs(v) for v in dz) < mp.mpf(10) ** -27:
            break
    return [y[k] + z[2][k] for k in range(3)]


def robertson(mp: ModuleType, ratio: float) -> dict:
    """Return the three states at the output times for a geometric grid of the given ratio."""
    tab = radau_tableau(mp)
    y = [mp.mpf(1), mp.mpf(0), mp.mpf(0)]
    t = mp.mpf(0)
    for _ in range(20):
        y = radau_step(mp, tab, y, mp.mpf("1e-6") / 20)
        t += mp.mpf("1e-6") / 20
    out = {}
    for text in TIMES:
        end = mp.mpf(text)
        count = int(mp.ceil(mp.log(end / t) / mp.log(ratio)))
        r = (end / t) ** (mp.mpf(1) / count)
        for _ in range(count):
            y = radau_step(mp, tab, y, t * (r - 1))
            t *= r
        out[text] = y.copy()
    return out


def rows_robertson(mp: ModuleType, rows: list) -> None:
    """Robertson at the three times with a self-check between two grids."""
    coarse = robertson(mp, 1.04)
    fine = robertson(mp, 1.02)
    for text in TIMES:
        for k in range(3):
            err = abs(coarse[text][k] - fine[text][k]) / max(
                abs(fine[text][k]), mp.mpf("1e-30")
            )
            if err > mp.mpf("1e-9"):
                sys.exit("grid check failed at t = " + text + ": " + mp.nstr(err, 3))
            rows.append(("robertson", text, k, fine[text][k]))


def rows_closed(mp: ModuleType, rows: list) -> None:
    """Add the closed forms."""
    for text in ("0.5", "1", "2"):
        t = mp.mpf(text)
        rows.extend((("known", text, 0, mp.exp(-t)), ("known", text, 1, mp.sin(t))))
    for text in ("1", "3"):
        t = mp.mpf(text)
        rows.append(("product", text, 0, mp.sqrt(1 + t * t)))
    # Start y = (1, 0, 0.5): y1 and y2 differential, y3 algebraic; the repaired y3 = 1 - y1 - y2 and
    # the repaired yp1, yp2 are the right sides of the two kinetics equations at (1, 0, y3).
    y = [mp.mpf(1), mp.mpf(0)]
    y3 = 1 - y[0] - y[1]
    f = rob(mp, [y[0], y[1], y3])
    rows.extend(
        [("start", "0", 0, f[0]), ("start", "0", 1, f[1]), ("start", "0", 2, y3)]
    )


def write_data(mp: ModuleType) -> None:
    """Write the reference values."""
    rows: list = []
    rows_robertson(mp, rows)
    rows_closed(mp, rows)
    lines = [
        "# generator: tools/oracle/gen_dae.py (mpmath "
        + mp.__version__
        + ", 30 digits)",
        "function\tmethod\tproblem\tt\tindex\tvalue",
    ]
    lines.extend(
        "dae\tdae\t" + name + "\t" + t + "\t" + str(idx) + "\t" + mp.nstr(v, 25)
        for name, t, idx, v in rows
    )
    OUT.write_text("\n".join(lines) + "\n")
    print("wrote", OUT.relative_to(ROOT), len(rows), "rows")


if __name__ == "__main__":
    mpmath = importlib.import_module("mpmath")
    with mpmath.workdps(30):
        write_data(mpmath)
