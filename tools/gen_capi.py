"""Write capi/include/ricemath_ode.h from capi/src/lib.rs (standard library only).

Run as ``python3 -I tools/gen_capi.py``. With ``--check`` nothing is written and the
exit code is 1 when the committed header differs from the generated one.
"""

import re
import sys
from operator import itemgetter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "capi" / "src" / "lib.rs"
HEADER = ROOT / "capi" / "include" / "ricemath_ode.h"
NO_DETAIL = {"rm_ode_error_kind", "rm_ode_error_kind_name", "rm_ode_version"}
DETAIL = "detail: *mut RmOdeErrorDetail"
SCALARS = {
    "i32": "int32_t", "u8": "uint8_t", "u32": "uint32_t", "u64": "uint64_t",
    "usize": "size_t", "f64": "double",
}
GROUPS = [
    ("options", ("default_options", "validate_options")),
    ("work lengths", ("method_stages", "work_len", "rosenbrock23_work_len")),
    ("error norm and Hermite", ("error_norm", "hermite")),
    ("LU", ("lu_factor", "lu_solve", "band_len", "band_lu_factor", "band_lu_solve",
            "lu_det", "lu_solve_transpose", "band_lu_det", "matrix_norm1", "lu_rcond1")),
    ("step and start step", ("step", "initial_step")),
    ("adaptive solves", ("solve", "solve_with")),
    ("fixed step", ("solve_fixed", "solve_fixed_richardson", "richardson_work_len")),
    ("dense output and events",
     ("solve_dense", "solve_event", "solve_integral", "solve_event_dir")),
    ("DOP853", ("dop853_work_len", "dop853_step", "dop853_error_norm", "dop853_dense_prepare",
                "dop853_dense_eval", "dop853_solve", "dop853_solve_dense", "dop853_solve_event")),
    ("Radau IIA", ("radau5_work_len", "radau5_fd_work_len", "radau5_tableau", "radau5_interp",
                   "radau5", "radau5_observe", "radau5_mass", "radau5_fd", "radau5_mass_fd")),
    ("BDF", ("bdf_work_len", "bdf_fd_work_len", "bdf_band_work_len", "bdf_interp", "bdf",
             "bdf_observe", "bdf_fd", "bdf_band", "bdf_fixed")),
    ("DAE", ("dae_work_len", "dae_fd_work_len", "dae_band_work_len",
             "dae_consistent_start_work_len", "dae_consistent_start_fd_work_len",
             "dae", "dae_observe", "dae_differential", "dae_fd", "dae_band",
             "dae_consistent_start", "dae_consistent_start_fd")),
    ("Rosenbrock", ("rosenbrock23_step", "rosenbrock23", "fd_jacobian",
                    "rosenbrock23_fd_work_len", "rosenbrock23_fd")),
    ("fixed functions", ("error_kind", "error_kind_name", "version")),
]
INTRO = """\
/* Codes: 0 is success. Other codes are kind, or kind + 256 * (k + 1) when argument k
 * (from 0) is at fault. Kinds: 1 invalid input, 2 step size too small, 3 too many steps,
 * 4 non-finite value, 5 singular matrix, 6 null pointer or callback, 7 caught panic,
 * 8 unknown core error. Methods: 0 bs23, 1 dopri5, 2 rkf45, 3 cash_karp, 4 rk4,
 * 5 euler, 6 midpoint, 7 heun, 8 ralston, 9 ssprk3, 10 rk38.
 * Slices: a pointer plus a length. The caller owns every buffer; y is input and output.
 * Callbacks: ctx is passed unchanged. They must not unwind or keep pointers. dfdy is
 * row-major with n*n entries. Output: status 0 writes *out; other statuses leave it.
 * Null: a null pointer is rejected, also for a length of 0. A null detail is allowed.
 * Threads: the library has no state; calls may run at the same time with own buffers.
 * Strings that functions return are static. */
"""


class GenError(Exception):
    """A line of the Rust source that the generator cannot map."""


