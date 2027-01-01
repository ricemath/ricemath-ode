#!/usr/bin/env bash
# Wheel step of tools/gate.sh: build the pyrmathode wheel with maturin (abi3 pyo3 module
# pyrmathode._native_pyo3 plus the ctypes layer and its C library), install it in a fresh virtual
# environment, check that the pyo3 module is in use and run the fixture replay through it.
# Needs target/python/fixture_results.tsv from the gate's package test step.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$PWD"
fail() {
  echo "FAILED: $*" >&2
  exit 1
}
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing (wheel step)"
test -s target/python/fixture_results.tsv || fail "target/python/fixture_results.tsv is missing"
bash tools/python/stage_licences.sh
cmp LICENSE-MIT python/licenses/LICENSE-MIT
cmp LICENSE-APACHE python/licenses/LICENSE-APACHE

case "$(uname -s)" in
  Darwin) LIB=libricemath_ode_capi.dylib ;;
  MINGW* | MSYS* | CYGWIN*) LIB=ricemath_ode_capi.dll ;;
  *) LIB=libricemath_ode_capi.so ;;
esac
cargo build --offline --locked --quiet --release -p ricemath-ode-capi
mkdir -p python/pyrmathode/_lib
cp "target/release/$LIB" "python/pyrmathode/_lib/$LIB"

mkdir -p target/wheels
find target/wheels -maxdepth 1 -name 'pyrmathode-*.whl' -delete
(
  cd python
  CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" maturin build --quiet --release --offline \
    --compatibility linux --target-dir "$ROOT/target/pyo3" --out "$ROOT/target/wheels"
)
python3 -I tools/python/check_wheel_licences.py target/wheels
# The source package already includes the root crate's licence files at these paths. Remove the
# transient wheel inputs before the gate builds the sdist, which also includes python/licenses/.
python3 -I -c 'from pathlib import Path
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    (Path("python") / name).unlink(missing_ok=True)'
set -- target/wheels/pyrmathode-0.1.2-cp311-abi3-*.whl
test "$#" -eq 1 && test -f "$1" || fail "expected exactly one pyrmathode-0.1.2-cp311-abi3-*.whl wheel"
WHEEL="$1"
python3 -I - "$WHEEL" "$LIB" <<'PY'
import sys
import zipfile

names = set(zipfile.ZipFile(sys.argv[1]).namelist())
native = [n for n in names if n.startswith("pyrmathode/_native_pyo3") and ".abi3." in n]
assert len(native) == 1, sorted(names)
layer = {"__init__.py", "__init__.pyi", "_errors.py", "_functions.py", "_native.py", "py.typed"}
missing = {"pyrmathode/" + n for n in layer} - names
assert not missing, (missing, sorted(names))
assert "pyrmathode/_lib/" + sys.argv[2] in names, sorted(names)
PY

python3 -m venv --system-site-packages --clear target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index --force-reinstall "$WHEEL"
mkdir -p target/wheel-run
cd target/wheel-run
VENV_PY="$ROOT/target/wheel-venv/bin/python"
env -u RICEMATH_ODE_LIB -u PYTHONPATH -u RICEMATH_ODE_PYO3_DIR "$VENV_PY" -I -c '
import struct
import sysconfig
from pathlib import Path

import pyrmathode
import pyrmathode._native as n
from pyrmathode import _native_pyo3

assert pyrmathode._errors is _native_pyo3, pyrmathode._errors
assert Path(_native_pyo3.__file__).resolve().is_relative_to(Path(sysconfig.get_path("platlib")))
assert struct.pack("d", pyrmathode.matrix_norm1([1.0, 0.0, 2**-24, 0.0], 2)) == struct.pack(
    "d", _native_pyo3.matrix_norm1([1.0, 0.0, 2**-24, 0.0], 2)
)
assert "/site-packages/pyrmathode/" in _native_pyo3.__file__, _native_pyo3.__file__
assert "/_lib/" in n.LIB._name, n.LIB._name
'
env -u RICEMATH_ODE_LIB -u PYTHONPATH -u RICEMATH_ODE_PYO3_DIR PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_ODE_EXPECT_PYO3=1 RICEMATH_ODE_RESULTS="$ROOT/target/python/fixture_results.tsv" \
  "$VENV_PY" -m pytest -q -p no:cacheprovider --durations=3 --rootdir=. \
  "$ROOT/python/tests/test_replay.py" "$ROOT/python/tests/test_assistant.py"
