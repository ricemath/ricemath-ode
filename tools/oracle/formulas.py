"""The oracle of the fixtures: tableaux, test problems, exact solutions and routes O, S and X.

Route O evaluates the methods of the crate in mpmath at 70 digits (a step, the fixed-step
solve, the cubic Hermite form, the error norm, the LU solve, the Rosenbrock step) or gives
the exact solution of a test problem in closed form (adaptive solves, dense output, event
times). Route S is an independent mpmath calculation of the same value. Route X calls scipy
or numpy (float64) for a coarse check. Nothing here calls the code of the crate.
"""

from __future__ import annotations

from fractions import Fraction as Fr
from itertools import combinations_with_replacement

import mpmath as mp
import numpy as np
from scipy.integrate import solve_ivp

DPS = 70
mp.mp.dps = DPS


def fr(text: str) -> Fr:
    """Return the rational number of a text such as ``-56/15``."""
    return Fr(text)


def lower(rows: list[list[str]], stages: int) -> list[list[Fr]]:
    """Return the full matrix A from the rows below the diagonal (zero above it)."""
    a = [[Fr(0)] * stages for _ in range(stages)]
    for i, row in enumerate(rows, start=1):
        for j, v in enumerate(row):
            a[i][j] = fr(v)
    return a


def tableau(name: str, c: list[str], rows: list[list[str]], weights: tuple,
            orders: tuple[int, int]) -> dict:
    """Build one tableau: A, b, the error weights e = b - bhat, c and the two orders."""
    b, bhat = weights
    s = len(c)
    bb = [fr(v) for v in b]
    hat = [fr(v) for v in bhat] if bhat else bb
    a = lower(rows, s)
    fsal = bhat is not None and fr(c[-1]) == 1 and a[-1] == bb
    return {"name": name, "a": a, "b": bb, "e": [x - y for x, y in zip(bb, hat, strict=True)],
            "bhat": hat, "c": [fr(v) for v in c], "order": orders[0], "error_order": orders[1],
            "fsal": fsal, "stages": s}


TABLEAUX = {
    "bs23": tableau(
        "bs23", ["0", "1/2", "3/4", "1"],
        [["1/2"], ["0", "3/4"], ["2/9", "1/3", "4/9"]],
        (["2/9", "1/3", "4/9", "0"], ["7/24", "1/4", "1/3", "1/8"]), (3, 2)),
    "dopri5": tableau(
        "dopri5", ["0", "1/5", "3/10", "4/5", "8/9", "1", "1"],
        [["1/5"], ["3/40", "9/40"], ["44/45", "-56/15", "32/9"],
         ["19372/6561", "-25360/2187", "64448/6561", "-212/729"],
         ["9017/3168", "-355/33", "46732/5247", "49/176", "-5103/18656"],
         ["35/384", "0", "500/1113", "125/192", "-2187/6784", "11/84"]],
        (["35/384", "0", "500/1113", "125/192", "-2187/6784", "11/84", "0"],
        ["5179/57600", "0", "7571/16695", "393/640", "-92097/339200", "187/2100", "1/40"]), (5, 4)),
    "rkf45": tableau(
        "rkf45", ["0", "1/4", "3/8", "12/13", "1", "1/2"],
        [["1/4"], ["3/32", "9/32"], ["1932/2197", "-7200/2197", "7296/2197"],
         ["439/216", "-8", "3680/513", "-845/4104"],
         ["-8/27", "2", "-3544/2565", "1859/4104", "-11/40"]],
        (["16/135", "0", "6656/12825", "28561/56430", "-9/50", "2/55"],
        ["25/216", "0", "1408/2565", "2197/4104", "-1/5", "0"]), (5, 4)),
    "cash_karp": tableau(
        "cash_karp", ["0", "1/5", "3/10", "3/5", "1", "7/8"],
        [["1/5"], ["3/40", "9/40"], ["3/10", "-9/10", "6/5"],
         ["-11/54", "5/2", "-70/27", "35/27"],
         ["1631/55296", "175/512", "575/13824", "44275/110592", "253/4096"]],
        (["37/378", "0", "250/621", "125/594", "0", "512/1771"],
        ["2825/27648", "0", "18575/48384", "13525/55296", "277/14336", "1/4"]), (5, 4)),
    "rk4": tableau(
        "rk4", ["0", "1/2", "1/2", "1"], [["1/2"], ["0", "1/2"], ["0", "0", "1"]],
        (["1/6", "1/3", "1/3", "1/6"], None), (4, 0)),
}


