"""Number-type dispatch preserves the backend and rejects lossy integer inputs."""

from fractions import Fraction

import pyrmathode as ode
import pytest


def test_large_integer_is_refused() -> None:
    """Given an inexact integer, when passed as real input, then conversion fails."""
    with pytest.raises(ValueError, match="exact"):
        ode.matrix_norm1([2**53 + 1], 1)


def test_bool_is_refused() -> None:
    """Given bool in a real argument, when called, then it is refused."""
    with pytest.raises(TypeError, match="bool"):
        ode.matrix_norm1([True], 1)


def test_fraction_without_exact_form() -> None:
    """Given no ratio form, when a fraction is passed, then the plain result remains."""
    assert ode.matrix_norm1([Fraction(1, 2)], 1) == 0.5
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)


def test_float32_selects_existing_form() -> None:
    """Given only float32 real inputs, when called, then the f32 backend is selected."""
    np = pytest.importorskip("numpy")
    a = [np.float32(1), np.float32(2**-24), np.float32(1), np.float32(0)]
    assert ode.matrix_norm1(a, 2) == ode.matrix_norm1_f32(a, 2)
    assert ode.matrix_norm1(a, 2) != ode.matrix_norm1([float(v) for v in a], 2)
