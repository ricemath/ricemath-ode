"""Write tests/sverif/generated/fresh_points.tsv: fresh oracle points (route O) for tests/sverif.rs.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]   (needs mpmath)
Never type a reference value: every `o` value comes from tools/oracle/formulas.py (mpmath, 70
digits). Route X (upstream) needs numpy and scipy; with none installed the column `x` is `-`.
Inputs of the rows are checked against tests/fixtures/ after rounding to f64 and f32.
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import importlib.metadata
import importlib.util
import os
import shutil
import struct
import subprocess
import sys
import types
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
UPSTREAM = "none"
if importlib.util.find_spec("scipy") and importlib.util.find_spec("numpy"):
    UPSTREAM = importlib.metadata.version("scipy")
else:  # the oracle module imports them at the top; only route X needs them
    for _name in ("numpy", "scipy", "scipy.integrate"):
        sys.modules[_name] = types.ModuleType(_name)
    sys.modules["scipy.integrate"].solve_ivp = None  # type: ignore[attr-defined]
oracle = importlib.import_module("formulas")  # the oracle of the crate; read only

mp.mp.dps = 70
FIX = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
HEAD = [
    "function",
    "method",
    "problem",
    "in1",
    "in2",
    "in3",
    "in4",
    "in5",
    "in6",
    "o",
    "x",
]


class Lcg:
    """A fixed pseudo-random sequence (64-bit linear congruential generator)."""

    def __init__(self, seed: int) -> None:
        """Start the sequence at `seed`."""
        self.state = seed

    def uniform(self, lo: float, hi: float) -> float:
        """Return the next value in [lo, hi)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return lo + (hi - lo) * (self.state >> 11) / 2**53


RNG = Lcg(20261206)


def r32(x: float) -> float:
    """Round to the nearest float32 (the result is exact in float64)."""
    return float(struct.unpack("f", struct.pack("f", x))[0])


def fixture_keys() -> set:
    """Return the (function, problem, extra, numbers) key of every fixture row."""
    keys = set()
    for name in ("cases.tsv", "cases_f32.tsv"):
        for line in (FIX / name).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            c = line.split("\t")
            keys.add(
                (
                    c[0],
                    c[2],
                    c[8],
                    tuple(None if v == "-" else float(v) for v in c[4:8]),
                )
            )
    return keys


KEYS = fixture_keys()


def fresh(function: str, problem: str, nums: tuple) -> bool:
    """Return True when no fixture row has this input after rounding to f64 or f32."""
    for rnd in (float, r32):
        key = (
            function,
            problem,
            "-",
            tuple(None if v is None else rnd(v) for v in nums),
        )
        if key in KEYS:
            return False
    return True


def fmt(x: object) -> str:
    """Return the text of a number with 17 significant digits."""
    return mp.nstr(mp.mpf(x), 17, min_fixed=-30, max_fixed=30)


def lst(v: list) -> str:
    """Return a list as numbers joined by `;`."""
    return ";".join(fmt(x) for x in v)


def rnd(lo: float, hi: float) -> float:
    """Return a value in [lo, hi) with 6 digits, exact in f32 and f64."""
    return r32(float(f"{RNG.uniform(lo, hi):.6g}"))


def mpl(v: list) -> list:
    """Return the list as mpmath numbers."""
    return [mp.mpf(x) for x in v]


rows: list[list[str]] = []


def check_cramer(a: list, b: list, out: list) -> None:
    """Check route O independently with determinants, at 70 digits."""
    matrix = mp.matrix([[mp.mpf(v) for v in row] for row in a])
    determinant = mp.det(matrix)
    for column, expected in enumerate(out):
        replaced = matrix.copy()
        for row, entry in enumerate(b):
            replaced[row, column] = mp.mpf(entry)
        assert mp.almosteq(mp.det(replaced) / determinant, expected)


def add(
    function: str,
    method: str,
    problem: str,
    ins: list,
    out: list,
) -> None:
    """Add oracle and upstream values for the same rounded inputs."""
    upstream = "-"
    if UPSTREAM != "none":
        upstream = lst([float(v) for v in upstream_value(function, method, problem, ins, out)])
    _append((function, method, problem), ins, out, upstream)


