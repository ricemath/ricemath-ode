# First steps with pyrmathode

An ordinary differential equation (ODE) says how fast a value changes. This library follows the value through time from a start value. `pyrmathode` is the Python package of the library. It integrates stiff initial-value problems with a Rosenbrock method and it solves linear equations. A stiff problem has very fast and very slow changes together.

This page has three tasks. Run each cell from top to bottom.

```python
%pip install -q pyrmathode==0.1.2
```

Import the package. The state, the time and the tolerances in this page have no unit, unless the text says one.

```python
import math

import pyrmathode as ode
from pyrmathode import _native

Options = _native.TYPES["rm_ode_options"]
```

## Task 1: integrate an initial-value problem

A sample of two substances decays. Substance 1 has the rate 1 per second. Substance 2 has the rate 1001 per second. The amounts start at 1.0 mol each, and time is in seconds. The rates differ by a factor of 1001, so the problem is stiff. The function `rosenbrock23` needs the rates `f` and the Jacobian `jac`. The Jacobian is the table of the derivatives of the rates, in 1/s. Solve from t = 0 s to t = 1 s. The exact amount of substance 1 is exp(-1) mol.

```python
def f(t, y, dy):
    dy[0] = -y[0]
    dy[1] = -1001.0 * y[1]


def jac(t, y, dfdy, dfdt):
    dfdy[0], dfdy[1], dfdy[2], dfdy[3] = -1.0, 0.0, 0.0, -1001.0
    dfdt[0], dfdt[1] = 0.0, 0.0


def solve(rtol, max_steps=100000):
    y = [1.0, 1.0]
    work = [0.0] * ode.rosenbrock23_work_len(2)
    stats = ode.rosenbrock23(f, jac, 0.0, 1.0, y, Options(rtol, 1e-9, 0.0, math.inf, max_steps), work, [0, 0])
    return y, stats


y, stats = solve(1e-6)
print(f"substance 1 after 1 s: {y[0]:.6f} mol")
print(f"substance 2 is gone: {abs(y[1]) < 1e-12}")
print(f"steps: {stats.steps}")
```

## Task 2: control the tolerance

The options set the tolerances. `rtol` is the relative tolerance, with no unit. `atol` is the absolute tolerance, in mol here. A smaller `rtol` gives a smaller error and more steps. This table has one row for each `rtol`. The error is in mol.

```python
print("rtol     steps  error")
for rtol in (1e-3, 1e-4, 1e-5, 1e-6):
    y, stats = solve(rtol)
    print(f"{rtol:.0e}  {stats.steps:5d}  {abs(y[0] - math.exp(-1)):.2e}")
```

A call can fail. Here the limit is 3 steps, which is too small. The call raises `TooManyStepsError`. Read the error with its `kind_name`. The fix is a larger `max_steps` or a larger `rtol`.

```python
try:
    solve(1e-6, max_steps=3)
except ode.TooManyStepsError as err:
    print(err.kind_name)
```

## Task 3: solve linear equations

The function `lu_factor` splits a matrix into two triangles. Then `lu_solve` solves `A x = b`. A call changes its lists in place. Here A has the rows (4, 3) and (6, 3), in ohms. The vector b is (10, 12) in volts. The answer x is in amperes and the determinant is in ohm squared.

```python
a = [4.0, 3.0, 6.0, 3.0]
pivots = [0, 0]
ode.lu_factor(a, 2, pivots)
print(f"determinant: {ode.lu_det(a, 2, pivots)}")
b = [10.0, 12.0]
ode.lu_solve(a, 2, pivots, b)
print(f"x: {b}")
```

One step of the same method is `rosenbrock23_step`. It takes one step of size h for the equation y' = -y with y = 1 at t = 0. It writes the new value and the error estimate of the step. This table has one row for each step size h, with no unit.

```python
for h in (0.001, 0.1, 0.5):
    out = [0.0, 0.0]
    ode.rosenbrock23_step(lambda t, y, dy: dy.__setitem__(0, -y[0]), lambda t, y, dfdy, dfdt: (dfdy.__setitem__(0, -1.0), dfdt.__setitem__(0, 0.0)), 0.0, h, [1.0], out, [0.0] * ode.rosenbrock23_work_len(1), [0])
    print(f"step h={h!r} y={out[0]!r} err={out[1]!r}")
```

The Rust crate has more methods than this Python package: explicit Runge-Kutta methods, dense output and event location.

A picture needs `matplotlib`. The next cell draws it only when the package is there.

```python
try:
    import matplotlib.pyplot as plt

    plt.plot([0.0, 0.5, 1.0], [1.0, math.exp(-0.5), math.exp(-1.0)])
    plt.xlabel("time (s)")
    plt.ylabel("substance 1 (mol)")
    plt.show()
except ImportError:
    pass
```

## Exercise

Solve y' = -2 y with y = 1 at t = 0. Use `rosenbrock23_fd`, which finds the Jacobian by differences. Print y at t = 1 with 4 digits. The exact value is exp(-2).

```python
y = [1.0]
work = [0.0] * ode.rosenbrock23_fd_work_len(1)
ode.rosenbrock23_fd(lambda t, y, dy: dy.__setitem__(0, -2.0 * y[0]), 0.0, 1.0, y, Options(1e-8, 1e-10, 0.0, math.inf, 100000), work, [0])
print(f"{y[0]:.4f}")
```

The answer is 0.1353.

## Links

Read the [function page](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) for every function. The [source](https://github.com/ricemath/ricemath-ode) is on GitHub.
