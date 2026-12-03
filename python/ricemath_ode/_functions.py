"""ctypes function factory; lists are copied back after each native call.

Callbacks receive (t, y, dy) or (t, y, jy, jt), using temporary array views.
Views are valid only during the callback. A callback failure fills outputs with
NaN, then the original exception is raised after C returns.
"""

import contextlib
import ctypes as c
import inspect
import sys

from . import _errors, _native

# Append new exports in header order, preserving the existing ABI table.
for _line in """rm_ode_band_len:int32_t:size_t n, size_t kl, size_t ku, size_t *out, \
rm_ode_error_detail *detail
rm_ode_rosenbrock23_fd_work_len:int32_t:size_t n, size_t *out, rm_ode_error_detail \
*detail
rm_ode_band_lu_factor:int32_t:double *ab, size_t ab_len, size_t n, size_t kl, size_t \
ku, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail
rm_ode_band_lu_solve:int32_t:const double *ab, size_t ab_len, size_t n, size_t kl, \
size_t ku, const size_t *pivots, size_t pivots_len, double *b, size_t b_len, \
rm_ode_error_detail *detail
rm_ode_lu_det:int32_t:const double *a, size_t a_len, size_t n, const size_t *pivots, \
size_t pivots_len, double *out, rm_ode_error_detail *detail
rm_ode_lu_solve_transpose:int32_t:const double *a, size_t a_len, size_t n, const \
size_t *pivots, size_t pivots_len, double *b, size_t b_len, rm_ode_error_detail \
*detail
rm_ode_band_lu_det:int32_t:const double *ab, size_t ab_len, size_t n, size_t kl, \
size_t ku, const size_t *pivots, size_t pivots_len, double *out, rm_ode_error_detail \
*detail
rm_ode_matrix_norm1:int32_t:const double *a, size_t a_len, size_t n, double *out, \
rm_ode_error_detail *detail
rm_ode_lu_rcond1:int32_t:const double *a, size_t a_len, size_t n, const size_t \
*pivots, size_t pivots_len, double anorm, double *work, size_t work_len, double *out, \
rm_ode_error_detail *detail
rm_ode_fd_jacobian:int32_t:rm_ode_rhs f, void *ctx, double t, const double *y, size_t \
n, const double *f0, size_t f0_len, double *jy, size_t jy_len, double *jt, size_t \
jt_len, double *work, size_t work_len, rm_ode_error_detail *detail
rm_ode_rosenbrock23_fd:int32_t:rm_ode_rhs f, void *ctx, double t0, double t1, double \
*y, size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t \
*pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_band_len_f32:int32_t:size_t n, size_t kl, size_t ku, size_t *out, \
rm_ode_error_detail *detail
rm_ode_rosenbrock23_fd_work_len_f32:int32_t:size_t n, size_t *out, \
rm_ode_error_detail *detail
rm_ode_band_lu_factor_f32:int32_t:float *ab, size_t ab_len, size_t n, size_t kl, \
size_t ku, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail
rm_ode_band_lu_solve_f32:int32_t:const float *ab, size_t ab_len, size_t n, size_t kl, \
size_t ku, const size_t *pivots, size_t pivots_len, float *b, size_t b_len, \
rm_ode_error_detail *detail
rm_ode_lu_det_f32:int32_t:const float *a, size_t a_len, size_t n, const size_t \
*pivots, size_t pivots_len, float *out, rm_ode_error_detail *detail
rm_ode_lu_solve_transpose_f32:int32_t:const float *a, size_t a_len, size_t n, const \
size_t *pivots, size_t pivots_len, float *b, size_t b_len, rm_ode_error_detail \
*detail
rm_ode_band_lu_det_f32:int32_t:const float *ab, size_t ab_len, size_t n, size_t kl, \
size_t ku, const size_t *pivots, size_t pivots_len, float *out, rm_ode_error_detail \
*detail
rm_ode_matrix_norm1_f32:int32_t:const float *a, size_t a_len, size_t n, float *out, \
rm_ode_error_detail *detail
rm_ode_lu_rcond1_f32:int32_t:const float *a, size_t a_len, size_t n, const size_t \
*pivots, size_t pivots_len, float anorm, float *work, size_t work_len, float *out, \
rm_ode_error_detail *detail
rm_ode_fd_jacobian_f32:int32_t:rm_ode_rhs_f32 f, void *ctx, float t, const float *y, \
size_t n, const float *f0, size_t f0_len, float *jy, size_t jy_len, float *jt, size_t \
jt_len, float *work, size_t work_len, rm_ode_error_detail *detail
rm_ode_rosenbrock23_fd_f32:int32_t:rm_ode_rhs_f32 f, void *ctx, float t0, float t1, \
float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, \
size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_rosenbrock23_work_len_f32:int32_t:size_t n, size_t *out, rm_ode_error_detail \
*detail""".splitlines():
    _name, _ret, _args = _line.split(":")
    _fields = [_native.field(v.strip()) for v in _args.split(",")]
    _native.PROTOTYPES.append((_name, _fields, _native.kind(_ret)))
    _fn = getattr(_native.LIB, _name)
    _fn.argtypes, _fn.restype = [v[1] for v in _fields], _native.kind(_ret)

