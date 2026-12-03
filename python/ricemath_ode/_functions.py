"""One factory adapts Rust-shaped Python calls to the checked C ABI."""

import ctypes as c
import inspect
from dataclasses import fields, make_dataclass
from enum import IntEnum

from ._errors import check
from ._native import LIB, PROTOTYPES, TYPES

Method = IntEnum("Method", "BS23 DOPRI5 RKF45 CASH_KARP RK4", start=0)
Options = make_dataclass("Options", [("rtol", float, 1e-3), ("atol", float, 1e-6),
    ("first_step", float, 0.0), ("max_step", float, float("inf")), ("max_steps", int, 100000)], frozen=True)
Stats = make_dataclass("Stats", [(n, int) for n in "steps accepted rejected evaluations jacobians".split()], frozen=True)
Event = make_dataclass("Event", [("t", float), ("found", bool), ("stats", Stats)], frozen=True)
Accepted = make_dataclass("Accepted", [("t0", float), ("t1", float)] +
    [(n, tuple[float, ...]) for n in "y0 y1 f0 f1".split()], frozen=True)
EventOptions = make_dataclass("EventOptions", [("solve", Options, Options()), ("direction", int, 0)], frozen=True)
FUNCTIONS = {
    "error_norm": "err y0 y1 atol rtol", "initial_step": "f t0 t1 y0 f0 q options work",
    "hermite": "step t out", "step": "tableau f t h y k y_new err", "work_len": "stages n",
    "solve": "tableau f t0 t1 y options work", "solve_with": "tableau f t0 t1 y options work observe",
    "solve_dense": "tableau f t0 y t_out y_out options work",
    "solve_integral": "tableau f t0 t1 y integral options work",
    "solve_event": "tableau f g t0 t1 y options work",
    "solve_event_dir": "tableau f g t0 t1 y event_options work",
    "solve_fixed": "tableau f t0 t1 steps y work", "richardson_work_len": "stages n",
    "solve_fixed_richardson": "tableau f t0 t1 steps y err work",
}


def accepted(value: object) -> object:
    """Copy borrowed C step storage into an immutable Python value."""
    return Accepted(value.t0, value.t1, *(tuple(getattr(value, n)[:value.n]) for n in ("y0", "y1", "f0", "f1")))


def result(value: object) -> object:
    """Freeze native structs; scalar outputs become Python scalars."""
    if hasattr(value, "stats"):
        return Event(value.t, bool(value.found), result(value.stats))
    if hasattr(value, "steps"):
        return Stats(*(getattr(value, f.name) for f in fields(Stats)))
    return value.value


def factory(name: str, parameters: str, suffix: str) -> object:
    """Build a documented callable with explicit parameter names."""
    signature = inspect.Signature([inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD)
                                   for n in parameters.split()])
    native = "rm_ode_" + name + ("" if name.endswith("work_len") else suffix)
    proto = next(p for p in PROTOTYPES if p[0] == native)[1]
    real = c.c_float if suffix else c.c_double

    def invoke(*args: object, **kwargs: object) -> object:
        bound = dict(signature.bind(*args, **kwargs).arguments)
        bound["method"] = bound.get("tableau")
        if name == "initial_step":
            bound["y"] = bound["y0"]
        if "event_options" in bound:
            bound["options"], bound["direction"] = bound["event_options"].solve, bound["event_options"].direction
        n = len(bound.get("y", bound.get("y0", bound.get("out", ()))))
        bound["n"], bound["ctx"] = n, None
        errors, copies, keep, arguments = [], [], [], []

        def callback(role: str, fn: object, kind: type) -> object:
            def call(*items: object) -> object:
                try:
                    if errors:
                        raise errors[0]
                    if role == "observe":
                        return int(bool(fn(accepted(items[0].contents))))
                    t, y = items[:2]
                    size = items[-2]
                    if role == "g":
                        return fn(t, tuple(y[:size]))
                    fn(t, tuple(y[:size]), (real * size).from_address(c.addressof(items[2].contents)))
                except BaseException as exc:
                    if not errors:
                        errors.append(exc)
                    if role == "f":
                        for i in range(items[-2]):
                            items[2][i] = float("nan")
                    return 1 if role == "observe" else float("nan")
                return None
            return kind(call)

        for key, kind in proto:
            if key == "detail":
                value = TYPES["rm_ode_error_detail"]()
                detail = value
            elif key == "out" and name != "hermite":
                value = kind._type_()
                output = value
            elif key in ("f", "g", "observe"):
                value = callback(key, bound[key], kind)
            elif key == "options":
                value = kind._type_(*(getattr(bound[key], f.name) for f in fields(Options)))
            elif key == "step":
                step = bound[key]
                arrays = [(real * len(getattr(step, a)))(*getattr(step, a)) for a in ("y0", "y1", "f0", "f1")]
                if len({len(a) for a in arrays}) != 1:
                    message = "accepted step arrays must have matching lengths"
                    raise ValueError(message)
                keep.extend(arrays)
                value = kind._type_(step.t0, step.t1, *arrays, len(arrays[0]))
            elif key.endswith("_len"):
                value = len(bound[key[:-4]])
            else:
                value = bound[key]
                if isinstance(value, (list, tuple)):
                    if key in ("y0", "y1", "f0", "y_new", "err") and len(value) < n:
                        message = f"{key} must hold at least {n} entries"
                        raise ValueError(message)
                    value = (real * len(value))(*value)
                    if isinstance(bound[key], list):
                        copies.append((bound[key], value))
            keep.append(value)
            arguments.append(value)
        code = getattr(LIB, native)(*arguments)
        for destination, source in copies:
            destination[:] = source
        if errors:
            raise errors[0]
        check(code, detail)
        return None if name in ("step", "hermite") else result(output)

    invoke.__name__, invoke.__doc__, invoke.__signature__ = name + suffix, f"Call {native}; mutable lists are updated in place.", signature
    return invoke


for _name, _parameters in FUNCTIONS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = factory(_name, _parameters, _suffix)
