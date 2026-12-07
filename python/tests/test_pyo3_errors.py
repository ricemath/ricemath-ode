"""The exception classes of the pyo3 module equal those of the ctypes layer (pyrmode._errors)."""

import importlib
import importlib.machinery
import os
import pathlib

import pyrmode
import pytest
from pyrmode import _errors
from pyrmode._native import TYPES

# tools/gate.sh builds the pyo3 module and names the folder that holds pyrmode/_native_pyo3.
PYO3_DIR = os.environ.get("RICEMATH_ODE_PYO3_DIR")
if not PYO3_DIR:
    pytest.skip("RICEMATH_ODE_PYO3_DIR is not set", allow_module_level=True)
pyrmode.__path__.append(str(pathlib.Path(PYO3_DIR, "pyrmode")))
native = importlib.import_module("pyrmode._native_pyo3")
CORE = range(native.testing_core_error_count())
# Statuses with no core error: kinds 6 to 8 of the C library, and three outside the kinds.
OTHER = (6, 774, 7, 8, 9, 511, 512)


def mro_names(cls: type) -> list[str]:
    """Return the class names of the method resolution order."""
    return [c.__name__ for c in cls.__mro__]


def test_module_and_classes_equal_errors_py() -> None:
    """The module is a compiled extension; each class has the name, bases and kind of errors.py."""
    assert isinstance(native.__loader__, importlib.machinery.ExtensionFileLoader)
    assert str(native.__file__).endswith(tuple(importlib.machinery.EXTENSION_SUFFIXES))
    assert native.NAMES == _errors.NAMES
    assert mro_names(native.OdeError) == mro_names(_errors.OdeError)
    for kind, (cls, ctypes_cls) in enumerate(
        zip(native.ERRORS, _errors.ERRORS, strict=True), 1
    ):
        assert getattr(native, ctypes_cls.__name__) is cls
        assert cls.__bases__ == (native.OdeError, ctypes_cls.__bases__[1])
        assert mro_names(cls) == mro_names(ctypes_cls)
        assert (cls.__doc__, cls.__module__) == (
            f"C error kind {kind}.",
            native.__name__,
        )
        with pytest.raises(cls) as raised:
            native.testing_raise_status(kind + 256, "field", "reason")
        assert (raised.value.kind, raised.value.status) == (kind, kind + 256)


@pytest.mark.parametrize(
    ("core", "n"), [(True, n) for n in CORE] + [(False, n) for n in OTHER]
)
def test_error_raises_the_ctypes_class_message_and_fields(
    *, core: bool, n: int
) -> None:
    """A Rust core error or other status raises the class, message and fields of its C status."""
    other = {"code": n, "field": b"out", "reason": "été".encode()}
    fields = native.testing_core_error_detail(n) if core else other
    with pytest.raises(_errors.OdeError) as expected:
        _errors.check(fields["code"], TYPES["rm_ode_error_detail"](**fields))
    with pytest.raises(native.OdeError) as raised:
        native.testing_raise_core_error(n) if core else native.testing_raise_status(
            n, "out", "été"
        )
    got, want = raised.value, expected.value
    assert mro_names(type(got)) == mro_names(type(want))
    assert type(got).__bases__[1:] == type(want).__bases__[1:]
    assert (str(got), got.args, vars(got)) == (str(want), want.args, vars(want))


def test_core_errors_cover_every_core_kind() -> None:
    """The core cases reach kinds 1 to 5, an invalid input with and without a position."""
    codes = [native.testing_core_error_detail(c)["code"] for c in CORE]
    assert {code & 255 for code in codes} == {1, 2, 3, 4, 5}
    assert 1 in codes and any(code > 256 and code & 255 == 1 for code in codes)
    with pytest.raises(ValueError, match="no such test case"):
        native.testing_raise_core_error(len(CORE))
