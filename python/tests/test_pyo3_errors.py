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

# Statuses with no core error: kinds 6 to 8 of the C library, and two outside the kinds.
OTHER_STATUSES = (6, 6 + 256 * 3, 7, 8, 9, 0x1FF, 256 * 2)


def mro_names(cls: type) -> list[str]:
    """Return the class names of the method resolution order."""
    return [c.__name__ for c in cls.__mro__]


def assert_same(ctypes_error: BaseException, pyo3_error: BaseException) -> None:
    """Check that the class, the message and every field are equal."""
    assert mro_names(type(pyo3_error)) == mro_names(type(ctypes_error))
    assert type(pyo3_error).__bases__[1:] == type(ctypes_error).__bases__[1:]
    assert str(pyo3_error) == str(ctypes_error)
    assert pyo3_error.args == ctypes_error.args
    assert vars(pyo3_error) == vars(ctypes_error)


def ctypes_error(fields: dict) -> BaseException:
    """Return the exception that the ctypes layer raises for a C error detail."""
    detail = TYPES["rm_ode_error_detail"](**fields)
    with pytest.raises(_errors.OdeError) as raised:
        _errors.check(detail.code, detail)
    return raised.value


def test_module_is_a_compiled_extension() -> None:
    """The module loads from a shared library through the extension loader."""
    assert isinstance(native.__loader__, importlib.machinery.ExtensionFileLoader)
    assert native.__file__.endswith(tuple(importlib.machinery.EXTENSION_SUFFIXES))
    assert native.__name__ == "pyrmode._native_pyo3"


def test_classes_have_the_names_bases_and_kinds_of_errors_py() -> None:
    """Each class has the name, the bases and the C error kind of its ctypes class."""
    assert native.NAMES == _errors.NAMES
    assert mro_names(native.OdeError) == mro_names(_errors.OdeError)
    assert len(native.ERRORS) == len(_errors.ERRORS) == 8
    for kind, (pyo3_class, ctypes_class) in enumerate(
        zip(native.ERRORS, _errors.ERRORS, strict=True), start=1
    ):
        assert pyo3_class.__name__ == ctypes_class.__name__
        assert getattr(native, pyo3_class.__name__) is pyo3_class
        assert pyo3_class.__bases__[0] is native.OdeError
        assert pyo3_class.__bases__[1] is ctypes_class.__bases__[1]
        assert mro_names(pyo3_class) == mro_names(ctypes_class)
        assert pyo3_class.__doc__ == ctypes_class.__doc__ == f"C error kind {kind}."
        assert pyo3_class.__module__ == "pyrmode._native_pyo3"
        with pytest.raises(pyo3_class) as raised:
            native.testing_raise_status(kind + 256, "field", "reason")
        assert raised.value.kind == kind
        assert raised.value.status == kind + 256


@pytest.mark.parametrize("case", range(native.testing_core_error_count()))
def test_core_error_raises_the_ctypes_class_and_message(case: int) -> None:
    """A Rust core error raises the class, message and fields of its C status."""
    fields = native.testing_core_error_detail(case)
    expected = ctypes_error(fields)
    with pytest.raises(native.OdeError) as raised:
        native.testing_raise_core_error(case)
    assert raised.value.status == fields["code"]
    assert_same(expected, raised.value)


def test_core_errors_cover_every_core_kind() -> None:
    """The core cases reach kinds 1 to 5 and an invalid input with and without a position."""
    codes = [
        native.testing_core_error_detail(c)["code"]
        for c in range(native.testing_core_error_count())
    ]
    assert {code & 255 for code in codes} == {1, 2, 3, 4, 5}
    assert 1 in codes
    assert any(code > 256 and code & 255 == 1 for code in codes)


@pytest.mark.parametrize("code", OTHER_STATUSES)
def test_other_status_raises_the_ctypes_class_and_message(code: int) -> None:
    """A status with no core error raises the class, message and fields of the ctypes layer."""
    expected = ctypes_error({"code": code, "field": b"out", "reason": "été".encode()})
    with pytest.raises(native.OdeError) as raised:
        native.testing_raise_status(code, "out", "été")
    assert_same(expected, raised.value)


def test_unknown_case_is_a_value_error() -> None:
    """A test hook case outside the table raises ValueError, not an OdeError."""
    with pytest.raises(ValueError, match="no such test case"):
        native.testing_raise_core_error(native.testing_core_error_count())
