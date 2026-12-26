# RiceMath ODE for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

Follow a system that changes with time. Supply its rate of change and its start state.
The library follows the state with adaptive or fixed steps. It also finds events,
integrates the state, solves stiff equations, and solves small linear systems.

## Dependency

The package is not on Maven Central yet. Until then, build it from the source: see
"Install and run" below. Use JDK 22 or later and start Java with
`--enable-native-access=ALL-UNNAMED`.

When the package is on Maven Central, this command installs it. The jar holds the C library
for each platform, so no C library needs an install.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-ode</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Kotlin or Groovy):

```kotlin
implementation("com.ricemath:ricemath-ode:0.1.2")
```

Platforms in the jar: `linux-x86_64`, `linux-aarch64`, `macos-x86_64`, `macos-aarch64`
and `windows-x86_64`. The loader writes the file for the running platform to a private
temporary folder, loads it and removes it when the process ends. On any other platform
the error names the platform and the property `ricemath.ode.lib`; set that property (or
`RICEMATH_ODE_LIB`) to the path of your own build of the C library.

## Install and run

Until then, build it from the source. Use JDK 22 or later. No JNI or third-party Java
package is needed. Run these commands in a copy of this repository. Build the C library,
then compile the source package into a jar:

```sh
cargo build --release -p ricemath-ode-capi
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/ode/*.java
jar --create --file ricemath-ode.jar -C classes .
javac --release 22 -cp ricemath-ode.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib=$PWD/target/release/libricemath_ode_capi.so -cp ricemath-ode.jar:. Example
```

On Windows use `ricemath_ode_capi.dll` and `;` between class path entries.
On macOS use `libricemath_ode_capi.dylib`.
The loader tries the `ricemath.ode.lib` system property, then `RICEMATH_ODE_LIB`,
then `/com/ricemath/ode/native/` in the jar, then the system library path.
Each failed load moves to the next choice. A final load error names the property
and the expected file name. A packed library is extracted to a temporary file.

## Example

Save this as `Example.java`. The value starts at 1 and decays at a rate equal to itself.
Time is in seconds. The state is a fraction of its start value.

```java
import com.ricemath.ode.Ode;

public final class Example {
    private Example() {}
    public static void main(String[] args) {
        double[] y = {1};
        double[] work = new double[Math.toIntExact(Ode.workLen(Ode.methodStages(Ode.DOPRI5), 1))];
        Ode.solve(Ode.DOPRI5, (t, state, rate) -> rate[0] = -state[0],
            0.0, 1.0, y, 1, Ode.defaultOptions(), work);
        System.out.printf(java.util.Locale.ROOT, "y(1) = %.3f%n", y[0]);
    }
}
```

Output:

```text
y(1) = 0.368
```

## Read an error

All fallible C calls throw `OdeException` on failure. A numeric status is never a
solver result. `kind()` gives the enum category. `detail()` gives `code`, `set`,
`expected`, `found`, `index`, `expectedValue`, `foundValue`, `field`, and `reason`.
The `set` bits 1, 2, 4, 8, and 16 mark which numeric fields are present, in that order.

```java
try {
    Ode.validateOptions(new Ode.Options(-1, 1e-6, 0, Double.POSITIVE_INFINITY, 100000));
} catch (com.ricemath.ode.OdeException error) {
    System.out.println(error.kind() + " " + error.detail().field());
}
```

Output:

```text
INVALID_INPUT rtol
```

Java rejects null arrays and arrays too short for an implicit `n` before entering C.
The C library checks its explicit slice lengths. The same process can make another
call after an error. Arrays are updated only after success. Use distinct arrays for
different input and output buffers. Work arrays have unspecified contents after a call.

## Values and callbacks

`Ode.Options`, `OptionsFloat`, `Stats`, `Event`, `EventFloat`, `Accepted`,
`AcceptedFloat`, and `ErrorDetail` are records. The float records have float scalar
fields and `float[]` arrays. `Stats` counters and `maxSteps` preserve unsigned C
32-bit values in Java `int` fields; use `Integer.toUnsignedLong` when needed.
Lengths and pivots use `long` and `long[]`. Matrices are row-major.
The methods infer every C slice length from the array, but keep `n` for state or matrix order.

`Rhs` receives `(t, y, dy)` and must write all of `dy`.
`Jac` receives `(t, y, dfdy, dfdt)` and must write the full Jacobian and time derivative.
`EventFn` receives `(t, y)` and returns a signed value.
`Observer` receives an `Accepted` record and returns true to stop.
Each has a `Float` counterpart. Input arrays in callbacks are copies.
No native pointer escapes. Callback exceptions and errors are caught in Java,
stop further user callbacks, and are thrown again after the C call returns.
Each call closes its confined arena. Independent calls can run on different threads;
callers must protect arrays or callback state that they share.

## Functions

Method IDs are `BS23`, `DOPRI5`, `RKF45`, `CASH_KARP`, `RK4`, `EULER`,
`MIDPOINT`, `HEUN`, `RALSTON`, `SSPRK3`, and `RK38` in `Ode`.
Each numeric method has a float overload where C has a float form.
`defaultOptionsFloat`, `bandLenFloat`, `rosenbrock23WorkLenFloat`, and
`rosenbrock23FdWorkLenFloat` have distinct names because Java cannot overload
on a return type or on a C symbol alone.

### solve
**In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

**Inputs:**

- `method`: the method ID, for example `Ode.DOPRI5`. It must have an error estimate.
- `f`: your function. It writes the rate of change of the state into its last argument.
- `t0`, `t1`: start time and end time, in your unit of time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances. `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1.
- `work`: work space. At least `Ode.workLen(S, y.length)` values, where `S` is the number of stages of the tableau.

**Result:** The statistics of the run (`Stats`: accepted steps, rejected steps, calls of `f`). The state `y` holds the value at `t1`.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`).

**Method:** It makes adaptive Runge-Kutta steps with an embedded pair and checks the error of each step against the tolerance.


### solveWith
**In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

**Inputs:**