def add_routes(key: tuple, ins: list, out: list, independent: list) -> None:
    """Add a row whose column x is a second route computed here (route S), not upstream."""
    _append(key, ins, out, lst(independent))


def _append(key: tuple, ins: list, out: list, x: str) -> None:
    """Append one row: key (function, method, problem), six inputs, o and x."""
    cols = [str(i) for i in ins] + ["-"] * (6 - len(ins))
    rows.append([*key, *cols, lst(out), x])


def _parse(value: object) -> list[float]:
    """Read one TSV input vector as upstream float64 values."""
    return [float(v) for v in str(value).split(";")]


def _up_linear(function: str, ins: list, out: list) -> list:
    """Upstream route of the matrix rows."""
    np = importlib.import_module("numpy")
    n = int(ins[0])
    a = np.array(_parse(ins[1])).reshape(n, n)
    if function == "lu_det":
        return [np.linalg.det(a)]
    if function == "lu_solve_t":
        return list(np.linalg.solve(a.T, np.array(_parse(ins[2]))))
    b = np.array(_parse(ins[2]))
    value = np.linalg.solve(a, b)
    check_cramer(a.tolist(), b.tolist(), out)
    return list(value)


def _up_scalar(function: str, ins: list) -> list:
    """Upstream route of the error norm and Hermite rows."""
    np = importlib.import_module("numpy")
    if function == "error_norm":
        err, y0, y1 = (np.array(_parse(v)) for v in ins[:3])
        scaled = err / (float(ins[3]) + float(ins[4]) * np.maximum(abs(y0), abs(y1)))
        return [np.sqrt(np.mean(scaled**2))]
    t0, t1 = float(ins[0]), float(ins[1])
    y, f = _parse(ins[2]), _parse(ins[3])
    h = t1 - t0
    # Solve the endpoint constraints for the polynomial in normalized time.
    matrix = np.array([[1, 0, 0, 0], [1, 1, 1, 1], [0, 1, 0, 0], [0, 1, 2, 3]])
    coef = np.linalg.solve(matrix, [y[0], y[1], h * f[0], h * f[1]])
    return [np.polynomial.polynomial.polyval((float(ins[4]) - t0) / h, coef)]


def _up_solve(method: str, problem: str, ins: list) -> list:
    """Upstream route of the solve rows."""
    np = importlib.import_module("numpy")
    integrate = importlib.import_module("scipy.integrate")
    rhs_by_problem = {
        "decay": lambda _t, y: -y,
        "oscillator": lambda _t, y: np.array([y[1], -y[0]]),
        "gaussian": lambda t, y: -2.0 * t * y,
        "forced": lambda t, y: np.cos(t) - y,
        "rotdecay": lambda _t, y: np.array([-0.5 * y[0] + 2.0 * y[1], -2.0 * y[0] - 0.5 * y[1]]),
    }
    rhs = rhs_by_problem.get(problem, lambda _t, y: y * (1 - y))
    result = integrate.solve_ivp(
        rhs,
        (0, float(ins[0])),
        np.array(_parse(ins[3])),
        method="RK23" if method == "bs23" else "RK45",
        rtol=float(ins[1]),
        atol=float(ins[2]),
    )
    assert result.success, result.message
    return list(result.y[:, -1])


def upstream_value(function: str, method: str, problem: str, ins: list, out: list) -> list:
    """Compute the independent upstream route for one row."""
    if function in ("lu_solve", "lu_det", "lu_solve_t"):
        return _up_linear(function, ins, out)
    if function in ("error_norm", "hermite"):
        return _up_scalar(function, ins)
    return _up_solve(method, problem, ins)


