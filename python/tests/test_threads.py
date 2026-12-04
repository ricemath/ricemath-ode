"""Concurrent calls through the package must equal the serial run bit for bit."""

import struct
import time
from concurrent.futures import ThreadPoolExecutor

import pytest
import ricemath_ode as ode
from test_replay import FUNCTIONS, Row, read_rows, run_call

# The C library has no state: each call makes its own detail struct and its own
# buffers, and ctypes releases the interpreter lock during a foreign call, so
# calls from several threads run at the same time without shared mutable data.


def outcome(row: Row) -> tuple:
    """Return the bits of a call, or the class, status and name of its error."""
    try:
        return ("ok", ",".join(struct.pack(">d", v).hex() for v in run_call(row)))
    except ode.OdeError as error:
        return ("error", type(error).__name__, error.status, error.name)


@pytest.fixture(scope="module")
def grouped_rows() -> dict[tuple[str, int], list[Row]]:
    """Group every native row once so each threaded case has a bounded workload."""
    rows, _ = read_rows()
    groups: dict[tuple[str, int], list[Row]] = {}
    for row in rows:
        groups.setdefault((row.precision, row.number), []).append(row)
    return groups


@pytest.mark.parametrize("number", FUNCTIONS, ids=FUNCTIONS.keys())
@pytest.mark.parametrize("precision", ("f32", "f64"))
def test_threads_equal_serial(
    grouped_rows: dict[tuple[str, int], list[Row]], precision: str, number: int
) -> None:
    """Given each function and precision, when 8 threads replay rows 4 times, then bits agree."""
    start = time.monotonic()
    rows = grouped_rows[precision, number]
    assert rows
    serial = [outcome(row) for row in rows]
    assert any(v[0] == "ok" for v in serial)
    with ThreadPoolExecutor(max_workers=8) as pool:
        futures = [pool.submit(outcome, row) for _ in range(4) for row in rows]
        flat = [future.result() for future in futures]
    assert flat == serial * 4
    # Keep all four replays; budget each function and precision independently.
    assert time.monotonic() - start < 45
