# pyrmathode

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A drug spreads in the body. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. It is a set of tools for a program that must predict such a path. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter. You give the library that rule and the first temperature. The library tells you the temperature of the tea after ten minutes. The library works on small devices too, because it does not use extra memory by itself.

`pyrmathode` is the Python package of this library. It has the functions for dense matrices, band matrices and stiff problems. Each function works in f64 and in f32 (the `_f32` names). The results have the same bits on every platform. You do not need to know Rust.

## Install

```sh
pip install pyrmathode
```

- Python 3.11 or later is required.
- The package is one file (a wheel) for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (amd64).
- The package needs no other package.

The package is on PyPI from release 0.1.1 (2026-12-11). Use this line in your program:

```python
import pyrmathode
```

Read the [install guide](https://github.com/ricemath/ricemath-ode/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-ode/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-ode/blob/main/docs/python-notes.md). The [Python guide](https://github.com/ricemath/ricemath-ode/blob/main/docs/python.md) tells how the package is built.

## Quick start

This program solves the equations `4x + 3y = 10` and `6x + 3y = 12`. First it splits the matrix with `lu_factor`. Then it solves with `lu_solve`.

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

The answer is x = 1 and y = 2.

This program shows an error. The matrix is singular: its second row is two times its first row. The call raises `SingularMatrixError`.

```python
import pyrmathode as ode

try:
    ode.lu_factor([1.0, 2.0, 2.0, 4.0], 2, [0, 0])
except ode.SingularMatrixError as err:
    print(err.kind_name)
```

The program prints:

```text
singular_matrix
```

## Functions

A function that changes a list writes the new values in the list. It does not return them. A function takes the sizes from its arguments `n`, `kl` and `ku`. Each name below also has an `_f32` form that works in f32. The types `F`, `I`, `T`, `R`, `J` and `O` are in [Number types](#number-types).

**Dense matrices:** [`lu_factor`](#lu_factor), [`lu_solve`](#lu_solve), [`lu_solve_transpose`](#lu_solve_transpose), [`lu_det`](#lu_det), [`matrix_norm1`](#matrix_norm1), [`lu_rcond1`](#lu_rcond1)

**Band matrices:** [`band_len`](#band_len), [`band_lu_factor`](#band_lu_factor), [`band_lu_solve`](#band_lu_solve), [`band_lu_det`](#band_lu_det)

**Stiff problems:** [`fd_jacobian`](#fd_jacobian), [`rosenbrock23_work_len`](#rosenbrock23_work_len), [`rosenbrock23_fd_work_len`](#rosenbrock23_fd_work_len), [`rosenbrock23_step`](#rosenbrock23_step), [`rosenbrock23`](#rosenbrock23), [`rosenbrock23_fd`](#rosenbrock23_fd)

### Dense matrices

#### `lu_factor`

- **In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

- **Call:** `lu_factor(a: F, n: int, pivots: I) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `F` | none | The matrix, row by row. The call writes the factors in it. | `n * n` values |
| `n` | `int` | count | The size of the matrix. | At least 1 |
| `pivots` | `I` | none | Room for the row swaps. The call writes them. | At least `n` values |

- **Result:** `None`. `a` and `pivots` hold the factors when the call ends.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` is 0, or `a` or `pivots` is too short. Fix: give `n` of at least 1 and lists that are long enough.
  - `SingularMatrixError` (also `ArithmeticError`): A number on the diagonal is 0. The matrix has no single answer. Fix: check the matrix. Read `err.position` for the column.
- **f32 form:** `lu_factor_f32` has the same call. It works in f32.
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

#### `lu_solve`

- **In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

- **Call:** `lu_solve(a: F, n: int, pivots: I, b: F) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `F` | none | The factors from `lu_factor`, row by row. | `n * n` values |
| `n` | `int` | count | The size of the matrix. | At least 1 |
| `pivots` | `I` | none | The row swaps from `lu_factor`. | `n` values, each less than `n` |
| `b` | `F` | unit of the right-hand side | The right-hand side. The call writes the answer `x` in it. | At least `n` values |

- **Result:** `None`. `b` holds the answer `x` when the call ends.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` is 0, or a list is too short, or a pivot is not less than `n`. Fix: give `n` of at least 1, a list of `n * n` values and the pivots from `lu_factor`.
  - `SingularMatrixError` (also `ArithmeticError`): A number on the diagonal is 0. The matrix has no single answer. Fix: check the matrix. Read `err.position` for the column.
- **f32 form:** `lu_solve_f32` has the same call. It works in f32.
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

#### `lu_solve_transpose`

- **In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

- **Call:** `lu_solve_transpose(a: F, n: int, pivots: I, b: F) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `F` | none | The factors from `lu_factor`, row by row. | `n * n` values |
| `n` | `int` | count | The size of the matrix. | At least 1 |
| `pivots` | `I` | none | The row swaps from `lu_factor`. | `n` values, each less than `n` |
| `b` | `F` | unit of the right-hand side | The right-hand side. The call writes the answer `x` in it. | At least `n` values |

- **Result:** `None`. `b` holds the answer `x` of `A^T x = b` when the call ends.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` is 0, or a list is too short, or a pivot is not less than `n`. Fix: give `n` of at least 1, a list of `n * n` values and the pivots from `lu_factor`.
  - `SingularMatrixError` (also `ArithmeticError`): A number on the diagonal is 0. The matrix has no single answer. Fix: check the matrix. Read `err.position` for the column.
- **f32 form:** `lu_solve_transpose_f32` has the same call. It works in f32.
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

#### `lu_det`

- **In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

- **Call:** `lu_det(a: F, n: int, pivots: I) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `F` | none | The factors from `lu_factor`, row by row. | `n * n` values |
| `n` | `int` | count | The size of the matrix. | At least 1 |
| `pivots` | `I` | none | The row swaps from `lu_factor`. | `n` values, each less than `n` |

- **Result:** `float`, no unit. The determinant of the matrix.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` is 0, or a list is too short, or a pivot is not less than `n`. Fix: give `n` of at least 1, a list of `n * n` values and the pivots from `lu_factor`.
- **f32 form:** `lu_det_f32` has the same call. It works in f32.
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

#### `matrix_norm1`

- **In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

- **Call:** `matrix_norm1(a: F, n: int) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `F` | none | The original matrix, before `lu_factor`, row by row. | `n * n` values |
| `n` | `int` | count | The size of the matrix. | At least 1 |

- **Result:** `float`, same unit as the values of `a`. The largest column sum.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` is 0, or `a` is too short. Fix: give `n` of at least 1 and `n * n` values.
- **f32 form:** `matrix_norm1_f32` has the same call. It works in f32.
- **Example:**

```python
import pyrmathode as ode

a = [4.0, 3.0, 6.0, 3.0]
print(ode.matrix_norm1(a, 2))
```

The program prints:

```text
10.0
```

- **Method:** It adds the absolute values in each column and takes the largest sum.

#### `lu_rcond1`

- **In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

- **Call:** `lu_rcond1(a: F, n: int, pivots: I, anorm: float, work: F) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `F` | none | The factors from `lu_factor`, row by row. | `n * n` values |
| `n` | `int` | count | The size of the matrix. | At least 1 |
| `pivots` | `I` | none | The row swaps from `lu_factor`. | `n` values, each less than `n` |
| `anorm` | `float` | unit of `a` | The result of `matrix_norm1` for the original matrix. | Finite, at least 0 |
| `work` | `F` | none | Work space for the call. | At least `2 * n` values |

- **Result:** `float`, no unit. An estimate of one divided by the condition number, between 0 and 1. A value near 0 means that the answer is not safe.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` is 0, a list is too short, a pivot is not less than `n`, or `anorm` is not finite or is below 0. Fix: correct the argument.
  - `SingularMatrixError` (also `ArithmeticError`): A number on the diagonal is 0. The matrix has no single answer. Fix: check the matrix. Read `err.position` for the column.
- **f32 form:** `lu_rcond1_f32` has the same call. It works in f32.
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

### Band matrices

#### `band_len`

- **In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

- **Call:** `band_len(n: int, kl: int, ku: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | The size of the matrix. | At least 1 |
| `kl` | `int` | count | The number of diagonals below the main diagonal. | At least 0 |
| `ku` | `int` | count | The number of diagonals above the main diagonal. | At least 0 |

- **Result:** `int`. The number of values that the band storage needs.
- **Errors:**
  - None. This function does not raise an error for a normal input.
- **f32 form:** `band_len_f32` has the same call. It works in f32.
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

#### `band_lu_factor`

- **In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

- **Call:** `band_lu_factor(ab: F, n: int, kl: int, ku: int, pivots: I) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ab` | `F` | none | The matrix in band storage. The call writes the factors in it. | At least `band_len(n, kl, ku)` values |
| `n` | `int` | count | The size of the matrix. | At least 1 |
| `kl` | `int` | count | The number of diagonals below the main diagonal. | At least 0 |
| `ku` | `int` | count | The number of diagonals above the main diagonal. | At least 0 |
| `pivots` | `I` | none | Room for the row swaps. The call writes them. | At least `n` values |

- **Result:** `None`. `ab` and `pivots` hold the factors when the call ends.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` is 0, or `ab` or `pivots` is too short. Fix: give `n` of at least 1 and lists that are long enough. Use `band_len`.
  - `SingularMatrixError` (also `ArithmeticError`): A pivot is 0. Fix: check the matrix. Read `err.position` for the column.
- **f32 form:** `band_lu_factor_f32` has the same call. It works in f32.
- **Example:**

```python
import pyrmathode as ode

ab = [0.0, 0.0, 2.0, 1.0, 0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 2.0, 0.0]
pivots = [0, 0, 0]
ode.band_lu_factor(ab, 3, 1, 1, pivots)
print(ab)
print(pivots)
```

The program prints:

```text
[0.0, 0.0, 2.0, 0.5, 0.0, 1.0, 1.5, 0.6666666666666666, 0.0, 1.0, 1.3333333333333335, 0.0]
[0, 1, 2]
```

- **Method:** It does Gaussian elimination with row swaps, inside the band.

#### `band_lu_solve`

- **In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

- **Call:** `band_lu_solve(ab: F, n: int, kl: int, ku: int, pivots: I, b: F) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ab` | `F` | none | The factors from `band_lu_factor`. | At least `band_len(n, kl, ku)` values |
| `n` | `int` | count | The size of the matrix. | At least 1 |
| `kl` | `int` | count | The number of diagonals below the main diagonal. | At least 0 |
| `ku` | `int` | count | The number of diagonals above the main diagonal. | At least 0 |
| `pivots` | `I` | none | The row swaps from `band_lu_factor`. | At least `n` values |
| `b` | `F` | unit of the right-hand side | The right-hand side. The call writes the answer `x` in it. | At least `n` values |

- **Result:** `None`. `b` holds the answer `x` when the call ends.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` is 0, a list is too short, or a pivot is out of its band. Fix: use the lists from `band_lu_factor` and the same `n`, `kl` and `ku`.
  - `SingularMatrixError` (also `ArithmeticError`): A number on the diagonal is 0. Fix: check the matrix.
- **f32 form:** `band_lu_solve_f32` has the same call. It works in f32.
- **Example:**

```python
import pyrmathode as ode

ab = [0.0, 0.0, 2.0, 1.0, 0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 2.0, 0.0]
pivots = [0, 0, 0]
ode.band_lu_factor(ab, 3, 1, 1, pivots)
b = [4.0, 8.0, 8.0]
ode.band_lu_solve(ab, 3, 1, 1, pivots, b)
print(b)
```

The program prints:

```text
[0.9999999999999998, 2.0000000000000004, 2.9999999999999996]
```

- **Method:** It applies the row swaps and solves forward and then backward inside the band.

#### `band_lu_det`

- **In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

- **Call:** `band_lu_det(ab: F, n: int, kl: int, ku: int, pivots: I) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ab` | `F` | none | The factors from `band_lu_factor`. | At least `band_len(n, kl, ku)` values |
| `n` | `int` | count | The size of the matrix. | At least 1 |
| `kl` | `int` | count | The number of diagonals below the main diagonal. | At least 0 |
| `ku` | `int` | count | The number of diagonals above the main diagonal. | At least 0 |
| `pivots` | `I` | none | The row swaps from `band_lu_factor`. | At least `n` values |

- **Result:** `float`, no unit. The determinant of the matrix.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` is 0, a list is too short, or a pivot is out of its band. Fix: use the lists from `band_lu_factor` and the same `n`, `kl` and `ku`.
- **f32 form:** `band_lu_det_f32` has the same call. It works in f32.
- **Example:**

```python
import pyrmathode as ode

ab = [0.0, 0.0, 2.0, 1.0, 0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 2.0, 0.0]
pivots = [0, 0, 0]
ode.band_lu_factor(ab, 3, 1, 1, pivots)
print(ode.band_lu_det(ab, 3, 1, 1, pivots))
```

The program prints:

```text
4.0
```

- **Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### Stiff problems

#### `fd_jacobian`

- **In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

- **Call:** `fd_jacobian(f: R, t: T, y: F, f0: F, jy: F, jt: F, work: F) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `R` | none | Your function `f(t, y, dy)`. It writes the rate of change of the state in `dy`. | Gives finite values |
| `t` | `float` | time unit | The time. | Finite |
| `y` | `F` | state unit | The state at `t`. | At least 1 value, all finite |
| `f0` | `F` | rate unit | The value of `f(t, y)`. You compute it first. | `n` values |
| `jy` | `F` | rate unit per state unit | Room for the Jacobian, row by row. The call writes it. | `n * n` values |
| `jt` | `F` | rate unit per time unit | Room for the rate of change with time. The call writes it. | `n` values |
| `work` | `F` | none | Work space for the call. | At least `2 * n` values |

- **Result:** `None`. `jy` holds the Jacobian and `jt` holds the time derivative when the call ends.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `t` or `y` is not finite, `y` is empty, or `f0`, `jy`, `jt` or `work` is too short. Fix: correct the argument.
- **f32 form:** `fd_jacobian_f32` has the same call. It works in f32.
- **Example:**

```python
import pyrmathode as ode

def f(t, y, dy):
    dy[0] = -1000.0 * y[0]


y = [2.0]
f0 = [0.0]
f(0.0, y, f0)
jy = [0.0]
jt = [0.0]
ode.fd_jacobian(f, 0.0, y, f0, jy, jt, [0.0, 0.0])
print(jy)
print(jt)
```

The program prints:

```text
[-1000.0]
[0.0]
```

- **Method:** It makes one small change in each value and in time and divides the change of `f` by the size of the change.

#### `rosenbrock23_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

- **Call:** `rosenbrock23_work_len(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | The number of values in the state. | At least 1 |

- **Result:** `int`. The number of values that `work` must hold for `rosenbrock23` and `rosenbrock23_step`.
- **Errors:**
  - None. This function does not raise an error for a normal input.
- **f32 form:** `rosenbrock23_work_len_f32` has the same call. It works in f32.
- **Example:**

```python
import pyrmathode as ode

print(ode.rosenbrock23_work_len(1))
print(ode.rosenbrock23_work_len(3))
```

The program prints:

```text
10
36
```

- **Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.

#### `rosenbrock23_fd_work_len`

- **In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

- **Call:** `rosenbrock23_fd_work_len(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | The number of values in the state. | At least 1 |

- **Result:** `int`. The number of values that `work` must hold for `rosenbrock23_fd`.
- **Errors:**
  - None. This function does not raise an error for a normal input.
- **f32 form:** `rosenbrock23_fd_work_len_f32` has the same call. It works in f32.
- **Example:**

```python
import pyrmathode as ode

print(ode.rosenbrock23_fd_work_len(1))
print(ode.rosenbrock23_fd_work_len(3))
```

The program prints:

```text
13
45
```

- **Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.

#### `rosenbrock23_step`

- **In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

- **Call:** `rosenbrock23_step(f: R, jac: J, t: T, h: T, y: F, out: F, work: F, pivots: I) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `R` | none | Your function `f(t, y, dy)`. It writes the rate of change of the state in `dy`. | Gives finite values |
| `jac` | `J` | none | Your function `jac(t, y, dfdy, dfdt)`. It writes the Jacobian row by row in `dfdy`, and the rate of change with time in `dfdt`. | Gives finite values |
| `t` | `float` | time unit | The time at the start. | Finite |
| `h` | `float` | time unit | The step size. It must not be 0. | Finite |
| `y` | `F` | state unit | The state at the start. | `n` values, all finite |
| `out` | `F` | state unit | Room for the new state and then the error estimate. The call writes them. | `2 * n` values |
| `work` | `F` | none | Work space for the call. | At least `rosenbrock23_work_len(n)` values |
| `pivots` | `I` | none | Room for the row swaps. The call writes them. | At least `n` values |

- **Result:** `None`. `out` holds the new state (the first `n` values) and the error estimate (the next `n` values).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is not valid. For example `t` or `h` is not finite, `h` is 0, or a list is too short. Fix: correct the argument.
  - `SingularMatrixError` (also `ArithmeticError`): The matrix of the step is singular. Fix: use a smaller step `h`, or check `jac`.
  - `NonFiniteValueError` (also `ArithmeticError`): `f` gave a value that is not finite. Fix: check `f`.
- **f32 form:** `rosenbrock23_step_f32` has the same call. It works in f32.
- **Example:**

```python
import pyrmathode as ode

def f(t, y, dy):
    dy[0] = -1000.0 * y[0]


def jac(t, y, dfdy, dfdt):
    dfdy[0] = -1000.0
    dfdt[0] = 0.0


y = [1.0]
out = [0.0, 0.0]
work = [0.0] * ode.rosenbrock23_work_len(1)
ode.rosenbrock23_step(f, jac, 0.0, 0.001, y, out, work, [0])
print(out)
```

The program prints:

```text
[0.35044026276028184, 0.01871218075407098]
```

- **Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.

#### `rosenbrock23`

- **In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

- **Call:** `rosenbrock23(f: R, jac: J, t0: T, t1: T, y: F, options: O, work: F, pivots: I) -> O`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `R` | none | Your function `f(t, y, dy)`. It writes the rate of change of the state in `dy`. | Gives finite values |
| `jac` | `J` | none | Your function `jac(t, y, dfdy, dfdt)`. It writes the Jacobian row by row in `dfdy`, and the rate of change with time in `dfdt`. | Gives finite values |
| `t0` | `float` | time unit | The start time. | Finite |
| `t1` | `float` | time unit | The end time. | Finite |
| `y` | `F` | state unit | The state at `t0`. The call writes the state at `t1` in it. | `n` values, all finite |
| `options` | `O` | none | The tolerances and limits. See [`Options`](#options). | See the table of `Options` |
| `work` | `F` | none | Work space for the call. | At least `rosenbrock23_work_len(n)` values |
| `pivots` | `I` | none | Room for the row swaps. The call writes them. | At least `n` values |

- **Result:** A [`Stats`](#stats) object. `y` holds the state at `t1`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is not valid. For example `t0` or `t1` is not finite, or a field of `options` is wrong. Fix: correct the argument.
  - `StepSizeTooSmallError` (also `ArithmeticError`): The step became too small to move forward. Fix: check `f` and `jac`, or relax the tolerances.
  - `TooManyStepsError` (also `ArithmeticError`): The run needed more than `options.max_steps` steps. Fix: raise `max_steps` or split the time span.
  - `NonFiniteValueError` (also `ArithmeticError`): `f` gave a value that is not finite. Fix: check `f`.
  - `SingularMatrixError` (also `ArithmeticError`): The matrix of a step is singular. Fix: check `jac`.
- **f32 form:** `rosenbrock23_f32` has the same call. It works in f32.
- **Example:**

```python
import pyrmathode as ode

def f(t, y, dy):
    dy[0] = -1000.0 * y[0]


def jac(t, y, dfdy, dfdt):
    dfdy[0] = -1000.0
    dfdt[0] = 0.0


from pyrmathode._native import TYPES

options = TYPES["rm_ode_options"](1e-6, 1e-9, 0.0, float("inf"), 100000)

y = [1.0]
work = [0.0] * ode.rosenbrock23_work_len(1)
stats = ode.rosenbrock23(f, jac, 0.0, 1.0, y, options, work, [0])
print(f"{y[0]:.3e}")
print(stats.steps, stats.accepted, stats.rejected, stats.jacobians)
```

The program prints:

```text
-7.744e-17
366 366 0 366
```

- **Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.

#### `rosenbrock23_fd`

- **In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

- **Call:** `rosenbrock23_fd(f: R, t0: T, t1: T, y: F, options: O, work: F, pivots: I) -> O`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `R` | none | Your function `f(t, y, dy)`. It writes the rate of change of the state in `dy`. | Gives finite values |
| `t0` | `float` | time unit | The start time. | Finite |
| `t1` | `float` | time unit | The end time. | Finite |
| `y` | `F` | state unit | The state at `t0`. The call writes the state at `t1` in it. | `n` values, all finite |
| `options` | `O` | none | The tolerances and limits. See [`Options`](#options). | See the table of `Options` |
| `work` | `F` | none | Work space for the call. | At least `rosenbrock23_fd_work_len(n)` values |
| `pivots` | `I` | none | Room for the row swaps. The call writes them. | At least `n` values |

- **Result:** A [`Stats`](#stats) object. `y` holds the state at `t1`.
- **Errors:**
  - The same errors as `rosenbrock23`.
- **f32 form:** `rosenbrock23_fd_f32` has the same call. It works in f32.
- **Example:**

```python
import pyrmathode as ode

def f(t, y, dy):
    dy[0] = -1000.0 * y[0]


from pyrmathode._native import TYPES

options = TYPES["rm_ode_options"](1e-6, 1e-9, 0.0, float("inf"), 100000)

y = [1.0]
work = [0.0] * ode.rosenbrock23_fd_work_len(1)
stats = ode.rosenbrock23_fd(f, 0.0, 1.0, y, options, work, [0])
print(f"{y[0]:.3e}")
print(stats.steps, stats.accepted, stats.rejected, stats.jacobians)
```

The program prints:

```text
-7.744e-17
366 366 0 366
```

- **Method:** It builds the Jacobian with small changes of each value (`fd_jacobian`) and then runs the same method as `rosenbrock23`.

### Result and option classes

#### `Options`

`Options` holds the tolerances and limits of a run. Make it with `TYPES["rm_ode_options"]` from `pyrmathode._native` (use `rm_ode_options_f32` for f32). Its fields, in this order, are:

| Field | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rtol` | `float` | none | The relative tolerance. | Finite, at least 0 |
| `atol` | `float` | state unit | The absolute tolerance. | Finite, at least 0. `rtol + atol` must be more than 0 |
| `first_step` | `float` | time unit | The size of the first step. 0 means that the library picks it. | Finite, at least 0 |
| `max_step` | `float` | time unit | The largest step size. `float("inf")` means no limit. | More than 0 |
| `max_steps` | `int` | count | The largest number of steps, accepted and rejected together. | At least 1 |

#### `Stats`

`Stats` is the result of `rosenbrock23` and `rosenbrock23_fd`. All its fields are whole numbers.

| Field | Meaning |
|---|---|
| `steps` | The number of steps that the call made, accepted and rejected together. |
| `accepted` | The number of steps that the call kept. |
| `rejected` | The number of steps that the call did again with a smaller step. |
| `evaluations` | The number of times that the call used `f`. |
| `jacobians` | The number of times that the call made or used the Jacobian. |

## Errors

A failed call raises a subclass of `OdeError`. Use `try` and `except` to catch it:

```python
import pyrmathode as ode

try:
    ode.lu_factor([1.0, 2.0, 2.0, 4.0], 2, [0, 0])
except ode.OdeError as err:
    print(type(err).__name__, isinstance(err, ArithmeticError))
    print(err.status, err.kind, err.kind_name)
    print(err.name, err.position)
    print(err.reason)
```

The program prints:

```text
SingularMatrixError True
5 5 singular_matrix
 None

```

Catch the built-in class when you do not need the detail:

```python
import pyrmathode as ode

try:
    ode.lu_factor([1.0, 2.0], 2, [0, 0])
except ValueError as err:
    print(type(err).__name__)
    print(err.name)
    print(err.reason)
```

The program prints:

```text
InvalidInputError
a
is shorter than the length that the function needs
```

- `InvalidInputError` and `NullPointerError` are also a `ValueError`.
- `StepSizeTooSmallError`, `TooManyStepsError`, `NonFiniteValueError`, `SingularMatrixError` and `PanicError` are also an `ArithmeticError`.
- `UnknownError` is the class of an error code that has no other class.

An error has these attributes:

- `status`: the number code of the error.
- `kind` and `kind_name`: the number and the name of the kind, for example `singular_matrix`.
- `name`: the name of the argument that is wrong, or of the check that failed.
- `reason`: a short text that tells why.
- `position`: the number of the argument, or `None`.
- `expected`, `found`, `index`, `expected_value` and `found_value`: more detail, when the error has it.

An exception that your callback `f` or `jac` raises is raised again after the call ends.

## Number types

- A function in f64 takes Python floats.
- A function in f32 takes Python floats and rounds them to f32.
- Integer arguments are Python integers.
- `F` is a list of floats. The wheel also takes an `array.array` or a `memoryview`.
- `I` is a list of integers. The wheel also takes an `array.array` or a `memoryview`.
- `T` is a float.
- `R` is your function `f(t, y, dy)`. `y` is a tuple. You write the rates of change in `dy`.
- `J` is your function `jac(t, y, dfdy, dfdt)`.
- `O` is an `Options` object.

## Accuracy

The test report has 44 records for f32 and f64, with 3,062 test rows.
Each result was compared with mpmath, a Python package that calculates with 70 digits.
It was also compared with independent formulas, and with scipy and numpy.
Input errors and properties of the results were checked too.
The `worst` value of a record is the largest error of the comparison with mpmath.
It is the error divided by the rounding step of the number type and the size of the values.
For the functions of this page the largest `worst` value is 1286.000 (`rosenbrock23`, f64).
It is not an absolute error and not a guarantee for all inputs.
Read the [test report](https://github.com/ricemath/ricemath-ode/blob/main/docs/validation-report.json) for the numbers.

## Release notes

Newest first. Read the full list in [CHANGELOG.md](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-11)

First release of the package `pyrmathode` on PyPI.

- It gives the same results as the Rust core, bit for bit.
- It is safe to use from several threads.
- It has the functions on this page.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ode/issues).

Not in this language: error_norm, hermite, initial_step, richardson_work_len, solve, solve_dense, solve_event, solve_event_dir, solve_fixed, solve_fixed_richardson, solve_integral, solve_with, step, work_len

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
