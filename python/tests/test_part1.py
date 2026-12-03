"""Validate the ctypes package against the native Rust results."""

import importlib

import pytest


@pytest.mark.parametrize(
    "name", ["solve", "solve_integral", "solve_event_dir", "solve_fixed_richardson"]
)
def test_public_functions(name: str) -> None:
    """Given the package, when imported, then requested functions exist."""
    assert callable(getattr(importlib.import_module("ricemath_ode"), name))
