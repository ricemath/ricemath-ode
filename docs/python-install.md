# Install pyrmathode

## Install from PyPI

Use pip to install the package:

```sh
pip install pyrmathode
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The package has no runtime dependency.
Each wheel is an abi3 wheel with the tag `cp311-abi3`.
One wheel works with Python 3.11 and with all later versions on the same platform.
[docs/python-wheels.md](python-wheels.md) lists the platforms.

## Use a virtual environment

On Linux and macOS, make and use a virtual environment as follows:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathode
```

On Windows, use these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathode
```

## Check the install

Run this program. It uses the same functions as the example in the package readme:

```python
import pyrmathode as ode

a = [4.0, 3.0, 6.0, 3.0]
pivots = [0, 0]
ode.lu_factor(a, 2, pivots)
print(ode.lu_det(a, 2, pivots))
```

The program prints `-6.0`.

## Build from source

Build from source when no wheel matches your platform.
The workflow builds no source distribution, so use a copy of the repository.
Use the Rust toolchain of `rust-toolchain.toml`.
That file selects the `stable` channel with the components `clippy` and `rustfmt`.
Install `maturin` as well (`maturin>=1.8,<2`).

First, build the C library and copy it into the package.
The commands below are for Linux.
On macOS, the library is `libricemath_ode_capi.dylib`.
On Windows, the library is `ricemath_ode_capi.dll`.

```sh
cargo build --release --locked -p ricemath-ode-capi
mkdir -p python/pyrmathode/_lib
cp target/release/libricemath_ode_capi.so python/pyrmathode/_lib/
```

Then build the wheel with the command that `tools/python_wheel.sh` runs:

```sh
cd python
maturin build --quiet --release --offline --compatibility linux --target-dir ../target/pyo3 --out ../target/wheels
```

Remove `--offline` when the build must download crates.
Install the wheel that the command writes to `target/wheels`:

```sh
pip install target/wheels/pyrmathode-0.1.0-cp311-abi3-*.whl
```

## Point the package at your own C library

The package loads the C library in this order:

1. The file that the environment variable `RICEMATH_ODE_LIB` names.
2. The library in the package folder `pyrmathode/_lib/`.
3. The library in `target/release/` of a repository copy.

When `RICEMATH_ODE_LIB` is set, the package tries only that file.
Set the variable to the full path of your own build:

```sh
export RICEMATH_ODE_LIB=/full/path/of/libricemath_ode_capi.so
```

The package uses the C library in the ctypes layer.
The compiled module `pyrmathode._native_pyo3` does not need the C library at import time.

## Error: library not found

When the ctypes layer finds no library, the package raises `LibraryNotFoundError`.
The message names the variable and the two paths that the package tried.
The message has this form:

```text
RICEMATH_ODE_LIB=None; wheel library=<path>; repository library=<path>: <reason>
```

To fix the error, build the C library and set `RICEMATH_ODE_LIB`.

## Uninstall

Use pip to remove the package:

```sh
pip uninstall pyrmathode
```