SIGNATURES = """lu_factor:a,n,pivots
lu_solve:a,n,pivots,b
band_len:n,kl,ku
band_lu_factor:ab,n,kl,ku,pivots
band_lu_solve:ab,n,kl,ku,pivots,b
lu_det:a,n,pivots
lu_solve_transpose:a,n,pivots,b
band_lu_det:ab,n,kl,ku,pivots
matrix_norm1:a,n
lu_rcond1:a,n,pivots,anorm,work
rosenbrock23_work_len:n
fd_jacobian:f,t,y,f0,jy,jt,work
rosenbrock23_step:f,jac,t,h,y,out,work,pivots
rosenbrock23:f,jac,t0,t1,y,options,work,pivots
rosenbrock23_fd_work_len:n
rosenbrock23_fd:f,t0,t1,y,options,work,pivots"""


def callback(fn: object, kind: type, failures: list) -> object:
    """Keep the first callback exception and poison native derivative outputs."""

    def invoke(t: float, y: object, *args: object) -> None:
        *outputs, n, _ctx = args
        lengths = [n] if len(outputs) == 1 else [n * n, n]
        views = [
            (p._type_ * size).from_address(c.addressof(p.contents))
            for p, size in zip(outputs, lengths, strict=True)
        ]
        if not failures:
            with contextlib.suppress(BaseException):
                try:
                    fn(t, tuple(y[:n]), *views)
                    return
                finally:
                    failure = sys.exc_info()[1]
                    if failure is not None:
                        failures.append(failure)
        for view in views:
            for i in range(len(view)):
                view[i] = float("nan")

    return kind(invoke)


def buffer(values: dict, key: str, kind: type, copies: list) -> None:
    """Convert Python sequences to live ctypes storage for a call."""
    original = values[key]
    if isinstance(original, (list, tuple)):
        values[key] = (kind._type_ * len(original))(*original)
        copies.append((key, original, values[key]))


def finish(code: int, detail: object, failures: list) -> None:
    """Prefer a saved Python exception to the derivative error it caused."""
    if failures:
        raise failures[0]
    _errors.check(code, detail)


def make(name: str, params: str) -> object:
    """Bind a core signature to the ordered C prototype and caller-owned detail."""
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params.split(",")]
    )
    fields = next(fields for key, fields, _ in _native.PROTOTYPES if key == "rm_ode_" + name)
    native = getattr(_native.LIB, "rm_ode_" + name)

    def call(*args: object, **kwargs: object) -> object:
        values = signature.bind(*args, **kwargs).arguments
        if "y" in values:
            values["n"] = len(values["y"])
        values["ctx"], values["detail"] = None, _native.TYPES["rm_ode_error_detail"]()
        copies, failures = [], []
        result = None
        for key, kind in fields:
            if key.endswith("_len"):
                values[key] = len(values[key[:-4]])
            elif key in ("f", "jac"):
                values[key] = callback(values[key], kind, failures)
            elif key == "out" and key not in values:
                result = kind._type_()
                values[key] = result
            elif isinstance(getattr(kind, "_type_", None), type):
                buffer(values, key, kind, copies)
        code = native(*(values[key] for key, _ in fields))
        base = name.removesuffix("_f32")
        writes = {
            "lu_factor": "a pivots",
            "band_lu_factor": "ab pivots",
            "fd_jacobian": "jy jt work",
            "rosenbrock23_step": "out work pivots",
            "rosenbrock23": "y work pivots",
            "rosenbrock23_fd": "y work pivots",
        }
        for key, original, storage in copies:
            if key in writes.get(base, "b work").split() and isinstance(original, list):
                original[:] = storage[:]
        finish(code, values["detail"], failures)
        return result.value if hasattr(result, "value") else result

    call.__name__, call.__doc__, call.__signature__ = name, f"Call the core {name}.", signature
    return call


FUNCTIONS = {
    name + suffix: make(name + suffix, params)
    for line in SIGNATURES.splitlines()
    for name, params in [line.split(":")]
    for suffix in ("", "_f32")
}
