"""Four threads replay the fixture rows with the same bits as one thread."""

import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import outcome


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result equals the serial one."""
    start = time.monotonic()
    rows, _ = read_rows()
    serial = [outcome(row) for row in rows]
    assert any(v[0] == "ok" for v in serial)
    with ThreadPoolExecutor(max_workers=4) as pool:
        threaded = list(pool.map(outcome, rows))
    assert threaded == serial
    assert time.monotonic() - start < 50


def test_gil_state_is_kept_by_the_import() -> None:
    """Given a GIL that is off before the import, when pyrmathode loads, it stays off."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "probe = getattr(sys, '_is_gil_enabled', None)\n"
                "if probe is None or probe():\n"
                "    sys.exit(0)\n"
                "import pyrmathode\n"
                "assert not sys._is_gil_enabled(), 'the import turned the GIL on'\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr
