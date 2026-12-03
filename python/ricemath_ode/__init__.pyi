from collections.abc import Callable, Sequence
from ctypes import Structure
from typing import TypeAlias

from ._errors import OdeError as OdeError

class InvalidInputError(OdeError): ...
class StepSizeTooSmallError(OdeError): ...
class TooManyStepsError(OdeError): ...
class NonFiniteValueError(OdeError): ...
class SingularMatrixError(OdeError): ...
class NullPointerError(OdeError): ...
class PanicError(OdeError): ...
class UnknownError(OdeError): ...

_T: TypeAlias = float
_O: TypeAlias = Structure
_F: TypeAlias = list[float]
_I: TypeAlias = list[int]
_R: TypeAlias = Callable[[float, Sequence[float], _F], None]
_J: TypeAlias = Callable[[float, Sequence[float], _F, _F], None]

def lu_factor(a: _F, n: int, pivots: _I) -> None: ...

lu_factor_f32 = lu_factor

def lu_solve(a: _F, n: int, pivots: _I, b: _F) -> None: ...

lu_solve_f32 = lu_solve

def band_len(n: int, kl: int, ku: int) -> int: ...

band_len_f32 = band_len

def band_lu_factor(ab: _F, n: int, kl: int, ku: int, pivots: _I) -> None: ...

band_lu_factor_f32 = band_lu_factor

def band_lu_solve(ab: _F, n: int, kl: int, ku: int, pivots: _I, b: _F) -> None: ...

band_lu_solve_f32 = band_lu_solve

def lu_det(a: _F, n: int, pivots: _I) -> float: ...

lu_det_f32 = lu_det

def lu_solve_transpose(a: _F, n: int, pivots: _I, b: _F) -> None: ...

lu_solve_transpose_f32 = lu_solve_transpose

def band_lu_det(ab: _F, n: int, kl: int, ku: int, pivots: _I) -> float: ...

band_lu_det_f32 = band_lu_det

def matrix_norm1(a: _F, n: int) -> float: ...

matrix_norm1_f32 = matrix_norm1

def lu_rcond1(a: _F, n: int, pivots: _I, anorm: float, work: _F) -> float: ...

lu_rcond1_f32 = lu_rcond1

def rosenbrock23_work_len(n: int) -> int: ...

rosenbrock23_work_len_f32 = rosenbrock23_work_len

def fd_jacobian(f: _R, t: _T, y: _F, f0: _F, jy: _F, jt: _F, work: _F) -> None: ...

fd_jacobian_f32 = fd_jacobian

def rosenbrock23_step(
    f: _R, jac: _J, t: _T, h: _T, y: _F, out: _F, work: _F, pivots: _I
) -> None: ...

rosenbrock23_step_f32 = rosenbrock23_step

def rosenbrock23(
    f: _R, jac: _J, t0: _T, t1: _T, y: _F, options: _O, work: _F, pivots: _I
) -> Structure: ...

rosenbrock23_f32 = rosenbrock23

def rosenbrock23_fd_work_len(n: int) -> int: ...

rosenbrock23_fd_work_len_f32 = rosenbrock23_fd_work_len

def rosenbrock23_fd(
    f: _R, t0: _T, t1: _T, y: _F, options: _O, work: _F, pivots: _I
) -> Structure: ...

rosenbrock23_fd_f32 = rosenbrock23_fd
