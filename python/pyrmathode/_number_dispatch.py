"""Validate real inputs and select existing native functions without importing numpy."""

import inspect
import math
import sys
from collections.abc import Callable, Iterable, Mapping
from ctypes import Structure
from functools import wraps
from typing import Any

_F32_MAX = float.fromhex("0x1.fffffep127")


def _leaves(values: Iterable[Any]) -> Iterable[Any]:
    """Yield real scalar values, borrowing caller containers."""
    for value in values:
        if isinstance(value, (list, tuple, memoryview)) or hasattr(value, "typecode"):
            yield from value
        else:
            yield value


def _call(
    backend: Mapping[str, Callable],
    name: str,
    single: str | None,
    inputs: tuple,
    args: tuple,
) -> Any:
    """Check exact integer conversion and call the matching existing backend."""
    numpy = sys.modules.get("numpy")
    float32 = getattr(numpy, "float32", ())
    use_single, seen = single is not None, False
    for value in _leaves(inputs):
        seen = True
        if isinstance(value, bool):
            message = "bool is not a real number input"
            raise TypeError(message)
        if isinstance(value, int):
            try:
                exact = int(float(value)) == value
            except OverflowError:
                exact = False
            if not exact:
                message = "integer cannot be represented exactly as a float"
                raise ValueError(message)
        use_single = use_single and isinstance(value, float32)
    if not (use_single and seen):
        return backend[name](*args)
    for value in _leaves(inputs):
        if math.isfinite(value) and abs(value) > _F32_MAX:
            message = "real input is above the f32 range"
            raise ValueError(message)
    # Options contain native reals rather than Python scalar types. Match their ABI to the
    # selected callback and state precision, leaving the caller-owned record untouched.
    converted = []
    for arg in args:
        if isinstance(arg, Structure) and hasattr(arg, "rtol"):
            from ._native import TYPES

            arg = TYPES["rm_ode_options_f32"](
                arg.rtol,
                arg.atol,
                arg.first_step,
                arg.max_step,
                arg.max_steps,
            )
        converted.append(arg)
    return backend[single](*converted)


def _wrap(
    backend: Mapping[str, Callable], name: str, single: str | None, inputs: tuple
) -> Callable:
    """Build one signature-preserving wrapper around the selected native function."""
    signature = inspect.signature(backend[name])

    @wraps(backend[name])
    def call(*args: Any, **kwargs: Any) -> Any:
        values = signature.bind(*args, **kwargs).arguments
        return _call(
            backend, name, single, tuple(values[key] for key in inputs), tuple(values.values())
        )

    return call


def _build(backend: Mapping[str, Callable], forms: Mapping[str, tuple]) -> dict[str, Callable]:
    """Make the generated forms use the package's selected backend."""
    return {name: _wrap(backend, name, single, inputs) for name, (single, inputs) in forms.items()}
