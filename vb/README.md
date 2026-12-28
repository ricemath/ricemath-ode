# RiceMath ODE for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ode/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ode/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ode/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ode/blob/main/vb/README.md)

This page is for VB.NET on .NET 10 or newer. A Visual Basic program calls the assembly `RiceMath.Ode`. There is no second wrapper. VBA in Office is not covered. For a worksheet, use the [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) page.

Follow a system that changes with time. Supply its rate of change and its start state.
The library follows the state with adaptive or fixed steps. It also finds events,
integrates the state, solves stiff equations, and solves small linear systems.

## Install

Add a project reference to `csharp/src/RiceMath.Ode.csproj`. Build the C library. Set `RICEMATH_ODE_LIB` to that library.

Run these commands in a copy of this repository:

```sh
cargo build --release -p ricemath-ode-capi
export RICEMATH_ODE_LIB=$PWD/target/release/libricemath_ode_capi.so
```

Put this line in the Visual Basic project file. The path is the path from your project to `csharp/src/RiceMath.Ode.csproj`:

```xml
<ProjectReference Include="csharp/src/RiceMath.Ode.csproj" />
```

The library file is `libricemath_ode_capi.so` on Linux, `libricemath_ode_capi.dylib` on macOS and `ricemath_ode_capi.dll` on Windows.

## Example

Save this program as `Program.vb`. The value starts at 1 and decays at a rate equal to itself. Time is in seconds.

```vb
Imports System.Globalization
Imports RiceMath.Ode

Module Example
    Sub Main()
        Dim y() As Double = {1.0}
        Dim options As Options = Ode.DefaultOptions()
        Dim stats As Stats = OdeSimple.Solve(Method.Dopri5, Sub(t As Double, s As Double(), rate As Double())
                                                                  rate(0) = -s(0)
                                                              End Sub, 0.0, 1.0, y, options)
        Console.WriteLine(String.Format(CultureInfo.InvariantCulture, "y(1) = {0:F3}, accepted steps {1}", y(0), stats.Accepted))
    End Sub
End Module
```

Output:

```text
y(1) = 0.368, accepted steps 2
```

## Read an error

A rejected call throws `OdeException`. `Kind` is the kind of the error. `Field` is the name of the bad input. You can make another call after the error.

```vb
Imports System.Globalization
Imports RiceMath.Ode

Module ErrorExample
    Sub Main()
        Try
            Ode.ValidateOptions(New Options(-1.0, 0.000001, 0.0, Double.PositiveInfinity, 100000UI))
        Catch problem As OdeException
            Console.WriteLine(String.Format(CultureInfo.InvariantCulture, "{0} {1}", problem.Kind, problem.Field))
        End Try
    End Sub
End Module
```

Output:

```text
InvalidInput rtol
```

## Values with a standard deviation

This library has no call that returns a value with a standard deviation and a note. A result is a number, an array, or a record.

## Functions

Visual Basic calls the static methods of `Ode`. `OdeSimple.Solve` takes arrays. Use that call when a method needs a span. The table of every function, with one line for each function, is on the [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md#functions) page.

### BandLen

**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

### BandLuDet

**In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

### BandLuFactor

**In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

### BandLuSolve

**In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

### ErrorNorm

**In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

### FdJacobian

**In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

### Hermite

**In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

### InitialStep

**In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

### LuDet

**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

### LuFactor

**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

### LuRcond1

**In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

### LuSolve

**In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

### LuSolveTranspose

**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

### MatrixNorm1

**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

### RichardsonWorkLen

**In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

### Rosenbrock23

**In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

### Rosenbrock23Fd

**In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

### Rosenbrock23FdWorkLen

**In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

### Rosenbrock23Step

**In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

### Rosenbrock23WorkLen

**In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

### Solve

**In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

### SolveDense

**In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

### SolveEvent

**In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

### SolveEventDir

**In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

### SolveFixed

**In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

### SolveFixedRichardson

**In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

### SolveIntegral

**In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

### SolveWith

**In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

### Step

**In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

### WorkLen

**In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

Not in this language: batch_kernel, error_norm_batch, hermite_batch

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
