import json
import re
import sys

sys.path.insert(0, "docs/worker-notes")
sys.path.insert(0, "tools")
from check_pages import FOOTER, LANGS
from gen_examples import EX, QS_ERROR, QS_RESULT

BASE = "https://github.com/ricemath/ricemath-ode/blob/main/"
OUT = {k: v.removesuffix("ok\n") for k, v in json.load(open("docs/worker-notes/outputs.json")).items()}

fm = open("docs/pages/functions.md").read()
intro = re.search(r"## In plain words\n\n(.*?)\n\n## ", fm, re.S).group(1)
secs = {}
for m in re.finditer(r"^### (\w+)\n(.*?)(?=^#{2,3} )", fm, re.S | re.M):
    secs[m.group(1)] = m.group(2)
order = list(secs)


def field(body, name):
    m = re.search(r"\*\*" + re.escape(name) + r"\*\*\s*(.*?)(?=\n\n\*\*|\Z)", body, re.S)
    return m.group(1).strip() if m else None


# signatures
SRC = ""
for f in "solve step control hermite dense event fixed rosenbrock23 linalg".split():
    SRC += open(f"src/{f}.rs").read() + "\n"
BOUND = {
    "F": "impl FnMut(T, &[T], &mut [T])",
    "G": "impl FnMut(T, &[T]) -> T",
    "J": "impl FnMut(T, &[T], &mut [T], &mut [T])",
    "O": "impl FnMut(&Accepted<'_, T>) -> bool",
}


def signature(name):
    m = re.search(r"^pub (?:const )?fn " + name + r"\b.*?\n?(?=\{\s*$)", SRC, re.S | re.M)
    text = m.group(0).strip()
    text = re.sub(r"\s*\{$", "", text)
    return "pub " + text[4:] if not text.startswith("pub") else text


def params(sig):
    inner = sig[sig.index("(") :]
    depth, start, parts, buf = 0, None, [], ""
    # find matching close of the parameter list
    d = 0
    for i, ch in enumerate(inner):
        if ch == "(":
            d += 1
        elif ch == ")":
            d -= 1
            if d == 0:
                body, rest = inner[1:i], inner[i + 1 :]
                break
    d = 0
    for ch in body:
        if ch in "<([":
            d += 1
        elif ch in ">)]":
            d -= 1
        if ch == "," and d == 0:
            parts.append(buf)
            buf = ""
        else:
            buf += ch
    if buf.strip():
        parts.append(buf)
    out = {}
    for p in parts:
        n, t = p.split(":", 1)
        out[n.replace("mut", "").strip()] = " ".join(t.split())
    ret = re.search(r"->\s*(.*?)(?:\s*where|$)", rest.replace("\n", " "))
    return out, (ret.group(1).strip() if ret else "()")


def resolve(t):
    for k, v in BOUND.items():
        t = re.sub(r"(?<![\w])" + k + r"(?![\w])", v, t) if t in (k, "&mut " + k) else t
    return t