def trees(order: int) -> list[tuple]:
    """Return the rooted trees with ``order`` nodes; a tree is the sorted tuple of its children."""
    if order == 1:
        return [()]
    out = set()
    for parts in partitions(order - 1):
        pools = [trees(p) for p in parts]
        for combo in product_of_multisets(parts, pools):
            out.add(tuple(sorted(combo)))
    return sorted(out)


def partitions(n: int, largest: int | None = None) -> list[tuple[int, ...]]:
    """Return the partitions of n into parts of at most ``largest``, largest part first."""
    largest = n if largest is None else largest
    if n == 0:
        return [()]
    out = []
    for p in range(min(n, largest), 0, -1):
        out += [(p, *rest) for rest in partitions(n - p, p)]
    return out


def product_of_multisets(parts: tuple[int, ...], pools: list[list[tuple]]) -> list[tuple]:
    """Return the multisets of children: for equal part sizes, combinations with replacement."""
    groups: dict[int, int] = {}
    for p in parts:
        groups[p] = groups.get(p, 0) + 1
    combos: list[tuple] = [()]
    for size, count in groups.items():
        pool = pools[parts.index(size)]
        combos = [c + g for c in combos for g in combinations_with_replacement(pool, count)]
    return combos


def tree_order(t: tuple) -> int:
    """Return the number of nodes of a tree."""
    return 1 + sum(tree_order(u) for u in t)


def gamma(t: tuple) -> int:
    """Return the density of a tree (the product of the orders of all its subtrees)."""
    g = tree_order(t)
    for u in t:
        g *= gamma(u)
    return g


def weight_vector(a: list[list[Fr]], t: tuple) -> list[Fr]:
    """Return g(t): g_i = product over the children u of (A g(u))_i."""
    s = len(a)
    g = [Fr(1)] * s
    for u in t:
        gu = weight_vector(a, u)
        agu = [sum((a[i][j] * gu[j] for j in range(s)), Fr(0)) for i in range(s)]
        g = [x * y for x, y in zip(g, agu, strict=True)]
    return g


def order_conditions_hold(tab: dict, weights: list[Fr], order: int) -> bool:
    """Check every order condition b . g(t) = 1 / gamma(t) up to ``order``, exactly."""
    for q in range(1, order + 1):
        for t in trees(q):
            if sum((w * g for w, g in zip(weights, weight_vector(tab["a"], t), strict=True)),
                   Fr(0)) != Fr(1, gamma(t)):
                return False
    return True


def check_tableaux() -> list[str]:
    """Check row sums, the explicit form and the order conditions of every tableau (exact)."""
    notes = []
    for name, tab in TABLEAUX.items():
        s = tab["stages"]
        for i in range(s):
            if sum(tab["a"][i], Fr(0)) != tab["c"][i] or any(tab["a"][i][j] for j in range(i, s)):
                msg = f"{name}: row {i} of A"
                raise ValueError(msg)
        if not order_conditions_hold(tab, tab["b"], tab["order"]):
            msg = f"{name}: b fails the order conditions of order {tab['order']}"
            raise ValueError(msg)
        if order_conditions_hold(tab, tab["b"], tab["order"] + 1):
            msg = f"{name}: b has a higher order than stated"
            raise ValueError(msg)
        if tab["error_order"] and not order_conditions_hold(tab, tab["bhat"], tab["error_order"]):
            msg = f"{name}: bhat fails the order conditions of order {tab['error_order']}"
            raise ValueError(msg)
        count = sum(len(trees(q)) for q in range(1, tab["order"] + 1))
        notes.append(f"{name} order {tab['order']} ({count} trees)"
                     + (f", embedded {tab['error_order']}" if tab["error_order"] else ""))
    return notes


