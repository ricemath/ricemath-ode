"""Write tests/fixtures/cases.tsv, cases_f32.tsv and MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):
    nice -n 10 python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import sys
import warnings

import mpmath as mp
import numpy as np
import scipy

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")
Mirror, StepTooSmallError, TooManyStepsError = mi.Mirror, mi.StepTooSmallError, mi.TooManyStepsError

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "method", "problem", "variant", "t0", "t1", "rtol", "atol", "extra",
           "index", "error", "o", "o_dec", "unit", "scale", "k", "x", "steps"]
SQRT3 = math.sqrt(3.0)
EXPLICIT = ["bs23", "dopri5", "rkf45", "cash_karp"]
STEP_H = [0.001, 0.1, 0.5, -0.25]
SOLVES = [("decay", 5.0), ("decay", -2.0), ("decay", 50.0), ("oscillator", 10.0),
          ("logistic", 10.0), ("gaussian", 3.0), ("kepler", 6.0)]
TAYLOR = {"decay", "oscillator", "logistic", "gaussian"}


def tolerances(dtype: type, method: str) -> list[tuple[float, float]]:
    """Return the (rtol, atol) pairs of the solve rows of a type and method."""
    if dtype is np.float32:
        return [(1e-3, 1e-6), (1e-4, 1e-6)]
    if method in ("bs23", "rosenbrock23"):
        return [(1e-3, 1e-6), (1e-6, 1e-9), (1e-8, 1e-10)]
    return [(1e-3, 1e-6), (1e-6, 1e-9), (1e-10, 1e-12)]


def pow2ceil(v: float) -> float:
    """Return the smallest power of two at least v (v > 0)."""
    return 2.0 ** math.ceil(math.log2(v))


def text(v: float) -> str:
    """Return the shortest round-trip text of a float64 value."""
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


class Writer:
    """Collects the rows of one file and the measurements of its header."""

    def __init__(self, dtype: type) -> None:
        """Start an empty file for the type."""
        self.dtype = dtype
        self.m = Mirror(dtype)
        self.eps = float(np.finfo(dtype).eps)
        self.k = fo.MpK(float(dtype(SQRT3)))
        self.rows: list[list[str]] = []
        self.worst: dict[str, float] = {}
        self.os_diff = 0.0
        self.os_rows = 0
        self.x_dropped = 0

    def r(self, v: float) -> float:
        """Round an input to the type (exact as float64)."""
        return float(self.dtype(v))

    def y0(self, problem: str) -> list:
        """Return the start values of a problem in the type, as float64 numbers."""
        return [float(v) for v in fo.PROBLEMS[problem]["y0"](fo.NpK(self.dtype, SQRT3))]

    def note_s(self, o: object, s: object, rel: float = 1e-45) -> None:
        """Compare routes O and S; stop the run when they differ."""
        o, s = mp.mpf(o), mp.mpf(s)
        d = abs(o - s) / max(abs(o), mp.mpf(10) ** -300)
        if d > rel:
            msg = f"routes O and S differ: {o} {s}"
            raise ValueError(msg)
        self.os_diff = max(self.os_diff, float(d))
        self.os_rows += 1

    def add(self, key: tuple, o: object, bound: tuple, mirror: float,
            extra: dict | None = None) -> None:
        """Add one value row; ``key`` holds the first ten columns, ``mirror`` the mirror value."""
        unit, scale = bound
        extra = extra or {}
        of = float(o)
        base = self.eps if unit == "eps" else 1.0
        err = abs(float(mirror) - of) / (base * scale) if scale > 0 else 0.0
        if not math.isfinite(err):
            msg = f"mirror gives no finite value: {key}"
            raise ValueError(msg)
        floor = 16.0 if unit == "eps" else 1.0
        k = max(floor, pow2ceil(4 * err)) if err > 0 else floor
        name = f"{key[0]} {key[1]}"
        self.worst[name] = max(self.worst.get(name, 0.0), err)
        x = extra.get("x")
        xs = "-"
        if x is not None and math.isfinite(x):
            if abs(x - of) <= max(1e-2 * abs(of), 100 * k * base * scale):
                xs = text(x)
            else:
                self.x_dropped += 1
        self.rows.append([*map(str, key), "-", text(of), mp.nstr(mp.mpf(o), 30, strip_zeros=False),
                          unit, text(scale), text(k), xs, str(extra.get("steps", "-"))])

    def error_row(self, key: tuple, error: str) -> None:
        """Add one row that must give an error."""
        self.rows.append([*map(str, key), error, "-", "-", "-", "-", "-", "-", "-"])


def mp_list(vals: list) -> list:
    """Return the values as mpmath numbers."""
    return [mp.mpf(v) for v in vals]


def gen_steps(w: Writer) -> None:
    """Rows of step (every tableau) and rosenbrock23_step."""
    k = w.k
    for name in [*EXPLICIT, "rk4"]:
        tab = fo.TABLEAUX[name]
        for problem in ["decay", "oscillator", "logistic", "gaussian", "kepler", "stiff_linear"]:
            y = w.y0(problem)
            for h in STEP_H:
                hh = w.r(h)
                ymp = mp_list(y)
                y_new, err, ks = fo.rk_step(tab, problem, (mp.mpf(0), ymp), mp.mpf(hh), k)
                y_s, err_s, _ = fo.rk_step(
                    tab, problem, (mp.mpf(0), ymp, "fixed_point"), mp.mpf(hh), k)
                f0 = w.m.rhs(problem, w.dtype(0.0), [w.dtype(v) for v in y])
                my, me, _ = w.m.step(name, problem, (w.dtype(0.0), [w.dtype(v) for v in y]), f0,
                                     w.dtype(hh))
                for i in range(len(y)):
                    w.note_s(y_new[i], y_s[i])
                    sc = abs(ymp[i]) + abs(hh) * mp.fsum(
                        abs(mp.mpf(tab["b"][j]) * ks[j][i]) for j in range(tab["stages"]))
                    w.add(("step", name, problem, "y", 0.0, hh, "-", "-", "-", i), y_new[i], ("eps",
                          float(sc)), float(my[i]))
                    if tab["error_order"]:
                        if err[i]:
                            w.note_s(err[i], err_s[i], 1e-40)
                        sc = abs(ymp[i]) + abs(hh) * mp.fsum(
                            abs(mp.mpf(tab["e"][j]) * ks[j][i]) for j in range(tab["stages"]))
                        w.add(("step", name, problem, "err", 0.0, hh, "-", "-", "-", i), err[i],
                              ("eps", float(sc)), float(me[i]))
    for problem in ["decay", "oscillator", "logistic", "gaussian", "stiff_linear",
                    "prothero_robinson"]:
        y = w.y0(problem)
        for h in STEP_H:
            hh = w.r(h)
            ymp = mp_list(y)
            y_new, err, ks = fo.rosenbrock_step(problem, (mp.mpf(0), ymp), mp.mpf(hh), k)
            y_s, err_s, _ = fo.rosenbrock_step(problem, (mp.mpf(0), ymp), mp.mpf(hh), k,
                                                inverse=True)
            my, me, _ = w.m.rosenbrock_step(problem, w.dtype(0.0), [w.dtype(v) for v in y],
                                            w.dtype(hh))
            for i in range(len(y)):
                w.note_s(y_new[i], y_s[i], 1e-40)
                w.note_s(err[i], err_s[i], 1e-35)
                sc = abs(ymp[i]) + abs(hh) * (abs(ks[0][i]) + 2 * abs(ks[1][i]) + abs(ks[2][i]))
                w.add(("rosenbrock23_step", "rosenbrock23", problem, "y", 0.0, hh, "-", "-", "-",
                       i),
                      y_new[i], ("eps", float(sc)), float(my[i]))
                w.add(("rosenbrock23_step", "rosenbrock23", problem, "err", 0.0, hh, "-", "-", "-",
                       i), err[i], ("eps", float(sc)), float(me[i]))


def solve_rows(w: Writer, function: str, method: str, cases: list) -> None:
    """Rows of an adaptive solve: the exact solution, the mirror bound and the scipy value."""
    for problem, t1 in cases:
        y = w.y0(problem)
        tt1 = w.r(t1)
        o = fo.exact(problem, y, tt1)
        if problem in TAYLOR and 0 < t1 <= 10 and method in ("bs23", "rosenbrock23"):
            for a, b in zip(o, fo.exact_by_taylor(problem, y, tt1), strict=True):
                w.note_s(a, b, 1e-30)
        for rtol, atol in tolerances(w.dtype, method):
            rt, at = w.r(rtol), w.r(atol)
            tol = (w.dtype(rt), w.dtype(at))
            yd = [w.dtype(v) for v in y]
            if method == "rosenbrock23":
                my, stats = w.m.rosenbrock(problem, (w.dtype(0.0), w.dtype(tt1)), yd, tol)
            else:
                my, stats = w.m.drive(method, problem, ((w.dtype(0.0), w.dtype(tt1)), yd, tol))
            x = fo.scipy_solve(method, problem, y, ("solve", tt1), (rt, at))
            for i in range(len(y)):
                sc = at + rt * abs(float(o[i]))
                w.add((function, method, problem, "-", 0.0, tt1, rt, at, "-", i), o[i], ("tol", sc),
                      float(my[i]), {"x": x[i] if x else None, "steps": stats["steps"]})


def gen_solves(w: Writer) -> None:
    """Rows of solve, solve_with and rosenbrock23, with their error rows."""
    for method in EXPLICIT:
        solve_rows(w, "solve", method, SOLVES)
        y = w.y0("decay")
        w.add(("solve", method, "decay", "-", 0.0, 0.0, w.r(1e-6), w.r(1e-9), "-", 0), y[0],
              ("tol", w.r(1e-9) + w.r(1e-6) * y[0]), y[0], {"steps": 0})
        base = ("solve", method, "decay")
        w.error_row((*base, "-", 0.0, 1.0, -1.0, 1e-9, "-", 0), "InvalidInput:rtol")
        w.error_row((*base, "-", 0.0, 1.0, 1e-6, "nan", "-", 0), "InvalidInput:atol")
        w.error_row((*base, "-", 0.0, "inf", 1e-6, 1e-9, "-", 0), "InvalidInput:t1")
        w.error_row((*base, "short_work", 0.0, 1.0, 1e-6, 1e-9, "-", 0), "InvalidInput:work")
        w.error_row((*base, "empty_y", 0.0, 1.0, 1e-6, 1e-9, "-", 0), "InvalidInput:y")
        w.error_row((*base, "-", 0.0, 1.0, 1e-6, 1e-9, 0, 0), "InvalidInput:max_steps")
        solve_key = ("solve", method, "stiff_linear", "-", 0.0, 10.0, 1e-6, 1e-9, 50, 0)
        w.error_row(solve_key, "TooManySteps")
        tol = (w.dtype(1e-6), w.dtype(1e-9))
        try:
            w.m.drive(method, "stiff_linear", ((w.dtype(0.0), w.dtype(10.0)),
                      [w.dtype(2.0), w.dtype(0.0)], tol), max_steps=50)
        except TooManyStepsError:
            pass
        else:
            msg = f"no TooManySteps in the mirror: {solve_key}"
            raise ValueError(msg)
    solve_rows(w, "solve_with", "bs23", [("decay", 5.0), ("oscillator", 10.0)])
    solve_rows(w, "rosenbrock23", "rosenbrock23",
               [("stiff_linear", 1.0), ("stiff_linear", 10.0), ("prothero_robinson", 2.0),
                ("decay", 5.0), ("oscillator", 10.0), ("logistic", 10.0)])
    base = ("rosenbrock23", "rosenbrock23", "decay")
    w.error_row((*base, "-", 0.0, 1.0, -1.0, 1e-9, "-", 0), "InvalidInput:rtol")
    w.error_row((*base, "short_work", 0.0, 1.0, 1e-6, 1e-9, "-", 0), "InvalidInput:work")
    w.error_row((*base, "short_pivots", 0.0, 1.0, 1e-6, 1e-9, "-", 0), "InvalidInput:pivots")
    w.error_row((*base, "-", 0.0, "nan", 1e-6, 1e-9, "-", 0), "InvalidInput:t1")


def gen_fixed(w: Writer) -> None:
    """Rows of solve_fixed (rk4 and bs23 as fixed-step methods)."""
    for name in ["rk4", "bs23"]:
        tab = fo.TABLEAUX[name]
        for problem, t1 in [("decay", 1.0), ("oscillator", 2.0), ("logistic", 1.0),
                            ("gaussian", 1.0), ("kepler", 1.0)]:
            y = w.y0(problem)
            for steps in [1, 10, 100]:
                o, sc = fo.rk_fixed(tab, problem, (mp.mpf(0), mp.mpf(t1), steps), mp_list(y), w.k)
                my = w.m.solve_fixed(name, problem, (w.dtype(0.0), w.dtype(t1)), steps,
                                     [w.dtype(v) for v in y])
                for i in range(len(y)):
                    w.add(("solve_fixed", name, problem, "-", 0.0, t1, "-", "-", steps, i), o[i],
                          ("eps", float(sc[i])), float(my[i]), {"steps": steps})
        base = ("solve_fixed", name, "decay", "-")
        w.error_row((*base, 0.0, 1.0, "-", "-", 0, 0), "InvalidInput:steps")
        w.error_row((*base, 0.0, "nan", "-", "-", 10, 0), "InvalidInput:t1")
        w.error_row((*base[:3], "short_work", 0.0, 1.0, "-", "-", 10, 0), "InvalidInput:work")


def gen_control(w: Writer) -> None:
    """Rows of initial_step, error_norm and hermite."""
    for problem in ["decay", "oscillator", "logistic", "gaussian", "kepler", "stiff_linear"]:
        y = w.y0(problem)
        for q in (2, 4):
            for t1 in (5.0, -2.0, 1e-8):
                for rtol, atol in [(1e-3, 1e-6), (1e-6, 1e-9)]:
                    rt, at, tt1 = w.r(rtol), w.r(atol), w.r(t1)
                    o = fo.initial_step(problem, (mp.mpf(0), mp.mpf(tt1)), mp_list(y), (q,
                                        mp.mpf(rt), mp.mpf(at)), w.k)
                    yd = [w.dtype(v) for v in y]
                    f0 = w.m.rhs(problem, w.dtype(0.0), yd)
                    mh, _ = w.m.initial_step(problem, (w.dtype(0.0), w.dtype(tt1)), (yd, f0), q,
                                             (w.dtype(rt), w.dtype(at)))
                    w.add(("initial_step", "-", problem, q, 0.0, tt1, rt, at, "-", 0), o, ("eps",
                          float(abs(o))), float(mh))
    w.error_row(("initial_step", "-", "decay", 2, 0.0, 0.0, 1e-6, 1e-9, "-", 0),
                "InvalidInput:t1")
    w.error_row(("initial_step", "-", "decay", "short_work", 0.0, 1.0, 1e-6, 1e-9, "-", 0),
                "InvalidInput:work")
    norm_cases = [
        ((1e-7, -3e-8), (1.0, 2.0), (1.1, 1.9)),
        ((0.0, 0.0), (1.0, -1.0), (1.0, -1.0)),
        ((1e-3, 2e-3), (0.0, 0.0), (0.0, 0.0)),
        ((5e-10, 1e-12), (1e-20, 3.0), (2e-20, -3.0)),
        ((-2.5e-4, 7.5e-5), (1e5, -1e-5), (1.0001e5, -2e-5)),
        ((3e-6, 4e-6), (0.5, 0.25), (0.25, 0.5)),
    ]
    for err, y0, y1 in norm_cases:
        for rtol, atol in [(1e-3, 1e-6), (1e-6, 1e-9), (0.0, 1e-6), (1e-4, 0.0)]:
            if atol == 0.0 and min(max(abs(a), abs(b)) for a, b in zip(y0, y1, strict=True)) == 0:
                continue
            vals = [w.r(v) for v in (*err, *y0, *y1)]
            rt, at = w.r(rtol), w.r(atol)
            mv = mp_list(vals)
            o = fo.error_norm(mv[0:2], mv[2:4], mv[4:6], mp.mpf(at), mp.mpf(rt))
            w.note_s(o, fo.error_norm_s(mv[0:2], mv[2:4], mv[4:6], mp.mpf(at), mp.mpf(rt)), 1e-60)
            d = [w.dtype(v) for v in vals]
            mo = w.m.error_norm(d[0:2], d[2:4], d[4:6], w.dtype(at), w.dtype(rt))
            w.add(("error_norm", "-", "-", "-", "-", "-", rt, at, ",".join(map(text, vals)), 0), o,
                  ("eps", float(abs(o))), float(mo), {"x": float(np.sqrt(np.mean(
                      (np.array(vals[0:2]) / (at + rt * np.maximum(np.abs(vals[2:4]),
                                                                    np.abs(vals[4:6])))) ** 2)))})
    gen_hermite(w)


def gen_hermite(w: Writer) -> None:
    """Rows of hermite: scalar steps and points inside and at the ends."""
    steps = [(0.0, 1.0, 1.0, 0.5, -1.0, -0.25), (2.0, 2.5, -3.0, 4.0, 10.0, -7.0),
             (0.0, -0.5, 1e-3, 2e-3, 0.1, 0.3), (100.0, 100.125, 1.0, 1.0 + 1e-6, 1e-5, 7e-6),
             (1.0, 1.0 + 2.0 ** -20, 5.0, 5.0, 0.0, 0.0)]
    for t0, t1, y0, y1, f0, f1 in steps:
        for th in (0.0, 0.25, 0.5, 0.75, 1.0, 1.0 / 3.0):
            vals = [w.r(v) for v in (t0, t1, y0, y1, f0, f1)]
            t = w.r(vals[0] + th * (vals[1] - vals[0]))
            mv = [*mp_list(vals), mp.mpf(t)]
            o = fo.hermite(mv[:6], mv[6])
            w.note_s(o, fo.hermite_s(mv[:6], mv[6]), 1e-55)
            h = mv[1] - mv[0]
            the = (mv[6] - mv[0]) / h
            sc = (abs(1 - the) * abs(mv[2]) + abs(the) * abs(mv[3]) + abs(the * (the - 1)) * (
                abs(1 - 2 * the) * (abs(mv[2]) + abs(mv[3])) + abs(the - 1) * abs(h * mv[4])
                + abs(the) * abs(h * mv[5])))
            d = [w.dtype(v) for v in vals]
            mo = w.m.hermite((d[0], d[1], [d[2]], [d[3]], [d[4]], [d[5]]), w.dtype(t))[0]
            x = float(fo.hermite_s(tuple([float(v) for v in vals]), t))
            w.add(("hermite", "-", "-", "-", vals[0], vals[1], "-", "-",
                   ",".join(map(text, [*vals[2:], t])), 0), o, ("eps", float(sc) or 1.0), float(mo),
                  {"x": x})


DENSE = {"oscillator": [i * 0.5 for i in range(21)], "kepler": [i * 0.25 for i in range(25)],
         "decay": [i * 0.5 for i in range(11)]}


def gen_dense_event(w: Writer) -> None:
    """Rows of solve_dense and solve_event (bs23 and dopri5)."""
    for method in ["bs23", "dopri5"]:
        for problem, times in DENSE.items():
            y = w.y0(problem)
            for rtol, atol in tolerances(w.dtype, method)[:2]:
                rt, at = w.r(rtol), w.r(atol)
                tol = (w.dtype(rt), w.dtype(at))
                mo = w.m.dense(method, problem, [w.dtype(v) for v in y],
                               [w.dtype(t) for t in times], tol)
                xs = fo.scipy_solve(method, problem, y, ("dense", times), (rt, at))
                for j, t in enumerate(times):
                    o = fo.exact(problem, y, t)
                    for i in range(len(y)):
                        w.add(("solve_dense", method, problem, "-", 0.0, times[-1], rt, at, text(t),
                               i), o[i], ("tol", at + rt * abs(float(o[i]))), float(mo[j][i]),
                              {"x": xs[j][i]})
        for problem, t1 in [("oscillator", 5.0), ("decay", 5.0), ("logistic", 10.0),
                            ("kepler", 6.0), ("decay", 0.5)]:
            event_rows(w, method, problem, t1)
    base = ("solve_dense", "bs23", "decay", "-", 0.0, 1.0, 1e-6, 1e-9)
    w.error_row((*base, "1,0.5", 0), "InvalidInput:t_out")
    w.error_row((*base[:3], "short_y_out", *base[4:], "1", 0), "InvalidInput:y_out")
    w.error_row((*base, "nan", 0), "InvalidInput:t_out")


def event_rows(w: Writer, method: str, problem: str, t1: float) -> None:
    """Rows of one event search: found, the time and the state."""
    y = w.y0(problem)
    te = fo.event_time(problem, y)
    w.note_s(te, fo.event_time_s(problem, y), 1e-50)
    for rtol, atol in tolerances(w.dtype, method)[:2]:
        rt, at = w.r(rtol), w.r(atol)
        found, mt, my = w.m.event(method, problem, [w.dtype(v) for v in y], w.dtype(t1),
                                  (w.dtype(rt), w.dtype(at)))
        hit = te < t1
        if hit != found:
            msg = f"mirror event {found} differs from the oracle {hit}: {problem} {t1}"
            raise ValueError(msg)
        tx = fo.scipy_solve(method, problem, y, ("event", t1), (rt, at))
        key = ("solve_event", method, problem)
        w.add((*key, "found", 0.0, t1, rt, at, "-", 0), 1.0 if hit else 0.0, ("tol", 1.0),
              1.0 if found else 0.0)
        t_o = te if hit else mp.mpf(t1)
        w.add((*key, "t", 0.0, t1, rt, at, "-", 0), t_o, ("tol", at + rt * abs(float(t_o))),
              float(mt), {"x": tx if hit else None})
        o = fo.exact(problem, y, t_o)
        for i in range(len(y)):
            w.add((*key, "y", 0.0, t1, rt, at, "-", i), o[i], ("tol", at + rt * abs(float(o[i]))),
                  float(my[i]))


MATRICES = {
    "one": ([[4.0]], [2.0]),
    "identity2": ([[1.0, 0.0], [0.0, 1.0]], [3.0, -5.0]),
    "general3": ([[2.0, -1.0, 0.5], [4.0, 3.0, -2.0], [-1.0, 0.25, 6.0]], [1.0, 2.0, 3.0]),
    "pivot3": ([[0.0, 2.0, 1.0], [1.0, 1.0, 1.0], [3.0, 0.0, -1.0]], [1.0, 0.0, -2.0]),
    "hilbert4": ([[1.0 / (i + j + 1) for j in range(4)] for i in range(4)], [1.0, 0.0, 0.0, 1.0]),
    "w_stiff2": ([[1.0 + 0.29 * 501.0, -0.29 * 500.0], [-0.29 * 500.0, 1.0 + 0.29 * 501.0]],
                 [1.0, -1.0]),
}


def gen_lu(w: Writer) -> None:
    """Rows of lu_solve and its error rows."""
    for name, (a, b) in MATRICES.items():
        n = len(b)
        ar = [[w.r(v) for v in row] for row in a]
        br = [w.r(v) for v in b]
        am, bm = [mp_list(r) for r in ar], mp_list(br)
        x = fo.lu_solve(am, bm)
        for xo, xs in zip(x, fo.lu_solve_s(am, bm), strict=True):
            w.note_s(xo, xs, 1e-55)
        inv = mp.matrix(am) ** -1
        mx = w.m.lu_solve([[w.dtype(v) for v in r] for r in ar], [w.dtype(v) for v in br])
        xn = np.linalg.solve(np.array(ar), np.array(br))
        extra = f"{n};" + ",".join(text(v) for r in ar for v in r) + ";" + ",".join(map(text, br))
        for i in range(n):
            sc = mp.fsum(abs(inv[i, j]) * (mp.fsum(abs(am[j][m]) * abs(x[m]) for m in range(n))
                                           + abs(bm[j])) for j in range(n))
            w.add(("lu_solve", "-", name, "-", "-", "-", "-", "-", extra, i), x[i], ("eps",
                  float(sc)), float(mx[i]), {"x": float(xn[i])})
    w.error_row(("lu_solve", "-", "singular3", "-", "-", "-", "-", "-",
                 "3;1,2,3,2,4,6,1,0,1;1,1,1", 0), "SingularMatrix")
    w.error_row(("lu_solve", "-", "short_a", "-", "-", "-", "-", "-", "2;1,2,3;1,1", 0),
                "InvalidInput:a")


def write_file(w: Writer, path: pathlib.Path, date: str, notes: list[str]) -> None:
    """Write one fixture file with its header."""
    name = "f64" if w.dtype is np.float64 else "f32"
    worst = ", ".join(f"{k} {v:.2f}" for k, v in sorted(w.worst.items()))
    head = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {sys.version.split()[0]}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
        (f"# file: {name} values of every function of the plan; {len(w.rows)} rows; inputs rounded "
        f"to {name}; sqrt(3) of the kepler start is rounded to {name}"),
        ("# columns: function method problem variant t0 t1 rtol atol extra index ('-': none). "
        "method: a tableau (bs23, dopri5, rkf45, cash_karp, rk4) or rosenbrock23. problem: a test "
        "problem of tools/oracle/formulas.py and tests/common/problems.rs (lu_solve: a matrix "
        "name). variant: y or err (a step), the q of initial_step, found, t or y (solve_event), "
        "short_work, empty_y, short_pivots, short_y_out (input error rows). extra: max_steps "
        "(solve), steps (solve_fixed), the output time (solve_dense), the argument list "
        "(error_norm: err0,err1,y00,y01,y10,y11; hermite: y0,y1,f0,f1,t), 'n;a row by row;b' "
        "(lu_solve), the output times of an input error row (solve_dense). index: the component "
        "of the result."),
        ("# error: '-' or the Error variant the function must return (InvalidInput:<name>, "
        "TooManySteps, SingularMatrix). o: the oracle value as the nearest float64; o_dec: 30 "
        f"digits; route O: mpmath {mp.__version__} at {fo.DPS} digits (the method in exact "
        "arithmetic for unit eps rows; the exact solution of the problem for unit tol rows)"),
        ("# check: |y - o| <= k * u * scale, u = eps of the type (unit eps) or 1 (unit tol). "
        "unit eps scale: the rounding scale of the method (|y| + |h| sum |w_j k_j| over the "
        "stages; for lu_solve (|A^-1| (|A| |x| + |b|))_i; for initial_step and error_norm |o|). "
        "unit tol scale: atol + rtol |o| (the event time: atol + rtol |t|; found: 1)."),
        ("# k: the smallest power of two >= 4 * (error of the float mirror, "
         "tools/oracle/mirror.py, "
        "in units of u * scale), at least 16 (unit eps) or 1 (unit tol)"),
        ("# x (route X): scipy.integrate.solve_ivp (RK23 for bs23, RK45 for the other explicit "
        "tableaux, Radau for rosenbrock23) with the same rtol and atol, numpy.linalg.solve, numpy "
        "of the error norm and the Newton form of the Hermite cubic; check |y - x| <= k * u * "
        "scale + |x - o|; '-': none or dropped"),
        ("# steps (route P): the steps (accepted and rejected) of the mirror run; a solve may "
        "differ by at most max(3, steps / 5)"),
        f"# largest relative difference of routes O and S: {w.os_diff:.2e} over {w.os_rows} values",
        (f"# largest error of the float mirror per function and method (units of u * scale): "
        f"{worst}"),
        f"# x values dropped: {w.x_dropped}; " + "; ".join(notes),
    ]
    lines = [*head, "\t".join(COLUMNS), *("\t".join(r) for r in w.rows)]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Run the generator."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    warnings.simplefilter("ignore", RuntimeWarning)
    notes = fo.check_tableaux()
    notes.append(fo.rosenbrock_order_check())
    FIX.mkdir(parents=True, exist_ok=True)
    files = []
    for dtype, fname in [(np.float64, "cases.tsv"), (np.float32, "cases_f32.tsv")]:
        w = Writer(dtype)
        for part in (gen_steps, gen_solves, gen_fixed, gen_control, gen_dense_event, gen_lu):
            try:
                part(w)
            except (StepTooSmallError, TooManyStepsError) as exc:
                msg = f"{part.__name__}: the mirror stopped: {exc!r}"
                raise ValueError(msg) from exc
        path = FIX / fname
        write_file(w, path, args.date, notes)
        files.append((path, len(w.rows)))
        print(f"{fname}: {len(w.rows)} rows")
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.")]
    for path, rows in files:
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest.append(f"{digest}  {rows}  {path.relative_to(ROOT)}")
    for rel in SOURCES:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        manifest.append(f"{digest}  0  {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
