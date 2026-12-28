"""Generate the PHP package sources and the function table of php/README.md.

Run: python3 -I tools/gen_php.py [--check]
The input is capi/include/ricemath_ode.h. The output is php/src/declarations.h,
php/src/Ode.php, php/src/Callbacks.php and two marked blocks of php/README.md.
"""

import importlib
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_ode.h"
PAGE = ROOT / "php/README.md"
BANNER = "// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_ode.h."
BANNER_C = "/* DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_ode.h. */"
ELEMENTS = ("double", "float", "size_t")
SCALARS = {
    "double": "float", "float": "float", "size_t": "int", "uint32_t": "int", "int32_t": "int",
}
UNITS = {
    "t": "time", "t0": "time", "t1": "time", "h": "time", "t_out": "time",
    "first_step": "time", "max_step": "time", "y": "state", "y0": "state",
    "y1": "state", "yp": "state", "f0": "state per time", "f1": "state per time",
    "work": "state, work space", "pivots": "count", "atol": "state", "rtol": "none",
    "theta": "none", "s": "none", "anorm": "matrix",
}
SIZES = {"dfdy": "$n * $n", "z": "3 * $n", "d": "($order + 1) * $n"}


@dataclass(frozen=True)
class Param:
    """One C parameter."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function."""

    ret: str
    name: str
    params: tuple[Param, ...]


@dataclass(frozen=True)
class Callback:
    """One C callback type."""

    ret: str
    name: str
    params: tuple[Param, ...]


def split_param(text: str) -> Param:
    """Split a C parameter into its type and its name."""
    m = re.match(r"^(.*?)(\w+)$", text.strip())
    if m is None:
        message = f"bad parameter: {text}"
        raise ValueError(message)
    return Param(" ".join(m.group(1).replace("*", " * ").split()), m.group(2))


def split_params(text: str) -> tuple[Param, ...]:
    """Split a C parameter list."""
    if text.strip() in ("", "void"):
        return ()
    return tuple(split_param(p) for p in text.split(","))


def read_header() -> tuple[list[str], list[Func], list[Callback], list[tuple[str, int]]]:
    """Read the declaration lines, the functions, the callbacks and the method codes."""
    lines: list[str] = []
    funcs: list[Func] = []
    calls: list[Callback] = []
    codes: list[tuple[str, int]] = []
    for raw in HEADER.read_text().splitlines():
        line = re.sub(r"/\*.*?\*/", "", raw).strip()
        mc = re.match(r"#define RM_ODE_METHOD_(\w+) (\d+)", raw)
        if mc:
            codes.append((mc.group(1), int(mc.group(2))))
        mf = re.match(r"^(int32_t|const char \*)\s*(rm_ode_\w+)\((.*)\);$", line)
        mt = re.match(r"^typedef (\w+) \(\*(\w+)\)\((.*)\);$", line)
        if mf:
            funcs.append(Func(mf.group(1).strip(), mf.group(2), split_params(mf.group(3))))
        elif mt:
            calls.append(Callback(mt.group(1), mt.group(2), split_params(mt.group(3))))
        if mf or line.startswith("typedef "):
            lines.append(line)
    return lines, funcs, calls, codes


def camel(name: str) -> str:
    """Return the PHP method name of a C function name."""
    parts = name.removeprefix("rm_ode_").split("_")
    return parts[0] + "".join(p.capitalize() for p in parts[1:])


def is_array(param: Param) -> bool:
    """Say whether a parameter is a pointer to a run of numbers."""
    return param.ctype.removeprefix("const ").removesuffix(" *") in ELEMENTS and (
        param.ctype.endswith("*")
    )


def element(param: Param) -> str:
    """Return the C element type of an array parameter."""
    return param.ctype.removeprefix("const ").removesuffix(" *")


def php_type(ctype: str) -> str:
    """Return the PHP type of a C scalar."""
    return SCALARS.get(ctype, "mixed")


def struct_name(param: Param) -> str:
    """Return the struct name behind a pointer parameter, or an empty string."""
    m = re.match(r"^(?:const )?(rm_ode_\w+) \*$", param.ctype)
    return m.group(1) if m else ""


