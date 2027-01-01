# Python package

## Status

The import package `pyrmathode` is in `python/pyrmathode`. Its PyPI distribution `pyrmathode` is a set of
abi3 platform wheels (`cp311-abi3-<platform>`), built with maturin. The wheel uses the compiled pyo3
module `pyrmathode._native_pyo3` (source in `python/pyo3/`): `import pyrmathode` takes its functions and
error classes from that module. The wheel also holds the ctypes layer (`_native.py`, `_functions.py`,
`_errors.py`) and the C library of [docs/c-api.md](c-api.md) in `pyrmathode/_lib/`; the package falls
back to the ctypes layer when the pyo3 module is not present (for example a source checkout on
`PYTHONPATH`). It needs Python 3.11 or later.
`.github/workflows/wheels.yml` builds and tests the wheels and, on a `py-v*` tag, publishes them to PyPI
(see [python-release.md](python-release.md)).

## Install

```sh
pip install pyrmathode
```

The package needs Python 3.11 or later and has no runtime dependency. The wheel exists for Linux (x86_64 and
aarch64), macOS (x86_64 and arm64) and Windows (amd64).

```python
import pyrmathode
```

To build from source, you need cargo and maturin. Put the C library into the package,
then run maturin; `tools/python_wheel.sh` does these steps and the gate runs it:

```sh
cargo build --release --locked -p ricemath-ode-capi
mkdir -p python/pyrmathode/_lib && cp target/release/libricemath_ode_capi.so python/pyrmathode/_lib/
cd python && maturin build --release --out ../target/wheels
```

## Call overhead: ctypes vs pyo3

The pyo3 module converts the Python lists in Rust and calls the solvers directly. The ctypes layer
copies each list into a ctypes array, makes a C detail struct and goes through the C library. Measured
on one Linux x86_64 machine (Xeon E5-2699 v4, CPython 3.14, best of 5 runs of 20000 calls, 2 by 2
matrix): `matrix_norm1` takes 9.55 us per call through ctypes and 0.44 us through pyo3; `lu_factor`
takes 13.27 us and 0.95 us. For small problems the per-call overhead of ctypes is about 15 to 20
times that of pyo3; for a long solve with Python callbacks, the callback time is the larger part.

## Why ctypes

`ctypes` is in the standard library, so the ctypes layer needs no compiler and no dependency. The
package loads the shared C library and declares each C function with its argument and result types.
The C header gives the order of the declarations; a test compares them. The ctypes layer stays as the
fallback and as the reference of the pyo3 parity test.

## Setup

Build the C library, then make the package importable:

