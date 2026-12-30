"""The import of the package must not turn the interpreter lock on."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent


def compare(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the pair of states is right for this kind of Python."""
    before, after = pair
    return (not before and not after) if free_threaded else before == after


def probe() -> tuple[bool, bool]:
    """Run the probe in a fresh process and return the two states."""
    env = {**os.environ, "PYTHONPATH": str(ROOT / "python")}
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        env=env,
        timeout=30,
    )
    before, after = done.stdout.split()
    return before == "True", after == "True"


def test_probe_pair_fits_this_python() -> None:
    """The two states are the same, and both False on a free-threaded Python."""
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    before, after = probe()
    assert compare((before, after), free_threaded=free)


def test_compare_rejects_a_wrong_pair() -> None:
    """A change of state, or a lock on a free-threaded Python, is wrong."""
    assert not compare((False, True), free_threaded=False)
    assert not compare((True, False), free_threaded=False)
    assert not compare((True, True), free_threaded=True)
    assert not compare((False, True), free_threaded=True)
    assert compare((True, True), free_threaded=False)
    assert compare((False, False), free_threaded=True)