def php_class(struct: str) -> str:
    """Return the PHP class that stands for a C struct."""
    if struct.startswith("rm_ode_options"):
        return "Options"
    if struct.startswith("rm_ode_event"):
        return "Event"
    if struct.startswith("rm_ode_accepted"):
        return "Accepted"
    return "Stats"


def scalar_c(struct: str) -> str:
    """Return the element type of a struct: float for the f32 forms."""
    return "float" if struct.endswith("_f32") else "double"


@dataclass
class Plan:
    """The pieces of one generated method."""

    args: list[str]
    cargs: list[str]
    pre: list[str]
    post: list[str]
    result: str = ""
    rtype: str = "void"


def plan_param(p: Param, names: set[str], calls: dict[str, Callback], plan: Plan) -> None:
    """Add the pieces of one parameter to the plan."""
    n = p.name
    struct = struct_name(p)
    base = n[:-4] if n.endswith("_len") else ""
    if n == "detail":
        plan.cargs.append("\\FFI::addr($detail)")
    elif n == "ctx":
        plan.cargs.append("null")
    elif base in names:
        plan.cargs.append(f"count(${base})")
    elif p.ctype in calls:
        plan.args.append(f"callable ${n}")
        plan.pre.append(f"$c_{n} = Callbacks::{p.ctype}(${n}, $trap);")
        plan.cargs.append(f"$c_{n}")
    elif struct:
        plan_struct(p, plan)
    elif is_array(p):
        plan_array(p, plan, scalar=n == "out" and "out_len" not in names)
    else:
        plan.args.append(f"{php_type(p.ctype)} ${n}")
        plan.cargs.append(f"${n}")


def plan_struct(p: Param, plan: Plan) -> None:
    """Add a struct pointer parameter to the plan."""
    struct = struct_name(p)
    cls = php_class(struct)
    n = p.name
    elem = scalar_c(struct)
    if p.ctype.startswith("const "):
        plan.args.append(f"{cls} ${n}")
        plan.pre.append(f"$c_{n} = Marshal::{cls.lower()}($c, '{struct}', '{elem}', ${n}, $keep);")
        plan.cargs.append(f"$c_{n}")
        return
    plan.pre.append(f"$c_{n} = $c->new('{struct}');")
    plan.cargs.append(f"\\FFI::addr($c_{n})")
    plan.rtype = cls
    plan.result = f"Marshal::{cls.lower()}Of($c_{n})"


def plan_array(p: Param, plan: Plan, *, scalar: bool) -> None:
    """Add an array or scalar-out pointer parameter to the plan."""
    n = p.name
    elem = element(p)
    const = p.ctype.startswith("const ")
    if scalar and not const:
        plan.pre.append(f"$c_{n} = $c->new('{elem}[1]');")
        plan.cargs.append(f"$c_{n}")
        plan.rtype = php_type(elem)
        plan.result = f"({plan.rtype}) $c_{n}[0]"
        return
    plan.args.append(f"array {'' if const else '&'}${n}")
    plan.pre.append(f"$c_{n} = Marshal::toC($c, '{elem}', ${n});")
    plan.cargs.append(f"$c_{n}")
    if not const:
        plan.post.append(f"${n} = Marshal::fromC($c_{n}, count(${n}));")


def make_plan(f: Func, calls: dict[str, Callback]) -> Plan:
    """Build the plan of one function."""
    plan = Plan([], [], [], [])
    names = {p.name for p in f.params}
    for p in f.params:
        plan_param(p, names, calls, plan)
    if not any(p.name == "detail" for p in f.params):
        plan.rtype = "string" if f.ret.startswith("const char") else "int"
    return plan


def emit_method(f: Func, calls: dict[str, Callback]) -> list[str]:
    """Write the PHP method of one C function."""
    plan = make_plan(f, calls)
    has_detail = any(p.name == "detail" for p in f.params)
    name = camel(f.name)
    head = f"    public static function {name}({', '.join(plan.args)}): {plan.rtype}"
    out = [f"    /** Call {f.name}. */", head, "    {", "        $c = Library::ffi();"]
    if has_detail:
        out += ["        $trap = new Trap();", "        $keep = [];",
                "        $detail = $c->new('rm_ode_error_detail');"]
    out += [f"        {x}" for x in plan.pre]
    call = f"$c->{f.name}({', '.join(plan.cargs)})"
    if not has_detail:
        value = f"({plan.rtype}) {call}"
        out += [f"        return {value};", "    }", ""]
        return out
    out += [f"        $status = {call};", "        Marshal::check($status, $detail, $trap);"]
    out += [f"        {x}" for x in plan.post]
    if plan.result:
        out.append(f"        return {plan.result};")
    out += ["    }", ""]
    return out


