"""Exercise both precisions of the linalg and Rosenbrock C bindings."""

import pytest
import ricemath_ode as ode


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("n", [1, 2])
def test_work_lengths(suffix: str, n: int) -> None:
    """Given dimensions, when queried, then the core storage lengths return."""
    assert getattr(ode, "band_len" + suffix)(n, 1, 1) == 4 * n
    assert getattr(ode, "rosenbrock23_work_len" + suffix)(n) == n * n + 9 * n
    assert getattr(ode, "rosenbrock23_fd_work_len" + suffix)(n) == n * n + 12 * n
