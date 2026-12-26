"""D5.11: every C function has a Python name in both precisions and a stub in __init__.pyi."""

import re
from pathlib import Path

import pyrmathode

ROOT = Path(__file__).resolve().parents[2]
# C-only helpers with a Python counterpart: the error kinds map to the OdeError
# subclasses. The list is exact: a new Python name for one of them makes this test fail.
C_ONLY = {"error_kind", "error_kind_name"}
# C functions the Python package does not export yet (open D5.11 gap in docs/sverif/report.md).
# The set is exact: a new Python name or a new missing name makes the tests fail.
PYTHON_GAP = {
    "default_options",
    "error_norm",
    "hermite",
    "initial_step",
    "method_stages",
    "richardson_work_len",
    "solve",
    "solve_dense",
    "solve_event",
    "solve_event_dir",
    "solve_fixed",
    "solve_fixed_richardson",
    "solve_integral",
    "solve_with",
    "step",
    "validate_options",
    "dop853_work_len",
    "dop853_step",
    "dop853_error_norm",
    "dop853_dense_prepare",
    "dop853_dense_eval",
    "dop853_solve",
    "dop853_solve_dense",
    "dop853_solve_event",
    "bdf",
    "dae",
    "dae_band",
    "dae_band_work_len",
    "dae_consistent_start",
    "dae_consistent_start_fd",
    "dae_consistent_start_fd_work_len",
    "dae_consistent_start_work_len",
    "dae_differential",
    "dae_fd",
    "dae_fd_work_len",
    "dae_observe",
    "dae_work_len",
    "bdf_band",
    "bdf_band_work_len",
    "bdf_fd",
    "bdf_fd_work_len",
    "bdf_fixed",
    "bdf_interp",
    "bdf_observe",
    "bdf_work_len",
    "radau5",
    "radau5_fd",
    "radau5_fd_work_len",
    "radau5_interp",
    "radau5_mass",
    "radau5_mass_fd",
    "radau5_observe",
    "radau5_tableau",
    "radau5_work_len",
    "version",
    "work_len",
}


def c_functions() -> list[str]:
    """Return the f64 C function names of the header, without the rm_ode_ prefix."""
    header = (ROOT / "capi/include/ricemath_ode.h").read_text(encoding="utf-8")
    return sorted({m for m in re.findall(r"\brm_ode_(\w+)\(", header) if not m.endswith("_f32")})


def test_every_c_function_has_a_python_name_and_stub() -> None:
    """Each C function has a Python name and a stub, except C_ONLY and PYTHON_GAP."""
    stubs = (ROOT / "python/pyrmathode/__init__.pyi").read_text(encoding="utf-8")
    stubbed = set(re.findall(r"^def (\w+)\(", stubs, flags=re.MULTILINE))
    names = set(dir(pyrmathode))
    missing = {n for n in c_functions() if n not in C_ONLY and n not in names}
    unstubbed = {n for n in c_functions() if n not in C_ONLY and n not in stubbed}
    assert missing == PYTHON_GAP, f"Python names differ from the declared gap: {missing}"
    assert unstubbed == PYTHON_GAP, f"stubs differ from the declared gap: {unstubbed}"
    assert all(n not in names for n in C_ONLY), "C_ONLY lists a name that Python now exports"


def test_every_f32_c_function_has_a_python_f32_name() -> None:
    """Each f32 C function has a Python name of the same spelling, except PYTHON_GAP."""
    header = (ROOT / "capi/include/ricemath_ode.h").read_text(encoding="utf-8")
    f32 = sorted(set(re.findall(r"\brm_ode_(\w+_f32)\(", header)))
    assert len(f32) > 25
    names = set(dir(pyrmathode))
    missing = {n for n in f32 if n not in names}
    assert missing == {n + "_f32" for n in PYTHON_GAP if n + "_f32" in f32}


def test_error_variants_are_declared() -> None:
    """Each error variant of the C API has an OdeError subclass."""
    for name in (
        "InvalidInputError",
        "StepSizeTooSmallError",
        "TooManyStepsError",
        "NonFiniteValueError",
        "SingularMatrixError",
    ):
        assert issubclass(getattr(pyrmathode, name), pyrmathode.OdeError)