def emit_callback(cb: Callback) -> list[str]:
    """Write the closure builder of one C callback type."""
    sizes = {p.name for p in cb.params}
    uses = []
    body = []
    accepted = any(struct_name(p).startswith("rm_ode_accepted") for p in cb.params)
    params = [f"${p.name}" for p in cb.params]
    for p in cb.params:
        if p.name in ("ctx", "n") or not is_array(p):
            continue
        size = SIZES.get(p.name, "$n") if p.name in sizes else "$n"
        if p.ctype.startswith("const "):
            body.append(f"            $a_{p.name} = Marshal::fromC(${p.name}, {size});")
        else:
            body.append(f"            $a_{p.name} = array_fill(0, {size}, 0.0);")
        uses.append(p)
    if accepted:
        step = next(p.name for p in cb.params if struct_name(p))
        body.append(f"            $a_{step} = Marshal::acceptedOf(${step});")
        args = f"$a_{step}"
    else:
        args = ", ".join(callback_args(cb))
    zero = {"void": "return;", "int32_t": "return 1;"}.get(cb.ret, "return 0.0;")
    call = {"void": f"$f({args});", "int32_t": f"$r = $f({args});",
            }.get(cb.ret, f"$r = $f({args});")
    give = {"void": "", "int32_t": "return $r ? 1 : 0;"}.get(cb.ret, "return (float) $r;")
    out = [f"    public static function {cb.name}(callable $f, Trap $trap): \\Closure", "    {",
           f"        return static function ({', '.join(params)}) use ($f, $trap) {{",
           f"            if ($trap->failed()) {{ {zero} }}", "            try {"]
    out += [*body, f"            {call}"]
    out += [f"            Marshal::intoC(${p.name}, $a_{p.name}, {SIZES.get(p.name, '$n')});"
            for p in uses if not p.ctype.startswith("const ")]
    out += [f"            {give}" if give else "            return;"]
    out += ["            } catch (\\Throwable $e) {", "                $trap->set($e);",
            f"                {zero}", "            }", "        };", "    }", ""]
    return out


def callback_args(cb: Callback) -> list[str]:
    """Return the PHP arguments that a user callback gets."""
    out = []
    for p in cb.params:
        if p.name in ("ctx", "n"):
            continue
        out.append(f"$a_{p.name}" if is_array(p) else f"${p.name}")
    return out


def render_ode(funcs: list[Func], calls: dict[str, Callback], codes: list[tuple[str, int]]) -> str:
    """Return the text of php/src/Ode.php."""
    out = ["<?php", BANNER, "", "declare(strict_types=1);", "", "namespace RiceMath\\Ode;", "",
           "/** The functions of the C library, one static method each. */",
           "final class Ode", "{"]
    out += [f"    public const {n} = {v};" for n, v in codes] + [""]
    for f in funcs:
        out += emit_method(f, calls)
    out[-1:] = ["}", ""]
    return "\n".join(out)


def render_callbacks(calls: list[Callback]) -> str:
    """Return the text of php/src/Callbacks.php."""
    out = ["<?php", BANNER, "", "declare(strict_types=1);", "", "namespace RiceMath\\Ode;", "",
           "/** Closures that give PHP callables to the C library. */",
           "final class Callbacks", "{"]
    for cb in calls:
        out += emit_callback(cb)
    out[-1:] = ["}", ""]
    return "\n".join(out)


def describe(p: Param) -> str:
    """Describe one input of the page table with its unit."""
    unit = UNITS.get(p.name)
    if unit is None and p.ctype.startswith("rm_ode_") and "*" not in p.ctype:
        return f"`{p.name}` (callback)"
    if unit is None and p.ctype.startswith(("const rm_ode_", "rm_ode_")):
        return f"`{p.name}` (see Values and callbacks)"
    if unit is None:
        unit = "count" if p.ctype in ("size_t", "uint32_t") else "none"
    return f"`{p.name}` ({unit})"


