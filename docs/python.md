# Python package

## Status

The import package `pyrmode` is in `python/pyrmode`. Its PyPI distribution `pyrmode` is a set of
platform wheels (`py3-none-<platform>`) with the C library of [docs/c-api.md](c-api.md) in
`pyrmode/_lib/`. It needs Python 3.10 or later with the standard library only. The owner does the first
upload; `.github/workflows/wheels.yml` builds and tests the wheels but publishes nothing.

## Install

```sh
pip install pyrmode
```

```python
import pyrmode
```

To build the wheel from the checkout (needs cargo, setuptools and wheel):

```sh
python3 -m pip wheel --no-deps --no-build-isolation -w target/wheels ./python
```

## Why ctypes

`ctypes` is in the standard library, so the package needs no compiler, no build tool and no
dependency. The package loads the shared C library and declares each C function with its argument and
result types. The C header gives the order of the declarations; a test compares them.

## Setup

Build the C library, then make the package importable:

```sh
cargo build --release -p ricemath-ode-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package loads, in this order: the file named by `RICEMATH_ODE_LIB`; the wheel library
`pyrmode/_lib/libricemath_ode_capi.so` next to `_native.py`; the repository library
`target/release/libricemath_ode_capi.so` (`.dylib` on macOS, `ricemath_ode_capi.dll` on Windows). When
no library loads, the package raises `LibraryNotFoundError` that names all three paths.

## API

Each function below calls the C function `rm_ode_<name>`, and `<name>_f32` calls `rm_ode_<name>_f32`.
Lists that a C function writes are updated in place; the function returns the value in the last column.
Arguments are positional or by name. Lengths are taken from the lists.

| Function (f64 and f32) | C function | Result |
|---|---|---|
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
package's C bindings (`pyrmode._native`), because the public functions cover the LU and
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
