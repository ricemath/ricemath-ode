"""Write csharp/src/Native.g.cs and csharp/src/Ode.g.cs from capi/include/ricemath_ode.h.

Run from the repository root: python3 -I csharp/tools/generate.py
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_ode.h"
SKIPPED = {"rm_ode_error_kind", "rm_ode_error_kind_name", "rm_ode_version"}
CB = {
    "rm_ode_rhs": ("Rhs", "double, double*, double*, nuint, nint, void", "Rhs64"),
    "rm_ode_rhs_f32": ("RhsF32", "float, float*, float*, nuint, nint, void", "Rhs32"),
    "rm_ode_jac": ("Jac", "double, double*, double*, double*, nuint, nint, void", "Jac64"),
    "rm_ode_jac_f32": ("JacF32", "float, float*, float*, float*, nuint, nint, void", "Jac32"),
    "rm_ode_jacobian": ("Jacobian", "double, double*, double*, nuint, nint, void", "Jacobian64"),
    "rm_ode_jacobian_f32": (
        "JacobianF32",
        "float, float*, float*, nuint, nint, void",
        "Jacobian32",
    ),
    "rm_ode_radau_observer": (
        "RadauObserver",
        "double, double, double*, double*, nuint, nint, void",
        "RadauObserver64",
    ),
    "rm_ode_radau_observer_f32": (
        "RadauObserverF32",
        "float, float, float*, float*, nuint, nint, void",
        "RadauObserver32",
    ),
    "rm_ode_bdf_observer": (
        "BdfObserver",
        "double, double, nuint, double*, nuint, nint, void",
        "BdfObserver64",
    ),
    "rm_ode_bdf_observer_f32": (
        "BdfObserverF32",
        "float, float, nuint, float*, nuint, nint, void",
        "BdfObserver32",
    ),
    "rm_ode_residual": (
        "Residual",
        "double, double*, double*, double*, nuint, nint, void",
        "Residual64",
    ),
    "rm_ode_residual_f32": (
        "ResidualF32",
        "float, float*, float*, float*, nuint, nint, void",
        "Residual32",
    ),
    "rm_ode_dae_jacobian": (
        "DaeJacobian",
        "double, double*, double*, double, double*, nuint, nint, void",
        "DaeJacobian64",
    ),
    "rm_ode_dae_jacobian_f32": (
        "DaeJacobianF32",
        "float, float*, float*, float, float*, nuint, nint, void",
        "DaeJacobian32",
    ),
    "rm_ode_event_fn": ("EventFn", "double, double*, nuint, nint, double", "Event64"),
    "rm_ode_event_fn_f32": ("EventFnF32", "float, float*, nuint, nint, float", "Event32"),
    "rm_ode_observer": ("Observer", "NativeAccepted*, nint, int", "Observer64"),
    "rm_ode_observer_f32": ("ObserverF32", "NativeAcceptedF32*, nint, int", "Observer32"),
}
STATE = {"Rhs": "OnRhs", "Jac": "OnJac", "EventFn": "OnEvent", "Observer": "OnObserver",
         "Jacobian": "OnJacobian", "RadauObserver": "OnRadauObserver",
         "BdfObserver": "OnBdfObserver", "Residual": "OnResidual", "DaeJacobian": "OnDaeJacobian"}


def camel(s: str) -> str:
    """snake_case to camelCase; `out` would be a C# keyword."""
    p = s.split("_")
    r = p[0] + "".join(x.capitalize() for x in p[1:])
    return "output" if r == "out" else r


def pascal(s: str) -> str:
    """snake_case to PascalCase."""
    return "".join(x[:1].upper() + x[1:] for x in s.split("_"))


