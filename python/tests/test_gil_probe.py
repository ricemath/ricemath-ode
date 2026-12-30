"""The import of the package must not turn the interpreter lock on."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).with_name("gil_probe.py")


def compare(before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the pair of states is right for this kind of Python."""
    return (not before and not after) if free_threaded else before == after


def probe() -> tuple[bool, bool]:
    """Run the probe in a fresh process and return the two states."""
    env = {**os.environ, "PYTHONPATH": str(PROBE.parent.parent)}
    done = subprocess.run(
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True, env=env
    )
    before, after = done.stdout.split()
    return before == "True", after == "True"


def test_probe_pair_fits_this_python() -> None:
    """The two states are the same, and both False on a free-threaded Python."""
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    before, after = probe()
    assert compare(before, after, free)


def test_compare_rejects_a_wrong_pair() -> None:
    """A change of state, or a lock on a free-threaded Python, is wrong."""
    assert not compare(False, True, free_threaded=False)
    assert not compare(True, False, free_threaded=False)
    assert not compare(True, True, free_threaded=True)
    assert not compare(False, True, free_threaded=True)
    assert compare(True, True, free_threaded=False)
    assert compare(False, False, free_threaded=True)
