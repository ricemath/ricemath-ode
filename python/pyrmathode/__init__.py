"""Linear algebra and Rosenbrock integration; mutable lists are updated in place.

The functions come from the pyo3 module ``pyrmathode._native_pyo3`` when it is present,
else from the ctypes layer over the C library. Both give the same names, parameters,
error classes and messages.
"""

import importlib

try:
    _errors = importlib.import_module(f"{__name__}._native_pyo3")
except ImportError:
    from . import _errors
    from ._functions import FUNCTIONS as _FUNCTIONS
else:
    _FUNCTIONS = {
        name: value
        for name, value in vars(_errors).items()
        if callable(value)
        and not isinstance(value, type)
        and not name.startswith(("_", "testing_"))
    }

globals().update(_FUNCTIONS)
globals().update(zip(_errors.NAMES, _errors.ERRORS, strict=True))
OdeError = _errors.OdeError

from ._number_dispatch import _build
from ._number_forms import _FORMS

globals().update(_build(_FUNCTIONS, _FORMS))
