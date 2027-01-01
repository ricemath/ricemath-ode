"""ctypes bindings; callbacks borrow output views only until they return."""

import contextlib
import ctypes as c
import inspect
from collections.abc import Callable
from typing import cast

from . import _errors, _native

# Appended C declarations: p means pointer, t means the selected precision.
EXTRA = """band_len:n/z,kl/z,ku/z,out/pz
rosenbrock23_fd_work_len:n/z,out/pz
band_lu_factor:ab/pt,ab_len/z,n/z,kl/z,ku/z,pivots/pz,pivots_len/z
band_lu_solve:ab/pt,ab_len/z,n/z,kl/z,ku/z,pivots/pz,pivots_len/z,b/pt,b_len/z
lu_det:a/pt,a_len/z,n/z,pivots/pz,pivots_len/z,out/pt
lu_solve_transpose:a/pt,a_len/z,n/z,pivots/pz,pivots_len/z,b/pt,b_len/z
band_lu_det:ab/pt,ab_len/z,n/z,kl/z,ku/z,pivots/pz,pivots_len/z,out/pt
matrix_norm1:a/pt,a_len/z,n/z,out/pt
lu_rcond1:a/pt,a_len/z,n/z,pivots/pz,pivots_len/z,anorm/t,work/pt,work_len/z,out/pt
fd_jacobian:f/rhs,ctx/ctx,t/t,y/pt,n/z,f0/pt,f0_len/z,jy/pt,jy_len/z,jt/pt,jt_len/z,work/pt,work_len/z
rosenbrock23_fd:f/rhs,ctx/ctx,t0/t,t1/t,y/pt,n/z,options/opts,work/pt,work_len/z,pivots/pz,pivots_len/z,out/stats""".splitlines()
for _suffix, _scalar in (("", "double"), ("_f32", "float")):
    _types = dict(
        pair.split("=")
        for pair in (
            f"z=size_t;pz=size_t *;t={_scalar};pt={_scalar} *;ctx=void *;"
            f"rhs=rm_ode_rhs{_suffix};opts=rm_ode_options{_suffix} *;stats=rm_ode_stats *"
        ).split(";")
    )
    for _row in EXTRA:
        _base, _args = _row.split(":")
        _fields = [
            (key, _native.kind(_types[code]))
            for token in _args.replace(" ", "").split(",")
            for key, code in (token.split("/"),)
        ]
        _fields.append(("detail", c.POINTER(_native.TYPES["rm_ode_error_detail"])))
        _name = "rm_ode_" + _base + _suffix
        _native.PROTOTYPES.append((_name, _fields, c.c_int32))
_fields = next(v[1] for v in _native.PROTOTYPES if v[0] == "rm_ode_rosenbrock23_work_len")
_native.PROTOTYPES.append(("rm_ode_rosenbrock23_work_len_f32", _fields, c.c_int32))
for _name, _fields, _ret in _native.PROTOTYPES:
    for _attr, _value in (("argtypes", [v[1] for v in _fields]), ("restype", _ret)):
        setattr(getattr(_native.LIB, _name), _attr, _value)

SIGNATURES = """default_options:/
validate_options:options/
error_norm:err,y0,y1,atol,rtol/
lu_factor:a,n,pivots/a pivots
lu_solve:a,n,pivots,b/b
band_len:n,kl,ku/
band_lu_factor:ab,n,kl,ku,pivots/ab pivots
band_lu_solve:ab,n,kl,ku,pivots,b/b
lu_det:a,n,pivots/
lu_solve_transpose:a,n,pivots,b/b
band_lu_det:ab,n,kl,ku,pivots/
matrix_norm1:a,n/
lu_rcond1:a,n,pivots,anorm,work/work
rosenbrock23_work_len:n/
fd_jacobian:f,t,y,f0,jy,jt,work/jy jt work
rosenbrock23_step:f,jac,t,h,y,out,work,pivots/out work pivots
rosenbrock23:f,jac,t0,t1,y,options,work,pivots/y work pivots
rosenbrock23_fd_work_len:n/
rosenbrock23_fd:f,t0,t1,y,options,work,pivots/y work pivots"""


def callback(fn: Callable, kind: type, failures: list) -> object:
    """Keep the first callback exception and poison native derivative outputs."""
    scalar = kind._argtypes_[1]._type_

    def invoke(t: float, y: c.c_void_p, *args: object) -> None:
        *outputs, n, _ctx = args
        n = cast("int", n)
        lengths = [n] if len(outputs) == 1 else [n * n, n]
        views = [
            c.cast(cast("c.c_void_p", p), c.POINTER(scalar * size)).contents
            for p, size in zip(outputs, lengths, strict=True)
        ]
        if not failures:
            with contextlib.suppress(BaseException):
                try:
                    fn(t, tuple(c.cast(y, c.POINTER(scalar))[:n]), *views)
                except BaseException as error:
                    failures.append(error)
                    raise
                return
        for view in views:
            for i in range(len(view)):
                view[i] = float("nan")

    return kind(invoke)


def input_lengths(name: str, values: dict) -> None:
    """Set the dimension and reject mismatched norm buffers before the C call."""
    values.setdefault("n", len(values.get("y", values.get("err", ()))))
    if name.removesuffix("_f32") == "error_norm" and any(
        len(values[key]) != values["n"] for key in ("y0", "y1")
    ):
        message = "error_norm inputs must have equal lengths"
        raise ValueError(message)


def make(name: str, params: str) -> Callable[..., object]:
    """Bind a core signature to its ordered C prototype and caller-owned detail."""
    params, writes = params.split("/")
    fields = next(fields for key, fields, _ in _native.PROTOTYPES if key == "rm_ode_" + name)
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD)
            for p in filter(None, params.split(","))
        ]
    )
    native = getattr(_native.LIB, "rm_ode_" + name)

    def call(*args: object, **kwargs: object) -> object:
        values = signature.bind(*args, **kwargs).arguments
        input_lengths(name, values)
        values["ctx"], values["detail"] = None, _native.TYPES["rm_ode_error_detail"]()
        copies, failures = {}, []
        result = None
        for key, kind in fields:
            if key.endswith("_len"):
                values[key] = len(values[key[:-4]])
            elif key in ("f", "jac"):
                values[key] = callback(values[key], kind, failures)
            elif key == "out" and key not in values:
                result = kind._type_()
                values[key] = result
            elif isinstance(values.get(key), (list, tuple)):
                copies[key] = values[key]
                values[key] = (kind._type_ * len(values[key]))(*values[key])
        code = native(*(values[key] for key, _ in fields))
        for key, original in copies.items():
            if key in writes.split() and isinstance(original, list):
                original[:] = values[key][:]
        if failures:
            raise failures[0]
        _errors.check(code, values["detail"])
        return getattr(result, "value", result)

    call.__dict__["__signature__"] = signature
    return call


FUNCTIONS = {
    name + suffix: make(name + suffix, params)
    for row in SIGNATURES.splitlines()
    for name, params in (row.split(":"),)
    for suffix in ("", "_f32")
}

for _name, _params in (
    ("method_stages", "method/"),
    ("work_len", "stages,n/"),
    ("richardson_work_len", "stages,n/"),
):
    FUNCTIONS[_name] = make(_name, _params)


def version() -> str:
    """Return the version of the loaded C library."""
    return _native.LIB.rm_ode_version().decode()


FUNCTIONS["version"] = version