# ---------------------------------------------------------------------------------------------
# Test problems. Each right-hand side is written once and runs on mpmath numbers (route O) and
# on numpy float64 or float32 scalars (the mirror). ``K`` turns a float constant into the type.

SQRT3 = "sqrt3"


def kepler_y0(k: object) -> list:
    """Return the start of the Kepler problem: q = (1/2, 0), p = (0, sqrt(3) in the type)."""
    return [k(0.5), k(0.0), k(0.0), k.sqrt3]


PROBLEMS = {
    "decay": {"n": 1, "t0": 0.0, "y0": lambda k: [k(1.0)]},
    "oscillator": {"n": 2, "t0": 0.0, "y0": lambda k: [k(1.0), k(0.0)]},
    "logistic": {"n": 1, "t0": 0.0, "y0": lambda k: [k(0.1)]},
    "gaussian": {"n": 1, "t0": 0.0, "y0": lambda k: [k(1.0)]},
    "kepler": {"n": 4, "t0": 0.0, "y0": kepler_y0},
    "stiff_linear": {"n": 2, "t0": 0.0, "y0": lambda k: [k(2.0), k(0.0)]},
    "prothero_robinson": {"n": 1, "t0": 0.0, "y0": lambda k: [k(0.0)]},
}


def rhs(problem: str, t: object, y: list, k: object) -> list:
    """Return the right-hand side of a test problem (the operation order of the Rust catalog)."""
    table = {
        "decay": lambda: [-y[0]],
        "oscillator": lambda: [y[1], -y[0]],
        "logistic": lambda: [y[0] * (k(1.0) - y[0])],
        "gaussian": lambda: [-(k(2.0) * t) * y[0]],
        "kepler": lambda: kepler_rhs(y, k),
        "stiff_linear": lambda: [k(-501.0) * y[0] + k(500.0) * y[1],
                                 k(500.0) * y[0] + k(-501.0) * y[1]],
        "prothero_robinson": lambda: [k(-10000.0) * (y[0] - k.sin(t)) + k.cos(t)],
    }
    return table[problem]()


def kepler_rhs(y: list, k: object) -> list:
    """Return the right-hand side of the Kepler problem (mu = 1)."""
    r2 = y[0] * y[0] + y[1] * y[1]
    r3 = r2 * k.sqrt(r2)
    return [y[2], y[3], -y[0] / r3, -y[1] / r3]


def jacobian(problem: str, t: object, y: list, k: object) -> tuple[list, list]:
    """Return (df/dy row by row, df/dt) of a test problem."""
    z = k(0.0)
    table = {
        "decay": lambda: ([k(-1.0)], [z]),
        "oscillator": lambda: ([z, k(1.0), k(-1.0), z], [z, z]),
        "logistic": lambda: ([k(1.0) - k(2.0) * y[0]], [z]),
        "gaussian": lambda: ([-(k(2.0) * t)], [-(k(2.0) * y[0])]),
        "stiff_linear": lambda: ([k(-501.0), k(500.0), k(500.0), k(-501.0)], [z, z]),
        "prothero_robinson": lambda: ([k(-10000.0)], [k(10000.0) * k.cos(t) - k.sin(t)]),
    }
    return table[problem]()


class MpK:
    """Constants and functions of mpmath for the problems."""

    sqrt3: object

    def __init__(self, sqrt3: object) -> None:
        """Keep sqrt(3) as the type of the fixture file rounds it."""
        self.sqrt3 = mp.mpf(sqrt3)

    def __call__(self, v: float) -> object:
        """Return v as an mpmath number."""
        return mp.mpf(v)

    @staticmethod
    def sqrt(v: object) -> object:
        """Return the square root."""
        return mp.sqrt(v)

    @staticmethod
    def sin(v: object) -> object:
        """Return the sine."""
        return mp.sin(v)

    @staticmethod
    def cos(v: object) -> object:
        """Return the cosine."""
        return mp.cos(v)