UNIT = {
    "t": "U_t", "t0": "U_t", "t1": "U_t", "h": "U_t", "t_out": "U_t",
    "y": "U_y", "y0": "U_y", "y1": "U_y", "y_new": "U_y", "y_out": "U_y", "err": "U_y",
    "f0": "U_y/U_t", "k": "U_y/U_t", "f": "U_y/U_t", "integral": "U_y * U_t",
    "g": "one unit that you choose", "atol": "U_y", "rtol": "none",
    "a": "matrix unit U_A", "ab": "matrix unit U_A", "b": "U_b", "anorm": "U_A", "jy": "U_y/(U_t * U_y)",
    "jt": "U_y/U_t^2", "out": "U_y (and U_y for the error)", "jac": "see meaning",
    "tableau": "none", "options": "none", "event_options": "none", "step": "see meaning",
    "observe": "none", "work": "none", "pivots": "none", "steps": "none", "n": "none",
    "kl": "none", "ku": "none", "q": "none", "stages": "none",
}
CORRECT = {
    "InvalidInput": "Correct the input that the error names.",
    "NonFiniteValue": "Make `f` give finite values at the start state.",
    "TooManySteps": "Raise `max_steps`, loosen the tolerance, or use `rosenbrock23` for a stiff problem.",
    "StepSizeTooSmall": "Loosen the tolerance, check `f` for a jump, or use `rosenbrock23` for a stiff problem.",
    "SingularMatrix": "Change the matrix: it has no single answer.",
}
RES_UNIT = {
    "work_len": "count of values, no unit", "rosenbrock23_work_len": "count of values, no unit",
    "rosenbrock23_fd_work_len": "count of values, no unit", "richardson_work_len": "count of values, no unit",
    "band_len": "count of values, no unit", "error_norm": "no unit", "initial_step": "U_t",
    "lu_det": "U_A^n", "band_lu_det": "U_A^n", "matrix_norm1": "U_A", "lu_rcond1": "no unit",
    "hermite": "`out` in U_y", "lu_factor": "none", "band_lu_factor": "none",
}
NOTES = {
    "solve": "`S` is the number of stages of the tableau, and `n` is `y.len()`. The work length is `(S + 2) * n`. Use `BS23`, `DOPRI5`, `RKF45` or `CASH_KARP`. A step is accepted when the scaled RMS error is at most 1. `t1` may be less than `t0`. Equal ends leave `y` unchanged.",
    "solve_with": "The observer gets the end points and the rates of change of each accepted step. When it returns true, the run stops at that step.",
    "work_len": "The result is a count of values, not bytes. It saturates on overflow.",
    "step": "The caller puts `f(t, y)` in the first `n` values of `k`. This function makes one explicit step.",
    "error_norm": "The scale of each component is `atol + rtol * max(abs(y0), abs(y1))`. An empty `err` gives 0. The state slices must be at least as long as `err`. This function returns no `Result`.",
    "initial_step": "Give `f0 = f(t0, y0)`. `t0` and `t1` must differ. The result is a positive step size.",
    "solve_fixed": "Use `RK4` for the classical fourth-order method. `RK4` has no error estimate. The work length is `(S + 2) * n`.",
    "hermite": "The curve is a cubic. It also works outside the step (extrapolation). Equal end times give NaN. The slices must have the same length. This function returns no `Result`.",
    "solve_dense": "The curve between steps is cubic Hermite of order 3, even with `DOPRI5`. Output times may repeat.",
    "solve_event": "Only the first change of sign is found. A zero at the start is ignored. The work length is `(S + 3) * n`.",
    "lu_factor": "The matrix is row-major. `L` has no unit when the matrix has the uniform unit U_A, and `U` has U_A.",
    "lu_solve": "Call `lu_factor` first. For a system with mixed units, the units follow the equations.",
    "rosenbrock23": "You write `df/dy` row-major and `df/dt`. `dfdy[i,j]` has the unit U_y_i/(U_t * U_y_j). `dfdt[i]` has the unit U_y_i/U_t^2. Pivots need a separate `n` elements.",
    "rosenbrock23_step": "The Jacobian callback has the same units as in `rosenbrock23`. `out` needs `2 * n` values.",
    "rosenbrock23_work_len": "The result is `n * n + 9 * n`. It saturates on overflow.",
}
STRUCTS = {
    "solve": """**Types that this function uses:**

- `Tableau<S>`: the coefficients of one Runge-Kutta method. `S` is the number of stages. Use the ready tables `BS23`, `DOPRI5`, `RKF45`, `CASH_KARP` (adaptive) and `RK4`, `EULER`, `HEUN`, `MIDPOINT`, `RALSTON`, `RK38`, `SSPRK3` (fixed step).
- `Options<T>`: the tolerances and limits. Fields:

  | Field | Type | Unit | Meaning | Default |
  |---|---|---|---|---|
  | `rtol` | `T` | none | relative tolerance, finite and at least 0 | `1e-3` |
  | `atol` | `T` | U_y | absolute tolerance, finite and at least 0 (`rtol + atol` must be above 0) | `1e-6` |
  | `first_step` | `T` | U_t | first step size, finite and at least 0; 0 means automatic | `0` |
  | `max_step` | `T` | U_t | largest step size, above 0 (infinity is allowed) | unlimited |
  | `max_steps` | `u32` | none | most attempted steps, at least 1 | `100000` |

- `Stats`: the counts of a run. Fields, all `u32` with no unit: `steps` (accepted and rejected), `accepted`, `rejected`, `evaluations` (calls of `f`) and `jacobians` (calls of the Jacobian).""",
    "solve_with": """**Type that this function uses:** `Accepted<'a, T>` holds one accepted step. Fields: `t0`, `t1` (`T`, U_t, the end times), `y0`, `y1` (`&[T]`, U_y, the states) and `f0`, `f1` (`&[T]`, U_y/U_t, the rates of change at both ends).""",
    "solve_event": """**Type that this function uses:** `Event<T>` is the result. Fields: `found` (`bool`, true when the event function changed sign before `t1`), `t` (`T`, U_t, the time of the event, or the end time when none was found) and `stats` (`Stats`).""",
    "solve_event_dir": """**Type that this function uses:** `EventOptions<'a, T>` holds `solve` (`&Options<T>`, the tolerances) and `direction` (`i8`: 1 for rising, -1 for falling, 0 for both). Make it with `EventOptions::new(&options)` and `.with_direction(d)`.""",
}


