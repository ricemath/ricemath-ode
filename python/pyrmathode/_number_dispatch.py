"""Validate real inputs and select existing native functions without importing numpy."""

import inspect
import sys
from collections.abc import Callable, Iterable, Mapping
from ctypes import Structure
from functools import wraps
from typing import Any


def _leaves(values: Iterable[Any]) -> Iterable[Any]:
    """Yield real scalar values, borrowing caller containers."""
    for value in values:
        if (
            isinstance(value, (list, tuple, memoryview))
            or hasattr(value, "typecode")
            or getattr(value, "ndim", 0) > 0
        ):
            yield from value
        else:
            yield value


def _validate(value: object) -> None:
    """Refuse booleans and integers that lose bits in the floating ABI."""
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


def _options(arg: object) -> object:
    """Match an options record to the selected f32 callback and state ABI."""
    if isinstance(arg, Structure) and hasattr(arg, "rtol"):
        native = sys.modules[f"{__package__}._native"]
        return native.TYPES["rm_ode_options_f32"](
            arg.rtol,
            arg.atol,
            arg.first_step,
            arg.max_step,
            arg.max_steps,
        )
    return arg


def _call(
    backend: Mapping[str, Callable],
    name: str,
    single: str | None,
    inputs: tuple,
    args: tuple,
) -> object:
    """Check exact integer conversion and call the matching existing backend."""
    numpy = sys.modules.get("numpy")
    float32 = getattr(numpy, "float32", ())
    use_single, seen = single is not None, False
    for value in _leaves(inputs):
        seen = True
        _validate(value)
        use_single = use_single and isinstance(value, float32)
    if use_single and seen and single is not None:
        return backend[single](*(_options(arg) for arg in args))
    return backend[name](*args)


def _wrap(
    backend: Mapping[str, Callable],
    name: str,
    single: str | None,
    inputs: tuple,
) -> Callable:
    """Build one signature-preserving wrapper around the selected native function."""
    signature = inspect.signature(backend[name])

    @wraps(backend[name])
    def call(*args: object, **kwargs: object) -> object:
        values = signature.bind(*args, **kwargs).arguments
        return _call(
            backend, name, single, tuple(values[key] for key in inputs), tuple(values.values())
        )

    return call


def _build(backend: Mapping[str, Callable], forms: Mapping[str, tuple]) -> dict[str, Callable]:
    """Make the generated forms use the package's selected backend."""
    return {name: _wrap(backend, name, single, inputs) for name, (single, inputs) in forms.items()}
