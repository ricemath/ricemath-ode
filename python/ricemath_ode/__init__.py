"""Linear algebra and Rosenbrock integration over the C library.

Pass lists for writable buffers; they are updated in place. Scalar functions
return numbers, drivers return native Stats objects, and other calls return None.
Options are ctypes structs from the native ABI; no array dependency is required.
"""

from . import _errors
from ._functions import FUNCTIONS

globals().update(FUNCTIONS)
globals().update(zip(_errors.NAMES, _errors.ERRORS, strict=True))
OdeError = _errors.OdeError
__all__ = list(FUNCTIONS) + list(_errors.NAMES) + ["OdeError"]
