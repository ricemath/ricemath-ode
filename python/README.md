# pyrmathode

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ode/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ode/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ode/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ode/blob/main/vb/README.md)

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A drug spreads in the body. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. It is a set of tools for a program that must predict such a path. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter. You give the library that rule and the first temperature. The library tells you the temperature of the tea after ten minutes. The library works on small devices too, because it does not use extra memory by itself.

`pyrmathode` is the Python package of this library. It solves linear equations and stiff ordinary differential equations (ODEs). A stiff problem has very fast and very slow changes together. You do not need to know Rust.

Each function works in f64 and in f32 (the `_f32` names). The results have the same bits on every platform.

Try it in a notebook: [Open the first-steps notebook in Colab](https://colab.research.google.com/github/ricemath/ricemath-ode/blob/main/notebooks/first_steps.ipynb).

## Install

```sh
pip install pyrmathode
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- A wheel is a ready-to-install package. Wheels are available for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (amd64).
- The wheel has no runtime dependency.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (Python 3.11 or later) | wheel (abi3) | on PyPI |
| Other platforms with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheel (not abi3) | built by the release workflow, not on PyPI yet |

Import the package in your program:

```python
import pyrmathode as ode
```

This import prints no output.

```text
```

Read the [install guide](https://github.com/ricemath/ricemath-ode/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-ode/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-ode/blob/main/docs/python-notes.md).

## Quick start

This program gets a result. It solves `A x = b` for a matrix `A` with two rows. A list that a call writes is changed in place.

```python
import pyrmathode as ode

a = [4.0, 3.0, 6.0, 3.0]
pivots = [0, 0]
ode.lu_factor(a, 2, pivots)
print(ode.lu_det(a, 2, pivots))
b = [10.0, 12.0]
ode.lu_solve(a, 2, pivots, b)
print(b)
```

The program prints:

```text
-6.0
[1.0, 2.0]
```

This program shows an error. The matrix has no unique answer, so the call raises `SingularMatrixError`.

```python
import pyrmathode as ode

try:
    ode.lu_factor([1.0, 2.0, 2.0, 4.0], 2, [0, 0])
except ode.SingularMatrixError as err:
    print(err.kind_name)
    print(err.position)
```

The program prints:

```text
singular_matrix
None
```

## Functions

`F` in a signature means a list of floats, an `array.array`, or a `memoryview`. `I` means the same containers with integers. `T` means a real input: `float`, an exactly representable `int`, a `Fraction`, or a value that converts to float. `R` is the function `f(t, y, dy)`. `J` is the function `jac(t, y, dfdy, dfdt)`. `O` means an options object on input and a statistics object on output. The input tables show lists, which all installations accept.

Each name has an `_f32` form that works in f32. The `_f32` form has the same arguments, errors and result. Lengths come from the lists. A list that a call writes is filled in place.

| Function | What it does |
|---|---|
| [`lu_factor`](#lu_factor) | factor a dense matrix |
| [`lu_solve`](#lu_solve) | solve with the factors |
| [`lu_solve_transpose`](#lu_solve_transpose) | solve with the transposed matrix |
| [`lu_det`](#lu_det) | determinant |
| [`matrix_norm1`](#matrix_norm1) | 1-norm of a matrix |
| [`lu_rcond1`](#lu_rcond1) | condition estimate |
| [`band_len`](#band_len) | size of band storage |
| [`band_lu_factor`](#band_lu_factor) | factor a band matrix |
| [`band_lu_solve`](#band_lu_solve) | solve a band system |
| [`band_lu_det`](#band_lu_det) | determinant of a band matrix |
| [`fd_jacobian`](#fd_jacobian) | estimate a Jacobian |
| [`rosenbrock23_work_len`](#rosenbrock23_work_len) | work size for `rosenbrock23` |
| [`rosenbrock23_fd_work_len`](#rosenbrock23_fd_work_len) | work size for `rosenbrock23_fd` |
| [`rosenbrock23_step`](#rosenbrock23_step) | one stiff step |
| [`rosenbrock23`](#rosenbrock23) | stiff solve with your Jacobian |
| [`rosenbrock23_fd`](#rosenbrock23_fd) | stiff solve, Jacobian by differences |

An `_f32` function takes Python floats and rounds them to f32. A right-hand side is a Python function `f(t, y, dy)`. The state is the list of values that you follow. A Jacobian is a table of rates of change with respect to each state value. You supply it with a Python function `jac(t, y, dfdy, dfdt)`. The two `rosenbrock23` solvers take an options object and return a statistics object.

Not in this language: error_norm, hermite, initial_step, richardson_work_len, solve, solve_dense, solve_event, solve_event_dir, solve_fixed, solve_fixed_richardson, solve_integral, solve_with, step, work_len

The variable `n` is the number of state values. A work space is a list that the function uses for temporary values. Choose consistent units for time and state.

**Options.** The options object has the fields `rtol` (relative tolerance, no unit), `atol` (absolute tolerance, in the unit of the state), `first_step` (0 lets the solver pick, in the unit of time), `max_step` (the largest step, in the unit of time, `inf` for no limit) and `max_steps` (the largest count of steps). Make it with `pyrmathode._native.TYPES["rm_ode_options"](rtol, atol, first_step, max_step, max_steps)`. For f32 use `"rm_ode_options_f32"`.

**Statistics.** The statistics object has these fields, all counts: `steps` (steps tried), `accepted` (steps kept), `rejected` (steps thrown away), `evaluations` (calls of `f`) and `jacobians` (Jacobians made).

### Linear equations

### `lu_factor`

- **In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

- **Call:** `lu_factor(a: F, n: int, pivots: I) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `list[float]` | as the matrix | The matrix, row by row (row-major). | At least `n * n` values. |
| `n` | `int` | count | The size of the matrix. | At least 1. |
| `pivots` | `list[int]` | none | Room for the row swaps. | At least `n` values. |

- **Result:** `None`. The list `a` and the list `pivots` hold the factors.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `n` is 0, or `a` or `pivots` is too short. Give a valid `n` and longer lists.
- `SingularMatrixError` (also an `ArithmeticError`): a column has no usable number. Check the matrix.

- **Example:**

```python
import pyrmathode as ode

a = [4.0, 3.0, 6.0, 3.0]
pivots = [0, 0]
ode.lu_factor(a, 2, pivots)
print(a)
print(pivots)
```

The program prints:

```text
[6.0, 3.0, 0.6666666666666666, 1.0]
[1, 1]
```

- **Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.
- **f32 form:** `lu_factor_f32`.

### `lu_solve`

- **In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

- **Call:** `lu_solve(a: F, n: int, pivots: I, b: F) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `list[float]` | as the matrix | The factors that `lu_factor` wrote, row by row. | At least `n * n` values. |
| `n` | `int` | count | The size of the matrix. | At least 1. |
| `pivots` | `list[int]` | none | The pivots that `lu_factor` wrote. | At least `n` values. Each less than `n`. |
| `b` | `list[float]` | as the right-hand side | The right-hand side. It holds the answer `x` when the call returns. | At least `n` values. |

- **Result:** `None`. The list `b` holds the answer `x`.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `n` is 0, or a list is too short. Give a valid `n` and longer lists.
- `SingularMatrixError` (also an `ArithmeticError`): a diagonal number is 0, so the matrix has no unique answer. Check the matrix.

- **Example:**

```python
import pyrmathode as ode

a = [4.0, 3.0, 6.0, 3.0]
pivots = [0, 0]
ode.lu_factor(a, 2, pivots)
b = [10.0, 12.0]
ode.lu_solve(a, 2, pivots, b)
print(b)
```

The program prints:

```text
[1.0, 2.0]
```

- **Method:** It applies the row swaps, then solves forward and then backward.
- **f32 form:** `lu_solve_f32`.

### `lu_solve_transpose`

- **In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

- **Call:** `lu_solve_transpose(a: F, n: int, pivots: I, b: F) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `list[float]` | as the matrix | The factors that `lu_factor` wrote, row by row. | At least `n * n` values. |
| `n` | `int` | count | The size of the matrix. | At least 1. |
| `pivots` | `list[int]` | none | The pivots that `lu_factor` wrote. | At least `n` values. Each less than `n`. |
| `b` | `list[float]` | as the right-hand side | The right-hand side. It holds the answer `x` when the call returns. | At least `n` values. |

- **Result:** `None`. The list `b` holds the answer `x`.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `n` is 0, or a list is too short. Give a valid `n` and longer lists.
- `SingularMatrixError` (also an `ArithmeticError`): a diagonal number is 0, so the matrix has no unique answer. Check the matrix.

- **Example:**

```python
import pyrmathode as ode

a = [4.0, 3.0, 6.0, 3.0]
pivots = [0, 0]
ode.lu_factor(a, 2, pivots)
b = [10.0, 12.0]
ode.lu_solve_transpose(a, 2, pivots, b)
print(b)
```

The program prints:

```text
[7.0, -2.999999999999999]
```

- **Method:** It solves with the two parts in the reverse order and then undoes the row swaps.
- **f32 form:** `lu_solve_transpose_f32`.

### `lu_det`

- **In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

- **Call:** `lu_det(a: F, n: int, pivots: I) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `list[float]` | as the matrix | The factors that `lu_factor` wrote, row by row. | At least `n * n` values. |
| `n` | `int` | count | The size of the matrix. | At least 1. |
| `pivots` | `list[int]` | none | The pivots that `lu_factor` wrote. | At least `n` values. Each less than `n`. |

- **Result:** `float`. The determinant of the matrix.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `n` is 0, a list is too short, or a pivot is not less than `n`. Give valid inputs.

- **Example:**

```python
import pyrmathode as ode

a = [4.0, 3.0, 6.0, 3.0]
pivots = [0, 0]
ode.lu_factor(a, 2, pivots)
print(ode.lu_det(a, 2, pivots))
```

The program prints:

```text
-6.0
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.
- **f32 form:** `lu_det_f32`.

### `matrix_norm1`

- **In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

- **Call:** `matrix_norm1(a: F, n: int) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `list[float]` | as the matrix | The matrix, row by row (row-major). | At least `n * n` values. |
| `n` | `int` | count | The size of the matrix. | At least 1. |

- **Result:** `float`. The largest column sum of absolute values, in the unit of the matrix values.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `n` is 0, or `a` is too short. Give a valid `n` and a longer list.

- **Example:**

```python
import pyrmathode as ode

print(ode.matrix_norm1([4.0, 3.0, 6.0, 3.0], 2))
```

The program prints:

```text
10.0
```

- **Method:** It adds the absolute values in each column and takes the largest sum.
- **f32 form:** `matrix_norm1_f32`.

### `lu_rcond1`

- **In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

- **Call:** `lu_rcond1(a: F, n: int, pivots: I, anorm: T, work: F) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `list[float]` | as the matrix | The factors that `lu_factor` wrote, row by row. | At least `n * n` values. |
| `n` | `int` | count | The size of the matrix. | At least 1. |
| `pivots` | `list[int]` | none | The pivots that `lu_factor` wrote. | At least `n` values. Each less than `n`. |
| `anorm` | `float` | as the matrix | The result of `matrix_norm1` for the original matrix. | Finite and at least 0. |
| `work` | `list[float]` | none | Work space. | At least `2 * n` values. |

- **Result:** `float`. An estimate of one divided by the condition number, between 0 and 1. It has no unit.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not valid, `anorm` is not finite or is negative, or `work` is too short. Correct the input.
- `SingularMatrixError` (also an `ArithmeticError`): a diagonal number is 0. Check the matrix.

- **Example:**

```python
import pyrmathode as ode

a = [4.0, 3.0, 6.0, 3.0]
anorm = ode.matrix_norm1(a, 2)
pivots = [0, 0]
ode.lu_factor(a, 2, pivots)
print(ode.lu_rcond1(a, 2, pivots, anorm, [0.0] * 4))
```

The program prints:

```text
0.06666666666666667
```

- **Method:** It estimates the size of the inverse with at most five rounds of the Hager method.
- **f32 form:** `lu_rcond1_f32`.

### Band matrices

### `band_len`

- **In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

- **Call:** `band_len(n: int, kl: int, ku: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | The size of the matrix. | At least 1. |
| `kl` | `int` | count | The number of diagonals below the main diagonal. | 0 or more. |
| `ku` | `int` | count | The number of diagonals above the main diagonal. | 0 or more. |

- **Result:** `int`. The number of values in the band storage.
- **Errors:**

- None. A very large input can overflow the whole number.

- **Example:**

```python
import pyrmathode as ode

print(ode.band_len(3, 1, 1))
```

The program prints:

```text
12
```

- **Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.
- **f32 form:** `band_len_f32`.

### `band_lu_factor`

- **In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

- **Call:** `band_lu_factor(ab: F, n: int, kl: int, ku: int, pivots: I) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | The size of the matrix. | At least 1. |
| `kl` | `int` | count | The number of diagonals below the main diagonal. | 0 or more. |
| `ku` | `int` | count | The number of diagonals above the main diagonal. | 0 or more. |
| `ab` | `list[float]` | as the matrix | The band matrix in band storage. It holds the factors when the call returns. | At least `band_len(n, kl, ku)` values. |
| `pivots` | `list[int]` | none | Room for the row swaps, or the pivots that `band_lu_factor` wrote. | At least `n` values. |

- **Result:** `None`. The lists `ab` and `pivots` hold the factors.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `n` is 0, or a list is too short. Give a valid `n` and longer lists.
- `SingularMatrixError` (also an `ArithmeticError`): a pivot is 0. Check the matrix.

- **Example:**

```python
import pyrmathode as ode

n, kl, ku = 3, 1, 1
w = 2 * kl + ku + 1
dense = [[4.0, 1.0, 0.0], [1.0, 4.0, 1.0], [0.0, 1.0, 4.0]]
ab = [0.0] * ode.band_len(n, kl, ku)
for j in range(n):
    for i in range(max(0, j - ku), min(n, j + kl + 1)):
        ab[kl + ku + i - j + j * w] = dense[i][j]
pivots = [0] * n
ode.band_lu_factor(ab, n, kl, ku, pivots)
print(pivots)
```

The program prints:

```text
[0, 1, 2]
```

- **Method:** It does Gaussian elimination with row swaps, inside the band.
- **f32 form:** `band_lu_factor_f32`.

### `band_lu_solve`

- **In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

- **Call:** `band_lu_solve(ab: F, n: int, kl: int, ku: int, pivots: I, b: F) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | The size of the matrix. | At least 1. |
| `kl` | `int` | count | The number of diagonals below the main diagonal. | 0 or more. |
| `ku` | `int` | count | The number of diagonals above the main diagonal. | 0 or more. |
| `ab` | `list[float]` | as the matrix | The factors that `band_lu_factor` wrote. | At least `band_len(n, kl, ku)` values. |
| `pivots` | `list[int]` | none | Room for the row swaps, or the pivots that `band_lu_factor` wrote. | At least `n` values. |
| `b` | `list[float]` | as the right-hand side | The right-hand side. It holds the answer `x` when the call returns. | At least `n` values. |

- **Result:** `None`. The list `b` holds the answer `x`.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `n` is 0, a list is too short, or a pivot is out of its band. Give valid inputs.
- `SingularMatrixError` (also an `ArithmeticError`): a diagonal number is 0. Check the matrix.

- **Example:**

```python
import pyrmathode as ode

n, kl, ku = 3, 1, 1
w = 2 * kl + ku + 1
dense = [[4.0, 1.0, 0.0], [1.0, 4.0, 1.0], [0.0, 1.0, 4.0]]
ab = [0.0] * ode.band_len(n, kl, ku)
for j in range(n):
    for i in range(max(0, j - ku), min(n, j + kl + 1)):
        ab[kl + ku + i - j + j * w] = dense[i][j]
pivots = [0] * n
ode.band_lu_factor(ab, n, kl, ku, pivots)
b = [5.0, 6.0, 5.0]
ode.band_lu_solve(ab, n, kl, ku, pivots, b)
print([round(v, 6) for v in b])
```

The program prints:

```text
[1.0, 1.0, 1.0]
```

- **Method:** It applies the row swaps and solves forward and then backward inside the band.
- **f32 form:** `band_lu_solve_f32`.

### `band_lu_det`

- **In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

- **Call:** `band_lu_det(ab: F, n: int, kl: int, ku: int, pivots: I) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | The size of the matrix. | At least 1. |
| `kl` | `int` | count | The number of diagonals below the main diagonal. | 0 or more. |
| `ku` | `int` | count | The number of diagonals above the main diagonal. | 0 or more. |
| `ab` | `list[float]` | as the matrix | The factors that `band_lu_factor` wrote. | At least `band_len(n, kl, ku)` values. |
| `pivots` | `list[int]` | none | Room for the row swaps, or the pivots that `band_lu_factor` wrote. | At least `n` values. |

- **Result:** `float`. The determinant.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `n` is 0, a list is too short, or a pivot is out of its band. Give valid inputs.

- **Example:**

```python
import pyrmathode as ode

n, kl, ku = 3, 1, 1
w = 2 * kl + ku + 1
dense = [[4.0, 1.0, 0.0], [1.0, 4.0, 1.0], [0.0, 1.0, 4.0]]
ab = [0.0] * ode.band_len(n, kl, ku)
for j in range(n):
    for i in range(max(0, j - ku), min(n, j + kl + 1)):
        ab[kl + ku + i - j + j * w] = dense[i][j]
pivots = [0] * n
ode.band_lu_factor(ab, n, kl, ku, pivots)
print(round(ode.band_lu_det(ab, n, kl, ku, pivots), 6))
```

The program prints:

```text
56.0
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.
- **f32 form:** `band_lu_det_f32`.

### Stiff problems

### `fd_jacobian`

- **In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

- **Call:** `fd_jacobian(f: R, t: T, y: F, f0: F, jy: F, jt: F, work: F) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable` | none | Your function `f(t, y, dy)`. It writes the rate of change into `dy`. | None. |
| `t` | `float` | time | The time. | Finite. |
| `y` | `list[float]` | as the state | The state at `t`. | At least 1 value, all finite. |
| `f0` | `list[float]` | as the rate of change | The value of `f(t, y)`. You compute it first. | At least `n` values. |
| `jy` | `list[float]` | rate of change divided by state | Room for the Jacobian, row by row. | At least `n * n` values. |
| `jt` | `list[float]` | rate of change divided by time | Room for the rate of change with time. | At least `n` values. |
| `work` | `list[float]` | none | Work space. | At least `2 * n` values. |

- **Result:** `None`. The list `jy` holds the Jacobian, row by row. The list `jt` holds the rate of change with time.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `t` is not finite, `y` is empty or not finite, or `f0`, `jy`, `jt` or `work` is too short. `work` needs `2 * n` values. Correct the input.

- **Example:**

```python
import pyrmathode as ode


def f(t, y, dy):
    dy[0] = -y[0]
    dy[1] = y[0] - 2.0 * y[1]


y = [1.0, 2.0]
f0 = [0.0, 0.0]
f(0.0, y, f0)
jy = [0.0] * 4
jt = [0.0] * 2
ode.fd_jacobian(f, 0.0, y, f0, jy, jt, [0.0] * 4)
print([round(v, 4) for v in jy])
print([round(v, 4) for v in jt])
```

The program prints:

```text
[-1.0, 0.0, 1.0, -2.0]
[0.0, 0.0]
```

- **Method:** It makes one small change in each value and in time and divides the change of `f` by the size of the change.
- **f32 form:** `fd_jacobian_f32`.

### `rosenbrock23_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

- **Call:** `rosenbrock23_work_len(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | The number of values in the state. | 0 or more. |

- **Result:** `int`. The number of values that `work` must hold.
- **Errors:**

- None for a valid non-negative integer. If the required size is too large, the result is the largest supported length. Do not allocate that length; reduce `n`.

- **Example:**

```python
import pyrmathode as ode

print(ode.rosenbrock23_work_len(2))
```

The program prints:

```text
22
```

- **Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.
- **f32 form:** `rosenbrock23_work_len_f32`.

### `rosenbrock23_fd_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

- **Call:** `rosenbrock23_fd_work_len(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | The number of values in the state. | 0 or more. |

- **Result:** `int`. The number of values that `work` must hold.
- **Errors:**

- None for a valid non-negative integer. If the required size is too large, the result is the largest supported length. Do not allocate that length; reduce `n`.

- **Example:**

```python
import pyrmathode as ode

print(ode.rosenbrock23_fd_work_len(2))
```

The program prints:

```text
28
```

- **Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.
- **f32 form:** `rosenbrock23_fd_work_len_f32`.

### `rosenbrock23_step`

- **In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

- **Call:** `rosenbrock23_step(f: R, jac: J, t: T, h: T, y: F, out: F, work: F, pivots: I) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable` | none | Your function `f(t, y, dy)`. It writes the rate of change into `dy`. | None. |
| `jac` | `Callable` | none | Your function `jac(t, y, dfdy, dfdt)`. It writes the Jacobian row by row into `dfdy` and the rate of change with time into `dfdt`. | None. |
| `t` | `float` | time | The time. | Finite. |
| `h` | `float` | same as `t` | The step size. | Finite and not 0. |
| `y` | `list[float]` | as the state | The state at `t`. | At least 1 value, all finite. |
| `out` | `list[float]` | as the state | Room for the new state and then the error estimate. | At least `2 * n` values. |
| `work` | `list[float]` | none | Work space. | At least `rosenbrock23_work_len(n)` values. |
| `pivots` | `list[int]` | none | Room for the row swaps. | At least `n` values. |

- **Result:** `None`. The first `n` values of `out` are the new state. The next `n` values are the error estimate.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not valid. `work` needs `rosenbrock23_work_len(n)` values. Correct the input.
- `SingularMatrixError` (also an `ArithmeticError`): a matrix of the step is singular. Use a smaller `h`.
- `NonFiniteValueError` (also an `ArithmeticError`): `f` gave a value that is not finite. Check `f`.

- **Example:**

```python
import pyrmathode as ode


def f(t, y, dy):
    dy[0] = -y[0]


def jac(t, y, dfdy, dfdt):
    dfdy[0] = -1.0
    dfdt[0] = 0.0


y = [1.0]
out = [0.0, 0.0]
work = [0.0] * ode.rosenbrock23_work_len(1)
ode.rosenbrock23_step(f, jac, 0.0, 0.1, y, out, work, [0])
print([round(v, 6) for v in out])
```

The program prints:

```text
[0.9048, 3.7e-05]
```

- **Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.
- **f32 form:** `rosenbrock23_step_f32`.

### `rosenbrock23`

- **In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

- **Call:** `rosenbrock23(f: R, jac: J, t0: T, t1: T, y: F, options: O, work: F, pivots: I) -> O`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable` | none | Your function `f(t, y, dy)`. It writes the rate of change into `dy`. | None. |
| `jac` | `Callable` | none | Your function `jac(t, y, dfdy, dfdt)`. It writes the Jacobian row by row into `dfdy` and the rate of change with time into `dfdt`. | None. |
| `t0` | `float` | time | The start time. | Finite. |
| `t1` | `float` | same as `t0` | The end time. | Finite. |
| `y` | `list[float]` | as the state | The state. For the solvers it holds the state at `t1` when the call returns. | At least 1 value, all finite. |
| `options` | `options object` | none | The tolerances. Its fields are `rtol`, `atol`, `first_step`, `max_step` and `max_steps` (see Options). | Valid tolerances. |
| `work` | `list[float]` | none | Work space. | At least `rosenbrock23_work_len(n)` values. |
| `pivots` | `list[int]` | none | Room for the row swaps. | At least `n` values. |

- **Result:** A statistics object with the fields `steps`, `accepted`, `rejected`, `evaluations` and `jacobians` (see Statistics). The list `y` holds the state at `t1`.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input or an option is not valid. Correct it.
- `StepSizeTooSmallError` (also an `ArithmeticError`): the step became too small. Relax the tolerances or check `f`.
- `TooManyStepsError` (also an `ArithmeticError`): the run needs more than `max_steps` steps. Raise `max_steps`.
- `NonFiniteValueError` (also an `ArithmeticError`): `f` gave a value that is not finite. Check `f`.
- `SingularMatrixError` (also an `ArithmeticError`): a matrix of a step is singular.

- **Example:**

```python
import pyrmathode as ode
from pyrmathode._native import TYPES

options = TYPES["rm_ode_options"](1e-6, 1e-9, 0.0, float("inf"), 10000)


def f(t, y, dy):
    dy[0] = -y[0]


def jac(t, y, dfdy, dfdt):
    dfdy[0] = -1.0
    dfdt[0] = 0.0


y = [1.0]
work = [0.0] * ode.rosenbrock23_work_len(1)
stats = ode.rosenbrock23(f, jac, 0.0, 1.0, y, options, work, [0])
print(round(y[0], 5))
print(stats.steps > 0, stats.jacobians > 0)
```

The program prints:

```text
0.36787
True True
```

- **Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.
- **f32 form:** `rosenbrock23_f32`.

### `rosenbrock23_fd`

- **In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

- **Call:** `rosenbrock23_fd(f: R, t0: T, t1: T, y: F, options: O, work: F, pivots: I) -> O`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable` | none | Your function `f(t, y, dy)`. It writes the rate of change into `dy`. | None. |
| `t0` | `float` | time | The start time. | Finite. |
| `t1` | `float` | same as `t0` | The end time. | Finite. |
| `y` | `list[float]` | as the state | The state. For the solvers it holds the state at `t1` when the call returns. | At least 1 value, all finite. |
| `options` | `options object` | none | The tolerances. Its fields are `rtol`, `atol`, `first_step`, `max_step` and `max_steps` (see Options). | Valid tolerances. |
| `work` | `list[float]` | none | Work space. | At least `rosenbrock23_fd_work_len(n)` values. |
| `pivots` | `list[int]` | none | Room for the row swaps. | At least `n` values. |

- **Result:** A statistics object, as for `rosenbrock23`. The list `y` holds the state at `t1`.
- **Errors:**

- As for `rosenbrock23`.

- **Example:**

```python
import pyrmathode as ode
from pyrmathode._native import TYPES

options = TYPES["rm_ode_options"](1e-6, 1e-9, 0.0, float("inf"), 10000)


def f(t, y, dy):
    dy[0] = -y[0]


y = [1.0]
work = [0.0] * ode.rosenbrock23_fd_work_len(1)
stats = ode.rosenbrock23_fd(f, 0.0, 1.0, y, options, work, [0])
print(round(y[0], 5))
print(stats.steps > 0)
```

The program prints:

```text
0.36787
True
```

- **Method:** It builds the Jacobian with small changes of each value (`fd_jacobian`) and then runs the same method as `rosenbrock23`.
- **f32 form:** `rosenbrock23_fd_f32`.

### `default_options`

- **Call:** `default_options() -> O`
- **In plain words:** Makes the default tolerance and step-control options.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | none | none | No inputs. | none |

- **Result:** An options object with rtol, atol, first_step, max_step and max_steps fields.
- **Errors:** This call has no input error.
- **Example:**

```python
import pyrmathode as ode

opts = ode.default_options()
print(opts.max_steps)
```

```text
100000
```

- **Method:** The defaults of the core Options type.
- **f32 form:** `default_options_f32`.

### `validate_options`

- **Call:** `validate_options(options: O) -> None`
- **In plain words:** Checks tolerance and step-control options before a solve.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| options | options object | mixed | Tolerances and step controls. | The fields of default_options(). |

- **Result:** None when every field is valid.
- **Errors:** Raises InvalidInputError with the rejected field and reason.
- **Example:**

```python
import pyrmathode as ode

opts = ode.default_options()
print(ode.validate_options(opts))
```

```text
None
```

- **Method:** The validation rules of the core Options type.
- **f32 form:** `validate_options_f32`.

### `error_norm`

- **Call:** `error_norm(err: F, y0: F, y1: F, atol: float, rtol: float) -> float`
- **In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| err | list[float] | as the state | Local errors. | Same length as y0 and y1. |
| y0, y1 | list[float] | state units | States at the step endpoints. | Same length as err. |
| atol | float | state units | Absolute tolerance. | Use a positive scale. |
| rtol | float | none | Relative tolerance. | Use a nonnegative value. |

- **Result:** The root mean square of the errors divided by the tolerance scale. Empty inputs give zero.
- **Errors:** Raises ValueError for unequal input lengths before any native buffer is read. Non-finite arithmetic follows the core norm.
- **Example:**

```python
import pyrmathode as ode

print(ode.error_norm([0.0], [1.0], [1.0], 1e-6, 1e-3))
```

```text
0.0
```

- **Method:** The error_norm function of the core crate; no new approximation is added.
- **f32 form:** `error_norm_f32`.

### `method_stages`

- **Call:** `method_stages(method: int) -> int`
- **In plain words:** Gives the number of stages for an explicit method code.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| method | int | none | C method code. | 0 through 10. |

- **Result:** The number of Runge-Kutta stages.
- **Errors:** Raises InvalidInputError for an unknown method code.
- **Example:**

```python
import pyrmathode as ode

print(ode.method_stages(0))
```

```text
4
```

- **Method:** The method-code mapping of the C library.
- Precision independent: this helper has no separate f32 C export.

### `work_len`

- **Call:** `work_len(stages: int, n: int) -> int`
- **In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| stages | int | none | Stage count from method_stages(). | Nonnegative size_t. |
| n | int | none | Number of state values. | Nonnegative size_t. |

- **Result:** The workspace length in float elements.
- **Errors:** Inputs must fit the C size_t type. The core length helper saturates on overflow.
- **Example:**

```python
import pyrmathode as ode

print(ode.work_len(4, 1))
```

```text
6
```

- **Method:** The core explicit-solver workspace helper.
- Precision independent: this helper has no separate f32 C export.

### `richardson_work_len`

- **Call:** `richardson_work_len(stages: int, n: int) -> int`
- **In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| stages | int | none | Number of stages of the base method. | Nonnegative size_t. |
| n | int | none | Number of state values. | Nonnegative size_t. |

- **Result:** The workspace length in float elements.
- **Errors:** Inputs must fit the C size_t type. The core length helper saturates on overflow.
- **Example:**

```python
import pyrmathode as ode

print(ode.richardson_work_len(4, 1) >= ode.work_len(4, 1))
```

```text
True
```

- **Method:** The core Richardson workspace helper.
- Precision independent: this helper has no separate f32 C export.

### `version`

- **Call:** `version() -> str`
- **In plain words:** Gives the version of the loaded numerical library.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | none | none | No inputs. | none |

- **Result:** The library version as a string.
- **Errors:** This call has no input error.
- **Example:**

```python
import pyrmathode as ode

print(isinstance(ode.version(), str))
```

```text
True
```

- **Method:** The version constant of the linked core crate.
- Precision independent: this helper has no separate f32 C export.

## Errors

A failed call raises a subclass of `OdeError`. The classes and their built-in base classes are:

- `InvalidInputError` and `NullPointerError` are also a `ValueError`.
- `StepSizeTooSmallError`, `TooManyStepsError`, `NonFiniteValueError`, `SingularMatrixError` and `PanicError` are also an `ArithmeticError`.
- `UnknownError` is also an `ArithmeticError`. It reports an error code that has no other class.

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`. `name` is the input that is wrong. `reason` is the cause in words. `position` is the argument number, or `None` when the call does not give one. An error can also have `expected`, `found`, `index`, `expected_value` and `found_value`. Use `getattr(err, "index", None)` to read an optional field. For a singular matrix, `index` gives the column.

```python
import pyrmathode as ode

try:
    ode.lu_factor([1.0, 2.0, 2.0, 4.0], 2, [0, 0])
except ode.OdeError as err:
    print(err.status, err.kind, err.kind_name)
    print(err.name, err.reason, err.position)
    print(isinstance(err, ArithmeticError))
```

The program prints:

```text
5 5 singular_matrix
  None
True
```

The [Python guide](https://github.com/ricemath/ricemath-ode/blob/main/docs/python.md) has the details of the layers below the package.

## Number types

The plain name chooses its precision from the real input values, including values in
input lists. Python `float` values use f64, with the same bits as the compiled function.
When every real input is a `numpy.float32`, the name calls its existing f32 function.
Import numpy yourself when you want this form; importing this package does not import it.
Mixed float and float32 inputs use f64. Output and work buffers do not choose precision.
The existing explicit `_f32` names remain available and round Python floats to f32.

An `int` in a real input must fit exactly in a Python float. For example, `2**53 + 1`
raises `ValueError`. Counts and pivot indices keep their existing integer meaning.
`bool` is refused in real inputs. The type hints accept floats, integers, fractions,
and objects such as numpy scalars that can convert to float.

```python
from fractions import Fraction
import pyrmathode as ode

print(ode.matrix_norm1([0.5], 1))
print(ode.matrix_norm1([2], 1))
print(ode.matrix_norm1([Fraction(1, 2)], 1))
print(ode.matrix_norm1_f32([0.5], 1))
```

```text
0.5
2.0
0.5
0.5
```

With numpy already imported, `ode.matrix_norm1([numpy.float32(0.5)], 1)` returns `0.5`
through f32. Values above the finite f32 range round to infinity where the backend permits it;
use f64 to keep such values finite.
A fraction with denominator zero raises `ZeroDivisionError` when it is constructed.

There is no exact ratio or integer form in the current number-form table. Fractions
still convert through the plain binding and results are Python floats, rather than
exact `fractions.Fraction` values. The C callback and mutable-buffer interfaces carry
floating values only. This also prevents measured-number forms through this binding.

<!-- number-forms-unavailable:start -->
Unavailable f64 forms: `error_norm_batch`, `hermite_batch`, `bdf_interp`, `bdf`, `bdf_observe`, `bdf_fd`, `bdf_band`, `bdf_fixed`, `error_norm`, `initial_step`, `solve_dense`, `solve_integral`, `dop853_step`, `dop853_error_norm`, `dop853_dense_prepare`, `dop853_dense_eval`, `solve_fixed`, `solve_fixed_richardson`, `hermite`, `radau5_tableau`, `radau5_interp`, `radau5`, `radau5_observe`, `radau5_mass`, `radau5_fd`, `radau5_mass_fd`, `solve`, `step`. The present Python binding has no plain wrapper for these functions, so it cannot carry their inputs and outputs through type dispatch.

Unavailable f32 forms: `error_norm_batch`, `hermite_batch`, `bdf_interp`, `bdf`, `bdf_observe`, `bdf_fd`, `bdf_band`, `bdf_fixed`, `error_norm`, `initial_step`, `solve_dense`, `solve_integral`, `dop853_step`, `dop853_error_norm`, `dop853_dense_prepare`, `dop853_dense_eval`, `solve_fixed`, `solve_fixed_richardson`, `hermite`, `radau5_tableau`, `radau5_interp`, `radau5`, `radau5_observe`, `radau5_mass`, `radau5_fd`, `radau5_mass_fd`, `solve`, `step`. The present Python binding has no plain wrapper for these functions, so it cannot carry their inputs and outputs through type dispatch.
<!-- number-forms-unavailable:end -->

## Accuracy

We compared each function with an independent high-precision calculation (mpmath at 70 digits), with independent formulas, and with scipy and numpy. We also checked properties and input errors. The validation report has 44 records for f32 and f64, with 3,062 test rows. The `worst` value of a record is the largest normalized error of the comparison with the high-precision value. It is not an absolute error and not a global accuracy guarantee. Read the [validation report](https://github.com/ricemath/ricemath-ode/blob/main/docs/validation-report.json) for the numbers.

Not in this language: error_norm_batch, hermite_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. Only what a Python user sees.

- **0.1.2 for Python (2026-12-14):**
  - New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
  - No change to the functions or their results.
- **0.1.1 for Python (2026-12-11):** first release of `pyrmathode` on PyPI. It gives the same results as the Rust crate, bit for bit, and it is safe to use from several threads.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