- `method`: the method ID, for example `Ode.DOPRI5`. It must have an error estimate.
- `f`: your function. It writes the rate of change of the state into its last argument.
- `t0`, `t1`: start time and end time, in your unit of time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances. `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1.
- `work`: work space. At least `Ode.workLen(S, y.length)` values, where `S` is the number of stages of the tableau.
- `observe`: your function. It gets each accepted step. When it returns true, the run stops.

**Result:** The statistics of the run. `y` holds the state at the end of the last accepted step.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). The tableau has no error estimate (`InvalidInput`, name `tableau`).

**Method:** It makes the same steps as `solve` and calls `observe` after each accepted step.


### workLen
**In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

**Inputs:**

- `stages`: the number of stages of the tableau. A whole number.
- `n`: the number of values in the state. A whole number.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

**Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.


### step
**In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

**Inputs:**

- `method`: the method ID.
- `f`: your function for the rate of change.
- `t`: the time at the start of the step. Finite.
- `h`: the step size, in your unit of time. Finite. A negative value steps back in time.
- `y`: the state at `t`. At least one value.
- `k`: work space for the stages. It holds `S * n` values. The first `n` values must hold `f(t, y)` when you call.
- `y_new`: the new state. At least `n` values.
- `err`: the error estimate. At least `n` values.

**Result:** The new state in `y_new` and the error estimate in `err`.

**It fails when:** An input is not valid (`InvalidInput`): `t` or `h` is not finite, `y` is empty, or `k`, `y_new` or `err` is too short.

**Method:** It computes each stage of the tableau, then adds the weighted stages to the state.


### errorNorm
**In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

**Inputs:**

- `err`: the error estimate of the step.
- `y0`: the state at the start of the step.
- `y1`: the state at the end of the step.
- `atol`: the absolute tolerance, in the unit of the state. At least 0.
- `rtol`: the relative tolerance. At least 0.

**Result:** One number: the root mean square of the scaled error.

**It fails when:** It does not return an error. The result is not a number when a tolerance makes the scale zero.

**Method:** It divides each error by `atol + rtol * max(|y0|, |y1|)` and takes the root mean square.


### initialStep
**In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

**Inputs:**

- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite and not equal.
- `y0`: the start state. At least one value, all finite.
- `f0`: the rate of change at the start. You must compute it first. At least as many values as `y0`.
- `q`: the order of the step size rule of the tableau.
- `options`: the tolerances, as for `solve`.
- `work`: work space of at least `2 * y0.len()` values.

**Result:** A positive step size.

**It fails when:** An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `t1` equals `t0`, `y0` is empty or not finite, `f0` is too short, an option is wrong or `work` is too short.

**Method:** It uses the usual start step rule: it tries a small test step and scales the size from the size of `y0` and of the rates of change.


### solveDense
**In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

**Inputs:**

- `tableau`, `f`, `options`, `work`: as for `solve`.
- `t0`: the start time. Finite.
- `y`: the start state. It holds the state at the last output time at the end.
- `t_out`: the output times. Not empty, all finite, and in one direction from `t0`. A time may repeat.
- `y_out`: room for the results. At least `y.len() * t_out.len()` values, one group for each output time.

**Result:** The statistics of the run. `y_out` holds the state at each output time.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). `t_out` is empty or not in order (`InvalidInput`).

**Method:** It runs the adaptive solver and fills each output time with a cubic curve over the step that holds it.


### hermite
**In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

**Inputs:**

- `step`: the accepted step, from `solve_with`. It holds the times, the states and the rates of change at both ends.
- `t`: the time to read, in your unit of time. It should lie inside the step.
- `out`: room for the state. It gets the smaller of `out.len()` and the state size.

**Result:** The state at `t` in `out`.

**It fails when:** It does not return an error. A time outside the step gives a guess that gets worse far from the step. A step of zero length gives values that are not numbers.

**Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.


### solveIntegral
**In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

**Inputs:**

- `tableau`, `f`, `options`, `work`: as for `solve`.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state. At least one value, all finite.
- `integral`: room for the areas. At least `y.length` values. The function sets them to 0 first.

**Result:** The statistics of the run. `y` holds the state at `t1`. `integral` holds the areas.

**It fails when:** An input is not valid (`InvalidInput`), including an `integral` that is too short. The other failures are those of `solve`. When `t0` equals `t1`, the areas are 0 and `f` is not called.

**Method:** It adds the area of the cubic curve of each accepted step.


### solveEvent
**In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

**Inputs:**

- `tableau`, `f`, `options`: as for `solve`.
- `g`: your event function. It gives a number. The event is where the sign changes.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state. It holds the state at the event, or at `t1`, when you return.
- `work`: work space of at least `work_len(S, n) + n` values.

**Result:** An `Event`: whether the event was found, the time of it, and the statistics. `y` holds the state at the event.

**It fails when:** As for `solve`. A zero of `g` at `t0` is not an event.

**Method:** It runs the adaptive solver, then finds the sign change inside the step with a bisection of the cubic curve.


### solveEventDir
**In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

**Inputs:**

- `tableau`, `f`: as for `solve`.
- `g`: your event function. It gives a number. The event is where the sign changes.
- `t0`, `t1`: start time and end time. Finite.
- `event_options`: the tolerances and the direction, made with `EventOptions::new` and `EventOptions::with_direction`. The direction is 1 (rising), -1 (falling) or 0 (both).
- `y`: the state. It holds the state at the event, or at `t1`, when you return.
- `work`: work space of at least `work_len(S, n) + n` values.

**Result:** An `Event`, as for `solve_event`.

**It fails when:** The direction is not 1, -1 or 0 (`InvalidInput`, name `direction`). The other failures are those of `solve_event`.

**Method:** It does the work of `solve_event`, and it accepts a sign change only in the direction that you ask for.


### solveFixed
**In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

**Inputs:**

- `method`: the method ID. The error estimate is not used.
- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite.
- `steps`: the number of steps. At least 1.
- `y`: the state. At least one value, all finite.
- `work`: work space of at least `Ode.workLen(S, y.length)` values.

**Result:** The statistics of the run. `y` holds the state at `t1`.

**It fails when:** An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short.

**Method:** It takes `steps` steps of the size `(t1 - t0) / steps` with the table that you give.


### solveFixedRichardson
**In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

**Inputs:**

- `method`: the method ID. The error estimate is not used.
- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite.
- `steps`: the number of steps. At least 1.
- `y`: the state. At least one value, all finite.
- `err`: room for the error estimate. At least `y.length` values.
- `work`: work space of at least `richardson_work_len(S, y.len())` values.

**Result:** The statistics of the run. `y` holds the improved state. `err` holds the estimate of the error.

**It fails when:** An input is not valid (`InvalidInput`): as for `solve_fixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short.