```sh
cargo build --release -p ricemath-ode-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package loads, in this order: the file named by `RICEMATH_ODE_LIB`; the wheel library
`pyrmathode/_lib/libricemath_ode_capi.so` next to `_native.py`; the repository library
`target/release/libricemath_ode_capi.so` (`.dylib` on macOS, `ricemath_ode_capi.dll` on Windows). When
no library loads, the package raises `LibraryNotFoundError` that names all three paths.

## API

Each function below calls the C function `rm_ode_<name>`, and `<name>_f32` calls `rm_ode_<name>_f32`.
Lists that a C function writes are updated in place; the function returns the value in the last column.
Arguments are positional or by name. Lengths are taken from the lists.

| Function (f64 and f32) | C function | Result |
|---|---|---|
| `default_options`, `default_options_f32` | `rm_ode_default_options` | Options with the default field values |
| `validate_options`, `validate_options_f32` | `rm_ode_validate_options` | `None`; rejects invalid fields |
| `error_norm`, `error_norm_f32` | `rm_ode_error_norm` | `float`; requires equal input lengths |
| `method_stages` | `rm_ode_method_stages` | Stage count for method codes 0 through 10 |
| `work_len` | `rm_ode_work_len` | Workspace length in float elements |
| `richardson_work_len` | `rm_ode_richardson_work_len` | Richardson workspace length |
| `version` | `rm_ode_version` | Library version string |
| `lu_factor`, `lu_factor_f32` | `rm_ode_lu_factor` | `None`; `a` and `pivots` change |
| `lu_solve`, `lu_solve_f32` | `rm_ode_lu_solve` | `None`; `b` changes |
| `band_len`, `band_len_f32` | `rm_ode_band_len` | `int` |
| `band_lu_factor`, `band_lu_factor_f32` | `rm_ode_band_lu_factor` | `None`; `ab` and `pivots` change |
| `band_lu_solve`, `band_lu_solve_f32` | `rm_ode_band_lu_solve` | `None`; `b` changes |
| `lu_det`, `lu_det_f32` | `rm_ode_lu_det` | `float` |
| `lu_solve_transpose`, `lu_solve_transpose_f32` | `rm_ode_lu_solve_transpose` | `None`; `b` changes |
| `band_lu_det`, `band_lu_det_f32` | `rm_ode_band_lu_det` | `float` |
| `matrix_norm1`, `matrix_norm1_f32` | `rm_ode_matrix_norm1` | `float` |
| `lu_rcond1`, `lu_rcond1_f32` | `rm_ode_lu_rcond1` | `float`; `work` changes |
| `rosenbrock23_work_len`, `rosenbrock23_work_len_f32` | `rm_ode_rosenbrock23_work_len` | `int` |
| `fd_jacobian`, `fd_jacobian_f32` | `rm_ode_fd_jacobian` | `None`; `jy`, `jt` and `work` change |
| `rosenbrock23_step`, `rosenbrock23_step_f32` | `rm_ode_rosenbrock23_step` | `None`; `out`, `work`, `pivots` change |
| `rosenbrock23`, `rosenbrock23_f32` | `rm_ode_rosenbrock23` | `rm_ode_stats` structure; `y`, `work`, `pivots` change |
| `rosenbrock23_fd_work_len`, `rosenbrock23_fd_work_len_f32` | `rm_ode_rosenbrock23_fd_work_len` | `int` |
| `rosenbrock23_fd`, `rosenbrock23_fd_f32` | `rm_ode_rosenbrock23_fd` | `rm_ode_stats` structure; `y`, `work`, `pivots` change |

Right-hand sides are Python callables `f(t, y, dy)` with `y` a tuple and `dy` an output view; a
Jacobian is `jac(t, y, dfdy, dfdt)`. An exception in a callback is raised again after the C call ends.

Extension names: the C exports `rm_ode_solve_integral`, `rm_ode_solve_event_dir` and
`rm_ode_solve_fixed_richardson` (and `_f32` twins) are declared in `_native.py` under the Python names
`solve_integral`, `solve_event_dir` and `solve_fixed_richardson`. They have no wrapper row in the table
above. The argument order is that of [docs/c-api.md](c-api.md); `richardson_work_len` maps to
`rm_ode_richardson_work_len`. Error mapping is as below for all of them.

Errors: `OdeError` is the base class. The C error kinds 1 to 8 are `InvalidInputError`,
`StepSizeTooSmallError`, `TooManyStepsError`, `NonFiniteValueError`, `SingularMatrixError`,
`NullPointerError`, `PanicError` and `UnknownError`. `InvalidInputError` and `NullPointerError` are also
`ValueError`; the others are also `ArithmeticError`. Each error has the fields `status` (the C code),
`kind`, `kind_name`, `name` (the C `field`), `reason` and `position` (the argument number, or `None`),
and `expected`, `found`, `index`, `expected_value` and `found_value` when the C detail sets them.

## Threads

Calls may run in several threads, each with its own lists. The C library has no shared state, each
call makes its own detail struct, and ctypes releases the interpreter lock during a C call. Callers
must synchronize any list or callback object that they share. `python/tests/test_threads.py` runs every
fixture row 4 times in 8 threads, in separate test cases for each function
to keep each case within the one-minute test budget.

## Equal bits

`python/tests/test_replay.py` replays every row of the native fixture results through the package.
Each result has the same IEEE bits as the Rust core, and each error has the same status and field
name. The gate sets `RICEMATH_ODE_RESULTS` to the file that the native program writes.

## Example

[python/examples/example.py](../python/examples/example.py) prints the same lines as the C example
[capi/examples/example.c](../capi/examples/example.c). It reaches the adaptive solvers through the
package's C bindings (`pyrmathode._native`), because the public functions cover the LU and
Rosenbrock rows. `python/tests/test_example.py` runs it and compares its output with this block, and
this block with the C block of [docs/c-api.md](c-api.md):

<!-- expected output of python/examples/example.py -->
```text
solve: -0.839071517801335 0.544021105799963 steps=135 accepted=126 rejected=9 evaluations=812 jacobians=0
dense: 0.540302300653085 -0.841470976778037 -0.416146830255936 -0.909297412898572 -0.989992470608015 -0.141120004220515
event: found=1 t=0.693147041683744
solve_f32: -0.839057 0.544022
rk4: code=257 kind=1 name=invalid_input argument=0 field=tableau reason=has no error estimate
```