def parse() -> list[tuple[str, str, list[tuple[str, str]]]]:
    """Return (return type, name, params) for each prototype."""
    out = []
    for line in HEADER.read_text().splitlines():
        m = re.match(r"^(int32_t |const char \*)(rm_ode_\w+)\((.*)\);$", line)
        if not m:
            continue
        params = []
        if m.group(3) != "void":
            for p in m.group(3).split(", "):
                t, name = re.match(r"^(.*?)(\w+)$", p).groups()
                params.append((t.strip(), name))
        out.append((m.group(1), m.group(2), params))
    return out


def elem(ctype: str) -> str:
    """Element type of a pointer parameter."""
    base = ctype.replace("const ", "").replace("*", "").strip()
    mapping = {"double": "double", "float": "float", "size_t": "nuint", "uint8_t": "byte"}
    return mapping.get(base, base)


_STRUCT_TYPES = (
    ("const rm_ode_options", "in OptionsF32", "in Options"),
    ("rm_ode_options", "out OptionsF32", "out Options"),
    ("rm_ode_stats", "out Stats", "out Stats"),
    ("rm_ode_event", "out NativeEventF32", "out NativeEvent"),
    ("const rm_ode_accepted", "in NativeAcceptedF32", "in NativeAccepted"),
)
_SCALAR_TYPES = {"int32_t": "int", "uint32_t": "uint", "size_t": "nuint"}


def _pointer_type(t: str, name: str, *, has_len: bool) -> str:
    """C# type of a plain pointer parameter."""
    e = elem(t)
    if name == "out" and not has_len:
        return f"out {e}"
    return ("ReadOnlySpan<" if t.startswith("const") else "Span<") + e + ">"


def native_type(t: str, name: str, *, has_len: bool = False) -> str:
    """C# declaration type of a parameter in Native."""
    fixed = {"ctx": "nint", "detail": "out Detail"}
    if name in fixed:
        return fixed[name]
    if t in CB:
        return f"delegate* unmanaged[Cdecl]<{CB[t][1]}>"
    f32 = "f32" in t
    for prefix, as_f32, as_f64 in _STRUCT_TYPES:
        if t.startswith(prefix):
            return as_f32 if f32 else as_f64
    if "*" in t:
        return _pointer_type(t, name, has_len=has_len)
    return _SCALAR_TYPES.get(t, t)


def gen_native(protos: list) -> str:
    """Native.g.cs text."""
    lines = [
        "// Generated by csharp/tools/generate.py from capi/include/ricemath_ode.h. Do not edit.",
        "using System;",
        "using System.Runtime.CompilerServices;",
        "using System.Runtime.InteropServices;",
        "",
        "namespace RiceMath.Ode;",
        "",
        "internal static unsafe partial class Native",
        "{",
    ]
    for ret, name, params in protos:
        has_len = any(n == "out_len" for _, n in params)
        args = ", ".join(f"{native_type(t, n, has_len=has_len)} {camel(n)}" for t, n in params)
        r = "nint" if ret.startswith("const") else "int"
        lines.append(f'    [LibraryImport(Lib, EntryPoint = "{name}")]')
        lines.append("    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]")
        lines.append(f"    internal static partial {r} {pascal(name[len("rm_ode_"):])}({args});")
        lines.append("")
    lines.append("}")
    return "\n".join(lines) + "\n"


