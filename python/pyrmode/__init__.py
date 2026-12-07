"""Linear algebra and Rosenbrock integration; mutable lists are updated in place."""

from . import _errors
from ._functions import FUNCTIONS as _FUNCTIONS

globals().update(_FUNCTIONS)
globals().update(zip(_errors.NAMES, _errors.ERRORS, strict=True))
OdeError = _errors.OdeError
