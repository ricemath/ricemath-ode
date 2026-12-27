"""Exceptions retain the status and caller-owned details of each C call."""

from typing import Protocol

from ._native import LIB


class _Detail(Protocol):
    """Layout of the C error-detail struct that the ctypes layer passes in."""

    field: bytes
    reason: bytes
    set: int


class OdeError(Exception):
    """A native failure, with only numeric fields marked present by C."""

    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, status: int, detail: _Detail) -> None:
        """Copy details before the native call's temporary storage expires."""
        self.status, self.kind = status, status & 255
        self.kind_name = LIB.rm_ode_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


NAMES = (
    "InvalidInputError",
    "StepSizeTooSmallError",
    "TooManyStepsError",
    "NonFiniteValueError",
    "SingularMatrixError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
ERRORS = [
    type(
        name,
        (OdeError, ValueError if i in (0, 5) else ArithmeticError),
        {"__module__": __name__, "__doc__": f"C error kind {i + 1}."},
    )
    for i, name in enumerate(NAMES)
]
globals().update(zip(NAMES, ERRORS, strict=True))


def check(code: int, detail: _Detail) -> None:
    """Raise the native error subclass on failure."""
    if code:
        raise (
            ERRORS[code - 1 & 255](code, detail) if 1 <= code & 255 <= 8 else OdeError(code, detail)
        )