def draw_error_norm() -> None:
    """Rows of error_norm: in1 err, in2 y0, in3 y1, in4 atol, in5 rtol."""
    for n in (1, 2, 3, 5):
        for scale in (1e-8, 1.0, 1e6):
            err = [rnd(-1, 1) * scale * 1e-3 for _ in range(n)]
            y0 = [rnd(-5, 5) * scale for _ in range(n)]
            y1 = [r32(v + rnd(-1, 1) * scale * 1e-2) for v in y0]
            atol, rtol = rnd(1e-9, 1e-6), rnd(1e-6, 1e-3)
            if fresh("error_norm", "-", (atol, rtol)):
                value = oracle.error_norm(mpl(err), mpl(y0), mpl(y1), mp.mpf(atol), mp.mpf(rtol))
                add(
                    "error_norm",
                    "-",
                    "-",
                    [lst(err), lst(y0), lst(y1), fmt(atol), fmt(rtol)],
                    [value],
                )


def draw_hermite() -> None:
    """Rows of hermite: in1 t0, in2 t1, in3 y0;y1, in4 f0;f1, in5 t (inside, ends, outside)."""
    for frac in (-0.5, 0.0, 0.1, 0.5, 0.9, 1.0, 1.5):
        t0 = rnd(-3, 3)
        t1 = r32(t0 + rnd(0.01, 2.0))
        h = t1 - t0
        y = [rnd(-4, 4), rnd(-4, 4)]
        f = [rnd(-4, 4), rnd(-4, 4)]
        t = r32(t0 + frac * h)
        step = (mp.mpf(t0), mp.mpf(t1), *mpl([y[0], y[1], f[0], f[1]]))
        expected = oracle.hermite(step, mp.mpf(t))
        assert mp.almosteq(expected, oracle.hermite_s(step, mp.mpf(t)))
        add(
            "hermite",
            "-",
            "-",
            [fmt(t0), fmt(t1), lst(y), lst(f), fmt(t)],
            [expected],
        )


def draw_lu_solve() -> None:
    """Rows of lu_solve: in1 n, in2 matrix by rows, in3 b; the first pivot is small (a swap)."""
    for n in (1, 2, 3, 4, 6):
        a = [[rnd(-1, 1) for _ in range(n)] for _ in range(n)]
        for i in range(n):
            a[i][i] = r32(a[i][i] + (n + 1) * (1 if i % 2 else -1))
        if n >= 2:
            a[0][0], a[1][0] = r32(a[1][0] * 0.01), r32(a[0][0] * 50)
        b = [rnd(-3, 3) for _ in range(n)]
        sol = oracle.lu_solve([mpl(row) for row in a], mpl(b))
        add(
            "lu_solve",
            "-",
            "matrix",
            [n, lst([v for row in a for v in row]), lst(b)],
            sol,
        )


def draw_solve() -> None:
    """Rows of solve: in1 t1, in2 rtol, in3 atol, in4 y0 (t0 = 0); tiny span, tight rtol, pi."""
    starts = (("decay", [2.5]), ("oscillator", [0.5, -1.25]), ("logistic", [0.375]))
    spans = [(r32(a), r32(b)) for a, b in ((1e-4, 1e-8), (2.7, 1e-6), (3.2, 1e-5), (7.3, 1e-4))]
    atol = r32(1e-9)
    for method in ("bs23", "dopri5", "rkf45", "cash_karp"):
        for problem, y0 in starts:
            for t1, rtol in spans:
                same = y0 == [float(v) for v in oracle.PROBLEMS[problem]["y0"](float)]
                if same and not fresh("solve", problem, (0.0, t1, rtol, atol)):
                    continue
                ex = oracle.exact(problem, mpl(y0), mp.mpf(t1))
                add(
                    "solve",
                    method,
                    problem,
                    [fmt(t1), fmt(rtol), fmt(atol), lst(y0)],
                    ex,
                )


def exact_new(problem: str, y0: list, t: float) -> list:
    """Return the exact solution of the closed-form problems that the oracle module lacks."""
    t = mp.mpf(t)
    y0 = mpl(y0)
    if problem == "forced":
        return [(y0[0] - mp.mpf(1) / 2) * mp.exp(-t) + (mp.cos(t) + mp.sin(t)) / 2]
    if problem == "rotdecay":
        decay = mp.exp(-t / 2)
        return [
            decay * (y0[0] * mp.cos(2 * t) + y0[1] * mp.sin(2 * t)),
            decay * (y0[1] * mp.cos(2 * t) - y0[0] * mp.sin(2 * t)),
        ]
    return oracle.exact(problem, y0, t)


