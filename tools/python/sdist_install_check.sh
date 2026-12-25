#!/usr/bin/env bash
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# Install the pyrmathode source package in a new virtual environment (in a temporary folder outside
# the repository), with no built C library: the ctypes layer must load the C functions from the
# file of the pyo3 module. Then run the fixture replay on that install.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
fail() {
  echo "FAILED: $*" >&2
  exit 1
}
test "$#" -eq 2 || fail "usage: sdist_install_check.sh <folder with the .tar.gz> <results file>"
SDIST_DIR="$(cd "$1" && pwd)"
RESULTS="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
test -s "$RESULTS" || fail "results file $RESULTS is missing or empty"
set -- "$SDIST_DIR"/pyrmathode-*.tar.gz
test "$#" -eq 1 && test -f "$1" || fail "expected exactly one pyrmathode-*.tar.gz in $SDIST_DIR"
ARCHIVE="$1"

TMP="$(mktemp -d "${TMPDIR:-/tmp}/pyrmathode-sdist.XXXXXX")"
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$TMP"' EXIT
unset RICEMATH_ODE_LIB PYTHONPATH RICEMATH_ODE_PYO3_DIR

python3 -m venv --system-site-packages "$TMP/venv"
case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*) VENV_PY="$TMP/venv/Scripts/python" ;;
  *) VENV_PY="$TMP/venv/bin/python" ;;
esac

if "$VENV_PY" -c 'import maturin' >/dev/null 2>&1; then
  "$VENV_PY" -m pip install --quiet --no-deps --no-build-isolation "$ARCHIVE"
else
  # maturin is a program and no Python module: unpack, build the wheel, install it.
  command -v maturin >/dev/null 2>&1 || fail "maturin is missing"
  mkdir -p "$TMP/src" "$TMP/wheels"
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' \
    "$ARCHIVE" "$TMP/src"
  set -- "$TMP"/src/pyrmathode-*
  (cd "$1" && maturin build --quiet --release --offline --out "$TMP/wheels")
  "$VENV_PY" -m pip install --quiet --no-deps --no-index --find-links "$TMP/wheels" pyrmathode
fi

mkdir -p "$TMP/run"
cd "$TMP/run"
"$VENV_PY" -I - <<'PY'
import importlib.util
import pathlib

import pyrmathode
import pyrmathode._native as native

package = pathlib.Path(pyrmathode.__file__).resolve().parent
assert not (package / "_lib").exists(), "the install has a _lib/ folder"
module = importlib.util.find_spec("pyrmathode._native_pyo3").origin
assert pathlib.Path(native.LIB._name).resolve() == pathlib.Path(module).resolve(), (
    native.LIB._name,
    module,
)
PY
RICEMATH_ODE_EXPECT_PYO3=1 RICEMATH_ODE_RESULTS="$RESULTS" PYTHONDONTWRITEBYTECODE=1 \
  "$VENV_PY" -m pytest -q -p no:cacheprovider --rootdir=. "$ROOT/python/tests/test_replay.py"
echo "sdist install check: ok"
