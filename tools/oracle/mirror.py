"""A float64 and float32 mirror (numpy scalars) of the methods of the crate and its stub docs.

The mirror follows the operation order that the module docs of the crate state. Its error
against the oracle sets the tolerance factor ``k`` of each fixture row. It is not the code
under test, and the fixtures never hold a mirror value as the oracle.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import numpy as np
from formulas import TABLEAUX, NpK, event_g, jacobian, rhs

if TYPE_CHECKING:
    from collections.abc import Callable

SAFETY, FAC_MIN, FAC_MAX = 0.9, 0.2, 10.0


class StepTooSmallError(Exception):
    """The driver stopped: the step size fell below its floor."""


class TooManyStepsError(Exception):
    """The driver stopped: max_steps steps were made."""


class Mirror:
    """The methods in one float type (np.float64 or np.float32)."""

    def __init__(self, dtype: type) -> None:
        """Keep the type, its epsilon and the problem constants in the type."""
        self.t = dtype
        self.eps = dtype(np.finfo(dtype).eps)
        self.k = NpK(dtype, float(np.sqrt(3.0)))

    def coef(self, v: object) -> object:
        """Return a tableau coefficient: the f64 value of the fraction, then the type."""
        return self.t(float(v))

    def rhs(self, problem: str, t: object, y: list) -> list:
        """Return f(t, y) in the type."""
        return [self.t(v) for v in rhs(problem, t, y, self.k)]

    def step(self, name: str, problem: str, state: tuple, f0: list,
             h: object) -> tuple[list, list, list]:
        """Return (y_new, err, stages) of one explicit step (src/step.rs order)."""
        t, y = state
        tab = TABLEAUX[name]
        s, n, z = tab["stages"], len(y), self.t(0.0)
        ks = [list(f0)]
        for i in range(1, s):
            yi = []
            for m in range(n):
                acc = z
                for j in range(i):
                    acc = acc + self.coef(tab["a"][i][j]) * ks[j][m]
                yi.append(y[m] + h * acc)
            ks.append(self.rhs(problem, t + self.coef(tab["c"][i]) * h, yi))
        y_new, err = [], []
        for m in range(n):
            acc = z
            for j in range(s):
                acc = acc + self.coef(tab["b"][j]) * ks[j][m]
            y_new.append(y[m] + h * acc)
            acc = z
            for j in range(s):
                acc = acc + self.coef(tab["e"][j]) * ks[j][m]
            err.append(h * acc)
        return y_new, err, ks

    def rms_scaled(self, v: list, sc: list) -> object:
        """Return sqrt(sum((v / sc)^2) / n) in order."""
        total = self.t(0.0)
        for a, b in zip(v, sc, strict=True):
            r = a / b
            total = total + r * r
        return np.sqrt(total / self.t(len(v)))

    def error_norm(self, err: list, y0: list, y1: list, atol: object, rtol: object) -> object:
        """Return the error norm of src/control.rs."""
        sc = [atol + rtol * max(abs(a), abs(b)) for a, b in zip(y0, y1, strict=True)]
        return self.rms_scaled(err, sc)

    def initial_step(self, problem: str, span: tuple, state: tuple, q: int,
                     tol: tuple) -> tuple[object, int]:
        """Return the start step of src/control.rs and the number of f calls (1)."""
        t0, t1 = span
        y0, f0 = state
        rtol, atol = tol
        tt = self.t
        sc = [atol + rtol * abs(v) for v in y0]
        d0, d1 = self.rms_scaled(y0, sc), self.rms_scaled(f0, sc)
        h0 = tt(1e-6) if d0 < tt(1e-5) or d1 < tt(1e-5) else tt(0.01) * d0 / d1
        span = abs(t1 - t0)
        h0 = min(h0, span)
        hs = h0 if t1 > t0 else -h0
        y1 = [a + hs * b for a, b in zip(y0, f0, strict=True)]
        f1 = self.rhs(problem, t0 + hs, y1)
        d2 = self.rms_scaled([a - b for a, b in zip(f1, f0, strict=True)], sc) / h0
        big = max(d1, d2)
        if big <= tt(1e-15):
            h1 = max(tt(1e-6), h0 * tt(1e-3))
        else:
            h1 = (tt(0.01) / big) ** (tt(1.0) / tt(q + 1))
        return min(tt(100.0) * h0, h1, span), 1

    def hermite(self, step: tuple, t: object) -> list:
        """Return the cubic Hermite value of src/hermite.rs at t."""
        t0, t1, y0, y1, f0, f1 = step
        one, two = self.t(1.0), self.t(2.0)
        h = t1 - t0
        th = (t - t0) / h
        out = []
        for a, b, fa, fb in zip(y0, y1, f0, f1, strict=True):
            inner = (one - two * th) * (b - a) + (th - one) * h * fa + th * h * fb
            out.append((one - th) * a + th * b + th * (th - one) * inner)
        return out

    def grow(self, en: object, expo: object, *, rejected_last: bool) -> object:
        """Return the factor of the next step after an accepted step (fn grow of src/solve.rs)."""
        tt = self.t
        fac = tt(FAC_MAX) if en == tt(0.0) else min(
            tt(FAC_MAX), max(tt(FAC_MIN), tt(SAFETY) * en ** expo))
        return min(fac, tt(1.0)) if rejected_last else fac

    def shrink(self, en: object, expo: object) -> object:
        """Return the factor after a rejected step (fn shrink of src/solve.rs)."""
        tt = self.t
        return max(tt(FAC_MIN), tt(SAFETY) * en ** expo) if np.isfinite(en) else tt(FAC_MIN)

    def drive(self, name: str, problem: str, setup: tuple,
              observe: Callable[[tuple], bool] | None = None,
              max_steps: int = 100000) -> tuple[list, dict]:
        """Run the adaptive driver of src/solve.rs; ``observe`` sees each accepted step."""
        span, y, tol = setup
        t0, t1 = span
        tab = TABLEAUX[name]
        s, tt = tab["stages"], self.t
        stats = {"steps": 0, "accepted": 0, "rejected": 0, "evaluations": 0}
        if t1 == t0:
            return list(y), stats
        f0 = self.rhs(problem, t0, y)
        h, calls = self.initial_step(problem, (t0, t1), (y, f0), self.q(tab), tol)
        stats["evaluations"] = 1 + calls
        expo = -(tt(1.0) / tt(self.q(tab) + 1))
        t, rejected_last = t0, False
        while True:
            if stats["steps"] >= max_steps:
                raise TooManyStepsError
            if h <= tt(16.0) * self.eps * abs(t):
                raise StepTooSmallError
            last = h >= abs(t1 - t)
            t_new = t1 if last else (t + h if t1 > t0 else t - h)
            hs = t_new - t
            y_new, err, ks = self.step(name, problem, (t, y), f0, hs)
            stats["evaluations"] += s - 1
            stats["steps"] += 1
            en = self.error_norm(err, y, y_new, tol[1], tol[0])
            if not (en <= tt(1.0) and all(np.isfinite(v) for v in y_new)):
                stats["rejected"] += 1
                h = abs(hs) * self.shrink(en, expo)
                rejected_last = True
                continue
            stats["accepted"] += 1
            f1 = ks[s - 1] if tab["fsal"] else self.rhs(problem, t_new, y_new)
            stats["evaluations"] += 0 if tab["fsal"] else 1
            stop = observe((t, t_new, y, y_new, f0, f1)) if observe else False
            y, f0, t = y_new, f1, t_new
            if stop or last:
                return y, stats
            h = min(abs(hs) * self.grow(en, expo, rejected_last=rejected_last), tt(np.inf))
            rejected_last = False

    @staticmethod
    def q(tab: dict) -> int:
        """Return the order of the step size rule: the smaller of the two orders."""
        return min(tab["order"], tab["error_order"])

    def solve_fixed(self, name: str, problem: str, span: tuple, steps: int, y: list) -> list:
        """Run the fixed-step solve of src/fixed.rs."""
        t0, t1 = span
        h = (t1 - t0) / self.t(steps)
        for i in range(steps):
            t = t0 + self.t(i) * h
            f0 = self.rhs(problem, t, y)
            y, _, _ = self.step(name, problem, (t, y), f0, h)
        return y

    def dense(self, name: str, problem: str, y: list, times: list, tol: tuple) -> list:
        """Run the dense output of src/dense.rs: the Hermite value at each output time."""
        out: list = [None] * len(times)
        state = {"next": 0}

        def observe(step: tuple) -> bool:
            t_a, t_b = step[0], step[1]
            while state["next"] < len(times):
                tj = times[state["next"]]
                if (tj - t_b) * (t_b - t_a) > 0:
                    break
                out[state["next"]] = self.hermite(step, tj)
                state["next"] += 1
            return False

        if times[0] == self.t(0.0):
            out[0] = list(y)
            state["next"] = 1
        self.drive(name, problem, ((self.t(0.0), times[-1]), y, tol), observe)
        return out

    def event(self, name: str, problem: str, y: list, t1: object, tol: tuple) -> tuple:
        """Run the event search of src/event.rs: (found, t, y at t)."""
        found: dict = {}
        g_prev = {"v": event_g(problem, y, self.t)}

        def observe(step: tuple) -> bool:
            ga, gb = g_prev["v"], event_g(problem, step[3], self.t)
            g_prev["v"] = gb
            if ga * gb > self.t(0.0) or ga == self.t(0.0):
                return False
            lo, hi = step[0], step[1]
            if gb == self.t(0.0):
                found["t"], found["y"] = hi, list(step[3])
                return True
            glo = ga
            for _ in range(200):
                mid = lo + (hi - lo) / self.t(2.0)
                if mid in (lo, hi):
                    break
                gm = event_g(problem, self.hermite(step, mid), self.t)
                if (gm < 0) == (glo < 0):
                    lo, glo = mid, gm
                else:
                    hi = mid
            found["t"], found["y"] = lo, self.hermite(step, lo)
            return True

        y_end, _ = self.drive(name, problem, ((self.t(0.0), t1), y, tol), observe)
        if found:
            return True, found["t"], found["y"]
        return False, t1, y_end

    def lu_solve(self, a: list, b: list) -> list:
        """Run the LU factorization with partial pivoting and the solve of src/linalg.rs."""
        n = len(b)
        a = [list(r) for r in a]
        b = list(b)
        piv = []
        for col in range(n):
            p = max(range(col, n), key=lambda r: (abs(a[r][col]), -r))
            piv.append(p)
            if a[p][col] == self.t(0.0):
                msg = f"singular at column {col}"
                raise ZeroDivisionError(msg)
            a[p], a[col] = a[col], a[p]
            for r in range(col + 1, n):
                lval = a[r][col] / a[col][col]
                a[r][col] = lval
                for c in range(col + 1, n):
                    a[r][c] = a[r][c] - lval * a[col][c]
        for i in range(n):
            b[i], b[piv[i]] = b[piv[i]], b[i]
        for i in range(n):
            s = b[i]
            for j in range(i):
                s = s - a[i][j] * b[j]
            b[i] = s
        for i in reversed(range(n)):
            s = b[i]
            for j in range(i + 1, n):
                s = s - a[i][j] * b[j]
            b[i] = s / a[i][i]
        return b

    def rosenbrock_step(self, problem: str, t: object, y: list, h: object,
                        f0: list | None = None) -> tuple[list, list, list]:
        """Run the Rosenbrock 2(3) step of src/rosenbrock23.rs: (y_new, err, f(t + h, y_new))."""
        tt, n = self.t, len(y)
        two = tt(2.0)
        d = tt(1.0) / (two + np.sqrt(two))
        e32 = tt(6.0) + np.sqrt(two)
        dfdy, dfdt = jacobian(problem, t, y, self.k)
        hd = h * d
        w = [[(tt(1.0) if i == j else tt(0.0)) - hd * tt(dfdy[i * n + j]) for j in range(n)]
             for i in range(n)]
        if f0 is None:
            f0 = self.rhs(problem, t, y)
        k1 = self.lu_solve(w, [f0[m] + hd * tt(dfdt[m]) for m in range(n)])
        hh = h * tt(0.5)
        f1 = self.rhs(problem, t + hh, [y[m] + hh * k1[m] for m in range(n)])
        k2 = self.lu_solve(w, [f1[m] - k1[m] for m in range(n)])
        k2 = [k2[m] + k1[m] for m in range(n)]
        y_new = [y[m] + h * k2[m] for m in range(n)]
        f2 = self.rhs(problem, t + h, y_new)
        k3 = self.lu_solve(w, [f2[m] - e32 * (k2[m] - f1[m]) - two * (k1[m] - f0[m])
                               + hd * tt(dfdt[m]) for m in range(n)])
        h6 = h / tt(6.0)
        err = [h6 * ((k1[m] - two * k2[m]) + k3[m]) for m in range(n)]
        return y_new, err, f2

    def rosenbrock(self, problem: str, span: tuple, y: list, tol: tuple) -> tuple[list, dict]:
        """Run the Rosenbrock 2(3) driver (the driver of src/solve.rs with q = 2)."""
        t0, t1 = span
        rtol, atol = tol
        tt = self.t
        stats = {"steps": 0, "accepted": 0, "rejected": 0, "evaluations": 1}
        if t1 == t0:
            return list(y), stats
        f0 = self.rhs(problem, t0, y)
        h, calls = self.initial_step(problem, (t0, t1), (y, f0), 2, tol)
        stats["evaluations"] += calls
        expo = -(tt(1.0) / tt(3.0))
        t, rejected_last = t0, False
        while True:
            if h <= tt(16.0) * self.eps * abs(t):
                raise StepTooSmallError
            last = h >= abs(t1 - t)
            t_new = t1 if last else (t + h if t1 > t0 else t - h)
            hs = t_new - t
            y_new, err, f2 = self.rosenbrock_step(problem, t, y, hs, f0)
            stats["evaluations"] += 2
            stats["steps"] += 1
            en = self.error_norm(err, y, y_new, atol, rtol)
            if en <= tt(1.0) and all(np.isfinite(v) for v in y_new):
                stats["accepted"] += 1
                y, f0, t = y_new, f2, t_new
                if last:
                    return y, stats
                h = abs(hs) * self.grow(en, expo, rejected_last=rejected_last)
                rejected_last = False
            else:
                stats["rejected"] += 1
                h = abs(hs) * self.shrink(en, expo)
                rejected_last = True