**Method:** It runs with `steps` and with `2 * steps` steps and uses the difference of the two results to estimate and remove the error.


### richardsonWorkLen
**In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

**Inputs:**

- `stages`: the number of stages of the tableau.
- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

**Method:** It adds the work space of one run to the room for the extra results.


### rosenbrock23
**In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

**Inputs:**

- `f`: your function for the rate of change.
- `jac`: your function for the Jacobian. It writes the table of rates (row by row, `n * n` values) and the rate of change with time.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state.
- `options`: the tolerances, as for `solve`.
- `work`: work space of at least `rosenbrock23_work_len(n)` values.
- `pivots`: room for `n` whole numbers.

**Result:** The statistics of the run, with the count of Jacobians. `y` holds the state at `t1`.

**It fails when:** As for `solve`. A matrix of a step is singular (`SingularMatrix`).

**Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.


### rosenbrock23Fd
**In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

**Inputs:**

- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state.
- `options`: the tolerances, as for `solve`.
- `work`: work space of at least `rosenbrock23_fd_work_len(n)` values.
- `pivots`: room for `n` whole numbers.

**Result:** The statistics of the run. `y` holds the state at `t1`.

**It fails when:** As for `rosenbrock23`.

**Method:** It builds the Jacobian with small changes of each value (`fd_jacobian`) and then runs the same method as `rosenbrock23`.


### rosenbrock23Step
**In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

**Inputs:**

- `f`, `jac`: as for `rosenbrock23`.
- `t`: the time at the start. Finite.
- `h`: the step size. Finite and not 0.
- `y`: the state at `t`.
- `out`: room for the new state and then the error estimate. `2 * n` values.
- `work`: work space of at least `rosenbrock23_work_len(n)` values.
- `pivots`: room for `n` whole numbers.

**Result:** The new state and the error estimate in `out`.

**It fails when:** An input is not valid (`InvalidInput`). A matrix is singular (`SingularMatrix`). `f` is not finite (`NonFiniteValue`).

**Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.


### rosenbrock23WorkLen
**In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

**Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.


### rosenbrock23FdWorkLen
**In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

**Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.


### fdJacobian
**In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

**Inputs:**

- `f`: your function for the rate of change.
- `t`: the time. Finite.
- `y`: the state at `t`. At least one value, all finite.
- `f0`: the value of `f(t, y)`. You must compute it first.
- `jy`: room for the Jacobian, row by row. `n * n` values.
- `jt`: room for the rate of change with time. `n` values.
- `work`: work space of `2 * n` values.

**Result:** The Jacobian in `jy` and the time derivative in `jt`.

**It fails when:** An input is not valid (`InvalidInput`): `t` is not finite, `y` is empty or not finite, or `f0`, `jy`, `jt` or `work` is too short.

**Method:** It makes one small change in each value and in time and divides the change of `f` by the size of the change.


### luFactor
**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

**Inputs:**

- `a`: the matrix. It holds the two parts when the function returns, row by row, `n * n` values.
- `n`: the size of the matrix. It holds the two parts when the function returns. At least 1.
- `pivots`: room for `n` whole numbers.

**Result:** `Ok`. The matrix `a` and the `pivots` hold the factors.

**It fails when:** `n` is 0, or `a` or `pivots` is too short (`InvalidInput`). A column has no usable number (`SingularMatrix`, with the column).

**Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.


### luSolve
**In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

**Inputs:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`. Each less than `n`.
- `b`: the right-hand side. At least `n` values. It holds the answer `x` when the function returns.

**Result:** The answer `x` in `b`.

**It fails when:** An input is not valid (`InvalidInput`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`SingularMatrix`).

**Method:** It applies the row swaps, then solves forward and then backward.


### luSolveTranspose
**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

**Inputs:**

As for `lu_solve`.

**Result:** The answer `x` in `b`.

**It fails when:** As for `lu_solve`.

**Method:** It solves with the two parts in the reverse order and then undoes the row swaps.


### luDet
**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

**Inputs:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`.

**Result:** The determinant.

**It fails when:** `n` is 0, the factors are too short or a pivot is not less than `n` (`InvalidInput`).

**Method:** It multiplies the diagonal numbers and changes the sign for each row swap.


### matrixNorm1
**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

**Inputs:**

- `a`: the original matrix, before `lu_factor`, row by row, `n * n` values.
- `n`: the size of the original matrix, before `lu_factor`. At least 1.

**Result:** One number, the largest column sum.

**It fails when:** `n` is 0, or the storage is too short (`InvalidInput`).

**Method:** It adds the absolute values in each column and takes the largest sum.


### luRcond1
**In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

