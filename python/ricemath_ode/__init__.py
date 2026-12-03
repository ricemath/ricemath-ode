"""Standard-library ctypes bindings to ricemath-ode, in both precisions."""

from . import _errors
from ._errors import OdeError as OdeError
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = LIB.rm_ode_version().decode()
__all__ = ["OdeError", "LibraryNotFoundError"]
__all__.extend(_errors.NAMES)
for _name in _errors.NAMES:
    globals()[_name] = getattr(_errors, _name)