def kepler_state(y0: list, t: object) -> list:
    """Return the exact Kepler state at time t from a start at periapsis (mu = 1)."""
    q1, p2 = mp.mpf(y0[0]), mp.mpf(y0[3])
    energy = p2 * p2 / 2 - 1 / q1
    a = -1 / (2 * energy)
    e = 1 - q1 / a
    n = a ** mp.mpf(-1.5)
    m = n * t
    ea = mp.findroot(lambda x: x - e * mp.sin(x) - m, m + e * mp.sin(m))
    for _ in range(3):
        ea -= (ea - e * mp.sin(ea) - m) / (1 - e * mp.cos(ea))
    den = 1 - e * mp.cos(ea)
    root = mp.sqrt(1 - e * e)
    return [a * (mp.cos(ea) - e), a * root * mp.sin(ea), -a * n * mp.sin(ea) / den,
            a * n * root * mp.cos(ea) / den]


def exact(problem: str, y0: list, t: object) -> list:
    """Return the exact solution at t (start at t0 = 0 with the start values y0)."""
    t = mp.mpf(t)
    y0 = [mp.mpf(v) for v in y0]
    u, v = (y0[0] + y0[-1]) / 2, (y0[0] - y0[-1]) / 2
    table = {
        "decay": lambda: [y0[0] * mp.exp(-t)],
        "oscillator": lambda: [y0[0] * mp.cos(t) + y0[1] * mp.sin(t),
                               y0[1] * mp.cos(t) - y0[0] * mp.sin(t)],
        "logistic": lambda: [y0[0] / (y0[0] + (1 - y0[0]) * mp.exp(-t))],
        "gaussian": lambda: [y0[0] * mp.exp(-t * t)],
        "kepler": lambda: kepler_state(y0, t),
        "stiff_linear": lambda: [u * mp.exp(-t) + v * mp.exp(-1001 * t),
                                 u * mp.exp(-t) - v * mp.exp(-1001 * t)],
        "prothero_robinson": lambda: [mp.sin(t) + y0[0] * mp.exp(-10000 * t)],
    }
    return table[problem]()


def exact_by_taylor(problem: str, y0: list, t: object) -> list:
    """Route S of the solves: mpmath.odefun (Taylor series) at 40 digits, small problems only."""
    k = MpK(0)
    with mp.workdps(40):
        sol = mp.odefun(lambda tt, yy: rhs(problem, tt, list(yy), k), 0, [mp.mpf(v) for v in y0])
        return [mp.mpf(v) for v in sol(mp.mpf(t))]


EVENTS = {
    "oscillator": "y0 = 0",
    "decay": "y0 = 1/2",
    "logistic": "y0 = 1/2",
    "kepler": "y0 = 0",
}


def event_g(problem: str, y: list, k: object) -> object:
    """Return g(t, y) of the event of a problem (its first zero after t0 is the event)."""
    if problem in ("decay", "logistic"):
        return y[0] - k(0.5)
    return y[0]


def event_time(problem: str, y0: list) -> object:
    """Return the exact time of the first zero of g after t0 = 0."""
    y0 = [mp.mpf(v) for v in y0]
    if problem == "oscillator":
        return mp.atan2(y0[0], -y0[1]) if y0[1] else mp.pi / 2
    if problem == "decay":
        return mp.log(2 * y0[0])
    if problem == "logistic":
        return mp.log((1 - y0[0]) / y0[0])
    q1, p2 = y0[0], y0[3]
    energy = p2 * p2 / 2 - 1 / q1
    a = -1 / (2 * energy)
    e = 1 - q1 / a
    ea = mp.acos(e)
    return (ea - e * mp.sin(ea)) * a ** mp.mpf(1.5)


def event_time_s(problem: str, y0: list) -> object:
    """Route S of an event time: findroot of g on the exact solution from a start near it."""
    t0 = event_time(problem, y0) * mp.mpf("1.001")
    return mp.findroot(lambda t: event_g(problem, exact(problem, y0, t), mp.mpf), t0)


# ---------------------------------------------------------------------------------------------
# Route O of the methods: the stage loop in mpmath with the exact coefficients.