class _Wrapper:
    """State collected while one public wrapper is built."""

    def __init__(self, name: str, params: list[tuple[str, str]]) -> None:
        """Start the wrapper of function `name` with the C parameters `params`."""
        self.f32 = "f32" in name
        self.P = [(t, n) for t, n in params if n not in ("ctx", "detail")]
        self.names = {n for _, n in self.P}
        self.pub: list[str] = []
        self.call: list[str] = []
        self.checks: list[str] = []
        self.assign: list[str] = []
        self.ret_type = "void"
        self.ret_expr: str | None = None
        self.pin = False
        self.lenless: list[str] = []

    def callback(self, t: str, n: str) -> bool:
        """Handle a callback parameter."""
        if t not in CB:
            return False
        c = camel(n)
        cname, _, tramp = CB[t]
        self.pub.append(f"{cname} {c}")
        self.call.append(f"&Trampolines.{tramp}")
        self.assign.append(f"state.{STATE[cname.replace('F32', '')]} = {c};")
        return True

    def struct(self, t: str, n: str) -> bool:
        """Handle an options, stats, event or accepted parameter."""
        c = camel(n)
        f32 = self.f32
        if t.startswith("const rm_ode_options"):
            self.pub.append(f"Options{'F32' if f32 else ''} {c}")
            self.call.append(f"in {c}")
        elif t.startswith("rm_ode_options"):
            self.ret_type = "OptionsF32" if f32 else "Options"
            self.call.append("out var result")
            self.ret_expr = "result"
        elif t.startswith("rm_ode_stats"):
            self.ret_type = "Stats"
            self.call.append("out var result")
            self.ret_expr = "result"
        elif t.startswith("rm_ode_event"):
            self.ret_type = "EventF32" if f32 else "Event"
            self.call.append("out var native")
            self.ret_expr = f"new {self.ret_type}(native.T, native.Found != 0, native.Stats)"
        elif t.startswith("const rm_ode_accepted"):
            self.pub.append(f"{'AcceptedF32' if f32 else 'Accepted'} {c}")
            self.call.append("in nativeStep")
            self.pin = True
        else:
            return False
        return True

    def pointer(self, t: str, n: str) -> bool:
        """Handle a pointer parameter."""
        if "*" not in t:
            return False
        c = camel(n)
        e = elem(t)
        if n == "out" and "out_len" not in self.names:
            self.ret_type = "long" if e == "nuint" else e
            self.call.append("out var result")
            self.ret_expr = "(long)result" if e == "nuint" else "result"
            return True
        self.pub.append(("ReadOnlySpan<" if t.startswith("const") else "Span<") + f"{e}> {c}")
        self.call.append(c)
        if n + "_len" not in self.names:
            self.lenless.append(c)
        return True

    def scalar(self, t: str, n: str) -> None:
        """Handle a scalar parameter."""
        c = camel(n)
        if n == "n" and self.lenless:
            for other in self.lenless[1:]:
                self.checks.append(
                    f'Check.AtLeast({other}.Length, {self.lenless[0]}.Length, "{other}");'
                )
            self.call.append(f"(nuint){self.lenless[0]}.Length")
        elif t == "size_t":
            self.pub.append(f"int {c}")
            self.call.append(f'Check.Size({c}, "{c}")')
        elif t in ("int32_t", "uint32_t"):
            self.pub.append(f"{'int' if t == 'int32_t' else 'uint'} {c}")
            self.call.append(c)
        else:
            self.pub.append(f"{t} {c}")
            self.call.append(c)

    def add(self, t: str, n: str) -> None:
        """Classify one parameter and record its public and call forms."""
        if n.endswith("_len") and n[:-4] in self.names:
            self.call.append(f"(nuint){camel(n[:-4])}.Length")
        elif self.callback(t, n):
            return
        elif n == "method":
            self.pub.append(f"Method {camel(n)}")
            self.call.append("(int)method")
        elif self.struct(t, n) or self.pointer(t, n):
            return
        else:
            self.scalar(t, n)


def _invocation(name: str, params: list[tuple[str, str]], call: list[str]) -> str:
    """Return the Native call with context, detail and the collected arguments."""
    it = iter(call)
    full = []
    for _, n in params:
        if n == "ctx":
            full.append("GCHandle.ToIntPtr(handle)")
        elif n == "detail":
            full.append("out var detail")
        else:
            full.append(next(it))
    return f"Native.{pascal(name[len("rm_ode_"):])}({', '.join(full)})"


