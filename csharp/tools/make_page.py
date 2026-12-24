"""Write csharp/README.md from docs/pages/functions.md, java/README.md and csharp/src/Ode.g.cs.

Run from the repository root: python3 -I csharp/tools/make_page.py
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-ode/"
SNAKE = re.compile(r"^### (\w+)\s*$")


def pascal(s: str) -> str:
    """snake_case to PascalCase."""
    return "".join(x[:1].upper() + x[1:] for x in s.split("_"))


def function_sections(text: str) -> list[tuple[str, list[str]]]:
    """Return (name, body lines) of each ### section of functions.md."""
    out: list[tuple[str, list[str]]] = []
    for line in text.splitlines():
        m = SNAKE.match(line)
        if m:
            out.append((m.group(1), []))
        elif line.startswith("## "):
            out.append(("", []))
        elif out:
            out[-1][1].append(line)
    return [(n, b) for n, b in out if n and not n.startswith("batch")]


def convert(line: str, names: list[str]) -> str:
    """Turn the Rust words of one line into C# words. The plain-words line stays as it is."""
    if line.startswith("**In plain words:**"):
        return line
    for n in names:
        p = pascal(n)
        line = line.replace(f"(#{n})", f"(#{p.lower()})")
        line = line.replace(f"`{n}`", f"`{p}`")
        if "_" in n:
            line = re.sub(rf"\b{n}\b", p, line)
    line = line.replace("`tableau`", "`method`").replace("`DOPRI5`", "`Method.Dopri5`")
    line = line.replace("y.len()", "y.Length").replace("`first_step`", "`FirstStep`")
    for a, b in (
        ("rtol", "Rtol"),
        ("atol", "Atol"),
        ("max_step", "MaxStep"),
        ("max_steps", "MaxSteps"),
    ):
        line = re.sub(rf"`{a}`", f"`{b}`", line)
    return line


EXAMPLE = """```csharp
using RiceMath.Ode;

double[] y = { 1.0 };
var options = new Options(Rtol: 1e-8, Atol: 1e-10, FirstStep: 0.0, \
MaxStep: double.PositiveInfinity, MaxSteps: 100000);
var work = new double[Ode.WorkLen(Ode.MethodStages(Method.Dopri5), y.Length)];
var stats = Ode.Solve(Method.Dopri5, (t, state, rate) => rate[0] = -state[0], 0.0, 1.0, y, \
options, work);
Console.WriteLine($"y(1) = {y[0]:F6}, exact {Math.Exp(-1):F6}, accepted steps {stats.Accepted}");
```"""
ERROR = """```csharp
try
{
    Ode.ValidateOptions(new Options(-1.0, 1e-6, 0.0, double.PositiveInfinity, 100000));
}
catch (OdeException error)
{
    Console.WriteLine($"{error.Kind} {error.Field}");
}
```"""
FSHARP = """```fsharp
open RiceMath.Ode

let y = [| 1.0 |]
let options = Ode.DefaultOptions()
let stats = OdeSimple.Solve(Method.Dopri5, (fun t y dy -> dy.[0] <- -y.[0]), 0.0, 1.0, y, options)
printfn "y(1) = %.3f, accepted steps %d" y.[0] stats.Accepted
```"""
VB = """```vb
Imports RiceMath.Ode

Module Example
    Sub Main()
        Dim y() As Double = {1.0}
        Dim options = Ode.DefaultOptions()
        Dim stats = OdeSimple.Solve(Method.Dopri5, Sub(t, s, rate) rate(0) = -s(0), 0.0, 1.0, y, \
options)
        Console.WriteLine("y(1) = {0:F3}, accepted steps {1}", y(0), stats.Accepted)
    End Sub
End Module
```"""
EXTRA = {
    "default_options": "Takes no input. Returns the options record of the C library: relative "
        "tolerance, absolute tolerance, automatic first step, no limit on the step size, and the "
        "step limit. `DefaultOptionsF32()` returns the float record.",
    "validate_options": "Takes an options record. Checks the tolerances and step settings and "
        "returns nothing. It throws `OdeException` when a value is not valid. `Atol` is in state "
        "units, step sizes are in time units, and `Rtol` has no unit.",
    "method_stages": "Takes a `Method`. Returns its number of stages as a `long`, without unit. "
        "Use it with `WorkLen` to size `work`.",
    "version": "Takes no input. Returns the version text of the C library as a string. The C# "
        "method is `Ode.Version()`.",
}
NOT_BOUND = {
    "rm_ode_error_kind": "A status code of the C library never reaches your code as a number. "
        "`OdeException.Kind` gives the kind.",
    "rm_ode_error_kind_name": "The same reason: use `OdeException.Kind.ToString()` for the name "
        "of the kind.",
}


def signatures() -> list[str]:
    """One line for each generated method."""
    lines = (ROOT / "csharp/src/Ode.g.cs").read_text().splitlines()
    out = []
    for i, line in enumerate(lines):
        m = re.match(r"\s+/// <summary>Calls (rm_ode_\w+)\.</summary>", line)
        if m:
            sig = lines[i + 1].strip().removeprefix("public static ")
            out.append(f"- `{m.group(1)}`: `{sig}`")
    out.append("- `rm_ode_version`: `string Version()`")
    return out


