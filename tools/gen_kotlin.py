"""Write the Kotlin wrapper and the function table of kotlin/README.md (standard library only).

Run as ``python3 -I tools/gen_kotlin.py``. With ``--check`` nothing is written and the exit
code is 1 when a committed file differs from the generated text.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/ode/Ode.java"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/ode/kotlin/Ode.kt"
PAGE = ROOT / "kotlin/README.md"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
FUNCTIONS = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- generated: begin functions -->"
END = "<!-- generated: end functions -->"
HEADER = "// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources."

SIG = re.compile(r"^    public static (\S+) (\w+)\((.*)\) \{$")
CONST = re.compile(r"^    public static final int (\w+) = (\d+);$")
INVOKE = re.compile(r'invoke\("(rm_ode_\w+)"')
PLAIN = re.compile(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", re.DOTALL)
KTYPES = {
    "double": "Double", "float": "Float", "long": "Long", "int": "Int", "boolean": "Boolean",
    "double[]": "DoubleArray", "float[]": "FloatArray", "long[]": "LongArray",
    "boolean[]": "BooleanArray", "String": "String", "void": "Unit",
    "OdeException.Kind": "JavaOdeException.Kind",
}
TIME = {"t", "t0", "t1", "h", "tOut", "theta", "s"}
STATE = {"y", "y0", "y1", "yp", "yOut", "f0", "hist"}


@dataclass
class Method:
    """One public static method of the Java class."""

    ret: str
    name: str
    params: list[tuple[str, str]]
    cnames: list[str] = field(default_factory=list)
    doc: list[str] = field(default_factory=list)


def kotlin_type(java_type: str) -> str:
    """Return the Kotlin type of a Java type name."""
    return KTYPES.get(java_type, java_type)


def parse_params(text: str) -> list[tuple[str, str]]:
    """Return the (name, Java type) pairs of a parameter list."""
    pairs = []
    for part in [p for p in text.split(",") if p.strip()]:
        java_type, name = part.split()
        pairs.append((name, java_type))
    return pairs


def read_java(text: str) -> tuple[list[Method], list[tuple[str, str]]]:
    """Return the public static methods and the integer constants of the Java class."""
    methods: list[Method] = []
    consts: list[tuple[str, str]] = []
    doc: list[str] = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("/**"):
            doc = []
        if stripped.startswith(("*", "/**")) and not stripped.startswith("*/"):
            doc.append(stripped.lstrip("/*").strip())
        const = CONST.match(line)
        if const:
            consts.append((const.group(1), const.group(2)))
        sig = SIG.match(line)
        if sig:
            methods.append(Method(sig.group(1), sig.group(2), parse_params(sig.group(3)), [], doc))
        elif methods and INVOKE.search(line):
            methods[-1].cnames.extend(INVOKE.findall(line))
    return methods, consts


def default_for(method: Method, index: int) -> str:
    """Return the Kotlin default text of a parameter, or an empty string."""
    name, java_type = method.params[index]
    names = [p[0] for p in method.params[:index]]
    if name == "method":
        return " = RK4" if "Fixed" in method.name else " = DOPRI5"
    if java_type == "Options":
        return " = defaultOptions()"
    if java_type == "OptionsFloat":
        return " = defaultOptionsFloat()"
    if name == "n" and "y" in names and java_type == "long":
        return " = y.size.toLong()"
    return ""


def kdoc(method: Method) -> list[str]:
    """Return the KDoc lines of a wrapper."""
    lines = ["/**", f" * Calls `Ode.{method.name}` of the Java package."]
    lines.extend(f" * C function: `{c}`." for c in dict.fromkeys(method.cnames))
    for name, _ in method.params:
        lines.append(f" * @param {name} see the page of this package")
    if method.ret != "void":
        lines.append(" * @return the value that the Java method returns")
    lines.append(" */")
    return lines


def wrapper(method: Method) -> list[str]:
    """Return the Kotlin lines of one wrapper function."""
    params = [
        f"{n}: {kotlin_type(t)}{default_for(method, i)}" for i, (n, t) in enumerate(method.params)
    ]
    call = ", ".join(n for n, _ in method.params)
    ret = kotlin_type(method.ret)
    head = f"fun {method.name}({', '.join(params)}): {ret} ="
    return [*kdoc(method), head, f"    JavaOde.{method.name}({call})", ""]


def render_kotlin(methods: list[Method], consts: list[tuple[str, str]]) -> str:
    """Return the text of the generated Kotlin file."""
    lines = [
        HEADER,
        "// The functions only pass their arguments to the Java package.",
        "",
        "package com.ricemath.ode.kotlin",
        "",
        "import com.ricemath.ode.Ode as JavaOde",
        "import com.ricemath.ode.OdeException as JavaOdeException",
        "",
        "/** The error of a failed call. */",
        "typealias OdeException = JavaOdeException",
    ]
    records = ["Options", "OptionsFloat", "Stats", "Event", "EventFloat", "Accepted",
               "AcceptedFloat", "ErrorDetail", "Rhs", "RhsFloat", "Jac", "JacFloat", "Jacobian",
               "JacobianFloat", "EventFn", "EventFnFloat", "Observer", "ObserverFloat",
               "Residual", "DaeJacobian", "ResidualFloat", "DaeJacobianFloat"]
    for rec in records:
        lines.append(f"/** The Java type `Ode.{rec}`. */")
        lines.append(f"typealias {rec} = JavaOde.{rec}")
    lines.append("")
    for name, value in consts:
        lines.extend([f"/** The method ID {name}. */", f"const val {name}: Int = {value}"])
    lines.append("")
    for method in methods:
        lines.extend(wrapper(method))
    return "\n".join(lines) + "\n"


def base_name(name: str, names: set[str]) -> str:
    """Return the name without a Float suffix when the double form exists."""
    stem = name.removesuffix("Float")
    return stem if stem in names and stem != name else name


def unit_of(name: str) -> str:
    """Return the unit text of an input name."""
    if name in TIME:
        return " (time unit of the problem)"
    if name in STATE:
        return " (unit of the state)"
    return ""


def result_text(method: Method) -> str:
    """Return the result column text."""
    table = {"Stats": "Stats (counts)", "void": "no value (arrays change)",
             "Event": "Event (time, found, Stats)", "EventFloat": "EventFloat (time, found, Stats)"}
    if method.ret in table:
        return table[method.ret]
    if method.ret in ("double", "float"):
        return "number (unit of the state)" if "Norm" not in method.name else "number (no unit)"
    return f"{kotlin_type(method.ret)} (count or text, no unit)"


def table_rows(methods: list[Method]) -> list[str]:
    """Return one table line for each function name, float and double forms together."""
    names = {m.name for m in methods}
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(base_name(method.name, names), []).append(method)
    rows = []
    for key in sorted(groups):
        first = groups[key][0]
        args = ", ".join(f"`{n}`{unit_of(n)}" for n, _ in first.params) or "none"
        forms = "double and float" if len(groups[key]) > 1 else "one form"
        rows.append(f"| `{key}` | {args} | {result_text(first)}; {forms} |")
    return rows


def plain_words(text: str) -> dict[str, str]:
    """Map each function name of functions.md (no underscore, lowercase) to its paragraph."""
    out: dict[str, str] = {}
    parts = re.split(r"^### (.+)$", text, flags=re.MULTILINE)
    for head, body in zip(parts[1::2], parts[2::2], strict=False):
        found = PLAIN.search(body)
        if not found:
            continue
        for word in re.findall(r"[a-z][a-z0-9_]*", head):
            out[word.replace("_", "")] = " ".join(found.group(1).split())
    return out


def tsv_rows() -> list[tuple[str, str]]:
    """Return the (function, reason) lines of the not-in-this-package file."""
    rows = []
    for line in TSV.read_text().splitlines():
        if line.strip():
            name, reason = line.split("\t", 1)
            rows.append((name, reason))
    return rows


def sections(methods: list[Method]) -> list[str]:
    """Return the page sections with the plain words of functions.md."""
    plain = plain_words(FUNCTIONS.read_text())
    names = {m.name for m in methods}
    keys = sorted({base_name(m.name, names) for m in methods})
    lines: list[str] = []
    for key in keys:
        if key.lower() in plain:
            lines.extend([f"### {key}", "", f"**In plain words:** {plain[key.lower()]}", ""])
    have = {k.lower() for k in keys}
    left = [w for w in plain if w not in have]
    return [*lines, "Not in this language: " + ", ".join(sorted(left)), ""]


def render_region(methods: list[Method]) -> str:
    """Return the text between the two marker comments of the page."""
    lines = ["", "| Function | Inputs | Result and forms |", "| --- | --- | --- |"]
    lines.extend(table_rows(methods))
    lines.extend(["", "### Not in this package", "",
                  "| C function | Reason |", "| --- | --- |"])
    lines.extend(f"| `{n}` | {r} |" for n, r in tsv_rows())
    lines.extend(["", *sections(methods)])
    return "\n".join(lines)


def splice(page: str, region: str) -> str:
    """Return the page text with the generated region between the markers."""
    head, rest = page.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return f"{head}{BEGIN}\n{region}\n{END}{tail}"


def main(argv: list[str]) -> int:
    """Write the generated files, or check them with --check."""
    methods, consts = read_java(JAVA.read_text())
    wanted = {OUT: render_kotlin(methods, consts)}
    if PAGE.read_text().count(BEGIN) == 1:
        wanted[PAGE] = splice(PAGE.read_text(), render_region(methods))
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