**Inputs:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`.
- `anorm`: the result of `matrix_norm1` for the original matrix. Finite and at least 0.
- `work`: work space. Read the rustdoc for the size.

**Result:** An estimate of one divided by the condition number, between 0 and 1.

**It fails when:** An input is not valid (`InvalidInput`), including `anorm` that is not finite or is negative. A diagonal number is 0 (`SingularMatrix`).

**Method:** It estimates the size of the inverse with at most five rounds of the Hager method.


### bandLen
**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

**Inputs:**

- `n`: the size of the matrix.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.


**Result:** The number of values of the storage.

**It fails when:** It does not fail. A very large input can overflow the whole number.

**Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.


### bandLuFactor
**In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the matrix in band storage. At least `band_len(n, kl, ku)` values. It holds the factors when the function returns.
- `pivots`: room for `n` whole numbers.

**Result:** `Ok`. `ab` and `pivots` hold the factors.

**It fails when:** `n` is 0 or a storage is too short (`InvalidInput`). A pivot is 0 (`SingularMatrix`, with the column).

**Method:** It does Gaussian elimination with row swaps, inside the band.


### bandLuSolve
**In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the factors of `band_lu_factor`.
- `pivots`: the pivots of `band_lu_factor`.
- `b`: the right-hand side, at least `n` values. It holds `x` when the function returns.

**Result:** The answer `x` in `b`.

**It fails when:** An input is not valid (`InvalidInput`): `n` is 0, a storage is too short, a pivot is out of its band. A diagonal number is 0 (`SingularMatrix`).

**Method:** It applies the row swaps and solves forward and then backward inside the band.


### bandLuDet
**In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the factors of `band_lu_factor`.
- `pivots`: the pivots of `band_lu_factor`.

**Result:** The determinant.

**It fails when:** `n` is 0, a storage is too short or a pivot is out of its band (`InvalidInput`).

**Method:** It multiplies the diagonal numbers and changes the sign for each row swap.



Not in this language: error_norm_batch, hermite_batch, batch_kernel

These SIMD helpers have no entry in the C library.

### defaultOptions

Returns the C default options record: relative tolerance, absolute tolerance, automatic
start step, unlimited maximum step, and the step limit. No inputs and no units.
`defaultOptionsFloat()` returns the float record.

### validateOptions

Takes an options record. Checks tolerances and step settings; returns no value.
`atol` uses state units, step sizes use time units, and `rtol` has no unit.

### methodStages

Takes a method ID. Returns its stage count as a `long`, without units.

### version

Takes no inputs. Returns the C library version string.

### errorKind

Takes an encoded C error code. Returns the `OdeException.Kind` enum.
Use `OdeException.kind()` for errors caught from Java calls.

### errorKindName

Takes an encoded C error code. Returns the C error category name as a string.

## Exact Java signatures

The names below correspond to every function of the C header. C context pointers
are carried by the Java callback closure. Detail and scalar output pointers become
exceptions and return values. Struct results are records; output slices remain arrays.

- `rm_ode_default_options` → ``.
- `rm_ode_default_options_f32` → ``.
- `rm_ode_validate_options` → `void validateOptions(Options options)` or `void validateOptions(OptionsFloat options)`.
- `rm_ode_validate_options_f32` → `void validateOptions(Options options)` or `void validateOptions(OptionsFloat options)`.
- `rm_ode_method_stages` → `long methodStages(int method)`.
- `rm_ode_work_len` → `long workLen(long stages, long n)`.
- `rm_ode_rosenbrock23_work_len` → `long rosenbrock23WorkLen(long n)`.
- `rm_ode_error_norm` → `double errorNorm(double[] err, double[] y0, double[] y1, long n, double atol, double rtol)` or `float errorNorm(float[] err, float[] y0, float[] y1, long n, float atol, float rtol)`.
- `rm_ode_error_norm_f32` → `double errorNorm(double[] err, double[] y0, double[] y1, long n, double atol, double rtol)` or `float errorNorm(float[] err, float[] y0, float[] y1, long n, float atol, float rtol)`.
- `rm_ode_hermite` → `void hermite(Accepted step, double t, double[] out)` or `void hermite(AcceptedFloat step, float t, float[] out)`.
- `rm_ode_hermite_f32` → `void hermite(Accepted step, double t, double[] out)` or `void hermite(AcceptedFloat step, float t, float[] out)`.
- `rm_ode_lu_factor` → `void luFactor(double[] a, long n, long[] pivots)` or `void luFactor(float[] a, long n, long[] pivots)`.
- `rm_ode_lu_solve` → `void luSolve(double[] a, long n, long[] pivots, double[] b)` or `void luSolve(float[] a, long n, long[] pivots, float[] b)`.
- `rm_ode_step` → `void step(int method, Rhs f, double t, double h, double[] y, long n, double[] k, double[] yNew, double[] err)` or `void step(int method, RhsFloat f, float t, float h, float[] y, long n, float[] k, float[] yNew, float[] err)`.
- `rm_ode_initial_step` → `double initialStep(Rhs f, double t0, double t1, double[] y, double[] f0, long n, int q, Options options, double[] work)` or `float initialStep(RhsFloat f, float t0, float t1, float[] y, float[] f0, long n, int q, OptionsFloat options, float[] work)`.
- `rm_ode_solve` → `Stats solve(int method, Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work)` or `Stats solve(int method, RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work)`.
- `rm_ode_solve_with` → `Stats solveWith(int method, Rhs f, Observer observe, double t0, double t1, double[] y, long n, Options options, double[] work)` or `Stats solveWith(int method, RhsFloat f, ObserverFloat observe, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work)`.
- `rm_ode_solve_fixed` → `Stats solveFixed(int method, Rhs f, double t0, double t1, int steps, double[] y, long n, double[] work)` or `Stats solveFixed(int method, RhsFloat f, float t0, float t1, int steps, float[] y, long n, float[] work)`.
- `rm_ode_lu_factor_f32` → `void luFactor(double[] a, long n, long[] pivots)` or `void luFactor(float[] a, long n, long[] pivots)`.
- `rm_ode_lu_solve_f32` → `void luSolve(double[] a, long n, long[] pivots, double[] b)` or `void luSolve(float[] a, long n, long[] pivots, float[] b)`.
- `rm_ode_step_f32` → `void step(int method, Rhs f, double t, double h, double[] y, long n, double[] k, double[] yNew, double[] err)` or `void step(int method, RhsFloat f, float t, float h, float[] y, long n, float[] k, float[] yNew, float[] err)`.
- `rm_ode_initial_step_f32` → `double initialStep(Rhs f, double t0, double t1, double[] y, double[] f0, long n, int q, Options options, double[] work)` or `float initialStep(RhsFloat f, float t0, float t1, float[] y, float[] f0, long n, int q, OptionsFloat options, float[] work)`.
- `rm_ode_solve_f32` → `Stats solve(int method, Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work)` or `Stats solve(int method, RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work)`.
- `rm_ode_solve_with_f32` → `Stats solveWith(int method, Rhs f, Observer observe, double t0, double t1, double[] y, long n, Options options, double[] work)` or `Stats solveWith(int method, RhsFloat f, ObserverFloat observe, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work)`.
- `rm_ode_solve_fixed_f32` → `Stats solveFixed(int method, Rhs f, double t0, double t1, int steps, double[] y, long n, double[] work)` or `Stats solveFixed(int method, RhsFloat f, float t0, float t1, int steps, float[] y, long n, float[] work)`.
- `rm_ode_solve_dense` → `Stats solveDense(int method, Rhs f, double t0, double[] y, long n, double[] tOut, double[] yOut, Options options, double[] work)` or `Stats solveDense(int method, RhsFloat f, float t0, float[] y, long n, float[] tOut, float[] yOut, OptionsFloat options, float[] work)`.
- `rm_ode_solve_event` → `Event solveEvent(int method, Rhs f, EventFn g, double t0, double t1, double[] y, long n, Options options, double[] work)` or `EventFloat solveEvent(int method, RhsFloat f, EventFnFloat g, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work)`.
- `rm_ode_rosenbrock23_step` → `void rosenbrock23Step(Rhs f, Jac jac, double t, double h, double[] y, long n, double[] out, double[] work, long[] pivots)` or `void rosenbrock23Step(RhsFloat f, JacFloat jac, float t, float h, float[] y, long n, float[] out, float[] work, long[] pivots)`.
- `rm_ode_rosenbrock23` → `Stats rosenbrock23(Rhs f, Jac jac, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats rosenbrock23(RhsFloat f, JacFloat jac, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_solve_dense_f32` → `Stats solveDense(int method, Rhs f, double t0, double[] y, long n, double[] tOut, double[] yOut, Options options, double[] work)` or `Stats solveDense(int method, RhsFloat f, float t0, float[] y, long n, float[] tOut, float[] yOut, OptionsFloat options, float[] work)`.
- `rm_ode_solve_event_f32` → `Event solveEvent(int method, Rhs f, EventFn g, double t0, double t1, double[] y, long n, Options options, double[] work)` or `EventFloat solveEvent(int method, RhsFloat f, EventFnFloat g, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work)`.
- `rm_ode_rosenbrock23_step_f32` → `void rosenbrock23Step(Rhs f, Jac jac, double t, double h, double[] y, long n, double[] out, double[] work, long[] pivots)` or `void rosenbrock23Step(RhsFloat f, JacFloat jac, float t, float h, float[] y, long n, float[] out, float[] work, long[] pivots)`.
- `rm_ode_rosenbrock23_f32` → `Stats rosenbrock23(Rhs f, Jac jac, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats rosenbrock23(RhsFloat f, JacFloat jac, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_solve_integral` → `Stats solveIntegral(int method, Rhs f, double t0, double t1, double[] y, long n, double[] integral, Options options, double[] work)` or `Stats solveIntegral(int method, RhsFloat f, float t0, float t1, float[] y, long n, float[] integral, OptionsFloat options, float[] work)`.
- `rm_ode_solve_event_dir` → `Event solveEventDir(int method, Rhs f, EventFn g, double t0, double t1, double[] y, long n, Options options, int direction, double[] work)` or `EventFloat solveEventDir(int method, RhsFloat f, EventFnFloat g, float t0, float t1, float[] y, long n, OptionsFloat options, int direction, float[] work)`.
- `rm_ode_solve_fixed_richardson` → `Stats solveFixedRichardson(int method, Rhs f, double t0, double t1, int steps, double[] y, long n, double[] err, double[] work)` or `Stats solveFixedRichardson(int method, RhsFloat f, float t0, float t1, int steps, float[] y, long n, float[] err, float[] work)`.
- `rm_ode_solve_integral_f32` → `Stats solveIntegral(int method, Rhs f, double t0, double t1, double[] y, long n, double[] integral, Options options, double[] work)` or `Stats solveIntegral(int method, RhsFloat f, float t0, float t1, float[] y, long n, float[] integral, OptionsFloat options, float[] work)`.
- `rm_ode_solve_event_dir_f32` → `Event solveEventDir(int method, Rhs f, EventFn g, double t0, double t1, double[] y, long n, Options options, int direction, double[] work)` or `EventFloat solveEventDir(int method, RhsFloat f, EventFnFloat g, float t0, float t1, float[] y, long n, OptionsFloat options, int direction, float[] work)`.
- `rm_ode_solve_fixed_richardson_f32` → `Stats solveFixedRichardson(int method, Rhs f, double t0, double t1, int steps, double[] y, long n, double[] err, double[] work)` or `Stats solveFixedRichardson(int method, RhsFloat f, float t0, float t1, int steps, float[] y, long n, float[] err, float[] work)`.
- `rm_ode_richardson_work_len` → `long richardsonWorkLen(long stages, long n)`.
- `rm_ode_error_kind` → `OdeException.Kind errorKind(int code)`.
- `rm_ode_error_kind_name` → `String errorKindName(int code)`.
- `rm_ode_version` → ``.
- `rm_ode_band_len` → `long bandLen(long n, long kl, long ku)`.
- `rm_ode_rosenbrock23_fd_work_len` → `long rosenbrock23FdWorkLen(long n)`.
- `rm_ode_band_lu_factor` → `void bandLuFactor(double[] ab, long n, long kl, long ku, long[] pivots)` or `void bandLuFactor(float[] ab, long n, long kl, long ku, long[] pivots)`.
- `rm_ode_band_lu_solve` → `void bandLuSolve(double[] ab, long n, long kl, long ku, long[] pivots, double[] b)` or `void bandLuSolve(float[] ab, long n, long kl, long ku, long[] pivots, float[] b)`.
- `rm_ode_lu_det` → `double luDet(double[] a, long n, long[] pivots)` or `float luDet(float[] a, long n, long[] pivots)`.
- `rm_ode_lu_solve_transpose` → `void luSolveTranspose(double[] a, long n, long[] pivots, double[] b)` or `void luSolveTranspose(float[] a, long n, long[] pivots, float[] b)`.
- `rm_ode_band_lu_det` → `double bandLuDet(double[] ab, long n, long kl, long ku, long[] pivots)` or `float bandLuDet(float[] ab, long n, long kl, long ku, long[] pivots)`.
- `rm_ode_matrix_norm1` → `double matrixNorm1(double[] a, long n)` or `float matrixNorm1(float[] a, long n)`.
- `rm_ode_lu_rcond1` → `double luRcond1(double[] a, long n, long[] pivots, double anorm, double[] work)` or `float luRcond1(float[] a, long n, long[] pivots, float anorm, float[] work)`.
- `rm_ode_fd_jacobian` → `void fdJacobian(Rhs f, double t, double[] y, long n, double[] f0, double[] jy, double[] jt, double[] work)` or `void fdJacobian(RhsFloat f, float t, float[] y, long n, float[] f0, float[] jy, float[] jt, float[] work)`.
- `rm_ode_rosenbrock23_fd` → `Stats rosenbrock23Fd(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats rosenbrock23Fd(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_band_len_f32` → `long bandLenFloat(long n, long kl, long ku)`.
- `rm_ode_rosenbrock23_fd_work_len_f32` → `long rosenbrock23FdWorkLenFloat(long n)`.
- `rm_ode_band_lu_factor_f32` → `void bandLuFactor(double[] ab, long n, long kl, long ku, long[] pivots)` or `void bandLuFactor(float[] ab, long n, long kl, long ku, long[] pivots)`.
- `rm_ode_band_lu_solve_f32` → `void bandLuSolve(double[] ab, long n, long kl, long ku, long[] pivots, double[] b)` or `void bandLuSolve(float[] ab, long n, long kl, long ku, long[] pivots, float[] b)`.
- `rm_ode_lu_det_f32` → `double luDet(double[] a, long n, long[] pivots)` or `float luDet(float[] a, long n, long[] pivots)`.
- `rm_ode_lu_solve_transpose_f32` → `void luSolveTranspose(double[] a, long n, long[] pivots, double[] b)` or `void luSolveTranspose(float[] a, long n, long[] pivots, float[] b)`.
- `rm_ode_band_lu_det_f32` → `double bandLuDet(double[] ab, long n, long kl, long ku, long[] pivots)` or `float bandLuDet(float[] ab, long n, long kl, long ku, long[] pivots)`.
- `rm_ode_matrix_norm1_f32` → `double matrixNorm1(double[] a, long n)` or `float matrixNorm1(float[] a, long n)`.
- `rm_ode_lu_rcond1_f32` → `double luRcond1(double[] a, long n, long[] pivots, double anorm, double[] work)` or `float luRcond1(float[] a, long n, long[] pivots, float anorm, float[] work)`.
- `rm_ode_fd_jacobian_f32` → `void fdJacobian(Rhs f, double t, double[] y, long n, double[] f0, double[] jy, double[] jt, double[] work)` or `void fdJacobian(RhsFloat f, float t, float[] y, long n, float[] f0, float[] jy, float[] jt, float[] work)`.
- `rm_ode_rosenbrock23_fd_f32` → `Stats rosenbrock23Fd(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats rosenbrock23Fd(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_rosenbrock23_work_len_f32` → `long rosenbrock23WorkLenFloat(long n)`.

## Release notes

Version 0.1.2: Java 22 Foreign Function and Memory binding for both precisions,
callback support, structured errors, and independent concurrent calls.

[Java source and downloads](https://github.com/ricemath/ricemath-ode/tree/main/java)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Dormand-Prince 8(5,3) functions (not in Java yet)

Java does not offer the DOP853 functions yet. The C library has them. A Java call is planned for a later release.

- `rm_ode_dop853_work_len` → `long dop853WorkLen(long n)`.
- `rm_ode_dop853_step` → `void dop853Step(Rhs f, double t, double h, double[] y, long n, double[] k, double[] yNew, double[] err5, double[] err3)` or `void dop853Step(RhsFloat f, float t, float h, float[] y, long n, float[] k, float[] yNew, float[] err5, float[] err3)`.
- `rm_ode_dop853_step_f32` → `void dop853Step(Rhs f, double t, double h, double[] y, long n, double[] k, double[] yNew, double[] err5, double[] err3)` or `void dop853Step(RhsFloat f, float t, float h, float[] y, long n, float[] k, float[] yNew, float[] err5, float[] err3)`.
- `rm_ode_dop853_error_norm` → `double dop853ErrorNorm(double[] err5, double[] err3, double[] y0, double[] y1, long n, double atol, double rtol)` or `float dop853ErrorNorm(float[] err5, float[] err3, float[] y0, float[] y1, long n, float atol, float rtol)`.
- `rm_ode_dop853_error_norm_f32` → `double dop853ErrorNorm(double[] err5, double[] err3, double[] y0, double[] y1, long n, double atol, double rtol)` or `float dop853ErrorNorm(float[] err5, float[] err3, float[] y0, float[] y1, long n, float atol, float rtol)`.
- `rm_ode_dop853_dense_prepare` → `void dop853DensePrepare(Rhs f, double t, double h, double[] y, long n, double[] yNew, double[] k, double[] rc)` or `void dop853DensePrepare(RhsFloat f, float t, float h, float[] y, long n, float[] yNew, float[] k, float[] rc)`.
- `rm_ode_dop853_dense_prepare_f32` → `void dop853DensePrepare(Rhs f, double t, double h, double[] y, long n, double[] yNew, double[] k, double[] rc)` or `void dop853DensePrepare(RhsFloat f, float t, float h, float[] y, long n, float[] yNew, float[] k, float[] rc)`.
- `rm_ode_dop853_dense_eval` → `void dop853DenseEval(double t0, double h, double[] y0, long n, double[] rc, double t, double[] out)` or `void dop853DenseEval(float t0, float h, float[] y0, long n, float[] rc, float t, float[] out)`.
- `rm_ode_dop853_dense_eval_f32` → `void dop853DenseEval(double t0, double h, double[] y0, long n, double[] rc, double t, double[] out)` or `void dop853DenseEval(float t0, float h, float[] y0, long n, float[] rc, float t, float[] out)`.
- `rm_ode_dop853_solve` → `Stats dop853Solve(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work)` or `Stats dop853Solve(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work)`.
- `rm_ode_dop853_solve_f32` → `Stats dop853Solve(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work)` or `Stats dop853Solve(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work)`.
- `rm_ode_dop853_solve_dense` → `Stats dop853SolveDense(Rhs f, double t0, double[] y, long n, double[] tOut, double[] yOut, Options options, double[] work)` or `Stats dop853SolveDense(RhsFloat f, float t0, float[] y, long n, float[] tOut, float[] yOut, OptionsFloat options, float[] work)`.
- `rm_ode_dop853_solve_dense_f32` → `Stats dop853SolveDense(Rhs f, double t0, double[] y, long n, double[] tOut, double[] yOut, Options options, double[] work)` or `Stats dop853SolveDense(RhsFloat f, float t0, float[] y, long n, float[] tOut, float[] yOut, OptionsFloat options, float[] work)`.
- `rm_ode_dop853_solve_event` → `Event dop853SolveEvent(Rhs f, EventFn g, double t0, double t1, double[] y, long n, Options options, double[] work)` or `EventFloat dop853SolveEvent(RhsFloat f, EventFnFloat g, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work)`.
- `rm_ode_dop853_solve_event_f32` → `Event dop853SolveEvent(Rhs f, EventFn g, double t0, double t1, double[] y, long n, Options options, double[] work)` or `EventFloat dop853SolveEvent(RhsFloat f, EventFnFloat g, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work)`.

## Radau IIA and BDF functions

These functions solve stiff problems. `radau5` uses the Radau IIA method of order 5, and `bdf` uses a BDF method of order 1 to 5. The `Fd` forms estimate the Jacobian for you. `radau5Mass` and `radau5MassFd` solve `M y' = f(t, y)` with the mass matrix `M` in `mass`, by rows. `bdfBand` takes the number of lower and upper diagonals `kl` and `ku` of the Jacobian. `bdfFixed` makes fixed steps from the history `hist` (a diagnostic).

A `Jacobian` is `(t, y, dfdy) -> ...`. Write the n by n matrix into `dfdy` by rows. Get the length of `work` from the work length function of the same name (`radau5FdWorkLen` for all `radau5` forms, `bdfFdWorkLen` for `bdf` and `bdfFd`, `bdfBandWorkLen` for `bdfBand`, `bdfWorkLen` for `bdfFixed`). `pivots` holds `3 * n` values for `radau5` and `n` values for `bdf`. Time and state use the units of your problem. Each function has a `float` form (`RhsFloat`, `JacobianFloat`, `OptionsFloat`); the work length functions of the `float` form end in `Float`. An invalid input throws `OdeException` with the status `INVALID_INPUT`.

- `rm_ode_radau5_work_len` → `long radau5WorkLen(long n)` or `long radau5WorkLen(long n)`.
- `rm_ode_radau5_work_len_f32` → `long radau5WorkLen(long n)` or `long radau5WorkLen(long n)`.
- `rm_ode_radau5_fd_work_len` → `long radau5FdWorkLen(long n)` or `long radau5FdWorkLen(long n)`.
- `rm_ode_radau5_fd_work_len_f32` → `long radau5FdWorkLen(long n)` or `long radau5FdWorkLen(long n)`.
- `rm_ode_bdf_work_len` → `long bdfWorkLen(long n)` or `long bdfWorkLen(long n)`.
- `rm_ode_bdf_work_len_f32` → `long bdfWorkLen(long n)` or `long bdfWorkLen(long n)`.
- `rm_ode_bdf_fd_work_len` → `long bdfFdWorkLen(long n)` or `long bdfFdWorkLen(long n)`.
- `rm_ode_bdf_fd_work_len_f32` → `long bdfFdWorkLen(long n)` or `long bdfFdWorkLen(long n)`.
- `rm_ode_bdf_band_work_len` → `long bdfBandWorkLen(long n, long kl, long ku)` or `long bdfBandWorkLen(long n, long kl, long ku)`.
- `rm_ode_bdf_band_work_len_f32` → `long bdfBandWorkLen(long n, long kl, long ku)` or `long bdfBandWorkLen(long n, long kl, long ku)`.
- `rm_ode_radau5_interp` → `void radau5Interp(double theta, double[] y0, double[] z, double[] out)` or `void radau5Interp(float theta, float[] y0, float[] z, float[] out)`.
- `rm_ode_radau5_interp_f32` → `void radau5Interp(double theta, double[] y0, double[] z, double[] out)` or `void radau5Interp(float theta, float[] y0, float[] z, float[] out)`.
- `rm_ode_bdf_interp` → `void bdfInterp(double s, long order, double[] d, double[] out)` or `void bdfInterp(float s, long order, float[] d, float[] out)`.
- `rm_ode_bdf_interp_f32` → `void bdfInterp(double s, long order, double[] d, double[] out)` or `void bdfInterp(float s, long order, float[] d, float[] out)`.
- `rm_ode_radau5` → `Stats radau5(Rhs f, Jacobian jac, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats radau5(RhsFloat f, JacobianFloat jac, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_radau5_f32` → `Stats radau5(Rhs f, Jacobian jac, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats radau5(RhsFloat f, JacobianFloat jac, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_radau5_fd` → `Stats radau5Fd(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats radau5Fd(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_radau5_fd_f32` → `Stats radau5Fd(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats radau5Fd(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_radau5_mass` → `Stats radau5Mass(Rhs f, Jacobian jac, double[] mass, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats radau5Mass(RhsFloat f, JacobianFloat jac, float[] mass, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_radau5_mass_f32` → `Stats radau5Mass(Rhs f, Jacobian jac, double[] mass, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats radau5Mass(RhsFloat f, JacobianFloat jac, float[] mass, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_radau5_mass_fd` → `Stats radau5MassFd(Rhs f, double[] mass, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats radau5MassFd(RhsFloat f, float[] mass, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_radau5_mass_fd_f32` → `Stats radau5MassFd(Rhs f, double[] mass, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats radau5MassFd(RhsFloat f, float[] mass, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_bdf` → `Stats bdf(Rhs f, Jacobian jac, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats bdf(RhsFloat f, JacobianFloat jac, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_bdf_f32` → `Stats bdf(Rhs f, Jacobian jac, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats bdf(RhsFloat f, JacobianFloat jac, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_bdf_fd` → `Stats bdfFd(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats bdfFd(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_bdf_fd_f32` → `Stats bdfFd(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats bdfFd(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_bdf_band` → `Stats bdfBand(Rhs f, Jacobian jac, long kl, long ku, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats bdfBand(RhsFloat f, JacobianFloat jac, long kl, long ku, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_bdf_band_f32` → `Stats bdfBand(Rhs f, Jacobian jac, long kl, long ku, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots)` or `Stats bdfBand(RhsFloat f, JacobianFloat jac, long kl, long ku, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots)`.
- `rm_ode_bdf_fixed` → `void bdfFixed(long order, int steps, Rhs f, Jacobian jac, double t0, double h, double[] hist, double[] y, long n, double[] work, long[] pivots)` or `void bdfFixed(long order, int steps, RhsFloat f, JacobianFloat jac, float t0, float h, float[] hist, float[] y, long n, float[] work, long[] pivots)`.
- `rm_ode_bdf_fixed_f32` → `void bdfFixed(long order, int steps, Rhs f, Jacobian jac, double t0, double h, double[] hist, double[] y, long n, double[] work, long[] pivots)` or `void bdfFixed(long order, int steps, RhsFloat f, JacobianFloat jac, float t0, float h, float[] hist, float[] y, long n, float[] work, long[] pivots)`.

Java does not offer these functions, for the reason given:

- `rm_ode_radau5_tableau`: the constants of the method; read them from the C library.
- `rm_ode_radau5_tableau_f32`: the constants of the method; read them from the C library.
- `rm_ode_radau5_observe`: a per-step callback that gets native stage arrays; call the C library.
- `rm_ode_radau5_observe_f32`: a per-step callback that gets native stage arrays; call the C library.
- `rm_ode_bdf_observe`: a per-step callback that gets native history arrays; call the C library.
- `rm_ode_bdf_observe_f32`: a per-step callback that gets native history arrays; call the C library.

## Implicit equations with algebraic constraints (index 1)

These functions solve `F(t, y, y') = 0` where some equations have no derivative (algebraic constraints), for problems of index 1. `dae` is the plain call. Give the start values `y` and `yp`; they must satisfy `F(t0, y, yp) = 0`, or the call fails with `INVALID_INPUT`. `daeFd` estimates the Jacobian. `daeDifferential` leaves the algebraic variables out of the error test (`differential[i]` is true for a variable with a derivative). `daeBand` takes `kl` and `ku` and a Jacobian in the band layout of `bandLen`. `daeConsistentStart` and `daeConsistentStartFd` repair `yp` and the algebraic part of `y` at `t0`.

A `Residual` is `(t, y, yp, out) -> ...`. Write `F` into `out`. A `DaeJacobian` is `(t, y, yp, c, out) -> ...`. Write `dF/dy + c dF/dy'` into `out` by rows. Get the length of `work` from `daeWorkLen`, `daeFdWorkLen` (for `daeFd` and `daeDifferential` with a Jacobian use `daeWorkLen`), `daeBandWorkLen`, `daeConsistentStartWorkLen` or `daeConsistentStartFdWorkLen`. `pivots` holds `n` values. `y` and `yp` change in place; the result is the `Stats` of the run. Time and state use the units of your problem. Each function has a `float` form (`ResidualFloat`, `DaeJacobianFloat`, `OptionsFloat`); the work length functions of the `float` form end in `Float`. An invalid input throws `OdeException` with the status `INVALID_INPUT`. An exception in a callback stops the solver and is thrown again after the call; it does not cross the C call.

```java
import com.ricemath.ode.Ode;

public final class DaeExample {
    private DaeExample() {}
    public static void main(String[] args) {
        double[] y = {1.0, 2.0};
        double[] yp = {-1.0, -2.0};
        Ode.dae((t, yy, yyp, r) -> { r[0] = yyp[0] + yy[0]; r[1] = yy[1] - 2 * yy[0]; },
            (t, yy, yyp, c, m) -> { m[0] = 1 + c; m[1] = 0; m[2] = -2; m[3] = 1; },
            0.0, 1.0, y, yp, 2, Ode.defaultOptions(), new double[(int) Ode.daeWorkLen(2)], new long[2]);
        System.out.println(Math.abs(y[0] - Math.exp(-1)) < 1e-2 && Math.abs(y[1] - 2 * y[0]) < 1e-6);
    }
}
```

```text
true
```

Java does not offer `rm_ode_dae_observe` and `rm_ode_dae_observe_f32`: a per-step callback that gets native history arrays; call the C library (the same reason as `bdfObserve`).

The C names map to Java names as follows.

- `rm_ode_dae` → `Ode.dae`.
- `rm_ode_dae_f32` → `Ode.dae`.
- `rm_ode_dae_fd` → `Ode.daeFd`.
- `rm_ode_dae_fd_f32` → `Ode.daeFd`.
- `rm_ode_dae_band` → `Ode.daeBand`.
- `rm_ode_dae_band_f32` → `Ode.daeBand`.
- `rm_ode_dae_differential` → `Ode.daeDifferential`.
- `rm_ode_dae_differential_f32` → `Ode.daeDifferential`.
- `rm_ode_dae_consistent_start` → `Ode.daeConsistentStart`.
- `rm_ode_dae_consistent_start_f32` → `Ode.daeConsistentStart`.
- `rm_ode_dae_consistent_start_fd` → `Ode.daeConsistentStartFd`.
- `rm_ode_dae_consistent_start_fd_f32` → `Ode.daeConsistentStartFd`.
- `rm_ode_dae_work_len` → `Ode.daeWorkLen`.
- `rm_ode_dae_work_len_f32` → `Ode.daeWorkLenFloat`.
- `rm_ode_dae_fd_work_len` → `Ode.daeFdWorkLen`.
- `rm_ode_dae_fd_work_len_f32` → `Ode.daeFdWorkLenFloat`.
- `rm_ode_dae_band_work_len` → `Ode.daeBandWorkLen`.
- `rm_ode_dae_band_work_len_f32` → `Ode.daeBandWorkLenFloat`.
- `rm_ode_dae_consistent_start_work_len` → `Ode.daeConsistentStartWorkLen`.
- `rm_ode_dae_consistent_start_work_len_f32` → `Ode.daeConsistentStartWorkLenFloat`.
- `rm_ode_dae_consistent_start_fd_work_len` → `Ode.daeConsistentStartFdWorkLen`.
- `rm_ode_dae_consistent_start_fd_work_len_f32` → `Ode.daeConsistentStartFdWorkLenFloat`.

These are not offered:

- `rm_ode_dae_observe`: a per-step callback that gets native history arrays; call the C library.
- `rm_ode_dae_observe_f32`: a per-step callback that gets native history arrays; call the C library.

