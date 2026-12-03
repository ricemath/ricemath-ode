"""Linear algebra and Rosenbrock integration; mutable lists are updated in place."""

from . import _errors
from ._functions import FUNCTIONS

globals().update(FUNCTIONS)
globals().update(zip(_errors.NAMES, _errors.ERRORS, strict=True))
OdeError = _errors.OdeError
__all__ = list(FUNCTIONS) + list(_errors.NAMES) + ["OdeError"]
