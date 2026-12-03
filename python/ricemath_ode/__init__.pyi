from collections.abc import Callable, MutableSequence, Sequence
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

Floats: TypeAlias = MutableSequence[float]
Pivots: TypeAlias = MutableSequence[int]
Rhs: TypeAlias = Callable[[float, Sequence[float], Floats], None]
Jac: TypeAlias = Callable[[float, Sequence[float], Floats, Floats], None]

def lu_factor(a: Floats, n: int, pivots: Pivots) -> None: ...
def lu_factor_f32(a: Floats, n: int, pivots: Pivots) -> None: ...
def lu_solve(a: Floats, n: int, pivots: Pivots, b: Floats) -> None: ...
def lu_solve_f32(a: Floats, n: int, pivots: Pivots, b: Floats) -> None: ...
def band_len(n: int, kl: int, ku: int) -> int: ...
def band_len_f32(n: int, kl: int, ku: int) -> int: ...
def band_lu_factor(ab: Floats, n: int, kl: int, ku: int, pivots: Pivots) -> None: ...
def band_lu_factor_f32(ab: Floats, n: int, kl: int, ku: int, pivots: Pivots) -> None: ...
def band_lu_solve(
    ab: Floats,
    n: int,
    kl: int,
    ku: int,
    pivots: Pivots,
    b: Floats,
) -> None: ...
def band_lu_solve_f32(
    ab: Floats,
    n: int,
    kl: int,
    ku: int,
    pivots: Pivots,
    b: Floats,
) -> None: ...
def lu_det(a: Floats, n: int, pivots: Pivots) -> float: ...
def lu_det_f32(a: Floats, n: int, pivots: Pivots) -> float: ...
def lu_solve_transpose(a: Floats, n: int, pivots: Pivots, b: Floats) -> None: ...
def lu_solve_transpose_f32(a: Floats, n: int, pivots: Pivots, b: Floats) -> None: ...
def band_lu_det(ab: Floats, n: int, kl: int, ku: int, pivots: Pivots) -> float: ...
def band_lu_det_f32(ab: Floats, n: int, kl: int, ku: int, pivots: Pivots) -> float: ...
def matrix_norm1(a: Floats, n: int) -> float: ...
def matrix_norm1_f32(a: Floats, n: int) -> float: ...
def lu_rcond1(
    a: Floats,
    n: int,
    pivots: Pivots,
    anorm: float,
    work: Floats,
) -> float: ...
def lu_rcond1_f32(
    a: Floats,
    n: int,
    pivots: Pivots,
    anorm: float,
    work: Floats,
) -> float: ...
def rosenbrock23_work_len(n: int) -> int: ...
def rosenbrock23_work_len_f32(n: int) -> int: ...
def fd_jacobian(
    f: Rhs,
    t: float,
    y: Floats,
    f0: Floats,
    jy: Floats,
    jt: Floats,
    work: Floats,
) -> None: ...
def fd_jacobian_f32(
    f: Rhs,
    t: float,
    y: Floats,
    f0: Floats,
    jy: Floats,
    jt: Floats,
    work: Floats,
) -> None: ...
def rosenbrock23_step(
    f: Rhs,
    jac: Jac,
    t: float,
    h: float,
    y: Floats,
    out: Floats,
    work: Floats,
    pivots: Pivots,
) -> None: ...
def rosenbrock23_step_f32(
    f: Rhs,
    jac: Jac,
    t: float,
    h: float,
    y: Floats,
    out: Floats,
    work: Floats,
    pivots: Pivots,
) -> None: ...
def rosenbrock23(
    f: Rhs,
    jac: Jac,
    t0: float,
    t1: float,
    y: Floats,
    options: Structure,
    work: Floats,
    pivots: Pivots,
) -> Structure: ...
def rosenbrock23_f32(
    f: Rhs,
    jac: Jac,
    t0: float,
    t1: float,
    y: Floats,
    options: Structure,
    work: Floats,
    pivots: Pivots,
) -> Structure: ...
def rosenbrock23_fd_work_len(n: int) -> int: ...
def rosenbrock23_fd_work_len_f32(n: int) -> int: ...
def rosenbrock23_fd(
    f: Rhs,
    t0: float,
    t1: float,
    y: Floats,
    options: Structure,
    work: Floats,
    pivots: Pivots,
) -> Structure: ...
def rosenbrock23_fd_f32(
    f: Rhs,
    t0: float,
    t1: float,
    y: Floats,
    options: Structure,
    work: Floats,
    pivots: Pivots,
) -> Structure: ...