def snake(name: str) -> str:
    """Return the snake_case form of a CamelCase name."""
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def ctype(rust: str, suffix: str) -> str:
    """Map a Rust type of the C interface to its C type; ``suffix`` is '' or '_f32'."""
    rust = rust.strip()
    if rust in ("T", "$t"):
        return "float" if suffix else "double"
    if rust in SCALARS:
        return SCALARS[rust]
    if rust == "c_void":
        return "void"
    if rust == "c_char":
        return "char"
    for prefix, const in (("*const ", "const "), ("*mut ", "")):
        if rust.startswith(prefix):
            inner = ctype(rust[len(prefix):], suffix)
            return f"{const}{inner} *"
    match = re.fullmatch(r"(RmOde\w+?)(<(?:T|\$t)>)?", rust)
    if not match:
        message = f"no C type for {rust!r}"
        raise GenError(message)
    return snake(match[1]) + (suffix if match[2] else "")


def declare(rust_type: str, name: str, suffix: str) -> str:
    """Return a C declarator such as ``double *y`` or ``char field[32]``."""
    array = re.fullmatch(r"\[(\w+); (\d+)\]", rust_type.strip())
    if array:
        return f"{ctype(array[1], suffix)} {name}[{array[2]}]"
    text = ctype(rust_type, suffix)
    return f"{text}{'' if text.endswith('*') else ' '}{name}"


def args_of(text: str, suffix: str) -> str:
    """Return the C argument list of a Rust argument list."""
    parts = [p for p in (x.strip() for x in text.split(",")) if p]
    return ", ".join(declare(t, n, suffix) for n, t in (p.split(": ", 1) for p in parts)) or "void"


def macro_templates(src: str) -> tuple[dict[str, list[tuple[str, str]]], dict[str, list[str]]]:
    """Return the solver_export! templates and the parameter names of each macro."""
    macros: dict[str, list[tuple[str, str]]] = {}
    params: dict[str, list[str]] = {}
    export = r"solver_export!\(\"(?:[^\"\\]|\\.)*\",\s*\$(\w+),\s*\(([^()]*)\),"
    for m in re.finditer(export, src):
        macro = src.rfind("macro_rules!", 0, m.start())
        key = src[macro:].split()[1]
        macros.setdefault(key, []).append((m[1], m[2]))
        head = re.search(r"\(\$t:ty,([^)]*)\) =>", src[macro:])
        names = head[1].split(",") if head else []
        params[key] = [p.split(":")[0].strip().lstrip("$") for p in names]
    if "detail: *mut RmOdeErrorDetail) -> i32" not in src:
        message = "solver_export! has no last argument detail"
        raise GenError(message)
    return macros, params


def instances(src: str) -> list[tuple[int, str, str, str, str]]:
    """Return (position, name, Rust args, suffix, C return type) of macro-made exports."""
    macros, params = macro_templates(src)
    one = r"macro_rules! (\w+) \{\s*\(@one[^\n]*\n.*?fn \$name\(([^\n]*?)\) -> i32"
    simple = {m[1]: m[2] for m in re.finditer(one, src, re.DOTALL)}
    found: list[tuple[int, str, str, str, str]] = []
    for m in re.finditer(r"^(\w+)!\(([^\n]*)\);$", src, re.MULTILINE):
        key, body = m[1], m[2]
        if key in simple:
            names = [x.strip() for x in body.rsplit(",", 2)[-2:]]
            found += [(m.start(), n, simple[key], x, "int32_t")
                      for n, x in zip(names, ("", "_f32"), strict=True)]
        elif key in macros:
            values = [x.strip() for x in body.split(",")[1:]]
            names = dict(zip(params[key], values, strict=True))
            suffix = "_f32" if body.startswith("f32") else ""
            found += [(m.start(), names[t], f"{a}, {DETAIL}", suffix, "int32_t")
                      for t, a in macros[key]]
    return found