def rhs_new(problem: str, t: object, y: list, k: object) -> list:
    """Return the right-hand side, with the problems that the oracle module lacks."""
    if problem == "forced":
        return [mp.cos(t) - y[0]]
    if problem == "rotdecay":
        return [mp.mpf(-0.5) * y[0] + 2 * y[1], -2 * y[0] - mp.mpf(0.5) * y[1]]
    return oracle.rhs(problem, t, y, k)


def draw_solve_eff() -> None:
    """Rows of solve_eff: in1 t1, in2 effective rtol, in3 effective atol, in4 y0, in5 precision.

    The f32 rows carry the tolerance that the crate test applies (floors 1e-4 and 1e-6), so SciPy
    runs with the same effective tolerance. Spans run forward and backward; the problems include
    gaussian, forced and rotdecay, which are closed forms outside the original three.
    """
    starts = (
        ("decay", [1.75]),
        ("oscillator", [0.5, -1.25]),
        ("logistic", [0.375]),
        ("gaussian", [1.5]),
        ("forced", [0.75]),
        ("rotdecay", [1.25, -0.5]),
    )
    spans = [(r32(a), r32(b)) for a, b in ((2.7, 1e-6), (-1.9, 1e-5), (-0.6, 1e-7))]
    for method in ("bs23", "dopri5", "rkf45", "cash_karp"):
        for problem, y0 in starts:
            for t1, rtol in spans:
                for prec, floor in (("f64", 0.0), ("f32", 1e-4)):
                    rt, at = max(rtol, floor), max(r32(1e-9), floor * 1e-2)
                    ex = exact_new(problem, y0, t1)
                    add(
                        "solve_eff",
                        method,
                        problem,
                        [fmt(t1), fmt(rt), fmt(at), lst(y0), prec],
                        ex,
                    )


def extra_tableaux() -> dict:
    """Return the six fixed-step tableaus as exact rationals (A, b, c and orders)."""
    t = oracle.tableau
    return {
        "euler": t("euler", ["0"], [], (["1"], None), (1, 0)),
        "midpoint": t("midpoint", ["0", "1/2"], [["1/2"]], (["0", "1"], None), (2, 0)),
        "heun": t("heun", ["0", "1"], [["1"]], (["1/2", "1/2"], None), (2, 0)),
        "ralston": t("ralston", ["0", "2/3"], [["2/3"]], (["1/4", "3/4"], None), (2, 0)),
        "ssprk3": t(
            "ssprk3",
            ["0", "1", "1/2"],
            [["1"], ["1/4", "1/4"]],
            (["1/6", "1/6", "2/3"], None),
            (3, 0),
        ),
        "rk38": t(
            "rk38",
            ["0", "1/3", "2/3", "1"],
            [["1/3"], ["-1/3", "1"], ["1", "-1", "1"]],
            (["1/8", "3/8", "3/8", "1/8"], None),
            (4, 0),
        ),
    }


ALL_TABLEAUX = {**oracle.TABLEAUX, **extra_tableaux()}
assert len(ALL_TABLEAUX) == 11


def to_mp(tab: dict) -> dict:
    """Return the tableau with mpmath numbers (exact: each entry is one division of integers)."""

    def cv(v: object) -> object:
        if isinstance(v, list):
            return [cv(x) for x in v]
        if hasattr(v, "numerator") and not isinstance(v, bool | int):
            return mp.mpf(v.numerator) / v.denominator
        return v

    return {key: cv(val) for key, val in tab.items()}


def draw_tableau() -> None:
    """Rows of tableau: exact rational order conditions of all 11 tableaus (o and x: orders)."""
    for name, tab in ALL_TABLEAUX.items():
        s, order = tab["stages"], tab["order"]
        for i in range(s):
            assert sum(tab["a"][i]) == tab["c"][i]
            assert not any(tab["a"][i][j] for j in range(i, s))
        assert oracle.order_conditions_hold(tab, tab["b"], order)
        assert not oracle.order_conditions_hold(tab, tab["b"], order + 1)
        if tab["error_order"]:
            assert oracle.order_conditions_hold(tab, tab["bhat"], tab["error_order"])
            assert not oracle.order_conditions_hold(tab, tab["bhat"], tab["error_order"] + 1)
        rows_out = [order, tab["error_order"]]
        add_routes(("tableau", name, "-"), [s, int(tab["fsal"])], rows_out, rows_out)