def main() -> None:
    """Write csharp/README.md."""
    java = (ROOT / "java/README.md").read_text().splitlines()
    langs = java[2]
    footer = (ROOT / "java/README.md").read_text().rsplit("\n---\n", 1)[1]
    funcs = function_sections((ROOT / "docs/pages/functions.md").read_text())
    names = [n for n, _ in funcs] + [
        "default_options",
        "validate_options",
        "method_stages",
        "version",
    ]
    page = [
        "# RiceMath ODE for C# and .NET",
        "",
        langs,
        "",
        "Follow a system that changes with time. Supply its rate of change and its start state.",
        "The library follows the state with adaptive or fixed steps. It also finds events,",
        "integrates the state, solves stiff equations, and solves small linear systems.",
        "",
        "## Install",
        "",
        ("The assembly `RiceMath.Ode` targets `net10.0` and uses no other package. It calls the C "
        "library"),
        ("`ricemath_ode_capi` with source-generated P/Invoke. Build the assembly and add it to "
        "your project:"),
        "",
        "```sh",
        "dotnet build csharp/src/RiceMath.Ode.csproj -c Release",
        "dotnet add reference csharp/src/RiceMath.Ode.csproj",
        "```",
        "",
        ("The loader looks for the C library in this order: the file named by the environment "
        "variable"),
        ("`RICEMATH_ODE_LIB`, the library of the package (under `runtimes/<rid>/native` or next to "
        "the"),
        "assembly), then the system search path. The file is `libricemath_ode_capi.so` on Linux,",
        ("`libricemath_ode_capi.dylib` on macOS and `ricemath_ode_capi.dll` on Windows. When none "
        "loads,"),
        "a `DllNotFoundException` names `RICEMATH_ODE_LIB` and the file that it expected.",
        "",
        "## Example",
        "",
        "The value starts at 1 and decays at a rate equal to itself. Time is in seconds.",
        "",
        EXAMPLE,
        "",
        "Output:",
        "",
        "```text",
        "y(1) = 0.367879, exact 0.367879, accepted steps 12",
        "```",
        "",
        "## Read an error",
        "",
        ("A call that the C library rejects throws `OdeException`. A status code never reaches you "
        "as a"),
        ("number. `Kind` is an `OdeErrorKind`. The other properties are `ArgumentIndex`, "
        "`Expected`,"),
        ("`Found`, `Index`, `ExpectedValue`, `FoundValue`, `Field` and `Reason`; a number that the "
        "library"),
        "does not give is `null`. The process goes on, and you can make the next call.",
        "",
        ERROR,
        "",
        "Output:",
        "",
        "```text",
        "InvalidInput rtol",
        "```",
        "",
        ("A span that is too short for an implicit length throws `ArgumentException` before the C "
        "call."),
        "",
        "## Values and callbacks",
        "",
        ("Use `double` or `float`: each function that has a 32-bit form has an overload with "
        "`float` spans"),
        ("(`OptionsF32`, `EventF32`, `AcceptedF32`, `RhsF32`, `JacF32`, `EventFnF32`, "
        "`ObserverF32`)."),
        ("`DefaultOptionsF32`, `BandLenF32`, `Rosenbrock23WorkLenF32` and "
        "`Rosenbrock23FdWorkLenF32` have"),
        "their own names because C# cannot overload on the return type alone.",
        ("A slice is a `Span<T>` (output) or a `ReadOnlySpan<T>` (input). Its length is the length "
        "that the"),
        ("C function gets. Matrices are row-major. `Options`, `Stats`, `Event` and `Accepted` are "
        "record"),
        ("structs. `Method` is an enum: `Bs23`, `Dopri5`, `Rkf45`, `CashKarp`, `Rk4`, `Euler`, "
        "`Midpoint`,"),
        "`Heun`, `Ralston`, `Ssprk3` and `Rk38`.",
        "",
        ("`Rhs` gets `(t, y, dy)` and must write all of `dy`. `Jac` gets `(t, y, dfdy, dfdt)`; "
        "both arrays"),
        ("are zero when it is called. `EventFn` gets `(t, y)` and returns a signed value. "
        "`Observer` gets"),
        ("an `Accepted` record and returns `true` to stop. An exception in a callback does not "
        "cross the C"),
        "call: it is kept, the solve stops, and the same exception is thrown again after the call.",
        "Independent calls can run on different threads.",
        "",
        "## F# and Visual Basic",
        "",
        ("Both call the same assembly. Visual Basic cannot use spans, so `OdeSimple.Solve` takes "
        "arrays."),
        "",
        "F#:",
        "",
        FSHARP,
        "",
        "Visual Basic:",
        "",
        VB,
        "",
        "Output of both:",
        "",
        "```text",
        "y(1) = 0.368, accepted steps 2",
        "```",
        "",
        "## Functions",
        "",
        ("Each C function has a static method of `Ode` in PascalCase. The C context pointer and "
        "the error"),
        ("detail are not parameters: closures carry the context and `OdeException` carries the "
        "detail."),
        "",
    ]
    for n, body in funcs:
        page.append(f"### {pascal(n)}")
        page.append("")
        page.extend(convert(b, names) for b in body)
        while page[-1] == "":
            page.pop()
        page.append("")
    for n, text in EXTRA.items():
        page += [f"### {pascal(n)}", "", text, ""]
    page += [
        "Not in this language: error_norm_batch, hermite_batch, batch_kernel",
        "",
        "These SIMD helpers have no entry in the C library.",
        "",
        "### Functions with no method",
        "",
    ]
    page += [f"- `{k}`: {v}" for k, v in NOT_BOUND.items()]
    page += ["", "## Exact signatures", "", *signatures()]
    page += [
        "",
        "## Release notes",
        "",
        "Version 0.1.2: .NET binding of both precisions with source-generated P/Invoke, callbacks,",
        "structured errors, and independent concurrent calls.",
        "",
        "[C# source](https://github.com/ricemath/ricemath-ode/tree/main/csharp)",
        "",
        "---",
        footer.rstrip("\n"),
        "",
    ]
    (ROOT / "csharp/README.md").write_text("\n".join(page))


if __name__ == "__main__":
    main()
