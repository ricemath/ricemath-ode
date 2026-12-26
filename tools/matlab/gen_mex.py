"""Generate the MATLAB bindings from the C declarations."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
BASE = { "band_lu_factor", "band_lu_solve", "lu_det", "lu_solve_transpose", "band_lu_det",
    "matrix_norm1", "lu_rcond1", "fd_jacobian", "rosenbrock23_fd", "default_options", "error_kind",
    "error_kind_name", "error_norm", "hermite", "initial_step", "lu_factor", "lu_solve",
    "method_stages", "richardson_work_len", "rosenbrock23", "rosenbrock23_step",
    "rosenbrock23_work_len", "solve", "solve_dense", "solve_event", "solve_event_dir",
    "solve_fixed", "solve_fixed_richardson", "solve_integral", "solve_with", "step",
    "validate_options", "version", "work_len" }
FIELDS = ["rtol", "atol", "first_step", "max_step", "max_steps"]
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


BASE |= {"band_len", "rosenbrock23_fd_work_len"}
DOP853 = {"dop853_work_len", "dop853_step", "dop853_error_norm", "dop853_dense_prepare",
    "dop853_dense_eval", "dop853_solve", "dop853_solve_dense", "dop853_solve_event"}
BASE |= DOP853
STIFF = {"radau5", "radau5_fd", "radau5_interp", "radau5_mass", "radau5_mass_fd", "bdf",
    "bdf_band", "bdf_fd", "bdf_fixed", "bdf_interp"}
BASE |= STIFF
DAE = {"dae", "dae_differential", "dae_fd", "dae_band", "dae_consistent_start",
    "dae_consistent_start_fd"}
DAE_LEN = {"dae_work_len", "dae_fd_work_len", "dae_band_work_len",
    "dae_consistent_start_work_len", "dae_consistent_start_fd_work_len"}
STIFF |= DAE
BASE |= DAE | DAE_LEN


def binding(name: str, args: str) -> str:
    """Emit a checked, elementwise C invocation for one scalar signature."""
    inputs = [x.strip() for x in args.split(",") if "*out" not in x and "*detail" not in x]
    inputs = [] if inputs == ["void"] else inputs
    options = "options" in name
    count = {"validate_options": 5, "default_options": 0}.get(name, len(inputs))
    code = [f"static mxArray *call_{name}(int argc, const mxArray *argv[], mxArray **error) {{",
        f"    check_args(argc, argv, {count}, {int(name == 'default_options')});",
        "    const bool single_precision = mxIsLogicalScalarTrue(argv[0]);",
        "    mxArray *result = NULL;", "    (void)error;"]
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
    for suffix, ty in (("", "double"), ("_f32", "float")):
        single = str(bool(suffix)).lower()
        code += [ f"static rm_ode_options{suffix} read_options{suffix}(const mxArray *value) {{",
            f"    rm_ode_options{suffix} result = {{0}};" ]
        code += [ f"    result.{key} = ({'uint32_t' if key == 'max_steps' else ty})" + (
                f'integer_arg(scalar(field(value, "{key}")), 0, 4294967296.0);'
                if key == "max_steps" else f'scalar(field(value, "{key}"));' ) for key in FIELDS ]
        code += ["    return result;", "}"]
        code += [ f"static rm_ode_accepted{suffix} read_accepted{suffix}(const mxArray *value) {{",
            f"    rm_ode_accepted{suffix} result = {{0}};",
            f'    result.t0 = ({ty})scalar(field(value, "t0"));',
            f'    result.t1 = ({ty})scalar(field(value, "t1"));',
            '    result.n = vector_length(field(value, "y0"));' ]
        for key in ("y0", "y1", "f0", "f1"):
            code += [ f'    require_length(vector_length(field(value, "{key}")), result.n);',
                f"    {ty} *{key} = mxCalloc(result.n == 0 ? 1 : result.n, sizeof({ty}));",
                f'    copy_in(field(value, "{key}"), {key}, result.n, false, {single});',
                f"    result.{key} = {key};" ]
        code += ["    return result;", "}"]
        code += [ f"static mxArray *pack_event{suffix}(const rm_ode_event{suffix} *event) {{",
            '    const char *fields[] = {"t", "found", "stats"};',
            "    mxArray *result = mxCreateStructMatrix(1, 1, 3, fields);",
            f'    mxSetField(result, 0, "t", number((double)event->t, {single}));',
            '    mxSetField(result, 0, "found", mxCreateLogicalScalar(event->found != 0));',
            '    mxSetField(result, 0, "stats", pack_stats(&event->stats));', "    return result;",
            "}" ]
        code += [ (f"static void callback_jacobian{suffix}({ty} t, const {ty} *y, {ty} *jy, "
                 "size_t n, void *ctx) {"),
            "    callback_context *context = ctx;",
            (f"    mxArray *result = callback_call(ctx, 1, "
             f"mxCreateDoubleScalar((double)t), pack_vector(y, n, false, {single}));"),
            "    const double *values = mxGetPr(result);",
            "    const size_t count = context->jac_len != 0 ? context->jac_len : n * n;",
            "    const size_t given = mxGetNumberOfElements(result);",
            (f"    for (size_t i = 0; i < count; ++i) {{ jy[i] = i < given ? ({ty})values[i] : "
             f"({ty})0; }}"),
            "    mxDestroyArray(result);", "}" ]
        for key, slot in (("f", 0), ("jac", 1), ("g", 2)):
            result_type = ty if key == "g" else "void"
            extra = f", {ty} *dy" if key == "f" else f", {ty} *jy, {ty} *jt" if key == "jac" else ""
            code += [ (f"static {result_type} callback_{key}{suffix}({ty} t, "
                 f"const {ty} *y{extra}, size_t n, void *ctx) {{"),
                (f"    mxArray *result = callback_call(ctx, {slot}, "
                 f"mxCreateDoubleScalar((double)t), pack_vector(y, n, false, {single}));"),
                "    const double *values = mxGetPr(result);" ]
            if key == "g":
                code += [ f"    const {ty} value = ({ty})values[0];", "    mxDestroyArray(result);",
                    "    return value;" ]
            else:
                count, dest = ("n", "dy") if key == "f" else ("n * n", "jy")
                code += [(f"    for (size_t i = 0; i < {count}; ++i) {{ "
                          f"{dest}[i] = ({ty})values[i]; }}")]
                if key == "jac":
                    code += [
                        f"    for (size_t i = 0; i < n; ++i) {{ jt[i] = ({ty})values[n * n + i]; }}"
                    ]
                code += ["    mxDestroyArray(result);"]
            code += ["}"]
        code += [ (f"static void callback_residual{suffix}({ty} t, const {ty} *y, const {ty} *yp, "
                 f"{ty} *out, size_t n, void *ctx) {{"),
            f"    {ty} *both = mxCalloc(2 * n + 1, sizeof({ty}));",
            "    for (size_t i = 0; i < n; ++i) { both[i] = y[i]; both[n + i] = yp[i]; }",
            (f"    mxArray *result = callback_call(ctx, 0, mxCreateDoubleScalar((double)t), "
             f"pack_vector(both, 2 * n, false, {single}));"),
            "    mxFree(both);", "    const double *values = mxGetPr(result);",
            f"    for (size_t i = 0; i < n; ++i) {{ out[i] = ({ty})values[i]; }}",
            "    mxDestroyArray(result);", "}" ]
        code += [ (f"static void callback_dae_jacobian{suffix}({ty} t, const {ty} *y, const {ty} *yp, "
                 f"{ty} c, {ty} *out, size_t n, void *ctx) {{"),
            "    callback_context *context = ctx;",
            f"    {ty} *both = mxCalloc(2 * n + 1, sizeof({ty}));",
            "    for (size_t i = 0; i < n; ++i) { both[i] = y[i]; both[n + i] = yp[i]; }",
            "    both[2 * n] = c;",
            (f"    mxArray *result = callback_call(ctx, 1, mxCreateDoubleScalar((double)t), "
             f"pack_vector(both, 2 * n + 1, false, {single}));"),
            "    mxFree(both);", "    const double *values = mxGetPr(result);",
            "    const size_t count = context->jac_len != 0 ? context->jac_len : n * n;",
            "    const size_t given = mxGetNumberOfElements(result);",
            (f"    for (size_t i = 0; i < count; ++i) {{ out[i] = i < given ? ({ty})values[i] : "
             f"({ty})0; }}"),
            "    mxDestroyArray(result);", "}" ]
        code += [ (f"static int32_t callback_observe{suffix}("
             f"const rm_ode_accepted{suffix} *step, void *ctx) {{"),
            (f"    mxArray *result = callback_call(ctx, 3, "
             f"mxCreateDoubleScalar((double)step->t1), "
             f"pack_vector(step->y1, step->n, false, {single}));"),
            "    const int32_t stop = mxGetScalar(result) != 0;", "    mxDestroyArray(result);",
            "    return stop;", "}" ]
    return "\n".join(code).replace("(double)scalar", "scalar")


def parameters(args: str) -> list[tuple[str, str]]:
    """Split declarations without changing their ABI order."""
    return [ (part[: match.start()].strip(), match.group()) for part in args.split(",")
        if (match := re.search(r"\w+$", part.strip())) for part in (part.strip(),) ]


def slice_inputs(name: str, args: str) -> list[str]:
    """Hide caller workspace, lengths and output-only buffers."""
    hidden = {"ctx", "detail", "work", "out", "y_new", "y_out", "integral", "jy", "jt"}
    hidden |= {"err"} if name != "error_norm" else set()
    hidden |= {"err5", "err3"} if "error_norm" not in name else set()
    hidden |= {"rc"} if name == "dop853_dense_prepare" else set()
    hidden -= {"y_new"} if name == "dop853_dense_prepare" else set()
    hidden |= {"out"} if name == "dop853_dense_eval" else set()
    hidden |= {"pivots"} if "factor" in name or "rosenbrock" in name or name in STIFF else set()
    return [key for _, key in parameters(args) if key not in hidden and not key.endswith("_len")]


class SliceBinding:
    """Generate one precision of a slice call, keeping buffer ownership local."""

    def __init__(self, name: str, args: str, suffix: str) -> None:
        """Start an independent set of buffers for this precision."""
        self.name, self.args, self.suffix = name, args, suffix
        self.ty = "float" if suffix else "double"
        self.inputs = slice_inputs(name, args)
        self.body = [ "rm_ode_error_detail detail = {0};",
            "callback_context context = {0};", "(void)context;" ]
        self.values, self.outputs, self.cleanup = [], [], []

    def workspace(self) -> str:
        """Use checked public workspace helpers and the event scratch state."""
        if self.name in {"initial_step", "fd_jacobian", "lu_rcond1"}:
            return "product(2, n)"
        if self.name in DOP853:
            helper = "rm_ode_dop853_work_len"
        elif self.name in STIFF:
            helper = "rm_ode_" + {"radau5_fd": "radau5_fd_work_len",
                "radau5_mass_fd": "radau5_fd_work_len", "bdf_fd": "bdf_fd_work_len",
                "bdf_band": "bdf_band_work_len", "bdf": "bdf_work_len",
                "bdf_fixed": "bdf_work_len", "dae": "dae_work_len",
                "dae_differential": "dae_work_len", "dae_fd": "dae_fd_work_len",
                "dae_band": "dae_band_work_len",
                "dae_consistent_start": "dae_consistent_start_work_len",
                "dae_consistent_start_fd": "dae_consistent_start_fd_work_len"}.get(
                self.name, "radau5_work_len")
        else:
            helper = "rm_ode_" + { "rosenbrock23_fd": "rosenbrock23_fd_work_len",
            "rosenbrock23": "rosenbrock23_work_len", "rosenbrock23_step": "rosenbrock23_work_len",
            "solve_fixed_richardson": "richardson_work_len" }.get(self.name, "work_len")
        args = "n, kl, ku" if self.name in {"bdf_band", "dae_band"} else "n"
        if helper in {"rm_ode_work_len", "rm_ode_richardson_work_len"}:
            self.body += [ "size_t stages = 0;",
                "check_status(rm_ode_method_stages(method, &stages, &detail), &detail);" ]
            args = "stages, n"
        self.body += [ "size_t work_count = 0;",
            f"check_status({helper}({args}, &work_count, &detail), &detail);" ]
        if self.name in {"bdf_band", "dae_band"}:
            self.body += [ "size_t band_count = 0;",
                "check_status(rm_ode_band_len(n, kl, ku, &band_count, &detail), &detail);",
                "context.jac_len = band_count;" ]
        return "product(2, work_count)" if "event" in self.name else "work_count"

    def buffer(self, ctype: str, key: str, source: str, *, provided: bool) -> None:
        """Allocate a non-null pointer even for an empty slice."""
        integer = str("size_t" in ctype).lower()
        flags = "uint8_t" in ctype
        elem = "uint8_t" if flags else "size_t" if integer == "true" else self.ty
        count = { "y_out": "product(n, t_out_len)", "jy": "product(n, n)", "rc": "product(7, n)",
            "out": {"hermite": "accepted.n", "rosenbrock23_step": "product(2, n)",
                "dop853_dense_eval": "n", "radau5_interp": "y0_len",
                "bdf_interp": "d_len / (order < 16 ? order + 1 : 16)"}.get(
                self.name, "1" ) }.get(key, "n")
        if key == "work":
            count = self.workspace()
        if key == "pivots" and self.name.startswith("radau5"):
            count = "product(3, n)"
        length = f"vector_length({source})" if provided else count
        allocation = "1" if length == "1" else f"{key}_len == 0 ? 1 : {key}_len"
        self.body += [ f"const size_t {key}_len = {length};",
            f"{elem} *{key} = mxCalloc({allocation}, sizeof({elem}));" ]
        if provided and flags:
            self.body += [f"copy_flags({source}, {key}, {key}_len);"]
        elif provided:
            self.body += [f"copy_in({source}, {key}, {key}_len, {integer}, single_precision);"]
        if key != "work" and "const" not in ctype:
            self.outputs.append(
                (key, f"pack_vector({key}, {key}_len, {integer}, single_precision)") )
        self.cleanup.append(f"mxFree({key});")
        self.values.append(key)

    def parameter(self, ctype: str, key: str) -> None:
        """Map each declaration to a scalar, callback, struct or owned slice."""
        provided = key in self.inputs
        source = f"argv[{self.inputs.index(key) + 1}]" if provided else "argv[0]"
        if key in {"detail", "ctx"}:
            self.values.append("&detail" if key == "detail" else "&context")
        elif key.endswith("_len"):
            self.values.append(key)
        elif ctype == "rm_ode_residual":
            self.body += [ f'require(mxIsClass({source}, "function_handle"));',
                "context.handles[0] = " + source + ";" ]
            self.values.append(f"callback_residual{self.suffix}")
        elif ctype == "rm_ode_dae_jacobian":
            self.body += [ f'require(mxIsClass({source}, "function_handle"));',
                "context.handles[1] = " + source + ";" ]
            self.values.append(f"callback_dae_jacobian{self.suffix}")
        elif ctype == "rm_ode_jacobian":
            self.body += [ f'require(mxIsClass({source}, "function_handle"));',
                "context.handles[1] = " + source + ";" ]
            self.values.append(f"callback_jacobian{self.suffix}")
        elif ctype.startswith("rm_ode_") and "*" not in ctype:
            slot = {"f": 0, "jac": 1, "g": 2, "observe": 3}[key]
            self.body += [ f'require(mxIsClass({source}, "function_handle"));',
                f"context.handles[{slot}] = {source};" ]
            self.values.append(f"callback_{key}{self.suffix}")
        elif "*" not in ctype:
            bounds = {"int32_t": "-2147483648.0, 2147483648.0", "uint32_t": "0, 4294967296.0"}.get(
                ctype, "0, (double)SIZE_MAX" )
            ty = self.ty if ctype == "double" else ctype
            value = ( f"scalar({source})" if ctype == "double"
                else (f"integer_arg(scalar({source}), {bounds})") )
            self.body += [f"const {ty} {key} = ({ty}){value};"]
            self.values.append(key)
        elif ctype.startswith("const rm_ode_") or "stats" in ctype or "event" in ctype:
            self.record(ctype, source)
        else:
            self.buffer(ctype, key, source, provided=provided)

    def record(self, ctype: str, source: str) -> None:
        """Read input records and pack output stats and events."""
        tag = "options" if "options" in ctype else "accepted"
        if tag == "options" or "accepted" in ctype:
            self.body += [f"rm_ode_{tag}{self.suffix} {tag} = read_{tag}{self.suffix}({source});"]
            self.values.append(f"&{tag}")
        else:
            tag = "event" + self.suffix if "event" in ctype else "stats"
            self.body += [f"rm_ode_{tag} out = {{0}};"]
            self.values.append("&out")
            self.outputs.append(("out", f"pack_{tag}(&out)"))

    def render(self) -> list[str]:
        """Call C, release temporary storage, then report its status."""
        for ctype, key in parameters(self.args):
            self.parameter(ctype, key)
        has_n = any(key == "n" for _, key in parameters(self.args))
        self.body += [ f"require_length({key}_len, n);" for key in self.inputs
            if has_n and key in {"y", "yp", "err", "y0", "y1", "f0", "f1"} ]
        self.body += [
            f"const int32_t status = rm_ode_{self.name}{self.suffix}({', '.join(self.values)});" ]
        if len(self.outputs) == 1:
            self.body += [f"mxArray *result = {self.outputs[0][1]};"]
        else:
            fields = ", ".join(f'"{key}"' for key, _ in self.outputs)
            self.body += [ f"const char *fields[] = {{{fields}}};",
                f"mxArray *result = mxCreateStructMatrix(1, 1, {len(self.outputs)}, fields);" ]
            self.body += [
                f'mxSetField(result, 0, "{key}", {value});' for key, value in self.outputs ]
        self.body += [*self.cleanup, "check_status(status, &detail);", "return result;"]
        return ["        " + line.replace("(double)scalar", "scalar") for line in self.body]


def slice_binding(name: str, args: str) -> str:
    """Generate typed buffers and exact C calls from pointer declarations."""
    code = [ f"static mxArray *call_{name}(int argc, const mxArray *argv[], mxArray **error) {{",
        f"    require(argc == {len(slice_inputs(name, args)) + 1} && mxIsLogicalScalar(argv[0]));",
        "    const bool single_precision = mxIsLogicalScalarTrue(argv[0]);" ]
    for suffix in ("", "_f32"):
        code += [ ("    else {" if suffix else "    if (!single_precision) {"),
            *SliceBinding(name, args, suffix).render(), "    }" ]
    return "\n".join([*code, "}"])


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Parse every supported export from the C header."""
    header = (ROOT / "capi/include/ricemath_ode.h").read_text()
    declarations = dict(re.findall(r"\brm_ode_(\w+)\(([^;]*)\);", header))
    if missing := BASE - declarations.keys():
        message = f"Baseline exports missing: {sorted(missing)}"
        raise ValueError(message)
    bound = sorted(name for name in declarations if name in BASE)
    table = ["/* Generated by tools/matlab/gen_mex.py. Do not edit. */", typed_helpers()]
    files = {"miss_hit.cfg": "enable: false\n"}
    for name in bound:
        is_slice = name not in {"default_options", "validate_options"} and bool(
            re.search(r"\*(?!out\b|detail\b)", declarations[name]) )
        table.append( slice_binding(name, declarations[name]) if is_slice
            else binding(name, declarations[name]) )
        usage = ", ".join(re.findall(r"\b(\w+)\s*(?:,|$)", declarations[name]))
        usage = ", ".join(x for x in usage.split(", ") if x not in {"void", "out", "detail"})
        usage = ", ".join(slice_inputs(name, declarations[name])) if is_slice else usage
        usage = "[precision_exemplar]" if name == "default_options" else usage
        output = "real numeric array with the broadcast input shape"
        if is_slice:
            output = "column buffer, or struct of C output buffers and out record"
        if name in {"default_options", "validate_options"}:
            output = "options struct: rtol, atol, first_step, max_step, max_steps"
        if name in {"version", "error_kind_name"}:
            output = "character string (cell array for nonscalar error codes)"
        files[f"+ricemath/+ode/{name}.m"] = (
            f"function [result, err] = {name}(varargin)\n% {name.upper()} Call C {name}.\n"
            f"% Usage: result = ricemath.ode.{name}({usage})\n"
            "% Inputs: real arrays; counts are dimensionless, step sizes use time units.\n"
            "% Options: rtol dimensionless, atol in state units, step sizes in time units.\n"
            f"% Outputs: {output}; single input selects single output.\n"
            "% Errors: ricemath:ode:<kind name>, with C field and reason.\n"
            + ("% residual(t,y,yp): n values; jac(t,y,yp,c): dF/dy + c dF/dyp, row-major.\n"
               if name.startswith("dae") and is_slice else "")
            + ("% f(t,y): n derivatives; jac(t,y): [row-major J; dfdt].\n"
               "% g(t,y), observe(t,y): real scalar; nonzero observe stops.\n"
               if is_slice else "") + COPYRIGHT
            + f"    [result, err] = ricemath_ode_call('{name}', nargout, varargin{{:}});\nend\n" )
    table += [ "static const struct { const char *name;",
        "    mxArray *(*call)(int, const mxArray **, mxArray **); } entries[] = {" ]
    table += [f'    {{"{name}", call_{name}}},' for name in bound if name != "version"]
    table += ['    {"version", NULL}', "};\n"]
    files["ricemath_ode_mex_table.h"] = re.sub(
        r"check_status\((.*?)\);", r"if (check_status(\1, error)) { return NULL; }",
        "\n".join(table), flags=re.DOTALL)
    return files, bound, []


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
                print( "".join( difflib.unified_diff( old.splitlines(keepends=True),
                            new.splitlines(keepends=True), fromfile=str(path), tofile="regenerated",
                        ) ) )
            elif name in files:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(new)
            else:
                path.unlink()
    return int(args.check and different)


if __name__ == "__main__":
    raise SystemExit(main())