def sentences(text):
    return [s for s in re.split(r"(?<=[.])\s+(?=[A-Z`])", text.strip()) if s]


def section(name):
    body = secs[name]
    sig = signature(name)
    ps, ret = params(sig)
    plain = field(body, "In plain words:")
    out = [f"### `{name}`\n", f"- **In plain words:** {plain}\n"]
    out.append("- **Call:**\n\n  ```rust\n" + "\n".join("  " + l if l else l for l in sig.splitlines()) + "\n  ```\n")
    out.append("  `T` is `f32` or `f64`.\n")
    ins = re.search(r"\*\*Inputs:\*\*\n\n(.*?)(?=\n\n\*\*)", body, re.S)
    rows = []
    for line in ins.group(1).splitlines():
        if not line.startswith("- "):
            continue
        pre, _, txt = line[2:].partition("`: ")
        names = re.findall(r"`(\w+)`", pre + "`")
        first, _, rest = txt.partition(". ")
        for n in names:
            t = resolve(ps.get(n, "see the call"))
            rows.append(f"| `{n}` | `{t}` | {UNIT.get(n, 'none')} | {first.rstrip('.')}. | {rest.strip() or 'none'} |")
    out.append("- **Inputs:**\n\n  | Name | Type | Unit | Meaning | Limits |\n  |---|---|---|---|---|\n" + "\n".join("  " + r for r in rows) + "\n")
    res = field(body, "Result:")
    out.append(f"- **Result:** type `{ret}`. Unit: {RES_UNIT.get(name, 'U_y for the state, no unit for counts')}. {res}\n")
    fails = field(body, "It fails when:")
    if fails.startswith("It does not fail"):
        errs = f"  - None. {fails}"
    else:
        lines = []
        for s in sentences(fails):
            c = [CORRECT[k] for k in CORRECT if k in s]
            lines.append(f"  - {s} {c[0] if c else ''}".rstrip())
        errs = "\n".join(lines)
    out.append("- **Errors:**\n\n" + errs + "\n")
    out.append(f"- **Example:**\n\n  ```rust\n" + "".join(("  " + l if l else l) + "\n" for l in EX[name].splitlines()) + "  ```\n\n  Printed result:\n\n  ```text\n" + "".join("  " + l + "\n" for l in OUT[name].splitlines()) + "  ```\n")
    out.append(f"- **Method:** {field(body, 'Method:')}\n")
    if name in NOTES:
        out.append(f"- **Notes:** {NOTES[name]}\n")
    text = "\n".join(out)
    if name in STRUCTS:
        text += "\n" + STRUCTS[name] + "\n"
    return text


def indexrow(name):
    plain = field(secs[name], "In plain words:")
    first = sentences(plain)[0]
    return f"| [`{name}`](#{name}) | {first} |"


report = [json.loads(l) for l in open("docs/validation-report.json") if l.strip()]
rows_total = sum(r["rows"] for r in report)
err_total = sum(r["error_rows"] for r in report)
x_total = sum(r["x_rows"] for r in report)
step_total = sum(r["step_rows"] for r in report)
worst = max(report, key=lambda r: float(r["worst"]))

