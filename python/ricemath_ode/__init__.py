"""Standard-library ctypes bindings to ricemath-ode, in both precisions."""

from . import _errors, _functions
from ._errors import OdeError as OdeError
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = LIB.rm_ode_version().decode()
__all__ = [name + suffix for name in _functions.FUNCTIONS for suffix in ("", "_f32")]
for _name in [*__all__, "Method", "Options", "EventOptions", "Accepted", "Stats", "Event"]:
    globals()[_name] = getattr(_functions, _name)
for _name in _errors.NAMES:
    globals()[_name] = getattr(_errors, _name)
