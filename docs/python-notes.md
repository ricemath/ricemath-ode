# pyrmathode: notes for Python users

## Number types

A function in f64 takes Python floats and Python ints.
The `_f32` form of each function rounds its float arguments to f32.
Integer arguments, such as `n`, `kl` and `ku`, are Python ints.
A negative int for a length or a pivot raises `OverflowError` in the compiled module.

```python
import pyrmathode as ode

print(ode.matrix_norm1([1, 2, 3, 4], 2))
print(ode.matrix_norm1([0.1], 1))
print(ode.matrix_norm1_f32([0.1], 1))
```

The program prints `6.0`, `0.1` and `0.10000000149011612`.

## Lists, tuples and buffers

A list that a call writes is filled in place.
A tuple is read, but a call does not change it.
The compiled module also reads and writes buffer objects, such as `array.array` and `memoryview`.
The ctypes layer takes lists and tuples only.
A pivot buffer must hold unsigned ints of the size of `usize`.
On Linux, use the typecode `L`: the typecode `q` is not accepted.

```python
# not run
import array
import pyrmathode as ode

a = array.array("d", [4.0, 3.0, 6.0, 3.0])
pivots = array.array("L", [0, 0])
ode.lu_factor(a, 2, pivots)
print(list(a), list(pivots))
```

NumPy is not a dependency.
The package code does not import NumPy.

## NaN and infinity

A NaN or an infinity in a matrix is not an input error.
`matrix_norm1` gives NaN or infinity back.
`lu_factor` raises `SingularMatrixError` for a matrix with NaN.
A solver raises `NonFiniteValueError` when the right-hand side gives NaN.

```python
import math

import pyrmathode as ode

print(math.isnan(ode.matrix_norm1([1.0, 2.0, 3.0, math.nan], 2)))
print(ode.matrix_norm1([1.0, 2.0, 3.0, math.inf], 2))
try:
    ode.lu_factor([1.0, math.nan, 2.0, 4.0], 2, [0, 0])
except ode.SingularMatrixError as err:
    print(err.kind_name)
```

## Exception classes

Every failed call raises a subclass of `OdeError`.
Each subclass is a C error kind from 1 to 8.
The Rust core returns the kinds 1 to 5.
The kinds 6 to 8 come from the C library only.

| Class | Kind | Rust error | Also a |
|---|---|---|---|
| `InvalidInputError` | 1 | `InvalidInput` | `ValueError` |
| `StepSizeTooSmallError` | 2 | `StepSizeTooSmall` | `ArithmeticError` |
| `TooManyStepsError` | 3 | `TooManySteps` | `ArithmeticError` |
| `NonFiniteValueError` | 4 | `NonFiniteValue` | `ArithmeticError` |
| `SingularMatrixError` | 5 | `SingularMatrix` | `ArithmeticError` |
| `NullPointerError` | 6 | none | `ValueError` |
| `PanicError` | 7 | none | `ArithmeticError` |
| `UnknownError` | 8 | none | `ArithmeticError` |

`OdeError` itself is raised for a status that has no kind from 1 to 8.
The field `status` is the C status code.
The low byte of `status` is the kind.
When one argument is at fault, `status` is `kind + 256 * (k + 1)`, with `k` the zero-based C argument.
The field `position` is `k`, or `None`.

```python
import pyrmathode as ode

try:
    ode.lu_factor([1.0, 2.0, 2.0], 2, [0, 0])
except ode.InvalidInputError as err:
    print(err.status, err.kind, err.kind_name, err.name, err.position)
    print(isinstance(err, ValueError))
```

The program prints `257 1 invalid_input a 0` and `True`.
The error also has the fields `reason`, and `expected`, `found`, `index`, `expected_value` and `found_value` when the C library sets them.

## Arguments and defaults

Each argument can be passed by position or by name.
The names are the names of the Rust and C arguments, such as `a`, `n` and `pivots`.
No argument has a default value.
The stub file `__init__.pyi` shows the parameter types.

```python
import pyrmathode as ode

print(ode.matrix_norm1(a=[1.0, 2.0, 3.0, 4.0], n=2))
```

## Lengths come from the lists

The Rust and C functions take a slice or a pointer with a length.
The Python functions take only the list.
The package reads the length from the list, so there are no `a_len` or `work_len` arguments.
Use `rosenbrock23_work_len(n)` and `rosenbrock23_fd_work_len(n)` to find the size of a work list.

## Callbacks

A right-hand side is a Python function `f(t, y, dy)`.
The argument `y` is a tuple.
Write the result into `dy` by index.
A Jacobian is a Python function `jac(t, y, dfdy, dfdt)`.
When a callback raises an exception, the call finishes and then raises that first exception again.
After a failure, the package does not call the function again.
The outputs of the later calls are NaN.

## Threads and the GIL

The linear algebra functions of the compiled module release the GIL while they calculate.
The solvers call Python functions, so they hold the GIL.
In the ctypes layer, ctypes releases the GIL during each C call.
The C library has no shared state.
Two threads can call a function at the same time with different lists.
You must protect a list or a callback that two threads share.

## Which backend is in use

The compiled pyo3 module `pyrmathode._native_pyo3` is the first choice.
The ctypes layer over the C library is the fallback.
The module name of an error class shows which one is in use.

```python
import pyrmathode as ode

print(ode.OdeError.__module__)
```

The program prints `pyrmathode._native_pyo3` for the compiled module.
It prints `pyrmathode._errors` for the ctypes layer.

## Differences from the Rust API

- The Rust functions are generic over the float type.
  The Python package has one name for f64 and one name with the `_f32` ending for f32.
- Rust functions return `Result`.
  Python functions return the value, or raise an exception.
- A Rust function writes into a `&mut` slice.
  A Python function writes into the list that you pass.
- Rust pivots are `usize` values.
  Python pivots are ints.
- The solvers `rosenbrock23` and `rosenbrock23_fd` return the statistics `steps`, `accepted`, `rejected`, `evaluations` and `jacobians`.
  In the compiled module, the result is a `SimpleNamespace` with these fields.
- The public functions cover the LU and Rosenbrock 2(3) functions.
  The other C solvers are available through the ctypes bindings in `pyrmathode._native`.

## How the packages are built

- The wheels are abi3 wheels from `maturin build`; the free-threaded wheels for Python 3.14t use `--no-default-features --features free-threaded`, because PyO3 does not support the free-threaded build below 3.14 and the abi3 wheels cannot be used there.
- The source package comes from `maturin sdist` and holds no built C library: the pyo3 module file exports the C functions (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), and the ctypes layer loads them from that file when it finds no other library.
- The workflow `wheels.yml` uploads both as artifacts named `extra-...`, so the job `publish` does not take them.