guide = f"{BASE}docs/guide/"
page = f"""# ricemath-ode

{LANGS}

{intro}

- `no_std`: set `default-features = false` to use the crate without the standard library.
- No allocation: all work memory comes from slices that you supply.
- No unsafe code in the Rust crate.
- `f32` and `f64`.
- Transcendental operations use `libm` through `Float`.

## Install

Run this command in your project:

```sh
cargo add ricemath-ode
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-ode = "0.1"
```

For `no_std`, use `ricemath-ode = {{ version = "0.1", default-features = false }}`.

- The crate needs Rust 1.85 or later (edition 2024).
- It works on every platform that Rust supports. With `no_std` it also works on devices with no operating system.
- Its only dependency is `libm`.

Import what you need from the crate root. Every function is at `ricemath_ode::<name>`:

```rust
use ricemath_ode::{{DOPRI5, Options, solve, work_len}};
```

## Quick start

### A result

This program solves exponential decay, `y' = -y`, from `y(0) = 1` to `t = 1` with Dormand-Prince 5(4).
Here `t` and `y` have no dimension. In a physical model, the derivative has units of state per time.
The solver writes the final state into `y`. `work` is scratch memory that you own.
The assertion checks this example only. It is not a global error guarantee.

```rust
{QS_RESULT}```

Printed result:

```text
{OUT["quick_result"]}```

### An error

This program gives a time that is not finite. The call returns an error and does not change `y`.

```rust
{QS_ERROR}```

Printed result:

```text
{OUT["quick_error"]}```

## Functions

Each function is available at `ricemath_ode::<name>`.
`U_t` is your time unit and `U_y` is the unit of each state component.
`n` is the number of components and `S` is the number of stages of the tableau.
Counts, orders, coefficients and relative tolerances have no dimension. `atol` has state units.
`T` is `f32` or `f64`. A function that returns `Result` gives `Error<T>` as its error.

These guides help you choose a task:

- [Integrate an initial value problem with adaptive Runge-Kutta]({guide}initial-value-problems-with-runge-kutta.md): Bogacki-Shampine 3(2), Dormand-Prince 5(4), Fehlberg 4(5) and Cash-Karp 5(4).
- [Integrate with fixed-step Runge-Kutta and classical RK4]({guide}fixed-step-runge-kutta.md).
- [Sample an ODE solution at output times]({guide}sample-ode-solutions-with-dense-output.md): cubic Hermite dense output.
- [Locate an ODE event]({guide}locate-ode-events.md): sign changes and bisection on the Hermite interpolant.
- [Solve a stiff ODE with Rosenbrock 2(3)]({guide}solve-stiff-odes-with-rosenbrock23.md): the Shampine-Reichelt method used by MATLAB ode23s, with a Jacobian that you supply or a finite-difference Jacobian.
- [Factor and solve a linear system with LU]({guide}solve-linear-systems-with-lu.md): Doolittle elimination with partial pivoting.
- [Control ODE error and choose a starting step]({guide}control-ode-error-and-step-size.md): scaled RMS error and the initial-step rule.

The [guide index and "Which function do I need?" map]({guide}index.md) helps you choose a task page.

Use `BS23`, `DOPRI5`, `RKF45` or `CASH_KARP` for adaptive explicit solves.
`RK4` has no embedded error estimate. Use it for fixed steps.
`Float` is sealed for `f32` and `f64`. `VERSION` is the package version.

| Function | What it does |
|---|---|
""" + "\n".join(indexrow(n) for n in order) + "\n\n" + "\n".join(section(n) for n in order) + f"""
## Errors

A function that can fail returns `Error<T>`. The enum is non-exhaustive, so add a fallback arm when you match it:

| Error | When it occurs |
|---|---|
| `InvalidInput {{ name, reason }}` | Checked inputs fail: nonfinite times or state, empty state, short buffers, invalid options or dimensions. The first failed check names its argument. |
| `StepSizeTooSmall {{ t, h }}` | An adaptive driver cannot continue at its time resolution: `h <= 16 * EPSILON * abs(t)`. |
| `TooManySteps {{ t }}` | An adaptive driver reaches `max_steps` attempted steps before completion. |
| `NonFiniteValue {{ t }}` | An adaptive driver receives a nonfinite initial derivative. Later nonfinite trial steps are rejected and reduced. |
| `SingularMatrix {{ column }}` | `lu_factor`, `band_lu_factor`, `rosenbrock23_step` or `rosenbrock23` meets a zero pivot. `lu_solve` needs factors from a successful `lu_factor` call. |

Use finite times and a finite state that is not empty. Explicit adaptive methods need an embedded error estimate.
`rtol` and `atol` must be finite and not negative, and their sum must be positive.
A specified `first_step` must be finite and not negative. `max_step` must be positive (infinity is permitted).
A scalar absolute tolerance applies to all components. Rescale a state with mixed units when necessary.
Backward integration is supported. Equal solve endpoints do not change the state.

`error_norm`, `hermite` and the work-length helpers return no `Result`.
For Rosenbrock methods, the Jacobian callback writes `dfdy[i,j]` in units `U_y_i/(U_t*U_y_j)`
and `dfdt[i]` in `U_y_i/U_t^2`. `rosenbrock23` needs your analytical derivatives. `rosenbrock23_fd` makes finite-difference derivatives for you.

## Number types

Every function works with `f32` and with `f64`. The state selects the type, for example `[1.0_f32]` or `[1.0_f64]`.
The times, tolerances and work space must have the same type as the state.
The trait `Float` is sealed: only `f32` and `f64` implement it.
Counts (`usize`, `u32`) and pivot lists (`usize`) do not change with the number type.

## Accuracy

The [validation report]({BASE}docs/validation-report.json) lists {len(report)} groups of functions and number types, for `f32` and `f64`.
It has {rows_total:,} test cases, and {err_total} of them check that the right error is returned.
The values came from independent tools: mpmath at 70 digits, independent formulas where they exist, and {x_total:,} comparisons with scipy and numpy.
Adaptive scipy values are coarse checks, not identical solver paths. The report also checks properties and input errors, with {step_total} step-count cases.
These counts are test cases, not unique problems.
The `worst` value of the report is the largest normalized error against the 70-digit mpmath values.
The largest `worst` value is {float(worst["worst"]):.3e}, for `{worst["function"]}` with `{worst["type"]}`.
It is not an absolute error or a global accuracy guarantee. Each test case has its own bound.

## Sources

The methods are published methods:

- Adaptive Runge-Kutta pairs: Bogacki and Shampine 3(2), Dormand and Prince 5(4), Fehlberg 4(5) and Cash and Karp 5(4).
- Fixed steps: the classical method of Kutta.
- Stiff problems: the Rosenbrock 2(3) method of Shampine and Reichelt.
- Step control and Hermite interpolation: Hairer, Norsett and Wanner.
- Linear equations: Gaussian elimination with partial pivoting (Golub and Van Loan).

The code is written new from the mathematics. Nobody read or copied code from another solver library.
The reference values come from the tools mpmath, numpy and scipy, which were called for values only.
[PROVENANCE.md]({BASE}PROVENANCE.md) lists each source, its licence, and whether its text was read.

## Release notes

Newest first. The [full CHANGELOG.md]({BASE}CHANGELOG.md) has every change.

### Unreleased

- A plain-language page for every function: [docs/pages/functions.md]({BASE}docs/pages/functions.md).
- This page now describes each function with its inputs, result, errors and an example.

### 0.1.1 (2026-12-08)

- The version number of the crate is now 0.1.1, the same number as the Python and JavaScript packages.

### 0.1.0 (2026-12-08)

First release of the crate `ricemath-ode` on crates.io.

- Solvers for `f32` and `f64` that use no extra memory by themselves. You give the work space. The crate works with `no_std`, uses `libm` as its only dependency, and has no unsafe code.
- Shared items: `Float`, `Error`, `Options`, `Stats`, `Accepted`, `Event`, `Tableau`, `VERSION`, `work_len` and `rosenbrock23_work_len`.
- Adaptive solvers: the method tables `BS23`, `DOPRI5`, `RKF45` and `CASH_KARP`; the functions `step`, `solve`, `solve_with`, `error_norm` and `initial_step`.
- Fixed-step solvers: the classical method `RK4` and the function `solve_fixed`.
- Output between steps and events: `hermite`, `solve_dense` and `solve_event`.
- Stiff problems: `rosenbrock23_step` and `rosenbrock23`, with a Jacobian that you give.
- Linear equations: `lu_factor` and `lu_solve` with row swaps.
- A [validation report]({BASE}docs/validation-report.json) lists 44 measured groups of functions, methods and types.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

{FOOTER}
"""
open("README.md", "w").write(page)

# Rust test functions for each example
t = ""
for name, label in [("quick_result", "A result"), ("quick_error", "An error")] + [(n, f"`{n}`") for n in order]:
    body = {"quick_result": QS_RESULT, "quick_error": QS_ERROR}.get(name) or EX[name]
    ind = "".join(("    " + l if l else l) + "\n" for l in body.splitlines())
    t += f"""
/// Given the README example of {label}, when it runs, then it prints the result that the README shows.
#[test]
fn readme_example_{name}() {{
    use std::fmt::Write;
    let mut out = String::new();
    macro_rules! println {{
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap()
        }};
    }}
{ind}    assert_eq!(out, printed("{label.strip('`')}"));
}}
"""
open("docs/worker-notes/ex_tests.rs", "w").write(t)
print("pages ok", len(order))