def rk_step(tab: dict, problem: str, state: tuple, h: object, k: object) -> tuple:
    """Return (y_new, err, stages) of one explicit step in mpmath."""
    t, y = state
    s, n = tab["stages"], len(y)
    ks: list[list] = []
    for i in range(s):
        yi = [y[m] + h * sum((mp.mpf(tab["a"][i][j]) * ks[j][m] for j in range(i)), mp.mpf(0))
              for m in range(n)]
        ks.append(rhs(problem, t + mp.mpf(tab["c"][i]) * h, yi, k))
    y_new = [y[m] + h * sum((mp.mpf(tab["b"][j]) * ks[j][m] for j in range(s)), mp.mpf(0))
             for m in range(n)]
    err = [h * sum((mp.mpf(tab["e"][j]) * ks[j][m] for j in range(s)), mp.mpf(0))
           for m in range(n)]
    return y_new, err, ks


def rk_step_s(tab: dict, problem: str, state: tuple, h: object, k: object) -> tuple:
    """Route S of a step: the stage vector as the fixed point of K = f(t + c h, y + h A K).

    The whole stage vector is iterated with the full matrix A (zeros included) until it does
    not change; for an explicit method this ends after at most ``stages`` sweeps.
    """
    t, y = state
    s, n = tab["stages"], len(y)
    ks = [[mp.mpf(0)] * n for _ in range(s)]
    for _ in range(s + 1):
        ks = [rhs(problem, t + mp.mpf(tab["c"][i]) * h,
                  [y[m] + h * mp.fsum(mp.mpf(tab["a"][i][j]) * ks[j][m] for j in range(s))
                   for m in range(n)], k) for i in range(s)]
    y_new = [y[m] + h * mp.fsum(mp.mpf(tab["b"][j]) * ks[j][m] for j in range(s))
             for m in range(n)]
    err = [h * mp.fsum(mp.mpf(tab["e"][j]) * ks[j][m] for j in range(s)) for m in range(n)]
    return y_new, err


def rk_fixed(tab: dict, problem: str, grid: tuple, y: list,
             k: object) -> tuple[list, list]:
    """Return y after ``steps`` equal steps and the rounding scale of each component."""
    t0, t1, steps = grid
    h = (t1 - t0) / steps
    scale = [abs(v) for v in y]
    t = t0
    for i in range(steps):
        y_new, _, ks = rk_step(tab, problem, (t, y), h, k)
        scale = [scale[m] + abs(y_new[m]) + abs(h) * mp.fsum(
            abs(mp.mpf(tab["b"][j]) * ks[j][m]) for j in range(tab["stages"]))
            for m in range(len(y))]
        y = y_new
        t = t0 + (i + 1) * h
    return y, scale


def hermite(step: tuple, t: object) -> object:
    """Route O of the cubic Hermite form of the crate (one component)."""
    t0, t1, y0, y1, f0, f1 = step
    h = t1 - t0
    th = (t - t0) / h
    return ((1 - th) * y0 + th * y1
            + th * (th - 1) * ((1 - 2 * th) * (y1 - y0) + (th - 1) * h * f0 + th * h * f1))


def hermite_s(step: tuple, t: object) -> object:
    """Route S: the Newton form with the divided differences of the doubled nodes."""
    t0, t1, y0, y1, f0, f1 = step
    h = t1 - t0
    d1 = (y1 - y0) / h
    d2a, d2b = (d1 - f0) / h, (f1 - d1) / h
    d3 = (d2b - d2a) / h
    return y0 + f0 * (t - t0) + d2a * (t - t0) ** 2 + d3 * (t - t0) ** 2 * (t - t1)


def error_norm(err: list, y0: list, y1: list, atol: object, rtol: object) -> object:
    """Route O of the error norm: the root mean square of err / (atol + rtol max(|y0|, |y1|))."""
    n = len(err)
    total = mp.fsum((e / (atol + rtol * max(abs(a), abs(b)))) ** 2
                    for e, a, b in zip(err, y0, y1, strict=True))
    return mp.sqrt(total / n)


def error_norm_s(err: list, y0: list, y1: list, atol: object, rtol: object) -> object:
    """Route S of the error norm: mpmath.norm of the scaled vector over sqrt(n)."""
    v = [e / (atol + rtol * max(abs(a), abs(b))) for e, a, b in zip(err, y0, y1, strict=True)]
    return mp.norm(mp.matrix(v)) / mp.sqrt(len(v))