def exports(src: str) -> list[tuple[str, str]]:
    """Return (group name, C declaration) per exported function in source order."""
    src = src.split("#[cfg(test)]", maxsplit=1)[0]
    found = instances(src)
    direct = r'^pub (?:unsafe )?extern "C" fn (rm_ode_\w+)\(([^\n]*?)\)(?: -> ([^\n{]+?))? \{'
    for m in re.finditer(direct, src, re.MULTILINE):
        ret = "int32_t" if m[3] and m[3].strip() == "i32" else ctype(m[3] or "c_void", "")
        if m[1] not in NO_DETAIL and not m[2].endswith(DETAIL):
            message = f"{m[1]} has no last argument detail: {m[0][:60]}"
            raise GenError(message)
        found.append((m.start(), m[1], m[2], "", ret))
    found.sort(key=itemgetter(0))
    result = []
    for _, name, args, suffix, ret in found:
        base = name.removeprefix("rm_ode_").removesuffix("_f32")
        group = next((g for g, names in GROUPS if base in names), None)
        if group is None:
            message = f"no group for {name}"
            raise GenError(message)
        sep = "" if ret.endswith("*") else " "
        result.append((group, f"{ret}{sep}{name}({args_of(args, suffix)});"))
    return result


def types(src: str) -> list[str]:
    """Return the constants, struct typedefs and callback typedefs as C lines."""
    code = r'(RM_ODE_\w+) = (\d+), "([^"]*)";'
    out = [f"#define {m[1]} {m[2]} /* {m[3]} */" for m in re.finditer(code, src)]
    bit = r"/// ([^\n]*)\npub const (RM_ODE_DETAIL_\w+): u32 = (\d+);"
    out += [f"#define {m[2]} {m[3]}u /* {m[1]} */" for m in re.finditer(bit, src)]
    struct = r'c_struct!\("[^"]*", (\w+)(<T>)?, \[[^\]]*\], \{(.*?)\}\);'
    for m in re.finditer(struct, src, re.DOTALL):
        fields = re.findall(r'(\w+): ([^=]*?) => "([^"]*)"', m[3])
        for suffix in ("", "_f32") if m[2] else ("",):
            body = " ".join(f"{declare(t, n, suffix)};" for n, t, _ in fields)
            out.append(f"typedef struct {{ {body} }} {snake(m[1]) + suffix};")
    callback = (r'pub type (\w+)<T> =\s*Option<\s*unsafe extern "C" fn\(([^)]*)\)'
                r"(?: -> (\w+))?,?\s*>;")
    for m in re.finditer(callback, src):
        for suffix in ("", "_f32"):
            ret = ctype(m[3], suffix) if m[3] else "void"
            name = snake(m[1]) + suffix
            out.append(f"typedef {ret} (*{name})({args_of(m[2], suffix)});")
    return out


def render(src: str) -> str:
    """Return the full header text for the Rust source ``src``."""
    lines = ["/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
             "#ifndef RICEMATH_ODE_H", "#define RICEMATH_ODE_H", "#include <stddef.h>",
             "#include <stdint.h>", INTRO + "#ifdef __cplusplus", 'extern "C" {', "#endif"]
    lines += types(src)
    previous = ""
    for group, declaration in exports(src):
        if group != previous:
            lines.append(f"/* {group} */")
            previous = group
        lines.append(declaration)
    lines += ["#ifdef __cplusplus", "}", "#endif", "#endif", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write the header, or with ``--check`` compare it; return the exit code."""
    try:
        text = render(SOURCE.read_text(encoding="utf-8"))
    except GenError as error:
        sys.stderr.write(f"gen_capi: {error}\n")
        return 1
    if "--check" in argv:
        if not HEADER.exists() or HEADER.read_text(encoding="utf-8") != text:
            sys.stderr.write(
                "capi/include/ricemath_ode.h is stale: run python3 -I tools/gen_capi.py\n",
            )
            return 1
        return 0
    HEADER.parent.mkdir(parents=True, exist_ok=True)
    HEADER.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
