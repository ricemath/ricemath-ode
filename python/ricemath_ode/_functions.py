"""ctypes bindings; callbacks borrow output views only until they return."""

import contextlib
import ctypes as c
import inspect
import sys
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
    _types = {
        "z": "size_t",
        "pz": "size_t *",
        "t": _scalar,
        "pt": _scalar + " *",
        "ctx": "void *",
        "rhs": "rm_ode_rhs" + _suffix,
        "opts": "rm_ode_options" + _suffix + " *",
        "stats": "rm_ode_stats *",
    }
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
        _fn = getattr(_native.LIB, _name)
        for _attr, _value in (("argtypes", [v[1] for v in _fields]), ("restype", c.c_int32)):
            setattr(_fn, _attr, _value)
_name = "rm_ode_rosenbrock23_work_len_f32"
_fields = next(v[1] for v in _native.PROTOTYPES if v[0] == "rm_ode_rosenbrock23_work_len")
_native.PROTOTYPES.append((_name, _fields, c.c_int32))
_fn = getattr(_native.LIB, _name)
for _attr, _value in (("argtypes", [v[1] for v in _fields]), ("restype", c.c_int32)):
    setattr(_fn, _attr, _value)

NAMES = [line.split(":")[0] for line in EXTRA] + [
    "lu_factor",
    "lu_solve",
    "rosenbrock23_work_len",
    "rosenbrock23_step",
    "rosenbrock23",
]


def callback(
    fn: Callable, kind: type, scalar: type[c.c_double] | type[c.c_float], failures: list
) -> object:
    """Keep the first callback exception and poison native derivative outputs."""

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
    """Prefer the original Python exception to the native derivative error."""
    if failures:
        raise failures[0]
    _errors.check(code, detail)


def signature_of(name: str, fields: list) -> inspect.Signature:
    """Hide C-only lengths, inferred dimensions and result pointers."""
    hidden = {"detail", "ctx", "out"} - set(
        {"rosenbrock23_step": "out"}.get(name.removesuffix("_f32"), "").split()
    )
    hidden.update({"n"} if any(key == "y" for key, _ in fields) else set())
    return inspect.Signature(
        [
            inspect.Parameter(key, inspect.Parameter.POSITIONAL_OR_KEYWORD)
            for key, _ in fields
            if key not in hidden and not key.endswith("_len")
        ]
    )


def make(name: str) -> object:
    """Bind a core signature to its ordered C prototype and caller-owned detail."""
    fields = next(fields for key, fields, _ in _native.PROTOTYPES if key == "rm_ode_" + name)
    signature = signature_of(name, fields)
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
                values[key] = callback(
                    values[key], kind, c.c_float if name.endswith("_f32") else c.c_double, failures
                )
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
        return getattr(result, "value", result)

    for attr, value in (("__name__", name), ("__signature__", signature)):
        setattr(call, attr, value)
    return call


FUNCTIONS = {name + suffix: make(name + suffix) for name in NAMES for suffix in ("", "_f32")}
