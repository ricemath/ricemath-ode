"""Write the Swift wrapper files and the function table of swift/README.md.

Run as ``python3 -I tools/gen_swift.py``. With ``--check`` nothing is written and the exit
code is 1 when a committed file differs from the generated text. Standard library only.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER_FILE = ROOT / "capi/include/ricemath_ode.h"
OUT_DIR = ROOT / "swift/Sources/RiceMathOde"
TEMPLATES = ROOT / "swift/templates"
TEST_DIR = ROOT / "swift/tests/RiceMathOdeTests"
PAGE = ROOT / "swift/README.md"
TSV = ROOT / "swift/not-in-this-package.tsv"
FUNCTIONS = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- generated: begin functions -->"
END = "<!-- generated: end functions -->"
BANNER = "// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_ode.h."

TYPEDEF = re.compile(r"^typedef (\w+) \(\*(\w+)\)\((.*)\);$")
FUNC = re.compile(r"^(int32_t|const char \*) ?(rm_ode_\w+)\((.*)\);$")
DEFINE = re.compile(r"^#define RM_ODE_(\w+) (\d+)")
PARAM = re.compile(r"^(const )?(\w+)\s*(\*?)\s*(\w+)$")
PLAIN = re.compile(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", re.DOTALL)
SCALAR = {"double": "Double", "float": "Float", "size_t": "Int", "uint32_t": "UInt32",
          "int32_t": "Int32", "uint8_t": "UInt8"}
STRUCT = {"rm_ode_options": "OdeOptions", "rm_ode_options_f32": "OdeOptionsFloat",
          "rm_ode_stats": "OdeStats", "rm_ode_event": "OdeEvent",
          "rm_ode_event_f32": "OdeEventFloat", "rm_ode_accepted": "OdeAccepted",
          "rm_ode_accepted_f32": "OdeAcceptedFloat"}
SIZE_SOURCES = ("y", "err", "err5", "y0")
TIME = {"t", "t0", "t1", "h", "tOut", "theta", "s"}
STATE = {"y", "y0", "y1", "yp", "yOut", "f0", "hist"}


@dataclass
class Param:
    """One parameter of a C function or callback type."""

    name: str
    base: str
    ptr: bool
    const: bool

    @property
    def label(self) -> str:
        """Return the Swift name of the parameter."""
        return camel(self.name)


@dataclass
class CFunc:
    """One function of the C header."""

    name: str
    ret: str
    params: list[Param]
    group: str = ""


@dataclass
class Plan:
    """The pieces of one generated Swift function."""

    decls: list[str] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    opens: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    ret: str = "Void"
    result: str = ""
    box: list[str] = field(default_factory=list)


def camel(snake: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *rest = snake.split("_")
    return head + "".join(w[:1].upper() + w[1:] for w in rest)


def upper_camel(snake: str) -> str:
    """Return the UpperCamelCase form of a snake_case name."""
    return "".join(w[:1].upper() + w[1:] for w in snake.lower().split("_"))


def parse_params(text: str) -> list[Param]:
    """Return the parameters of a C parameter list."""
    out: list[Param] = []
    for part in (p.strip() for p in text.split(",")):
        if part in ("", "void"):
            continue
        match = PARAM.match(part)
        if match is None:
            message = f"cannot read the parameter: {part}"
            raise ValueError(message)
        out.append(Param(match.group(4), match.group(2), bool(match.group(3)),
                         bool(match.group(1))))
    return out


def read_header(text: str) -> tuple[dict[str, CFunc], list[CFunc], list[tuple[str, str]]]:
    """Return the callback typedefs, the functions and the (name, value) defines."""
    typedefs: dict[str, CFunc] = {}
    funcs: list[CFunc] = []
    defines: list[tuple[str, str]] = []
    for line in text.splitlines():
        define = DEFINE.match(line)
        if define:
            defines.append((define.group(1), define.group(2)))
        tdef = TYPEDEF.match(line)
        if tdef:
            params = parse_params(tdef.group(3))
            typedefs[tdef.group(2)] = CFunc(tdef.group(2), tdef.group(1), params)
        func = FUNC.match(line)
        if func:
            funcs.append(CFunc(func.group(2), func.group(1).strip(), parse_params(func.group(3))))
    return typedefs, funcs, defines


def is_f32(name: str) -> bool:
    """Return True when a C name is the float form."""
    return name.endswith("_f32")


def elem(p: Param) -> str:
    """Return the Swift element type of a scalar or pointer parameter."""
    return SCALAR.get(p.base, p.base)


def callback_kind(typedef: str) -> str:
    """Return the box field name of a callback typedef."""
    name = typedef.removeprefix("rm_ode_")
    return name.replace("_f32", "F32") if name.endswith("_f32") else name


def buffer_len(typedef: str, p: Param) -> str:
    """Return the length expression of a pointer argument of a callback."""
    if p.name == "dfdy" or (p.name == "out" and "dae_jacobian" in typedef):
        return "n * n"
    if p.name == "z":
        return "3 * n"
    return "n"


def closure_params(td: CFunc) -> list[Param]:
    """Return the callback parameters that the Swift closure sees."""
    return [p for p in td.params if p.name not in ("n", "ctx")]


def closure_type(td: CFunc) -> str:
    """Return the Swift closure type of a callback typedef."""
    parts = []
    for p in closure_params(td):
        if p.base in STRUCT:
            parts.append(STRUCT[p.base])
        elif p.ptr:
            kind = "UnsafeBufferPointer" if p.const else "UnsafeMutableBufferPointer"
            parts.append(f"{kind}<{elem(p)}>")
        else:
            parts.append(SCALAR[p.base])
    ret = {"void": "Void", "int32_t": "Bool"}.get(td.ret, SCALAR.get(td.ret, "Void"))
    return f"({', '.join(parts)}) -> {ret}"


def c_type(p: Param) -> str:
    """Return the Swift type that the C importer gives to a callback parameter."""
    if p.base in STRUCT or p.base.startswith("rm_ode_"):
        return f"UnsafePointer<{p.base}>?"
    if p.base == "void":
        return "UnsafeMutableRawPointer?"
    inner = SCALAR[p.base]
    if p.ptr:
        return f"UnsafePointer<{inner}>?" if p.const else f"UnsafeMutablePointer<{inner}>?"
    return inner


def thunk(td: CFunc) -> list[str]:
    """Return the Swift lines of the C entry function for one callback typedef."""
    kind = callback_kind(td.name)
    sig = ", ".join(f"_ {p.name}: {c_type(p)}" for p in td.params)
    ret = {"void": "", "int32_t": " -> Int32"}.get(td.ret, f" -> {SCALAR.get(td.ret, '')}")
    args = []
    setup = []
    for p in closure_params(td):
        if p.base in STRUCT:
            args.append(f"{STRUCT[p.base]}({p.name}!.pointee)")
        elif p.ptr:
            size = buffer_len(td.name, p)
            if p.const:
                args.append(f"UnsafeBufferPointer(start: {p.name}, count: {size})")
            else:
                setup.append(f"let {p.name}Buffer = UnsafeMutableBufferPointer("
                             f"start: {p.name}, count: {size})")
                setup.append(f"{p.name}Buffer.update(repeating: 0)")
                args.append(f"{p.name}Buffer")
        else:
            args.append(p.name)
    call = f"box.{kind}!({', '.join(args)})"
    if td.ret == "int32_t":
        call = f"{call} ? 1 : 0"
    keyword = "return " if td.ret != "void" else ""
    return [
        f"func thunk_{kind}({sig}){ret} {{",
        "    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()",
        *(f"    {line}" for line in setup),
        f"    {keyword}{call}",
        "}",
        "",
    ]


def render_callbacks(typedefs: dict[str, CFunc]) -> str:
    """Return the text of Callbacks.swift."""
    lines = [BANNER, "", "import CRiceMathOde", "",
             "/// Holds the closures of one call. The C library gets it as the `ctx` pointer.",
             "final class CallbackBox {"]
    lines.extend(f"    var {callback_kind(n)}: (({closure_type(t)}))?"
                 for n, t in typedefs.items())
    lines.extend(["}", ""])
    for td in typedefs.values():
        lines.extend(thunk(td))
    return "\n".join(lines)


def swift_name(cname: str) -> str:
    """Return the Swift name of a C function name."""
    return camel(cname.removeprefix("rm_ode_").removesuffix("_f32"))


def len_partner(p: Param, func: CFunc) -> bool:
    """Return True when a pointer parameter has a name_len partner."""
    return any(q.name == f"{p.name}_len" for q in func.params)


def size_source(func: CFunc) -> str | None:
    """Return the array parameter that gives n, or None when n is explicit."""
    names = {p.name for p in func.params}
    if "n" not in names:
        return None
    for src in SIZE_SOURCES:
        if src in names:
            return src
    return None


def plan(func: CFunc, typedefs: dict[str, CFunc]) -> Plan:
    """Build the Swift pieces of one wrapper."""
    pl = Plan()
    src = size_source(func)
    names = {p.name: p for p in func.params}
    for p in func.params:
        add_param(pl, func, p, (src, names), typedefs)
    if func.ret == "const char *":
        pl.ret = "String"
    elif func.ret == "int32_t" and "detail" not in names:
        pl.ret = "Int32"
    return pl


def add_param(pl: Plan, func: CFunc, p: Param, ctx: tuple[str | None, dict[str, Param]],
              typedefs: dict[str, CFunc]) -> None:
    """Add the declaration, the setup and the C argument of one parameter."""
    src, names = ctx
    t32 = is_f32(func.name)
    if p.name == "detail":
        pl.args.append("&detail")
    elif p.name == "ctx":
        pl.args.append("ctxPointer")
    elif p.base in typedefs:
        pl.decls.append(f"{p.label}: @escaping {closure_type(typedefs[p.base])}")
        pl.box.append(f"box.{callback_kind(p.base)} = {p.label}")
        pl.args.append(f"thunk_{callback_kind(p.base)}")
    elif p.name == "n" and src:
        pl.args.append(f"{src}_p.count")
    elif p.name.endswith("_len") and p.name[:-4] in names:
        pl.args.append(f"{camel(p.name[:-4])}_p.count")
    else:
        add_value(pl, func, p, (src, t32))


def add_value(pl: Plan, func: CFunc, p: Param, ctx: tuple[str | None, bool]) -> None:
    """Add a struct, an output, an array or a scalar parameter."""
    src, t32 = ctx
    if p.base in ("rm_ode_accepted", "rm_ode_accepted_f32"):
        add_accepted(pl, p, t32=t32)
    elif p.base in STRUCT and p.name == "out":
        pl.pre.append(f"var out_c = {p.base}()")
        pl.args.append("&out_c")
        pl.ret = STRUCT[p.base]
        pl.result = f"{STRUCT[p.base]}(out_c)"
    elif p.base in STRUCT:
        pl.decls.append(f"{p.label}: {STRUCT[p.base]}")
        pl.pre.append(f"var {p.label}_c = {p.label}.c")
        pl.args.append(f"&{p.label}_c")
    elif p.ptr and p.name == "out" and not len_partner(p, func):
        zero = "0"
        pl.pre.append(f"var out_c: {elem(p)} = {zero}")
        pl.args.append("&out_c")
        pl.ret = elem(p)
        pl.result = "out_c"
    elif p.ptr:
        add_array(pl, func, p, src)
    elif p.base == "int32_t" and p.name == "method":
        pl.decls.append("method: OdeMethod")
        pl.args.append("method.rawValue")
    else:
        pl.decls.append(f"{p.label}: {SCALAR[p.base]}")
        pl.args.append(p.label)


def add_accepted(pl: Plan, p: Param, *, t32: bool) -> None:
    """Add the step record of the Hermite call: four arrays and a C struct."""
    kind = "OdeAcceptedFloat" if t32 else "OdeAccepted"
    pl.decls.append(f"{p.label}: {kind}")
    for key in ("y0", "y1", "f0", "f1"):
        pl.opens.append(f"{p.label}.{key}.withUnsafeBufferPointer {{ {key}_s -> Int32 in")
    ctype = p.base
    pl.opens.append(
        f"var step_c = {ctype}(t0: {p.label}.t0, t1: {p.label}.t1, y0: y0_s.baseAddress, "
        f"y1: y1_s.baseAddress, f0: f0_s.baseAddress, f1: f1_s.baseAddress, "
        f"n: {p.label}.y0.count)")
    pl.args.append("&step_c")


def add_array(pl: Plan, func: CFunc, p: Param, src: str | None) -> None:
    """Add an array parameter that the caller owns."""
    label = p.label
    kind = "" if p.const else "inout "
    pl.decls.append(f"{label}: {kind}[{elem(p)}]")
    if p.const:
        pl.opens.append(f"{label}.withUnsafeBufferPointer {{ {label}_p -> Int32 in")
    else:
        pl.opens.append(f"{label}.withUnsafeMutableBufferPointer {{ {label}_p -> Int32 in")
    pl.args.append(f"{label}_p.baseAddress")
    if src and not len_partner(p, func) and p.name != src:
        short = f'OdeError.shortArray("{p.name}")'
        pl.pre.append(f"guard {label}.count >= {src}.count else {{ throw {short} }}")


def render_function(func: CFunc, typedefs: dict[str, CFunc], swift: str) -> list[str]:
    """Return the Swift lines of one wrapper function."""
    pl = plan(func, typedefs)
    throws = any(p.name == "detail" for p in func.params)
    ret = pl.ret
    head = f"    public static func {swift}({', '.join(pl.decls)})"
    head += " throws" if throws else ""
    head += f" -> {ret} {{" if ret != "Void" else " {"
    lines = ["    /// Calls the C function `" + func.name + "`.", head]
    lines.extend(f"        {x}" for x in pl.pre if x)
    if any(p.name == "ctx" for p in func.params):
        lines.append("        let box = CallbackBox()")
        lines.extend(f"        {x}" for x in pl.box)
        lines.append("        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()")
    if throws:
        lines.append("        var detail = rm_ode_error_detail()")
    call = f"{func.name}({', '.join(pl.args)})"
    lines.extend(nest(pl.opens, call, has_code=throws or ret == "Int32"))
    if throws:
        lines.append("        try odeCheck(rc, &detail)")
    if pl.result:
        lines.append(f"        return {pl.result}")
    elif ret == "String":
        lines.append("        return String(cString: text!)")
    elif ret == "Int32" and not throws:
        lines.append("        return rc")
    lines.extend(["    }", ""])
    return lines


def nest(opens: list[str], call: str, *, has_code: bool) -> list[str]:
    """Return the lines that open the buffers, make the call and close the buffers."""
    closers = sum(1 for o in opens if o.endswith("in"))
    var = "rc" if has_code else "text"
    if not opens:
        return [f"        let {var} = {call}"]
    body = [f"        let {var}: {'Int32' if has_code else 'UnsafePointer<CChar>'} = {opens[0]}"]
    depth = 3
    prev = opens[0]
    for o in opens[1:]:
        lead = "return " if o.endswith("in") and not prev.endswith("in") else ""
        body.append("    " * depth + lead + o)
        depth += 1 if o.endswith("in") else 0
        prev = o
    body.append("    " * depth + ("return " if closers else "") + call)
    body.extend("    " * (level + 2) + "}" for level in range(closers - 1, -1, -1))
    return body


def method_cases(defines: list[tuple[str, str]]) -> list[tuple[str, str]]:
    """Return the (case name, value) pairs of the integration methods."""
    return [(camel(n.removeprefix("METHOD_").lower()), v) for n, v in defines
            if n.startswith("METHOD_")]


def kind_cases(defines: list[tuple[str, str]]) -> list[tuple[str, str]]:
    """Return the (case name, value) pairs of the error kinds."""
    skip = ("METHOD_", "DETAIL_")
    return [(camel(n.lower()), v) for n, v in defines if not n.startswith(skip)]


def render_types(defines: list[tuple[str, str]]) -> str:
    """Return the text of Types.swift."""
    text = (TEMPLATES / "types.swift.tmpl").read_text()
    kinds = "\n".join(f"    case {n} = {v}" for n, v in kind_cases(defines))
    methods = "\n".join(f"    case {n} = {v}" for n, v in method_cases(defines))
    return text.replace("@BANNER@", BANNER).replace("@KINDS@", kinds).replace("@METHODS@", methods)


def collide(funcs: list[CFunc], typedefs: dict[str, CFunc]) -> set[str]:
    """Return the C names of float forms whose Swift inputs equal those of the double form."""
    shapes: dict[str, list[tuple[str, str]]] = {}
    for f in funcs:
        shape = str(plan(f, typedefs).decls)
        shapes.setdefault(swift_name(f.name), []).append((f.name, shape))
    out: set[str] = set()
    for items in shapes.values():
        for name, shape in items:
            if is_f32(name) and sum(1 for _, s in items if s == shape) > 1:
                out.add(name)
    return out


def swift_names(funcs: list[CFunc], typedefs: dict[str, CFunc]) -> dict[str, str]:
    """Map each C function name to its Swift name."""
    bad = collide(funcs, typedefs)
    return {f.name: swift_name(f.name) + ("Float" if f.name in bad else "") for f in funcs}


def tsv_rows() -> list[tuple[str, str]]:
    """Return the (function, reason) lines of the not-in-this-package file."""
    rows = []
    for line in TSV.read_text().splitlines():
        if line.strip():
            name, reason = line.split("\t", 1)
            rows.append((name, reason))
    return rows


def render_functions(funcs: list[CFunc], typedefs: dict[str, CFunc]) -> str:
    """Return the text of Functions.swift."""
    skip = {n for n, _ in tsv_rows()}
    names = swift_names(funcs, typedefs)
    lines = [BANNER, "", "import CRiceMathOde", "", "extension Ode {"]
    for func in funcs:
        if func.name not in skip:
            lines.extend(render_function(func, typedefs, names[func.name]))
    lines.append("}")
    return "\n".join(lines) + "\n"


def unit_of(name: str) -> str:
    """Return the unit text of an input name."""
    if name in TIME:
        return " (time unit of the problem)"
    if name in STATE:
        return " (unit of the state)"
    return ""


def result_text(func: CFunc, typedefs: dict[str, CFunc]) -> str:
    """Return the result column text."""
    pl = plan(func, typedefs)
    if pl.ret in STRUCT.values():
        return f"{pl.ret} (counts or values, see the type)"
    if pl.ret in ("Double", "Float"):
        return "number (no unit)" if "norm" in func.name else "number (unit of the state)"
    if pl.ret == "Void":
        return "no value (arrays change)"
    return f"{pl.ret} (count or text, no unit)"


def table_rows(funcs: list[CFunc], typedefs: dict[str, CFunc]) -> list[str]:
    """Return one table line for each function name, float and double forms together."""
    skip = {n for n, _ in tsv_rows()}
    groups: dict[str, list[CFunc]] = {}
    for f in funcs:
        if f.name not in skip:
            groups.setdefault(swift_name(f.name), []).append(f)
    rows = []
    for key in sorted(groups):
        first = groups[key][0]
        pl = plan(first, typedefs)
        shown = [d.split(":")[0] for d in pl.decls]
        args = ", ".join(f"`{d}`{unit_of(d)}" for d in shown) or "none"
        forms = "double and float" if len(groups[key]) > 1 else "one form"
        rows.append(f"| `{key}` | {args} | {result_text(first, typedefs)}; {forms} |")
    return rows


def plain_words(text: str) -> dict[str, str]:
    """Map each function name of functions.md (no underscore, lowercase) to its paragraph."""
    out: dict[str, str] = {}
    parts = re.split(r"^### (.+)$", text, flags=re.MULTILINE)
    for head, body in zip(parts[1::2], parts[2::2], strict=False):
        found = PLAIN.search(body)
        if found:
            for word in re.findall(r"[a-z][a-z0-9_]*", head):
                out[word.replace("_", "")] = " ".join(found.group(1).split())
    return out


def sections(funcs: list[CFunc]) -> list[str]:
    """Return the page sections with the plain words of functions.md."""
    plain = plain_words(FUNCTIONS.read_text())
    skip = {n for n, _ in tsv_rows()}
    keys = sorted({swift_name(f.name) for f in funcs if f.name not in skip})
    lines: list[str] = []
    for key in keys:
        if key.lower() in plain:
            lines.extend([f"### {key}", "", f"**In plain words:** {plain[key.lower()]}", ""])
    have = {k.lower() for k in keys}
    left = sorted(w for w in plain if w not in have)
    return [*lines, "Not in this language: " + ", ".join(left), ""]


def render_region(funcs: list[CFunc], typedefs: dict[str, CFunc]) -> str:
    """Return the text between the two marker comments of the page."""
    lines = ["", "| Function | Inputs | Result and forms |", "| --- | --- | --- |"]
    lines.extend(table_rows(funcs, typedefs))
    lines.extend(["", "### Not in this package", "", "| C function | Reason |", "| --- | --- |"])
    lines.extend(f"| `{n}` | {r} |" for n, r in tsv_rows())
    lines.extend(["", *sections(funcs)])
    return "\n".join(lines)


def splice(page: str, region: str) -> str:
    """Return the page text with the generated region between the markers."""
    head, rest = page.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return f"{head}{BEGIN}\n{region}\n{END}{tail}"


def render_tests() -> dict[Path, str]:
    """Return the replay test files, one for each precision, from the template."""
    template = (TEMPLATES / "replay.swift.tmpl").read_text()
    out: dict[Path, str] = {}
    kinds = (("Double", "Double", "f64", "", "OdeOptions", "OdeAccepted"),
             ("Float", "Float", "f32", "Float", "OdeOptionsFloat", "OdeAcceptedFloat"))
    for suffix, scalar, tag, fsuffix, opts, acc in kinds:
        text = template.replace("@BANNER@", BANNER).replace("@SUFFIX@", suffix)
        for key, value in (("@T@", scalar), ("@TAG@", tag), ("@FS@", fsuffix),
                           ("@OPTS@", opts), ("@ACC@", acc)):
            text = text.replace(key, value)
        out[TEST_DIR / f"Replay{suffix}Tests.swift"] = text
    return out


def main(argv: list[str]) -> int:
    """Write the generated files, or check them with --check."""
    typedefs, funcs, defines = read_header(HEADER_FILE.read_text())
    wanted = {
        OUT_DIR / "Types.swift": render_types(defines),
        OUT_DIR / "Callbacks.swift": render_callbacks(typedefs),
        OUT_DIR / "Functions.swift": render_functions(funcs, typedefs),
    }
    if (TEMPLATES / "replay.swift.tmpl").is_file():
        wanted.update(render_tests())
    if PAGE.read_text().count(BEGIN) == 1:
        wanted[PAGE] = splice(PAGE.read_text(), render_region(funcs, typedefs))
    bad = [p for p, text in wanted.items() if not p.is_file() or p.read_text() != text]
    if "--check" in argv:
        for path in bad:
            sys.stderr.write(f"differs from the generator: {path.relative_to(ROOT)}\n")
        return 1 if bad else 0
    for path in bad:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(wanted[path])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
