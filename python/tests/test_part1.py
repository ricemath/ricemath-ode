"""Check the loader, ABI table and per-call errors at the C boundary."""

import ctypes as c
import os
import re
import subprocess
import sys
from pathlib import Path

import pytest
from ricemath_ode import _errors, _native


def test_loader_and_prototypes() -> None:
    """Given the release library, when loaded, then version and ordered ABI match."""
    root = Path(__file__).resolve().parents[2]
    version = re.search(r'^version = "([^"]+)"', (root / "Cargo.toml").read_text(), re.MULTILINE)
    assert version is not None
    assert _native.LIB.rm_ode_version().decode() == version[1]
    header = (root / "capi/include/ricemath_ode.h").read_text()
    assert [p[0] for p in _native.PROTOTYPES] == re.findall(r"\b(rm_ode_\w+)\(", header)
    assert c.sizeof(_native.TYPES["rm_ode_error_detail"]) == 208
    env = {**os.environ, "RICEMATH_ODE_LIB": str(root / "target/no-such-library")}
    child = subprocess.run(
        [sys.executable, "-c", "import ricemath_ode._native"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert child.returncode != 0
    assert all(
        s in child.stderr
        for s in ("LibraryNotFoundError", "no-such-library", "repository library=")
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_input_details(suffix: str) -> None:
    """Given invalid tolerance, when checked, then C status and field details survive."""
    detail = _native.TYPES["rm_ode_error_detail"]()
    options = _native.TYPES["rm_ode_options" + suffix]()
    getattr(_native.LIB, "rm_ode_default_options" + suffix)(options, detail)
    name = "rtol"
    setattr(options, name, -1)
    code = getattr(_native.LIB, "rm_ode_validate_options" + suffix)(options, detail)
    with pytest.raises(_errors.ERRORS[0]) as caught:
        _errors.check(code, detail)
    error = caught.value
    assert isinstance(error, ValueError)
    assert isinstance(error, _errors.OdeError)
    assert (error.status, error.kind, error.kind_name, error.name, error.position) == (
        257,
        1,
        "invalid_input",
        name,
        0,
    )
    assert error.reason == "must be finite and at least 0"
    assert not hasattr(error, "found_value")


@pytest.mark.parametrize("kind", range(1, 9))
def test_numeric_details(kind: int) -> None:
    """Given each C kind, when checked, then marked numbers and subclass survive."""
    detail = _native.TYPES["rm_ode_error_detail"]()
    detail.set, detail.index, detail.found_value = 20, 3, 2.5
    with pytest.raises(_errors.ERRORS[kind - 1]) as caught:
        _errors.check(kind, detail)
    assert (caught.value.index, caught.value.found_value, caught.value.position) == (3, 2.5, None)
    assert not hasattr(caught.value, "expected")
    _errors.check(0, detail)