def _pin_lines(*, f32: bool) -> list[str]:
    """Return the opening lines of a wrapper that pins an accepted step."""
    ty = "float" if f32 else "double"
    suffix = "F32" if f32 else ""
    return [
        "        ArgumentNullException.ThrowIfNull(step.Y0);",
        "        Check.Accepted(step.Y0.Length, step.Y1.Length, step.F0.Length, step.F1.Length);",
        f"        fixed ({ty}* py0 = step.Y0, py1 = step.Y1, pf0 = step.F0, pf1 = step.F1)",
        "        {",
        (f"            var nativeStep = new NativeAccepted{suffix}("
        "step.T0, step.T1, py0, py1, pf0, pf1, (nuint)step.Y0.Length);"),
    ]


def _body_lines(w: _Wrapper, invocation: str, ind: str) -> list[str]:
    """Call, error check and return of a wrapper, indented by `ind`."""
    if not w.assign and not any(t in CB for t, _ in w.P):
        lines = [
            ind + f"var status = {invocation};",
            ind + "if (status != 0)",
            ind + "{",
            ind + "    throw OdeException.Create(status, detail);",
            ind + "}",
        ]
        if w.ret_expr:
            lines += ["", ind + f"return {w.ret_expr};"]
        return lines
    lines = [
        ind + f"var state = new State{'32' if w.f32 else '64'}();",
        ind + "var handle = GCHandle.Alloc(state);",
        *[ind + a for a in w.assign],
        ind + "try",
        ind + "{",
        ind + f"    var status = {invocation};",
        ind + "    state.Rethrow();",
        ind + "    if (status != 0)",
        ind + "    {",
        ind + "        throw OdeException.Create(status, detail);",
        ind + "    }",
    ]
    if w.ret_expr:
        lines += ["", ind + f"    return {w.ret_expr};"]
    lines += [ind + "}", ind + "finally", ind + "{", ind + "    handle.Free();", ind + "}"]
    return lines


def gen_one(name: str, params: list[tuple[str, str]]) -> list[str]:
    """Public wrapper of one function."""
    w = _Wrapper(name, params)
    for t, n in w.P:
        w.add(t, n)
    base = pascal(name[len("rm_ode_") :].removesuffix("_f32"))
    if w.f32 and not any("float" in p or "F32" in p for p in w.pub):
        base += "F32"
    out = [
        f"    /// <summary>Calls {name}.</summary>",
        f"    public static {w.ret_type} {base}({', '.join(w.pub)})",
        "    {",
    ]
    out += ["        " + c for c in w.checks]
    if w.pin:
        out += _pin_lines(f32=w.f32)
    ind = "            " if w.pin else "        "
    out += _body_lines(w, _invocation(name, params, w.call), ind)
    if w.pin:
        out.append("        }")
    out.extend(("    }", ""))
    return out


def gen_ode(protos: list) -> str:
    """Ode.g.cs text."""
    L = [
        "// Generated by csharp/tools/generate.py from capi/include/ricemath_ode.h. Do not edit.",
        "using System;",
        "using System.Runtime.InteropServices;",
        "",
        "namespace RiceMath.Ode;",
        "",
        "public static unsafe partial class Ode",
        "{",
    ]
    for _, name, params in protos:
        if name not in SKIPPED:
            L += gen_one(name, params)
    L.append("}")
    return "\n".join(L) + "\n"


def main() -> None:
    """Write the generated C# files."""
    protos = parse()
    (ROOT / "csharp/src/Native.g.cs").write_text(gen_native(protos))
    (ROOT / "csharp/src/Ode.g.cs").write_text(gen_ode(protos))
    template = (ROOT / "csharp/tools/Replay.cs.in").read_text()
    for s, t, x in (("64", "double", ""), ("32", "float", "F32")):
        text = template.replace("@S@", s).replace("@T@", t).replace("@X@", x)
        (ROOT / f"csharp/tests/Replay{s}.cs").write_text(text)
    print(len(protos), "functions")


if __name__ == "__main__":
    main()