def draw_step() -> None:
    """Rows of step: in1 t, in2 h, in3 y; o = y_new;err (stage loop), x = route S (fixed point)."""
    mk = oracle.MpK(mp.sqrt(3))
    starts = (
        ("oscillator", [0.8125, -0.4375]),
        ("logistic", [0.3125]),
        ("gaussian", [1.1875]),
    )
    for name, exact_tab in ALL_TABLEAUX.items():
        tab = to_mp(exact_tab)
        for problem, y0 in starts:
            t0, h = rnd(-1.5, 1.5), rnd(0.02, 0.4) * (1 if len(rows) % 2 else -1)
            state = (mp.mpf(t0), mpl(y0))
            y_new, err, _ = oracle.rk_step(tab, problem, state, mp.mpf(h), mk)
            y_s, err_s, _ = oracle.rk_step(tab, problem, (*state, "fixed_point"), mp.mpf(h), mk)
            assert all(
                mp.almosteq(a, b, 1e-40, 1e-40)
                for a, b in zip(y_new + err, y_s + err_s, strict=True)
            )
            add_routes(
                ("step", name, problem),
                [fmt(t0), fmt(h), lst(y0)],
                y_new + err,
                y_s + err_s,
            )


def draw_fixed() -> None:
    """Rows of fixed: in1 t1 (t0 = 0, may be < 0), in2 steps, in3 y0, in4 scale; o, x as step."""
    mk = oracle.MpK(mp.sqrt(3))
    starts = (
        ("oscillator", [0.6875, 0.3125]),
        ("logistic", [0.4375]),
        ("gaussian", [0.9375]),
    )
    for name in ("euler", "midpoint", "heun", "ralston", "ssprk3", "rk38", "rk4"):
        tab = to_mp(ALL_TABLEAUX[name])
        for problem, y0 in starts:
            for t1, steps in ((r32(1.3), 9), (r32(-0.9), 16)):
                grid = (mp.mpf(0), mp.mpf(t1), steps)
                out, scale = oracle.rk_fixed(tab, problem, grid, mpl(y0), mk)
                h, t, y = mp.mpf(t1) / steps, mp.mpf(0), mpl(y0)
                for i in range(steps):
                    y, _, _ = oracle.rk_step(tab, problem, (t, y, "fixed_point"), h, mk)
                    t = (i + 1) * h
                assert all(mp.almosteq(a, b, 1e-40, 1e-40) for a, b in zip(out, y, strict=True))
                add_routes(
                    ("fixed", name, problem),
                    [fmt(t1), steps, lst(y0), lst(scale)],
                    out,
                    y,
                )


def draw_lu_extras() -> None:
    """Rows of lu_det and lu_solve_t (A^T x = b): in1 n, in2 matrix by rows, in3 b."""
    # Five sizes: tests/sverif.rs requires at least five fresh rows for each function.
    for n in (1, 2, 3, 4, 5):
        a = [[rnd(-1, 1) for _ in range(n)] for _ in range(n)]
        for i in range(n):
            a[i][i] = r32(a[i][i] + (n + 1) * (1 if i % 2 else -1))
        if n >= 2:
            a[0][0], a[1][0] = r32(a[1][0] * 0.01), r32(a[0][0] * 50)
        b = [rnd(-3, 3) for _ in range(n)]
        flat = lst([v for row in a for v in row])
        det = mp.det(mp.matrix([[mp.mpf(v) for v in row] for row in a]))
        assert mp.almosteq(
            det,
            mp.det(mp.matrix([[mp.mpf(a[j][i]) for j in range(n)] for i in range(n)])),
        )
        add("lu_det", "-", "matrix", [n, flat, lst(b)], [det])
        at = [[a[j][i] for j in range(n)] for i in range(n)]
        sol = oracle.lu_solve([mpl(row) for row in at], mpl(b))
        check_cramer(at, b, sol)
        add("lu_solve_t", "-", "matrix", [n, flat, lst(b)], sol)


