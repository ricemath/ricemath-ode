"""Typed signatures of the linear algebra and Rosenbrock bindings."""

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

Rhs: TypeAlias = Callable[[float, Sequence[float], MutableSequence[float]], None]
Jac: TypeAlias = Callable[
    [float, Sequence[float], MutableSequence[float], MutableSequence[float]], None
]

def lu_factor(a: MutableSequence[float], n: int, pivots: MutableSequence[int]) -> None: ...
def lu_factor_f32(a: MutableSequence[float], n: int, pivots: MutableSequence[int]) -> None: ...
def lu_solve(
    a: MutableSequence[float], n: int, pivots: MutableSequence[int], b: MutableSequence[float]
) -> None: ...
def lu_solve_f32(
    a: MutableSequence[float], n: int, pivots: MutableSequence[int], b: MutableSequence[float]
) -> None: ...
def band_len(n: int, kl: int, ku: int) -> int: ...
def band_len_f32(n: int, kl: int, ku: int) -> int: ...
def band_lu_factor(
    ab: MutableSequence[float], n: int, kl: int, ku: int, pivots: MutableSequence[int]
) -> None: ...
def band_lu_factor_f32(
    ab: MutableSequence[float], n: int, kl: int, ku: int, pivots: MutableSequence[int]
) -> None: ...
def band_lu_solve(
    ab: MutableSequence[float],
    n: int,
    kl: int,
    ku: int,
    pivots: MutableSequence[int],
    b: MutableSequence[float],
) -> None: ...
def band_lu_solve_f32(
    ab: MutableSequence[float],
    n: int,
    kl: int,
    ku: int,
    pivots: MutableSequence[int],
    b: MutableSequence[float],
) -> None: ...
def lu_det(a: MutableSequence[float], n: int, pivots: MutableSequence[int]) -> float: ...
def lu_det_f32(a: MutableSequence[float], n: int, pivots: MutableSequence[int]) -> float: ...
def lu_solve_transpose(
    a: MutableSequence[float], n: int, pivots: MutableSequence[int], b: MutableSequence[float]
) -> None: ...
def lu_solve_transpose_f32(
    a: MutableSequence[float], n: int, pivots: MutableSequence[int], b: MutableSequence[float]
) -> None: ...
def band_lu_det(
    ab: MutableSequence[float], n: int, kl: int, ku: int, pivots: MutableSequence[int]
) -> float: ...
def band_lu_det_f32(
    ab: MutableSequence[float], n: int, kl: int, ku: int, pivots: MutableSequence[int]
) -> float: ...
def matrix_norm1(a: MutableSequence[float], n: int) -> float: ...
def matrix_norm1_f32(a: MutableSequence[float], n: int) -> float: ...
def lu_rcond1(
    a: MutableSequence[float],
    n: int,
    pivots: MutableSequence[int],
    anorm: float,
    work: MutableSequence[float],
) -> float: ...
def lu_rcond1_f32(
    a: MutableSequence[float],
    n: int,
    pivots: MutableSequence[int],
    anorm: float,
    work: MutableSequence[float],
) -> float: ...
def rosenbrock23_work_len(n: int) -> int: ...
def rosenbrock23_work_len_f32(n: int) -> int: ...
def fd_jacobian(
    f: Rhs,
    t: float,
    y: MutableSequence[float],
    f0: MutableSequence[float],
    jy: MutableSequence[float],
    jt: MutableSequence[float],
    work: MutableSequence[float],
) -> None: ...
def fd_jacobian_f32(
    f: Rhs,
    t: float,
    y: MutableSequence[float],
    f0: MutableSequence[float],
    jy: MutableSequence[float],
    jt: MutableSequence[float],
    work: MutableSequence[float],
) -> None: ...
def rosenbrock23_step(
    f: Rhs,
    jac: Jac,
    t: float,
    h: float,
    y: MutableSequence[float],
    out: MutableSequence[float],
    work: MutableSequence[float],
    pivots: MutableSequence[int],
) -> None: ...
def rosenbrock23_step_f32(
    f: Rhs,
    jac: Jac,
    t: float,
    h: float,
    y: MutableSequence[float],
    out: MutableSequence[float],
    work: MutableSequence[float],
    pivots: MutableSequence[int],
) -> None: ...
def rosenbrock23(
    f: Rhs,
    jac: Jac,
    t0: float,
    t1: float,
    y: MutableSequence[float],
    options: Structure,
    work: MutableSequence[float],
    pivots: MutableSequence[int],
) -> Structure: ...
def rosenbrock23_f32(
    f: Rhs,
    jac: Jac,
    t0: float,
    t1: float,
    y: MutableSequence[float],
    options: Structure,
    work: MutableSequence[float],
    pivots: MutableSequence[int],
) -> Structure: ...
def rosenbrock23_fd_work_len(n: int) -> int: ...
def rosenbrock23_fd_work_len_f32(n: int) -> int: ...
def rosenbrock23_fd(
    f: Rhs,
    t0: float,
    t1: float,
    y: MutableSequence[float],
    options: Structure,
    work: MutableSequence[float],
    pivots: MutableSequence[int],
) -> Structure: ...
def rosenbrock23_fd_f32(
    f: Rhs,
    t0: float,
    t1: float,
    y: MutableSequence[float],
    options: Structure,
    work: MutableSequence[float],
    pivots: MutableSequence[int],
) -> Structure: ...