def initial_step(problem: str, span: tuple, y0: list, control: tuple, k: object) -> object:
    """Route O of the start step rule of the crate (stated in src/control.rs)."""
    t0, t1 = span
    q, rtol, atol = control
    f0 = rhs(problem, t0, y0, k)
    sc = [atol + rtol * abs(v) for v in y0]
    n = len(y0)

    def rms(v: list) -> object:
        return mp.sqrt(mp.fsum((a / b) ** 2 for a, b in zip(v, sc, strict=True)) / n)

    d0, d1 = rms(y0), rms(f0)
    h0 = mp.mpf("1e-6") if d0 < mp.mpf("1e-5") or d1 < mp.mpf("1e-5") else mp.mpf("0.01") * d0 / d1
    interval = abs(t1 - t0)
    h0 = min(h0, interval)
    direction = 1 if t1 > t0 else -1
    y1 = [a + direction * h0 * b for a, b in zip(y0, f0, strict=True)]
    f1 = rhs(problem, t0 + direction * h0, y1, k)
    d2 = rms([a - b for a, b in zip(f1, f0, strict=True)]) / h0
    big = max(d1, d2)
    if big <= mp.mpf("1e-15"):
        h1 = max(mp.mpf("1e-6"), h0 * mp.mpf("1e-3"))
    else:
        h1 = (mp.mpf("0.01") / big) ** (mp.mpf(1) / (q + 1))
    return min(100 * h0, h1, interval)


def lu_solve(a: list[list], b: list) -> list:
    """Route O of the LU solve: mpmath.lu_solve at 70 digits."""
    return list(mp.lu_solve(mp.matrix(a), mp.matrix(b)))


def lu_solve_s(a: list[list], b: list) -> list:
    """Route S of the LU solve: Cramer's rule with mpmath.det (no factorization of A)."""
    m = mp.matrix(a)
    d = mp.det(m)
    out = []
    for i in range(len(b)):
        mi = m.copy()
        for r in range(len(b)):
            mi[r, i] = b[r]
        out.append(mp.det(mi) / d)
    return out


ROS_D = 1 / (2 + mp.sqrt(2))
ROS_E32 = 6 + mp.sqrt(2)


def rosenbrock_step(problem: str, state: tuple, h: object, k: object,
                    *, inverse: bool = False) -> tuple[list, list, list]:
    """Route O of the Rosenbrock 2(3) step of the crate (stated in src/rosenbrock23.rs).

    With ``inverse`` set to True the solves use the inverse matrix of W (route S); else they
    use mpmath.lu_solve.
    """
    t, y = state
    n = len(y)
    dfdy, dfdt = jacobian(problem, t, y, k)
    d = ROS_D
    w = mp.matrix(n, n)
    for i in range(n):
        for j in range(n):
            w[i, j] = (1 if i == j else 0) - h * d * dfdy[i * n + j]
    winv = w ** -1 if inverse else None

    def solve(v: list) -> list:
        if winv is not None:
            return list(winv * mp.matrix(v))
        return list(mp.lu_solve(w, mp.matrix(v)))

    f0 = rhs(problem, t, y, k)
    k1 = solve([f0[m] + h * d * dfdt[m] for m in range(n)])
    f1 = rhs(problem, t + h / 2, [y[m] + h / 2 * k1[m] for m in range(n)], k)
    k2 = [v + k1[m] for m, v in enumerate(solve([f1[m] - k1[m] for m in range(n)]))]
    y_new = [y[m] + h * k2[m] for m in range(n)]
    f2 = rhs(problem, t + h, y_new, k)
    k3 = solve([f2[m] - ROS_E32 * (k2[m] - f1[m]) - 2 * (k1[m] - f0[m]) + h * d * dfdt[m]
                for m in range(n)])
    err = [h / 6 * (k1[m] - 2 * k2[m] + k3[m]) for m in range(n)]
    return y_new, err, [k1, k2, k3]


