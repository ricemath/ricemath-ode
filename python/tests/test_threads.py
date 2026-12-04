"""Concurrent calls through the package must equal the serial run bit for bit."""

import struct
import time
from concurrent.futures import ThreadPoolExecutor

import ricemath_ode as ode
from test_replay import Row, read_rows, run_call

# The C library has no state: each call makes its own detail struct and its own
# buffers, and ctypes releases the interpreter lock during a foreign call, so
# calls from several threads run at the same time without shared mutable data.


def outcome(row: Row) -> tuple:
    """Return the bits of a call, or the class, status and name of its error."""
    try:
        return ("ok", ",".join(struct.pack(">d", v).hex() for v in run_call(row)))
    except ode.OdeError as error:
        return ("error", type(error).__name__, error.status, error.name)


def test_threads_equal_serial() -> None:
    """Given 8 threads that run every row 4 times, then each result equals the serial run."""
    start = time.monotonic()
    rows, _ = read_rows()
    assert rows
    serial = [outcome(row) for row in rows]
    assert any(v[0] == "ok" for v in serial)
    assert any(v[0] == "error" for v in serial)
    with ThreadPoolExecutor(max_workers=8) as pool:
        futures = [pool.submit(outcome, row) for _ in range(4) for row in rows]
        flat = [future.result() for future in futures]
    assert flat == serial * 4
    # The expanded stream retains four full replays within the one-minute test budget.
    assert time.monotonic() - start < 45
