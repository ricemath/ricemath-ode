"""Print the state of the interpreter lock before and after the import of the package.

Run it in a fresh process: `python3 gil_probe.py`. It prints two words, `True` or `False`.
"""

import importlib
import sys


def state() -> bool:
    """Return True when the interpreter lock is on (a Python without the call has it on)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def main() -> None:
    """Read the state, import the package, read it again, print both."""
    before = state()
    importlib.import_module("pyrmathode")

    print(before, state())


if __name__ == "__main__":
    main()
