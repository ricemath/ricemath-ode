"""One factory adapts Rust-shaped Python calls to the checked C ABI."""

import ctypes as c
import inspect
import sys
from contextlib import suppress
from dataclasses import fields, make_dataclass
from enum import IntEnum

from ._errors import check
from ._native import LIB, PROTOTYPES, TYPES

Method = IntEnum("Method", "BS23 DOPRI5 RKF45 CASH_KARP RK4", start=0)
Options = make_dataclass(
    "Options",
    [
        ("rtol", float, 1e-3),
        ("atol", float, 1e-6),
        ("first_step", float, 0.0),
        ("max_step", float, float("inf")),
        ("max_steps", int, 100000),
    ],
    frozen=True,
)
Stats = make_dataclass(
    "Stats",
    [(n, int) for n in ["steps", "accepted", "rejected", "evaluations", "jacobians"]],
    frozen=True,
)
Event = make_dataclass("Event", [("t", float), ("found", bool), ("stats", Stats)], frozen=True)
Accepted = make_dataclass(
    "Accepted",
    [("t0", float), ("t1", float)] + [(n, tuple[float, ...]) for n in ["y0", "y1", "f0", "f1"]],
    frozen=True,
)
EventOptions = make_dataclass(
    "EventOptions", [("solve", Options, Options()), ("direction", int, 0)], frozen=True
)
FUNCTIONS = {
    "error_norm": "err y0 y1 atol rtol",
    "initial_step": "f t0 t1 y0 f0 q options work",
    "hermite": "step t out",
    "step": "tableau f t h y k y_new err",
    "work_len": "stages n",
    "solve": "tableau f t0 t1 y options work",
    "solve_with": "tableau f t0 t1 y options work observe",
    "solve_dense": "tableau f t0 y t_out y_out options work",
    "solve_integral": "tableau f t0 t1 y integral options work",
    "solve_event": "tableau f g t0 t1 y options work",
    "solve_event_dir": "tableau f g t0 t1 y event_options work",
    "solve_fixed": "tableau f t0 t1 steps y work",
    "richardson_work_len": "stages n",
    "solve_fixed_richardson": "tableau f t0 t1 steps y err work",
}


def accepted(value: object) -> object:
    """Copy borrowed C step storage into an immutable Python value."""
    return Accepted(
        value.t0, value.t1, *(tuple(getattr(value, n)[: value.n]) for n in ("y0", "y1", "f0", "f1"))
    )


def result(value: object) -> object:
    """Freeze native structs; scalar outputs become Python scalars."""
    if hasattr(value, "stats"):
        return Event(value.t, bool(value.found), result(value.stats))
    if hasattr(value, "steps"):
        return Stats(*(getattr(value, f.name) for f in fields(Stats)))
    return value.value


class Call:
    """Storage owned by one in-progress call, including nested calls."""

    def __init__(self, bound: dict[str, object], real: type) -> None:
        """Normalize Rust parameter names without allocating native work storage."""
        self.bound, self.real = bound, real
        self.errors, self.copies, self.keep = [], [], []
        bound["method"] = bound.get("tableau")
        if "y0" in bound and "f0" in bound:
            bound["y"] = bound["y0"]
        if "event_options" in bound:
            event = bound["event_options"]
            bound["options"], bound["direction"] = event.solve, event.direction
        self.n = len(bound.get("y", bound.get("y0", bound.get("out", ()))))
        bound.setdefault("n", self.n)
        bound["ctx"] = None
        self.detail = TYPES["rm_ode_error_detail"]()
        self.output = None

    def callback(self, role: str, fn: object, kind: type) -> object:
        """Contain every Python exception and restore its identity after C returns."""

        def call(*items: object) -> object:
            with suppress(BaseException):
                try:
                    return self.dispatch(role, fn, items)
                finally:
                    error = sys.exc_info()[1]
                    if error is not None and not self.errors:
                        self.errors.append(error)
            if role == "f":
                for i in range(items[-2]):
                    items[2][i] = float("nan")
            return 1 if role == "observe" else float("nan")

        return kind(call)

    def dispatch(self, role: str, fn: object, items: tuple[object, ...]) -> object:
        """Invoke callbacks with borrowed outputs and copied immutable inputs."""
        if self.errors:
            raise self.errors[0]
        if role == "observe":
            return int(bool(fn(accepted(items[0].contents))))
        t, y = items[:2]
        size = items[-2]
        if role == "g":
            return fn(t, tuple(y[:size]))
        fn(t, tuple(y[:size]), (self.real * size).from_address(c.addressof(items[2].contents)))
        return None

    def step_value(self, kind: type) -> object:
        """Own all endpoint arrays for the duration of a Hermite call."""
        step = self.bound["step"]
        arrays = [
            (self.real * len(getattr(step, a)))(*getattr(step, a)) for a in ("y0", "y1", "f0", "f1")
        ]
        if len({len(a) for a in arrays}) != 1:
            message = "accepted step arrays must have matching lengths"
            raise ValueError(message)
        self.keep.extend(arrays)
        return kind._type_(step.t0, step.t1, *arrays, len(arrays[0]))

    def array(self, key: str) -> object:
        """Copy sequences to disjoint native storage and retain mutable destinations."""
        value = self.bound[key]
        if not isinstance(value, (list, tuple)):
            return value
        if key in ("y0", "y1", "f0", "y_new", "err") and len(value) < self.n:
            message = f"{key} must hold at least {self.n} entries"
            raise ValueError(message)
        native = (self.real * len(value))(*value)
        if isinstance(value, list):
            self.copies.append((value, native))
        return native

    def argument(self, key: str, kind: type, name: str) -> object:
        """Convert one argument according to its declared ABI role."""
        if key == "detail":
            return self.detail
        if key == "out" and name != "hermite":
            self.output = kind._type_()
            return self.output
        if key in ("f", "g", "observe"):
            return self.callback(key, self.bound[key], kind)
        if key == "options":
            return kind._type_(*(getattr(self.bound[key], f.name) for f in fields(Options)))
        if key == "step":
            value = self.step_value(kind)
        elif key.endswith("_len"):
            value = len(self.bound[key[:-4]])
        else:
            value = self.array(key)
        return value


def factory(name: str, parameters: str, suffix: str) -> object:
    """Build a documented callable with explicit parameter names."""
    signature = inspect.Signature(
        [inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD) for n in parameters.split()]
    )
    native = "rm_ode_" + name + ("" if name.endswith("work_len") else suffix)
    proto = next(p for p in PROTOTYPES if p[0] == native)[1]

    def invoke(*args: object, **kwargs: object) -> object:
        call = Call(
            dict(signature.bind(*args, **kwargs).arguments), c.c_float if suffix else c.c_double
        )
        arguments = [call.argument(key, kind, name) for key, kind in proto]
        code = getattr(LIB, native)(*arguments)
        for destination, source in call.copies:
            destination[:] = source
        if call.errors:
            raise call.errors[0]
        check(code, call.detail)
        return None if call.output is None else result(call.output)

    invoke.__name__ = name + suffix
    invoke.__doc__ = f"Call {native}; mutable lists are updated in place."
    invoke.__signature__ = signature
    return invoke


for _name, _parameters in FUNCTIONS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = factory(_name, _parameters, _suffix)
