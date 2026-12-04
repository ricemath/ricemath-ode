"""Generate the baseline scalar MATLAB bindings from the C declarations."""
import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
BASE = {
    "default_options", "error_kind", "error_kind_name", "error_norm", "hermite",
    "initial_step", "lu_factor", "lu_solve", "method_stages", "richardson_work_len",
    "rosenbrock23", "rosenbrock23_step", "rosenbrock23_work_len", "solve", "solve_dense",
    "solve_event", "solve_event_dir", "solve_fixed", "solve_fixed_richardson",
    "solve_integral", "solve_with", "step", "validate_options", "version", "work_len",
}
FIELDS = ["rtol", "atol", "first_step", "max_step", "max_steps"]
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def binding(name: str, args: str) -> str:
    """Emit a checked, elementwise C invocation for one scalar signature."""
    inputs = [x.strip() for x in args.split(",") if "*out" not in x and "*detail" not in x]
    inputs = [] if inputs == ["void"] else inputs
    options = "options" in name
    count = 5 if name == "validate_options" else len(inputs)
    count = 0 if name == "default_options" else count
    code = [f"static mxArray *call_{name}(int argc, const mxArray *argv[]) {{",
        f"    check_args(argc, argv, {count}, {int(name == 'default_options')});",
        "    const bool single_precision = mxIsLogicalScalarTrue(argv[0]);",
        "    mxArray *result = NULL;"]
    if name == "version":
        return ""
    if options:
        code += [
            ('    const char *fields[] = {"rtol", "atol", "first_step", "max_step", "max_steps"};'),
            "    result = mxCreateStructMatrix(1, 1, 5, fields);"]
    elif name == "error_kind_name":
        code += ["    result = mxCreateCellArray(mxGetNumberOfDimensions(argv[1]),",
                 "        mxGetDimensions(argv[1]));",
                 "    for (size_t i = 0; i < mxGetNumberOfElements(argv[1]); ++i) {",
                 "        mxSetCell(result, (mwIndex)i, mxCreateString(rm_ode_error_kind_name(",
                 "            (int32_t)integer_arg(mxGetPr(argv[1])[i],",
                 "            -2147483648.0, 2147483648.0))));", "    }",
                 "    if (mxGetNumberOfElements(result) == 1) {",
                 "        mxArray *text = mxDuplicateArray(mxGetCell(result, 0));",
                 "        mxDestroyArray(result); return text;", "    }", "    return result;", "}"]
        return "\n".join(code[:2] + code[3:])
    else:
        code += ["    result = mxCreateNumericArray(mxGetNumberOfDimensions(argv[1]),",
            (
                "        mxGetDimensions(argv[1]), single_precision ? mxSINGLE_CLASS :"
                " mxDOUBLE_CLASS, mxREAL);")]
    code += [
        "    const size_t length = " + ("1;" if options else "mxGetNumberOfElements(argv[1]);"),
        "    for (size_t i = 0; i < length; ++i) {"]
    if options:
        for suffix in ("", "_f32"):
            condition = "single_precision" if suffix else "!single_precision"
            code += [f"        if ({condition}) {{",
                f"            rm_ode_options{suffix} value = {{0}};",
                "            rm_ode_error_detail detail = {0};"]
            if count:
                code += [f"            value.{field} = "
                    f"{'(uint32_t)' if k == 4 else '(float)' if suffix else ''}"
                    + (
                        "integer_arg(mxGetScalar(argv[5]), 0, 4294967296.0);"
                        if k == 4
                        else f"mxGetScalar(argv[{k + 1}]);")
                    for k, field in enumerate(FIELDS)]
            code += [f"            check_status(rm_ode_{name}{suffix}(&value, &detail), &detail);"]
            code += [f"            mxSetFieldByNumber(result, 0, {k},"
                f" number({'(double)' if suffix or k == 4 else ''}value.{field},"
                " single_precision));"
                for k, field in enumerate(FIELDS)]
            code += ["        }"]
    else:
        values = []
        for k, item in enumerate(inputs):
            ty = item.split()[0]
            lower, upper = (
                ("-2147483648.0", "2147483648.0") if ty == "int32_t" else ("0", "(double)SIZE_MAX"))
            values.append(f"({ty})integer_arg(mxGetPr(argv[{k + 1}])[i], {lower}, {upper})")
        if name == "error_kind":
            code += [f"        const double value = (double)rm_ode_error_kind({values[0]});"]
        else:
            code += ["        size_t value = 0;", "        rm_ode_error_detail detail = {0};",
                (
                    f"        check_status(rm_ode_{name}({', '.join(values)}, &value, &detail),"
                    " &detail);")]
        code += [
            ("        if (single_precision) { ((float *)mxGetData(result))[i] = (float)value; }"),
            "        else { mxGetPr(result)[i] = (double)value; }"]
    return "\n".join([*code, "    }", "    return result;", "}"])


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Parse eligible exports; exclude later functions and pointer-based operations."""
    header = (ROOT / "capi/include/ricemath_ode.h").read_text()
    declarations = dict(re.findall(r"\brm_ode_(\w+)\(([^;]*)\);", header))
    if missing := BASE - declarations.keys():
        message = f"Baseline exports missing: {sorted(missing)}"
        raise ValueError(message)
    names = sorted(name for name in declarations if name in BASE)
    bound = [name
        for name in names
        if name in {"default_options", "validate_options"}
        or not re.search(r"\*(?!out\b|detail\b)", declarations[name])]
    table = ["/* Generated by tools/matlab/gen_mex.py. Do not edit. */"]
    files = {"miss_hit.cfg": "enable: false\n"}
    for name in bound:
        table.append(binding(name, declarations[name]))
        usage = ", ".join(re.findall(r"\b(\w+)\s*(?:,|$)", declarations[name]))
        usage = ", ".join(x for x in usage.split(", ") if x not in {"void", "out", "detail"})
        if name == "default_options":
            usage = "[precision_exemplar]"
        output = "real numeric array with the broadcast input shape"
        if name in {"default_options", "validate_options"}:
            output = "options struct: rtol, atol, first_step, max_step, max_steps"
        if name in {"version", "error_kind_name"}:
            output = "character string (cell array for nonscalar error codes)"
        files[f"+ricemath/+ode/{name}.m"] = (
            f"function result = {name}(varargin)\n% {name.upper()} Call C {name}.\n"
            f"% Usage: result = ricemath.ode.{name}({usage})\n"
            "% Inputs: real arrays; counts are dimensionless, step sizes use time units.\n"
            "% Options: rtol dimensionless, atol in state units, step sizes in time units.\n"
            f"% Outputs: {output}; single input selects single output.\n"
            "% Errors: ricemath:ode:<kind name>, with C field and reason.\n"
            + COPYRIGHT
            + f"    result = ricemath_ode_call('{name}', varargin{{:}});\nend\n")
    table += ["static const struct { const char *name;",
        "    mxArray *(*call)(int, const mxArray **); } entries[] = {"]
    table += [f'    {{"{name}", call_{name}}},' for name in bound if name != "version"]
    table += ['    {"version", NULL}', "};\n"]
    files["ricemath_ode_mex_table.h"] = "\n".join(table)
    return files, bound, sorted(set(names) - set(bound))


def main() -> int:
    """Write, compare, or list the generated bindings."""
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("check", "list", "list-skipped"):
        parser.add_argument(f"--{flag}", action="store_true")
    args = parser.parse_args()
    files, bound, skipped = generate()
    if args.list or args.list_skipped:
        print("\n".join(skipped if args.list_skipped else bound))
        return 0
    existing = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()}
    different = False
    for name in sorted(existing | files.keys()):
        path = DEST / name
        old = path.read_text() if path.exists() else ""
        new = files.get(name, "/* Stale generated file: remove it. */\n")
        if old != new:
            different = True
            if args.check:
                print(
                    "".join(
                        difflib.unified_diff(
                            old.splitlines(keepends=True),
                            new.splitlines(keepends=True),
                            fromfile=str(path),
                            tofile="regenerated")))
            elif name in files:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(new)
            else:
                path.unlink()
    return int(args.check and different)


if __name__ == "__main__":
    raise SystemExit(main())
