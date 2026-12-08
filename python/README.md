# pyrmathode

This package solves ordinary differential equations (ODEs) for Python users.
It does the linear algebra and the stiff Rosenbrock 2(3) integration of the `ricemath-ode` Rust core.
It is for engineers and scientists who solve initial value problems.
Each function works in f64 and in f32 (the `_f32` names).
The results have the same bits on every platform.

## Install

```sh
pip install pyrmathode
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (amd64).
- The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-ode/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-ode/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-ode/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathode as ode

a = [4.0, 3.0, 6.0, 3.0]
pivots = [0, 0]
ode.lu_factor(a, 2, pivots)
print(ode.lu_det(a, 2, pivots))
b = [10.0, 12.0]
ode.lu_solve(a, 2, pivots, b)
print(b)
try:
    ode.lu_factor([1.0, 2.0, 2.0, 4.0], 2, [0, 0])
except ode.SingularMatrixError as err:
    print(err.kind_name)
```

The program prints these lines:

```text
-6.0
[1.0, 2.0]
singular_matrix
```

## What you can calculate

Each name has an `_f32` form that works in f32.

- LU factors of a dense matrix: `lu_factor`, `lu_solve`, `lu_solve_transpose`, `lu_det`, `lu_rcond1`, `matrix_norm1`.
- LU factors of a band matrix: `band_len`, `band_lu_factor`, `band_lu_solve`, `band_lu_det`.
- Finite-difference Jacobian: `fd_jacobian`.
- Rosenbrock 2(3) steps and solves: `rosenbrock23_step`, `rosenbrock23`, `rosenbrock23_fd`.
- Work buffer sizes: `rosenbrock23_work_len`, `rosenbrock23_fd_work_len`.

A list that a call writes is filled in place.
Lengths come from the lists.
A right-hand side is a Python function `f(t, y, dy)`.
A Jacobian is a Python function `jac(t, y, dfdy, dfdt)`.

## Errors and number types

A failed call raises a subclass of `OdeError`.

- `InvalidInputError` and `NullPointerError` are also a `ValueError`.
- `StepSizeTooSmallError`, `TooManyStepsError`, `NonFiniteValueError`, `SingularMatrixError` and `PanicError` are also an `ArithmeticError`.
- `UnknownError` is the class of an error code that has no other class.

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
A function in f64 takes Python floats.
A function in f32 takes Python floats and rounds them to f32.
Integer arguments are Python integers.

## Accuracy

The validation report has 44 records for f32 and f64, with 3,062 fixture rows.
Route O compares with mpmath at 70 digits.
Route S checks independent formulas, and route X compares with scipy and numpy.
Route P checks properties and input errors.
The `worst` value of a record is the largest normalized error of route O.
It is not an absolute error and not a global accuracy guarantee.
Read the [validation report](https://github.com/ricemath/ricemath-ode/blob/main/docs/validation-report.json) for the numbers.

## Rust core

The package calls the Rust crate `ricemath-ode` (https://crates.io/crates/ricemath-ode).
The [Python guide](https://github.com/ricemath/ricemath-ode/blob/main/docs/python.md) describes the package in full.

## Licence

MIT OR Apache-2.0
