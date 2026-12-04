"""Generate the MATLAB bindings from the C declarations."""
import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
BASE = {
    "band_lu_factor", "band_lu_solve", "lu_det", "lu_solve_transpose", "band_lu_det",
    "matrix_norm1", "lu_rcond1", "fd_jacobian", "rosenbrock23_fd",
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
    count = {"validate_options": 5, "default_options": 0}.get(name, len(inputs))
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
            ("        mxGetDimensions(argv[1]), single_precision ? mxSINGLE_CLASS :"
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
                (f"        check_status(rm_ode_{name}({', '.join(values)}, &value, &detail),"
                    " &detail);")]
        code += [
            ("        if (single_precision) { ((float *)mxGetData(result))[i] = (float)value; }"),
            "        else { mxGetPr(result)[i] = (double)value; }"]
    return "\n".join([*code, "    }", "    return result;", "}"])




def typed_helpers() -> str:
    """Emit both callback ABIs; only guarded handles cross the C call."""
    code = []
    for suffix, ty in [("", "double"), ("_f32", "float")]:
        start = len(code)
        code += [f"static rm_ode_options{suffix} read_options{suffix}(const mxArray *value) {{", f"    rm_ode_options{suffix} result = {{0}};"]
        code += [f'    result.{key} = ({"uint32_t" if key == "max_steps" else ty})' + (f'integer_arg(scalar(field(value, "{key}")), 0, 4294967296.0);' if key == "max_steps" else f'scalar(field(value, "{key}"));') for key in FIELDS]
        code += ["    return result;", "}"]
        code += [f"static rm_ode_accepted{suffix} read_accepted{suffix}(const mxArray *value) {{", f"    rm_ode_accepted{suffix} result = {{0}};", f'    result.t0 = ({ty})scalar(field(value, "t0"));', f'    result.t1 = ({ty})scalar(field(value, "t1"));', '    result.n = vector_length(field(value, "y0"));']
        for key in ["y0", "y1", "f0", "f1"]:
            code += [f'    require_length(vector_length(field(value, "{key}")), result.n);', f'    {ty} *{key} = mxCalloc(result.n == 0 ? 1 : result.n, sizeof({ty}));', f'    copy_in(field(value, "{key}"), {key}, result.n, false, {str(bool(suffix)).lower()});', f'    result.{key} = {key};']
        code += ["    return result;", "}"]
        code += [f"static mxArray *pack_event{suffix}(const rm_ode_event{suffix} *event) {{", '    const char *fields[] = {"t", "found", "stats"};', '    mxArray *result = mxCreateStructMatrix(1, 1, 3, fields);', f'    mxSetField(result, 0, "t", number((double)event->t, {str(bool(suffix)).lower()}));', '    mxSetField(result, 0, "found", mxCreateLogicalScalar(event->found != 0));', '    mxSetField(result, 0, "stats", pack_stats(&event->stats));', '    return result;', '}']
        for key, slot in [("f", 0), ("jac", 1), ("g", 2)]:
            result_type = ty if key == "g" else "void"
            extra = f", {ty} *dy" if key == "f" else f", {ty} *jy, {ty} *jt" if key == "jac" else ""
            code += [f"static {result_type} callback_{key}{suffix}({ty} t, const {ty} *y{extra}, size_t n, void *ctx) {{", f"    mxArray *result = callback_call(ctx, {slot}, mxCreateDoubleScalar((double)t), pack_vector(y, n, false, {str(bool(suffix)).lower()}));", "    const double *values = mxGetPr(result);"]
            if key == "g":
                code += [f"    const {ty} value = ({ty})values[0];", "    mxDestroyArray(result);", "    return value;"]
            else:
                code += [f"    for (size_t i = 0; i < {'n' if key == 'f' else 'n * n'}; ++i) {{ {'dy' if key == 'f' else 'jy'}[i] = ({ty})values[i]; }}"]
                if key == "jac":
                    code += [f"    for (size_t i = 0; i < n; ++i) {{ jt[i] = ({ty})values[n * n + i]; }}"]
                code += ["    mxDestroyArray(result);"]
            code += ["}"]
        code += [f"static int32_t callback_observe{suffix}(const rm_ode_accepted{suffix} *step, void *ctx) {{", f"    mxArray *result = callback_call(ctx, 3, mxCreateDoubleScalar((double)step->t1), pack_vector(step->y1, step->n, false, {str(bool(suffix)).lower()}));", "    const int32_t stop = mxGetScalar(result) != 0;", "    mxDestroyArray(result);", "    return stop;", "}"]
    return "\n".join(code)

def parameters(args: str) -> list[tuple[str, str]]:
    """Split declarations without changing their ABI order."""
    return [(part[:match.start()].strip(), match.group()) for part in args.split(",")
            if (match := re.search(r"\w+$", part.strip())) for part in [part.strip()]]


def slice_inputs(name: str, args: str) -> list[str]:
    """Hide caller workspace, lengths and output-only buffers."""
    hidden = {"ctx", "detail", "work", "out", "y_new", "y_out", "integral", "jy", "jt"}
    if name != "error_norm":
        hidden.add("err")
    if "factor" in name or "rosenbrock" in name:
        hidden.add("pivots")
    return [key for _, key in parameters(args) if key not in hidden and not key.endswith("_len")]


def slice_binding(name: str, args: str) -> str:
    """Generate typed buffers and exact C calls from pointer declarations."""
    inputs = slice_inputs(name, args)
    code = [f"static mxArray *call_{name}(int argc, const mxArray *argv[]) {{",
            f"    require(argc == {len(inputs)+1} && mxIsLogicalScalar(argv[0]));",
            "    const bool single_precision = mxIsLogicalScalarTrue(argv[0]);"]
    for suffix, ty, cls in [("", "double", "mxDOUBLE_CLASS"), ("_f32", "float", "mxSINGLE_CLASS")]:
        body, values, outputs, cleanup = [], [], [], []
        body += ["        rm_ode_error_detail detail = {0};", "        callback_context context = {{NULL, NULL, NULL, NULL}};", "        (void)context;"]
        for ctype, key in parameters(args):
            index = inputs.index(key)+1 if key in inputs else 0
            source = f"argv[{index}]"
            if key == "detail":
                values.append("&detail")
            elif key == "ctx":
                values.append("&context")
            elif ctype.startswith("rm_ode_") and "*" not in ctype:
                slot = {"f": 0, "jac": 1, "g": 2, "observe": 3}[key]
                body += [f"        require(mxIsClass({source}, \"function_handle\"));", f"        context.handles[{slot}] = {source};"]
                values.append(f"callback_{key}{suffix}")
            elif key.endswith("_len"):
                values.append(key)
            elif "*" not in ctype:
                bounds = "-2147483648.0, 2147483648.0" if ctype == "int32_t" else "0, 4294967296.0" if ctype == "uint32_t" else "0, (double)SIZE_MAX"
                value = f"scalar({source})" if ctype == "double" else f"integer_arg(scalar({source}), {bounds})"
                body += [f"        const {ty if ctype == 'double' else ctype} {key} = ({ty if ctype == 'double' else ctype}){value};"]
                values.append(key)
            elif "options" in ctype:
                body += [f"        rm_ode_options{suffix} options = read_options{suffix}({source});"]
                values.append("&options")
            elif "accepted" in ctype:
                body += [f"        rm_ode_accepted{suffix} accepted = read_accepted{suffix}({source});"]
                values.append("&accepted")
            elif "stats" in ctype or "event" in ctype:
                body += [f"        {ctype.replace(' *', '').replace('*', '')}{suffix if 'event' in ctype else ''} out = {{0}};"]
                values.append("&out")
                outputs.append(("out", f"pack_{'event' + suffix if 'event' in ctype else 'stats'}(&out)"))
            else:
                is_size = "size_t" in ctype
                count = "1" if key == "out" else "n"
                if key == "work":
                    count = "work_count"
                    helper = "rm_ode_rosenbrock23_fd_work_len" if name == "rosenbrock23_fd" else "rm_ode_rosenbrock23_work_len" if "rosenbrock" in name else "rm_ode_richardson_work_len" if "richardson" in name else "rm_ode_work_len"
                    if name in {"initial_step", "fd_jacobian", "lu_rcond1"}:
                        body += ["        const size_t work_count = product(2, n);"]
                    else:
                        body += ["        size_t work_count = 0;"]
                        if helper in {"rm_ode_work_len", "rm_ode_richardson_work_len"}:
                            body += ["        size_t stages = 0;", "        check_status(rm_ode_method_stages(method, &stages, &detail), &detail);"]
                        callargs = "stages, n" if helper in {"rm_ode_work_len", "rm_ode_richardson_work_len"} else "n"
                        body += [f"        check_status({helper}({callargs}, &work_count, &detail), &detail);"]
                if key == "y_out":
                    count = "product(n, t_out_len)"
                if key == "jy":
                    count = "product(n, n)"
                if key == "out" and name == "hermite":
                    count = "accepted.n"
                if key == "out" and name == "rosenbrock23_step":
                    count = "product(2, n)"
                body += [f"        const size_t {key}_len = " + (f"vector_length({source});" if index else f"{count};")]
                if index and key in {"y", "err", "y0", "y1", "f0", "f1"} and name != "hermite":
                    # n can occur after these pointers in the ABI; validate after declarations.
                    pass
                elem = "size_t" if is_size else ty
                body += [f"        {elem} *{key} = mxCalloc({key}_len == 0 ? 1 : {key}_len, sizeof({elem}));"]
                if index:
                    body += [f"        copy_in({source}, {key}, {key}_len, {str(is_size).lower()}, single_precision);"]
                values.append(key)
                if key != "work" and "const" not in ctype:
                    outputs.append((key, f"pack_vector({key}, {key}_len, {str(is_size).lower()}, single_precision)"))
                cleanup.append(f"        mxFree({key});")
        checks = [f"        require_length({key}_len, n);" for ctype, key in parameters(args) if key in inputs and key in {"y", "err", "y0", "y1", "f0", "f1"}]
        if not suffix:
            body = [line.replace("(double)scalar", "scalar") for line in body]
        body += checks
        body += [f"        const int32_t status = rm_ode_{name}{suffix}({', '.join(values)});"]
        if len(outputs) == 1:
            body += [f"        mxArray *result = {outputs[0][1]};"]
        else:
            fields = ", ".join(f'"{key}"' for key, _ in outputs)
            body += [f"        const char *fields[] = {{{fields}}};", f"        mxArray *result = mxCreateStructMatrix(1, 1, {len(outputs)}, fields);"]
            body += [f"        mxSetField(result, 0, \"{key}\", {value});" for key, value in outputs]
        body += cleanup + ["        check_status(status, &detail);", "        return result;"]
        code += [f"    if ({'single_precision' if suffix else '!single_precision'}) {{", *body, "    }"]
    return "\n".join([*code, "    return NULL;", "}"])

def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Parse eligible exports; exclude later functions and pointer-based operations."""
    header = (ROOT / "capi/include/ricemath_ode.h").read_text()
    declarations = dict(re.findall(r"\brm_ode_(\w+)\(([^;]*)\);", header))
    if missing := BASE - declarations.keys():
        message = f"Baseline exports missing: {sorted(missing)}"
        raise ValueError(message)
    names = sorted(name for name in declarations if name in BASE)
    bound = names
    table = ["/* Generated by tools/matlab/gen_mex.py. Do not edit. */", typed_helpers()]
    files = {"miss_hit.cfg": "enable: false\n"}
    for name in bound:
        is_slice = name not in {"default_options", "validate_options"} and bool(
            re.search(r"\*(?!out\b|detail\b)", declarations[name]))
        table.append(slice_binding(name, declarations[name]) if is_slice else binding(name, declarations[name]))
        usage = ", ".join(re.findall(r"\b(\w+)\s*(?:,|$)", declarations[name]))
        usage = ", ".join(x for x in usage.split(", ") if x not in {"void", "out", "detail"})
        usage = ", ".join(slice_inputs(name, declarations[name])) if is_slice else usage
        usage = "[precision_exemplar]" if name == "default_options" else usage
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
        listing = skipped if args.list_skipped else bound
        if listing:
            print("\n".join(listing))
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
                print("".join(difflib.unified_diff(
                    old.splitlines(keepends=True), new.splitlines(keepends=True),
                    fromfile=str(path), tofile="regenerated")))
            elif name in files:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(new)
            else:
                path.unlink()
    return int(args.check and different)


if __name__ == "__main__":
    raise SystemExit(main())