def rosenbrock_order_check() -> str:
    """Check that the local error of the Rosenbrock step is O(h^3) on two nonlinear problems."""
    k = MpK(mp.sqrt(3))
    out = []
    for problem, y0 in (("logistic", [mp.mpf("0.1")]), ("gaussian", [mp.mpf(1)])):
        errs = []
        hs = [mp.mpf("1e-3"), mp.mpf("5e-4")]
        t0 = mp.mpf("0.3")
        for h in hs:
            ystart = exact(problem, y0, t0)
            y_new, _, _ = rosenbrock_step(problem, (t0, ystart), h, k)
            errs.append(abs(y_new[0] - exact(problem, y0, t0 + h)[0]))
        slope = mp.log(errs[0] / errs[1]) / mp.log(2)
        if not 2.9 < slope < 3.1:
            msg = f"rosenbrock: local error slope {slope} on {problem}, expected 3"
            raise ValueError(msg)
        out.append(f"{problem} {float(slope):.3f}")
    return "Rosenbrock local error slopes " + ", ".join(out)


# ---------------------------------------------------------------------------------------------
# Route X (float64, coarse).

SCIPY_METHOD = {"bs23": "RK23", "dopri5": "RK45", "rkf45": "RK45", "cash_karp": "RK45",
                "rosenbrock23": "Radau"}


def scipy_solve(method: str, problem: str, y0: list, t1: float,
                tol: tuple[float, float]) -> list[float]:
    """Return scipy.integrate.solve_ivp at t1 (RK23, RK45 or Radau) with the same tolerances."""
    rtol, atol = tol

    def f(t: float, y: np.ndarray) -> list:
        return rhs(problem, t, list(y), NpK(np.float64, float(np.sqrt(3.0))))

    sol = solve_ivp(f, (0.0, t1), [float(v) for v in y0], method=SCIPY_METHOD[method],
                    rtol=rtol, atol=atol, dense_output=False)
    if not sol.success:
        return []
    return [float(v[-1]) for v in sol.y]


def scipy_dense(method: str, problem: str, y0: list, times: list[float],
                tol: tuple[float, float]) -> list[list[float]]:
    """Return the scipy solve_ivp values at the output times (t_eval)."""
    rtol, atol = tol

    def f(t: float, y: np.ndarray) -> list:
        return rhs(problem, t, list(y), NpK(np.float64, float(np.sqrt(3.0))))

    sol = solve_ivp(f, (0.0, times[-1]), [float(v) for v in y0], method=SCIPY_METHOD[method],
                    rtol=rtol, atol=atol, t_eval=times)
    return [[float(v) for v in col] for col in sol.y.T]


def scipy_event(method: str, problem: str, y0: list, t1: float,
                tol: tuple[float, float]) -> float | None:
    """Return the first event time that solve_ivp finds (None: no event)."""
    rtol, atol = tol

    def f(t: float, y: np.ndarray) -> list:
        return rhs(problem, t, list(y), NpK(np.float64, float(np.sqrt(3.0))))

    def g(_t: float, y: np.ndarray) -> float:
        return float(event_g(problem, list(y), float))

    g.terminal = True
    sol = solve_ivp(f, (0.0, t1), [float(v) for v in y0], method=SCIPY_METHOD[method],
                    rtol=rtol, atol=atol, events=g)
    times = sol.t_events[0]
    return float(times[0]) if len(times) else None


class NpK:
    """Constants and functions of numpy for the problems, in one float type."""

    def __init__(self, dtype: type, sqrt3: float) -> None:
        """Keep the type and sqrt(3) rounded to it."""
        self.dtype = dtype
        self.sqrt3 = dtype(sqrt3)

    def __call__(self, v: float) -> object:
        """Return v in the type."""
        return self.dtype(v)

    def sqrt(self, v: object) -> object:
        """Return the square root in the type."""
        return self.dtype(np.sqrt(v))

    def sin(self, v: object) -> object:
        """Return the sine in the type."""
        return self.dtype(np.sin(v))

    def cos(self, v: object) -> object:
        """Return the cosine in the type."""
        return self.dtype(np.cos(v))
