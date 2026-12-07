"""D5.11: every C function has a Python name in both precisions and a stub in __init__.pyi."""

import re
from pathlib import Path

import ricemath_ode

ROOT = Path(__file__).resolve().parents[2]
# C-only helpers with a Python counterpart: the error kinds map to the OdeError
# subclasses. The list is exact: a new Python name for one of them makes this test fail.
C_ONLY = {"error_kind", "error_kind_name"}


def c_functions() -> list[str]:
    """Return the f64 C function names of the header, without the rm_ode_ prefix."""
    header = (ROOT / "capi/include/ricemath_ode.h").read_text(encoding="utf-8")
    return sorted({m for m in re.findall(r"\brm_ode_(\w+)\(", header) if not m.endswith("_f32")})


def test_every_c_function_has_a_python_name_and_stub() -> None:
    """Each C function has a Python name and a stub, except the exact C_ONLY list."""
    stubs = (ROOT / "python/ricemath_ode/__init__.pyi").read_text(encoding="utf-8")
    stubbed = set(re.findall(r"^def (\w+)\(", stubs, flags=re.MULTILINE))
    names = set(dir(ricemath_ode))
    missing = [n for n in c_functions() if n not in C_ONLY and n not in names]
    unstubbed = [n for n in c_functions() if n not in C_ONLY and n not in stubbed]
    assert not missing, f"no Python name for: {missing}"
    assert not unstubbed, f"no stub in __init__.pyi for: {unstubbed}"
    assert all(n not in names for n in C_ONLY), "C_ONLY lists a name that Python now exports"


def test_every_f32_c_function_has_a_python_f32_name() -> None:
    """Each f32 C function has a Python name of the same spelling."""
    header = (ROOT / "capi/include/ricemath_ode.h").read_text(encoding="utf-8")
    f32 = sorted(set(re.findall(r"\brm_ode_(\w+_f32)\(", header)))
    assert len(f32) > 25
    names = set(dir(ricemath_ode))
    assert [n for n in f32 if n not in names] == []


def test_error_variants_are_declared() -> None:
    """Each error variant of the C API has an OdeError subclass."""
    for name in (
        "InvalidInputError",
        "StepSizeTooSmallError",
        "TooManyStepsError",
        "NonFiniteValueError",
        "SingularMatrixError",
    ):
        assert issubclass(getattr(ricemath_ode, name), ricemath_ode.OdeError)