def table_row(f: Func, plan: Plan) -> str:
    """Write the page table line of one function."""
    names = {p.name for p in f.params}
    shown = [
        p for p in f.params
        if p.name not in ("detail", "ctx")
        and not (p.name == "out" and plan.result)
        and not (p.name.endswith("_len") and p.name[:-4] in names)
    ]
    inputs = ", ".join(describe(p) for p in shown) or "none"
    result = {"void": "no value; array arguments change", "Stats": "`Stats` (counts, no unit)",
              "Event": "`Event` (time in your time unit, found flag, `Stats`)",
              "Options": "`Options` (tolerances)", "string": "text", "int": "count (no unit)",
              "float": "number (unit of the quantity)"}.get(plan.rtype, plan.rtype)
    return f"| `{camel(f.name)}` | {inputs} | {result} |"


def render_table(funcs: list[Func], calls: dict[str, Callback]) -> str:
    """Write the function table: the float form shares the line of the double form."""
    byname = {f.name: f for f in funcs}
    lines = ["| Function (and float form) | Inputs, with units | Result, with unit |",
             "|---|---|---|"]
    for f in funcs:
        if f.name.endswith("_f32") and f.name.removesuffix("_f32") in byname:
            continue
        row = table_row(f, make_plan(f, calls))
        twin = byname.get(f.name + "_f32")
        if twin:
            old, new = camel(f.name), f"{camel(f.name)}`, `{camel(twin.name)}"
            row = row.replace(f"| `{old}` |", f"| `{new}` |", 1)
        lines.append(row)
    return "\n".join(lines)


def render_sections(funcs: list[Func]) -> str:
    """Write one section for each function of the crate that the C library has."""
    pages = importlib.import_module("check_pages")
    have = {f.name for f in funcs}
    crate = pages.crate_functions((ROOT / "src/lib.rs").read_text())
    ref = pages.plain_map((ROOT / "docs/pages/functions.md").read_text(), crate)
    out: list[str] = []
    missing: list[str] = []
    for name in sorted(crate):
        words = ref.get(pages.norm(name))
        if f"rm_ode_{name}" not in have or not words:
            missing.append(name)
            continue
        php = camel("rm_ode_" + name)
        out += [f"### {php}", "", f"**In plain words:** {words}", "",
                f"The PHP call is `Ode::{php}`; the float form has the end `F32`.", ""]
    if missing:
        out.append("Not in this language: " + ", ".join(missing))
        out.append("")
    return "\n".join(out)


def replace_block(text: str, tag: str, body: str) -> str:
    """Replace the text between the two marker comments of a tag."""
    begin, end = f"<!-- {tag}:begin -->", f"<!-- {tag}:end -->"
    head, rest = text.split(begin, 1)
    tail = rest.split(end, 1)[1]
    return f"{head}{begin}\n{body.rstrip()}\n{end}{tail}"


def outputs() -> dict[Path, str]:
    """Return every generated file with its text."""
    lines, funcs, cbs, codes = read_header()
    calls = {c.name: c for c in cbs}
    page = PAGE.read_text()
    page = replace_block(page, "functions", render_table(funcs, calls))
    page = replace_block(page, "sections", render_sections(funcs))
    return {
        ROOT / "php/src/declarations.h": "\n".join([BANNER_C, *lines]) + "\n",
        ROOT / "php/src/Ode.php": render_ode(funcs, calls, codes),
        ROOT / "php/src/Callbacks.php": render_callbacks(cbs),
        PAGE: page,
    }


def main() -> int:
    """Write the files, or with --check compare them."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    files = outputs()
    if "--check" in sys.argv:
        stale = [str(p.relative_to(ROOT)) for p, t in files.items() if p.read_text() != t]
        for name in stale:
            sys.stderr.write(f"gen_php: {name} is not up to date; run tools/gen_php.py\n")
        return 1 if stale else 0
    for path, text in files.items():
        path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