def fnv1a64(data: bytes) -> str:
    """Return the 64-bit FNV-1a hash of data as 16 hex digits, as tests/sverif.rs does."""
    h = 0xCBF29CE484222325
    for byte in data:
        h = ((h ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


def regen_audit(scratch: Path, date: str) -> None:
    """Run each tools/oracle generator in a scratch copy and compare its files with the committed.

    The generators write below their own repository root, so a copy of tools/oracle in the scratch
    folder writes there and the committed tests/fixtures and tests/data stay untouched.
    """
    oracle = scratch / "tools" / "oracle"
    oracle.mkdir(parents=True, exist_ok=True)
    for sub in ("tests/fixtures", "tests/data"):
        (scratch / sub).mkdir(parents=True, exist_ok=True)
    for src in sorted((ROOT / "tools" / "oracle").glob("*.py")):
        shutil.copy2(src, oracle / src.name)
    for gen in sorted(oracle.glob("gen_*.py")):
        # Use fixed command arguments; the generator path and the date go in the environment.
        done = subprocess.run(
            ["/usr/bin/env", "python3", "-I", "-c",
             ("import os, runpy, sys; gen = os.environ['SVERIF_GEN']; "
              "sys.argv = [gen, '--date', os.environ['SVERIF_DATE']]; "
              "runpy.run_path(gen, run_name='__main__')")],
            cwd=scratch, check=False, capture_output=True, text=True,
            env={**os.environ, "SVERIF_GEN": str(gen), "SVERIF_DATE": date},
        )
        if done.returncode:
            sys.stderr.write(done.stderr)
            sys.stderr.write(gen.name + " failed\n")
            sys.exit(1)
    bad = 0
    for sub in ("tests/fixtures", "tests/data"):
        for got in sorted((scratch / sub).iterdir()):
            committed = ROOT / sub / got.name
            new = got.read_bytes()
            same = committed.is_file() and committed.read_bytes() == new
            bad += not same
            mark = "yes" if same else "no"
            sys.stdout.write(f"| {sub}/{got.name} | {len(new)} | {fnv1a64(new)} | {mark} |\n")
    sys.stdout.write(f"regenerated, differing files: {bad}\n")


def main() -> None:
    """Draw every row and write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--regen-audit", default=None, help="scratch folder for the generator rerun")
    ap.add_argument("--fixture-date", default="2026-12-01")
    args = ap.parse_args()
    if args.regen_audit:
        regen_audit(Path(args.regen_audit).resolve(), args.fixture_date)
        return
    date = dt.datetime.now(tz=dt.UTC).date().isoformat()
    draw_error_norm()
    draw_hermite()
    draw_lu_solve()
    draw_solve()
    draw_solve_eff()
    draw_tableau()
    draw_step()
    draw_fixed()
    draw_lu_extras()
    note = (
        "# inputs: error_norm in1 err in2 y0 in3 y1 in4 atol in5 rtol; hermite in1 t0 in2 t1 "
        "in3 y0;y1 in4 f0;f1 in5 t; lu_solve in1 n in2 matrix(rows) in3 b; solve in1 t1 in2 rtol "
        "in3 atol in4 y0 (t0 = 0); solve_eff as solve with effective tolerances and in5 precision; "
        "tableau in1 stages in2 fsal (o, x: order, error order); step in1 t in2 h in3 y (o: y_new, "
        "err; x: route S); fixed in1 t1 in2 steps in3 y0 in4 scale; lu_det and lu_solve_t as "
        "lu_solve; o: 17 digits of route O; x: upstream value or '-'\n"
    )
    with OUT.open("w") as fh:
        fh.write(
            f"# generator: tools/sverif/fresh_points.py {date} mpmath {mp.__version__} "
            f"scipy {UPSTREAM} upstream {UPSTREAM} precision 70 digits\n"
        )
        fh.write(note)
        fh.write("\t".join(HEAD) + "\n")
        fh.writelines("\t".join(r) + "\n" for r in rows)
    sys.stdout.write(f"{len(rows)} rows, upstream {UPSTREAM}\n")


main()
