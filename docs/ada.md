# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

## In plain words

`ricemath_ode` solves ordinary differential equations in Ada. You write the rule of change as an Ada procedure. The library follows the state of your system from a start time to an end time. It checks every input and it returns errors as values, so it does not raise an exception for bad input. It is written in Ada 2022. It follows the arithmetic of the Rust crate.

## Install

The crate is not in the Alire index yet. Plans put all Ada libraries into one crate named `ricemath`. Until then, use a copy of this repository.

With Alire, add the crate of `ada/alire.toml` from your copy of the repository:

```sh
alr with ricemath_ode --use=path/to/ricemath-ode/ada
```

Without Alire, add the project file to your own project and build it with `gprbuild`:

```ada
with "path/to/ricemath-ode/ada/ricemath_ode.gpr";
```

The library needs GNAT with Ada 2022 support and `gprbuild`. It has no other dependency. The tests need AUnit (`aunit.gpr` on `GPR_PROJECT_PATH`); the gate fails when AUnit or `gprbuild` is missing. Alire shows the text of `ada/alire.toml` on its index page.

## Use

The solvers are generic packages. First instantiate `Ricemath_Ode.Generic_Types` with your float type (`Float` or `Long_Float`). Then instantiate `Control`, `Step`, `Solve` and the others that you need, as the example below shows. Errors come back in a `Result` record: `Success` is `False` and `Fault` holds an `Error` value. Use `Types.Message` for the text of an error.

Use the same units everywhere. Times and step sizes have time units. States and absolute tolerances have state units. A rate has state per time units. Relative tolerances have no unit.

The error kinds are `Invalid_Input`, `Step_Size_Too_Small`, `Too_Many_Steps`, `Non_Finite_Value` and `Singular_Matrix`. The default options are `RTol` 1e-3, `ATol` 1e-6, no first step, no maximum step and `Max_Steps` 100000.

## Functions

Each call below uses the package names of the example. The full parameter types are in the specification files under `ada/src/`.

### Validate_Options

**In plain words:** Checks the tolerances and the step limits of an options record. It returns the first fault that it finds.

**Ada call:** `Control.Validate_Options (O)`, in the package `Ricemath_Ode.Control`.

**Result:** A `Result` that holds the first fault, or success.

**Example:** `Control.Validate_Options (O);` with the argument names of `ada/src/ricemath_ode-control.ads`. The checked program below uses `Solve_Fixed`.

### Error_Norm

**In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

**Ada call:** `Control.Error_Norm (Err, Y0, Y1, ATol, RTol)`, in the package `Ricemath_Ode.Control`.

**Inputs and units:**

- `err`: the error estimate of the step.
- `y0`: the state at the start of the step.
- `y1`: the state at the end of the step.
- `atol`: the absolute tolerance, in the unit of the state. At least 0.
- `rtol`: the relative tolerance. At least 0.

**Result:** One number: the root mean square of the scaled error.

**It fails when:** It does not return an error. The result is not a number when a tolerance makes the scale zero.

**Example:** `Control.Error_Norm (Err, Y0, Y1, ATol, RTol);` with the argument names of `ada/src/ricemath_ode-control.ads`. The checked program below uses `Solve_Fixed`.

### Initial_Step

**In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

**Ada call:** `Control.Initial_Step (F, T0, T1, Y0, F0, Q, Options, Work, Output)`, in the package `Ricemath_Ode.Control`.

**Inputs and units:**

- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite and not equal.
- `y0`: the start state. At least one value, all finite.
- `f0`: the rate of change at the start. You must compute it first. At least as many values as `y0`.
- `q`: the order of the step size rule of the tableau.
- `options`: the tolerances, as for `solve`.
- `work`: work space of at least `2 * y0.len()` values.

**Result:** A positive step size.

**It fails when:** An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `t1` equals `t0`, `y0` is empty or not finite, `f0` is too short, an option is wrong or `work` is too short.

**Example:** `Control.Initial_Step (F, T0, T1, Y0, F0, Q, Options, Work, Output);` with the argument names of `ada/src/ricemath_ode-control.ads`. The checked program below uses `Solve_Fixed`.

### Step

**In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

**Ada call:** `Steps.Step (Tab, F, T, H, Y, K, Y_New, Err, Output)`, in the package `Ricemath_Ode.Step`.

**Inputs and units:**

- `tableau`: the method table.
- `f`: your function for the rate of change.
- `t`: the time at the start of the step. Finite.
- `h`: the step size, in your unit of time. Finite. A negative value steps back in time.
- `y`: the state at `t`. At least one value.
- `k`: work space for the stages. It holds `S * n` values. The first `n` values must hold `f(t, y)` when you call.
- `y_new`: the new state. At least `n` values.
- `err`: the error estimate. At least `n` values.

**Result:** The new state in `y_new` and the error estimate in `err`.

**It fails when:** An input is not valid (`InvalidInput`): `t` or `h` is not finite, `y` is empty, or `k`, `y_new` or `err` is too short.

**Example:** `Steps.Step (Tab, F, T, H, Y, K, Y_New, Err, Output);` with the argument names of `ada/src/ricemath_ode-step.ads`. The checked program below uses `Solve_Fixed`.

### Work_Len

**In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

**Ada call:** `Solvers.Work_Len (Stages, N)`, in the package `Ricemath_Ode.Solve`.

**Inputs and units:**

- `stages`: the number of stages of the tableau. A whole number.
- `n`: the number of values in the state. A whole number.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

**Example:** `Solvers.Work_Len (Stages, N);` with the argument names of `ada/src/ricemath_ode-solve.ads`. The checked program below uses `Solve_Fixed`.

### Solve

**In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

**Ada call:** `Solvers.Solve (Tab, F, T0, T1, Y, Options, Work, Output)`, in the package `Ricemath_Ode.Solve`.

**Inputs and units:**

- `tableau`: the method table, for example `DOPRI5`. It must have an error estimate.
- `f`: your function. It writes the rate of change of the state into its last argument.
- `t0`, `t1`: start time and end time, in your unit of time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances. `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1.
- `work`: work space. At least `work_len(S, y.len())` values, where `S` is the number of stages of the tableau.

**Result:** The statistics of the run (`Stats`: accepted steps, rejected steps, calls of `f`). The state `y` holds the value at `t1`.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`).

**Example:** `Solvers.Solve (Tab, F, T0, T1, Y, Options, Work, Output);` with the argument names of `ada/src/ricemath_ode-solve.ads`. The checked program below uses `Solve_Fixed`.

### Solve_With

**In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

**Ada call:** `Solvers.Solve_With (Tab, F, T0, T1, Y, Options, Work, Observe, Output)`, in the package `Ricemath_Ode.Solve`.

**Inputs and units:**

- `tableau`: the method table, for example `DOPRI5`. It must have an error estimate.
- `f`: your function. It writes the rate of change of the state into its last argument.
- `t0`, `t1`: start time and end time, in your unit of time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances. `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1.
- `work`: work space. At least `work_len(S, y.len())` values, where `S` is the number of stages of the tableau.
- `observe`: your function. It gets each accepted step. When it returns true, the run stops.

**Result:** The statistics of the run. `y` holds the state at the end of the last accepted step.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). The tableau has no error estimate (`InvalidInput`, name `tableau`).

**Example:** `Solvers.Solve_With (Tab, F, T0, T1, Y, Options, Work, Observe, Output);` with the argument names of `ada/src/ricemath_ode-solve.ads`. The checked program below uses `Solve_Fixed`.

### Solve_Dense

**In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

**Ada call:** `Dense.Solve_Dense (Tab, F, T0, Y, T_Out, Y_Out, Options, Work, Output)`, in the package `Ricemath_Ode.Dense`.

**Inputs and units:**

- `tableau`, `f`, `options`, `work`: as for `solve`.
- `t0`: the start time. Finite.
- `y`: the start state. It holds the state at the last output time at the end.
- `t_out`: the output times. Not empty, all finite, and in one direction from `t0`. A time may repeat.
- `y_out`: room for the results. At least `y.len() * t_out.len()` values, one group for each output time.

**Result:** The statistics of the run. `y_out` holds the state at each output time.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). `t_out` is empty or not in order (`InvalidInput`).

**Example:** `Dense.Solve_Dense (Tab, F, T0, Y, T_Out, Y_Out, Options, Work, Output);` with the argument names of `ada/src/ricemath_ode-dense.ads`. The checked program below uses `Solve_Fixed`.

### Hermite

**In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

**Ada call:** `H.Evaluate (T0, T1, Y0, Y1, F0, F1, T, Output)`, in the package `Ricemath_Ode.Hermite`.

**Inputs and units:**

- `step`: the accepted step, from `solve_with`. It holds the times, the states and the rates of change at both ends.
- `t`: the time to read, in your unit of time. It should lie inside the step.
- `out`: room for the state. It gets the smaller of `out.len()` and the state size.

**Result:** The state at `t` in `out`.

**It fails when:** It does not return an error. A time outside the step gives a guess that gets worse far from the step. A step of zero length gives values that are not numbers.

**Example:** `H.Evaluate (T0, T1, Y0, Y1, F0, F1, T, Output);` with the argument names of `ada/src/ricemath_ode-hermite.ads`. The checked program below uses `Solve_Fixed`.

### Solve_Integral

**In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

**Ada call:** `Dense.Solve_Integral (Tab, F, T0, T1, Y, Integral, Options, Work, Output)`, in the package `Ricemath_Ode.Dense`.

**Inputs and units:**

- `tableau`, `f`, `options`, `work`: as for `solve`.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state. At least one value, all finite.
- `integral`: room for the areas. At least `y.len()` values. The function sets them to 0 first.

**Result:** The statistics of the run. `y` holds the state at `t1`. `integral` holds the areas.

**It fails when:** An input is not valid (`InvalidInput`), including an `integral` that is too short. The other failures are those of `solve`. When `t0` equals `t1`, the areas are 0 and `f` is not called.

**Example:** `Dense.Solve_Integral (Tab, F, T0, T1, Y, Integral, Options, Work, Output);` with the argument names of `ada/src/ricemath_ode-dense.ads`. The checked program below uses `Solve_Fixed`.

### Solve_Event

**In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

**Ada call:** `Events.Solve_Event (Tab, F, G, T0, T1, Y, O, W, R)`, in the package `Ricemath_Ode.Event`.

**Inputs and units:**

- `tableau`, `f`, `options`: as for `solve`.
- `g`: your event function. It gives a number. The event is where the sign changes.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state. It holds the state at the event, or at `t1`, when you return.
- `work`: work space of at least `work_len(S, n) + n` values.

**Result:** An `Event`: whether the event was found, the time of it, and the statistics. `y` holds the state at the event.

**It fails when:** As for `solve`. A zero of `g` at `t0` is not an event.

**Example:** `Events.Solve_Event (Tab, F, G, T0, T1, Y, O, W, R);` with the argument names of `ada/src/ricemath_ode-event.ads`. The checked program below uses `Solve_Fixed`.

### Solve_Event_Dir

**In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

**Ada call:** `Events.Solve_Event_Dir (Tab, F, G, T0, T1, Y, O, W, R)`, in the package `Ricemath_Ode.Event`.

**Inputs and units:**

- `tableau`, `f`: as for `solve`.
- `g`: your event function. It gives a number. The event is where the sign changes.
- `t0`, `t1`: start time and end time. Finite.
- `event_options`: the tolerances and the direction, made with `EventOptions::new` and `EventOptions::with_direction`. The direction is 1 (rising), -1 (falling) or 0 (both).
- `y`: the state. It holds the state at the event, or at `t1`, when you return.
- `work`: work space of at least `work_len(S, n) + n` values.

**Result:** An `Event`, as for `solve_event`.

**It fails when:** The direction is not 1, -1 or 0 (`InvalidInput`, name `direction`). The other failures are those of `solve_event`.

**Example:** `Events.Solve_Event_Dir (Tab, F, G, T0, T1, Y, O, W, R);` with the argument names of `ada/src/ricemath_ode-event.ads`. The checked program below uses `Solve_Fixed`.

### Solve_Fixed

**In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

**Ada call:** `Fixed.Solve_Fixed (Tab, F, T0, T1, Count, Y, W, R)`, in the package `Ricemath_Ode.Fixed`.

**Inputs and units:**

- `tableau`: the method table. The error estimate is not used.
- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite.
- `steps`: the number of steps. At least 1.
- `y`: the state. At least one value, all finite.
- `work`: work space of at least `work_len(S, y.len())` values.

**Result:** The statistics of the run. `y` holds the state at `t1`.

**It fails when:** An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short.

**Example:** `Fixed.Solve_Fixed (Tab, F, T0, T1, Count, Y, W, R);` with the argument names of `ada/src/ricemath_ode-fixed.ads`. The checked program below uses `Solve_Fixed`.

### Solve_Fixed_Richardson

**In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

**Ada call:** `Fixed.Solve_Fixed_Richardson (Tab, F, T0, T1, Count, Y, Err, W, R)`, in the package `Ricemath_Ode.Fixed`.

**Inputs and units:**

- `tableau`: the method table. The error estimate is not used.
- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite.
- `steps`: the number of steps. At least 1.
- `y`: the state. At least one value, all finite.
- `err`: room for the error estimate. At least `y.len()` values.
- `work`: work space of at least `richardson_work_len(S, y.len())` values.

**Result:** The statistics of the run. `y` holds the improved state. `err` holds the estimate of the error.

**It fails when:** An input is not valid (`InvalidInput`): as for `solve_fixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short.

**Example:** `Fixed.Solve_Fixed_Richardson (Tab, F, T0, T1, Count, Y, Err, W, R);` with the argument names of `ada/src/ricemath_ode-fixed.ads`. The checked program below uses `Solve_Fixed`.

### Richardson_Work_Len

**In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

**Ada call:** `Fixed.Richardson_Work_Len (Stages, N)`, in the package `Ricemath_Ode.Fixed`.

**Inputs and units:**

- `stages`: the number of stages of the tableau.
- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

**Example:** `Fixed.Richardson_Work_Len (Stages, N);` with the argument names of `ada/src/ricemath_ode-fixed.ads`. The checked program below uses `Solve_Fixed`.

### Rosenbrock23_Step

**In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

**Ada call:** `Rosen.Rosenbrock23_Step (F, Jac, T, H, Y, Out_Y, Work, P, E)`, in the package `Ricemath_Ode.Rosenbrock23`.

**Inputs and units:**

- `f`, `jac`: as for `rosenbrock23`.
- `t`: the time at the start. Finite.
- `h`: the step size. Finite and not 0.
- `y`: the state at `t`.
- `out`: room for the new state and then the error estimate. `2 * n` values.
- `work`: work space of at least `rosenbrock23_work_len(n)` values.
- `pivots`: room for `n` whole numbers.

**Result:** The new state and the error estimate in `out`.

**It fails when:** An input is not valid (`InvalidInput`). A matrix is singular (`SingularMatrix`). `f` is not finite (`NonFiniteValue`).

**Example:** `Rosen.Rosenbrock23_Step (F, Jac, T, H, Y, Out_Y, Work, P, E);` with the argument names of `ada/src/ricemath_ode-rosenbrock23.ads`. The checked program below uses `Solve_Fixed`.

### Rosenbrock23_Work_Len

**In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

**Ada call:** `Rosen.Rosenbrock23_Work_Len (N)`, in the package `Ricemath_Ode.Rosenbrock23`.

**Inputs and units:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

**Example:** `Rosen.Rosenbrock23_Work_Len (N);` with the argument names of `ada/src/ricemath_ode-rosenbrock23.ads`. The checked program below uses `Solve_Fixed`.

### Rosenbrock23_Fd_Work_Len

**In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

**Ada call:** `Rosen.Rosenbrock23_Fd_Work_Len (N)`, in the package `Ricemath_Ode.Rosenbrock23`.

**Inputs and units:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

**Example:** `Rosen.Rosenbrock23_Fd_Work_Len (N);` with the argument names of `ada/src/ricemath_ode-rosenbrock23.ads`. The checked program below uses `Solve_Fixed`.

### Lu_Factor

**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

**Ada call:** `Linear.Lu_Factor (A, N, P, E)`, in the package `Ricemath_Ode.Linalg`.

**Inputs and units:**

- `a`: the matrix. It holds the two parts when the function returns, row by row, `n * n` values.
- `n`: the size of the matrix. It holds the two parts when the function returns. At least 1.
- `pivots`: room for `n` whole numbers.

**Result:** `Ok`. The matrix `a` and the `pivots` hold the factors.

**It fails when:** `n` is 0, or `a` or `pivots` is too short (`InvalidInput`). A column has no usable number (`SingularMatrix`, with the column).

**Example:** `Linear.Lu_Factor (A, N, P, E);` with the argument names of `ada/src/ricemath_ode-linalg.ads`. The checked program below uses `Solve_Fixed`.

### Lu_Solve

**In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

**Ada call:** `Linear.Lu_Solve (A, N, P, B, E)`, in the package `Ricemath_Ode.Linalg`.

**Inputs and units:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`. Each less than `n`.
- `b`: the right-hand side. At least `n` values. It holds the answer `x` when the function returns.

**Result:** The answer `x` in `b`.

**It fails when:** An input is not valid (`InvalidInput`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`SingularMatrix`).

**Example:** `Linear.Lu_Solve (A, N, P, B, E);` with the argument names of `ada/src/ricemath_ode-linalg.ads`. The checked program below uses `Solve_Fixed`.

### Lu_Det

**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

**Ada call:** `Linear.Lu_Det (A, N, P)`, in the package `Ricemath_Ode.Linalg`.

**Inputs and units:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`.

**Result:** The determinant.

**It fails when:** `n` is 0, the factors are too short or a pivot is not less than `n` (`InvalidInput`).

**Example:** `Linear.Lu_Det (A, N, P);` with the argument names of `ada/src/ricemath_ode-linalg.ads`. The checked program below uses `Solve_Fixed`.

### Band_Len

**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

**Ada call:** `Linear.Band_Len (N, Kl, Ku)`.

**Inputs and units:** `n`, `kl` and `ku` are as for `Band_Lu_Factor`.

**Result:** `(2 * Kl + Ku + 1) * N`, or `Natural'Last` when this overflows. It has no errors.

**Example:** `Linear.Band_Len (4, 1, 1)` is 16.

### Band_Lu_Factor

**In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

**Ada call:** `Linear.Band_Lu_Factor (Ab, N, Kl, Ku, P, E)`, in the package `Ricemath_Ode.Linalg`. `Linear.Band_Len (N, Kl, Ku)` gives the size of `Ab`.

**Inputs and units:**

- `ab`: the matrix in band storage, `(2 * kl + ku + 1) * n` values. It holds the factors when the procedure returns.
- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `p`: room for `n` pivots.

**Result:** `Ab` and `P` hold the factors.

**It fails when:** `n` is 0 or `Ab` or `P` is too short (`Invalid_Input`). A pivot is 0 (`Singular_Matrix`, with the column).

**Example:** For `N = 1`, `Kl = 0`, `Ku = 0` and `Ab = [2.0]`, the procedure gives `P (0) = 0` and keeps `Ab (0) = 2.0`. The AUnit test replays the 414 rows of `tests/data/band_lu.tsv` (and the `f32` file) at the bound of each row.

### Band_Lu_Solve

**In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

**Ada call:** `Linear.Band_Lu_Solve (Ab, N, Kl, Ku, P, B, E)`.

**Inputs and units:** `ab` and `p` come from `Band_Lu_Factor`, with the same `n`, `kl` and `ku`. `b` has `n` values and gets `x`.

**Result:** `B` holds the solution.

**It fails when:** `n` is 0, `Ab`, `P` or `B` is too short, or a pivot is not in its column band (`Invalid_Input`). A diagonal entry of the factors is 0 (`Singular_Matrix`, with the column).

**Example:** After the factors of the example above, `B = [4.0]` gives `B (0) = 2.0`. The AUnit test replays the same rows as `Band_Lu_Factor`.

### Band_Lu_Det

**In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

**Ada call:** `Linear.Band_Lu_Det (Ab, N, Kl, Ku, P)`.

**Inputs and units:** As for `Band_Lu_Solve`, without `b`.

**Result:** The determinant: the product of the diagonal of the factors, with the sign changed for each row swap.

**It fails when:** `n` is 0, `Ab` or `P` is too short, or a pivot is not in its column band (`Invalid_Input`).

**Example:** For `N = 1`, `Kl = 0`, `Ku = 0` and `Ab = [2.0]` after the factors, the result is 2.0. The AUnit test replays the `band_lu_det` rows of `tests/data/lu_extras.tsv`.

### Matrix_Norm1

**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

**Ada call:** `Linear.Matrix_Norm1 (A, N)`, in the package `Ricemath_Ode.Linalg`.

**Inputs and units:**

- `a`: the original matrix, before `lu_factor`, row by row, `n * n` values.
- `n`: the size of the original matrix, before `lu_factor`. At least 1.

**Result:** One number, the largest column sum.

**It fails when:** `n` is 0, or the storage is too short (`InvalidInput`).

**Example:** `Linear.Matrix_Norm1 (A, N);` with the argument names of `ada/src/ricemath_ode-linalg.ads`. The checked program below uses `Solve_Fixed`.

### Radau5_Work_Len

**In plain words:** Tells you how big the work space must be for the Radau IIA functions. Radau IIA is a method of order 5 for stiff problems.

**Ada call:** `Rad.Radau5_Work_Len (N)`, in the package `Ricemath_Ode.Radau5`.

**Inputs and units:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space needs: `6*n*n+16*n`.

**It fails when:** It does not fail. A very large `n` gives the largest whole number.

**Example:** `Rad.Radau5_Work_Len (N);` with the argument names of `ada/src/ricemath_ode-radau5.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Radau5_Fd_Work_Len

**In plain words:** Tells you how big the work space must be for the Radau IIA functions that estimate the Jacobian.

**Ada call:** `Rad.Radau5_Fd_Work_Len (N)`, in the package `Ricemath_Ode.Radau5`.

**Inputs and units:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space needs: `6*n*n+19*n`.

**It fails when:** It does not fail. A very large `n` gives the largest whole number.

**Example:** `Rad.Radau5_Fd_Work_Len (N);` with the argument names of `ada/src/ricemath_ode-radau5.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Radau5_Interp

**In plain words:** Gives you the state at a position inside a Radau IIA step, from the stage increments of that step.

**Ada call:** `Rad.Radau5_Interp (Theta, Y0, Z, Out_Y, E)`, in the package `Ricemath_Ode.Radau5`.

**Inputs and units:**

- `Theta`: position in the step, no unit. 0 is the start and 1 is the end.
- `Y0`: the state at the start of the step, state units.
- `Z`: the `3*n` stage increments of the step, state units.
- `Out_Y`: storage for `n` state values.

**Result:** `Out_Y` holds the state at `Theta`, in state units.

**It fails when:** `Theta` or a value of `Y0` is not finite, `Y0` is empty, or `Z` or `Out_Y` is too short (`Invalid_Input`).

**Example:** `Rad.Radau5_Interp (Theta, Y0, Z, Out_Y, E);` with the argument names of `ada/src/ricemath_ode-radau5.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Bdf_Work_Len

**In plain words:** Tells you how big the work space must be for the BDF functions. BDF is a method of variable order for stiff problems.

**Ada call:** `Stiff.Bdf_Work_Len (N)`, in the package `Ricemath_Ode.Bdf`.

**Inputs and units:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space needs: `2*n*n+23*n`.

**It fails when:** It does not fail. A very large `n` gives the largest whole number.

**Example:** `Stiff.Bdf_Work_Len (N);` with the argument names of `ada/src/ricemath_ode-bdf.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Bdf_Fd_Work_Len

**In plain words:** Tells you how big the work space must be for the BDF functions that estimate the Jacobian.

**Ada call:** `Stiff.Bdf_Fd_Work_Len (N)`, in the package `Ricemath_Ode.Bdf`.

**Inputs and units:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space needs: `2*n*n+26*n`.

**It fails when:** It does not fail. A very large `n` gives the largest whole number.

**Example:** `Stiff.Bdf_Fd_Work_Len (N);` with the argument names of `ada/src/ricemath_ode-bdf.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Bdf_Band_Work_Len

**In plain words:** Tells you how big the work space must be for the BDF function with a banded Jacobian.

**Ada call:** `Stiff.Bdf_Band_Work_Len (N, Kl, Ku)`, in the package `Ricemath_Ode.Bdf`.

**Inputs and units:**

- `n`: the number of values in the state.
- `Kl`: the number of diagonals below the main diagonal.
- `Ku`: the number of diagonals above the main diagonal.

**Result:** The number of values that the work space needs: `2*(2*kl+ku+1)*n+23*n`.

**It fails when:** It does not fail. A very large `n` gives the largest whole number.

**Example:** `Stiff.Bdf_Band_Work_Len (N, Kl, Ku);` with the argument names of `ada/src/ricemath_ode-bdf.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Dae_Work_Len

**In plain words:** Tells you how big the work space must be for the DAE functions (implicit equations `F(t, y, y') = 0` of index 1).

**Ada call:** `Ricemath_Ode.Dae.Dae_Work_Len (N)`, in the package `Ricemath_Ode.Dae`.

**Inputs and units:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space needs: `n*n+24*n`.

**It fails when:** It does not fail. A very large `n` gives the largest whole number.

**Example:** `Ricemath_Ode.Dae.Dae_Work_Len (N);` with the argument names of `ada/src/ricemath_ode-dae.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Dae_Fd_Work_Len

**In plain words:** Tells you how big the work space must be for the DAE functions (implicit equations `F(t, y, y') = 0` of index 1) that estimate the Jacobian.

**Ada call:** `Ricemath_Ode.Dae.Dae_Fd_Work_Len (N)`, in the package `Ricemath_Ode.Dae`.

**Inputs and units:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space needs: `n*n+28*n`.

**It fails when:** It does not fail. A very large `n` gives the largest whole number.

**Example:** `Ricemath_Ode.Dae.Dae_Fd_Work_Len (N);` with the argument names of `ada/src/ricemath_ode-dae.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Dae_Band_Work_Len

**In plain words:** Tells you how big the work space must be for the DAE functions (implicit equations `F(t, y, y') = 0` of index 1) with a banded Jacobian.

**Ada call:** `Ricemath_Ode.Dae.Dae_Band_Work_Len (N, Kl, Ku)`, in the package `Ricemath_Ode.Dae`.

**Inputs and units:**

- `n`: the number of values in the state.
- `Kl`: the number of diagonals below the main diagonal.
- `Ku`: the number of diagonals above the main diagonal.

**Result:** The number of values that the work space needs: `(2*kl+ku+1)*n+24*n`.

**It fails when:** It does not fail. A very large `n` gives the largest whole number.

**Example:** `Ricemath_Ode.Dae.Dae_Band_Work_Len (N, Kl, Ku);` with the argument names of `ada/src/ricemath_ode-dae.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Dae_Consistent_Start_Work_Len

**In plain words:** Tells you how big the work space must be for the DAE functions (implicit equations `F(t, y, y') = 0` of index 1) that repair the start values.

**Ada call:** `Ricemath_Ode.Dae.Dae_Consistent_Start_Work_Len (N)`, in the package `Ricemath_Ode.Dae`.

**Inputs and units:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space needs: `2*n*n+6*n`.

**It fails when:** It does not fail. A very large `n` gives the largest whole number.

**Example:** `Ricemath_Ode.Dae.Dae_Consistent_Start_Work_Len (N);` with the argument names of `ada/src/ricemath_ode-dae.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Dae_Consistent_Start_Fd_Work_Len

**In plain words:** Tells you how big the work space must be for the DAE functions (implicit equations `F(t, y, y') = 0` of index 1) that repair the start values with an estimated Jacobian.

**Ada call:** `Ricemath_Ode.Dae.Dae_Consistent_Start_Fd_Work_Len (N)`, in the package `Ricemath_Ode.Dae`.

**Inputs and units:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space needs: `2*n*n+10*n`.

**It fails when:** It does not fail. A very large `n` gives the largest whole number.

**Example:** `Ricemath_Ode.Dae.Dae_Consistent_Start_Fd_Work_Len (N);` with the argument names of `ada/src/ricemath_ode-dae.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Dae solvers not offered

`Dae`, `Dae_Observe`, `Dae_Differential`, `Dae_Fd`, `Dae_Band`, `Dae_Consistent_Start` and `Dae_Consistent_Start_Fd` are not in the Ada package. The reason: the Ada package has no adaptive solver for stiff methods (`Bdf` has the work lengths, `Bdf_Interp` and `Bdf_Fixed` only), so the DAE solvers have no Ada partner to follow. Call the C library from Ada for them.

### Bdf_Interp

**In plain words:** Gives you the state at a position inside a BDF step, from the differences of that step.

**Ada call:** `Stiff.Bdf_Interp (S, Order, D, Out_Y, E)`, in the package `Ricemath_Ode.Bdf`.

**Inputs and units:**

- `S`: position, no unit. 0 is the last accepted time and -1 is one step back.
- `Order`: the order of the method, 1 to 5.
- `D`: the `(Order+1)*n` differences, row by row, state units.
- `Out_Y`: storage for `n` state values.

**Result:** `Out_Y` holds the state at `S`, in state units.

**It fails when:** `S` is not finite, `Order` is not 1 to 5, `Out_Y` is empty or `D` is too short (`Invalid_Input`).

**Example:** `Stiff.Bdf_Interp (S, Order, D, Out_Y, E);` with the argument names of `ada/src/ricemath_ode-bdf.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

### Bdf_Fixed

**In plain words:** Takes steps of one size with one order, to check the order of the method.

**Ada call:** `Stiff.Bdf_Fixed (Order, Steps, F, Jac, T0, H, Hist, Y, Work, P, E)`, in the package `Ricemath_Ode.Bdf`.

**Inputs and units:**

- `Order`: the order of the method, 1 to 5. `Steps`: the number of steps.
- `F`: the right side. `Jac`: writes the matrix of `df/dy`, row by row, in 1/time.
- `T0`, `H`: the first time and the step, time units. `H` is not 0.
- `Hist`: the `Order+1` states at `T0`, `T0+H`, and so on, state units.
- `Y`: the result at `T0 + (Order+Steps)*H`, state units.
- `Work`: at least `Bdf_Work_Len (n)` values. `P`: at least `n` values.

**Result:** `Y` holds the end state.

**It fails when:** An input is not valid (`Invalid_Input`: `T0`, `H`, `Order`, `Y`, `Hist`, `Work`, `P`), or the corrector does not converge (`Too_Many_Steps`).

**Example:** `Stiff.Bdf_Fixed (2, 6, F'Access, Jac'Access, 0.0, 0.125, Hist, Y, Work, P, E);` with the argument names of `ada/src/ricemath_ode-bdf.ads`. The checked program below uses `Solve_Fixed` and `Bdf_Work_Len` and `Bdf_Interp`.

The solvers `radau5`, `radau5_fd`, `radau5_mass`, `radau5_mass_fd`, `radau5_observe`, `radau5_tableau`, `bdf`, `bdf_fd`, `bdf_band`, and `bdf_observe` are not in the Ada package of this release: the Ada package has no adaptive solver for any stiff method (it has the step `Rosenbrock23_Step`), and a port of the stiff solvers needs the Ada solver base first.

Not in this language: radau5 radau5_fd radau5_mass radau5_mass_fd radau5_observe radau5_tableau bdf bdf_fd bdf_band bdf_observe batch_kernel error_norm_batch fd_jacobian hermite_batch lu_rcond1 lu_solve_transpose rosenbrock23 rosenbrock23_fd

### Lu_Solve_Transpose

**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

**Ada call:** `Linear.Lu_Solve_Transpose (A, N, P, B, E)`, in the package `Ricemath_Ode.Linalg`.

**Inputs and units:** As for `Lu_Solve`. `B` has the units of the right-hand side divided by the matrix units.

**Result:** The answer `x` in the first `n` values of `B`. The result record `E` holds the error.

**It fails when:** As for `Lu_Solve`: invalid `n`, `a`, `pivots` or `b` (`Invalid_Input`, in that order), or a zero diagonal of `U` (`Singular_Matrix`).

**Example:** With `A = [2.0]`, `N = 1`, `P = [0]` and `B = [4.0]`, `Linear.Lu_Solve_Transpose (A, N, P, B, E)` gives `E.Success = True` and `B (0) = 2.0`. The AUnit test replays the 68 rows of `tests/data/lu_extras.tsv` and `tests/data/lu_extras_f32.tsv`.

### Lu_Rcond1

**In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

**Ada call:** `Linear.Lu_Rcond1 (A, N, P, Anorm, Work)`, in the package `Ricemath_Ode.Linalg`. It returns a `Result`; `Value` holds the estimate.

**Inputs and units:** `A`, `N`, `P`: the factors from `Lu_Factor`. `Anorm`: `Matrix_Norm1` of the original matrix, in matrix units; finite and at least 0. `Work`: at least `2 * N` values (checked, not written). The result has no unit.

**Result:** An estimate of one divided by the condition number, between 0 and 1.

**It fails when:** An input is not valid (`Invalid_Input`: factors, `anorm`, `work`, in that order), or a diagonal number is 0 (`Singular_Matrix`).

**Example:** With `A = [2.0]`, `N = 1`, `P = [0]`, `Anorm = 2.0` and two work values, `Linear.Lu_Rcond1 (A, N, P, Anorm, Work).Value = 1.0`. The AUnit test replays the 30 value rows and 4 error rows of `tests/data/lu_rcond.tsv` and `tests/data/lu_rcond_f32.tsv`.

### Fd_Jacobian

**In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

**Ada call:** `Rosen.Fd_Jacobian (F, T, Y, F0, JY, JT, Work, E)`, in the package `Ricemath_Ode.Rosenbrock23`.

**Inputs and units:** `F`: your rate function. `T`: the time, finite. `Y`: the state, at least one value, all finite. `F0`: `F (T, Y)`, computed first. `JY`: `n * n` values, row by row, in 1/time. `JT`: `n` values, in state/time**2. `Work`: `2 * n` values (checked, not written). `F` cannot report an error, so no error crosses the call.

**Result:** The Jacobian in `JY` and the time derivative in `JT`, with `n + 1` calls of `F`.

**It fails when:** `T` is not finite, `Y` is empty or not finite, or `F0`, `JY`, `JT` or `Work` is too short (`Invalid_Input`, in that order).

**Example:** For `F = 3 * y`, `T = 0.0`, `Y = [2.0]`, `F0 = [6.0]`, the call gives `JY (1)` within `1.0e-6` of 3.0 and `JT (1)` within `1.0e-6` of 0.0. The AUnit test replays the 433 rows of `tests/data/fd_jacobian.tsv` and the 217 rows of `tests/data/fd_jacobian_f32.tsv` at the bound of the Rust test.

### Dop853_Step, Dop853_Dense_Prepare, Dop853_Dense_Eval

The package `Ricemath_Ode.Dop853` (generic over `Real`, `Types` and `Vec`) has the step of the method DOP853 (order 8, with two error estimates) and its dense output of order 7. The coefficients are in `Ricemath_Ode.Dop853_Coeffs`; the script `tools/ada/gen_dop853_coeffs.py` writes that file from `src/dop853_coeffs.rs`.

**Inputs and units:** `F`: your rate function. `T` and `H`: time and step size, finite, in time units. `Y`: the state, at least one value. `K`: the stages, `13 * n` values for `Dop853_Step` and `16 * n` for `Dop853_Dense_Prepare`; `K (0 .. n - 1)` must hold `F (T, Y)` before the step. `Y_New`, `Err5`, `Err3`: `n` values each. `Rc`: `7 * n` values. For `Dop853_Dense_Eval`: `T0`, `H`, `Y0`, `Rc` and the time `T` inside the step.

**Result:** `Dop853_Step` gives the new state, the two error vectors and the 13 stages with 12 calls of `F`. `Dop853_Dense_Prepare` makes 3 more calls of `F` and fills `Rc`. `Dop853_Dense_Eval` gives the state at `T` and makes no call of `F`.

**It fails when:** `T` or `H` is not finite, `Y` is empty, or an array is too short (`Invalid_Input`; `Dop853_Step` names `t`, `h`, `y`, `k`, `y_new`, `err5`, `err3` in that order; `Dop853_Dense_Prepare` names `t`, `h`, `y`, `y_new`, `k`, `rc`). `Dop853_Dense_Eval` has no error.

**Example:** For `y' = -y`, `y (0) = 1`, fixed steps of at most 0.025 reach the 20 rows of `tests/data/dop853.tsv` within `1.0e-10`. The AUnit test `Dop853_Checks` replays them and also checks the dense value at the end of the last step and the error names.

Not in this language:  batch_kernel dop853_error_norm dop853_solve dop853_solve_dense dop853_solve_event dop853_work_len error_norm_batch hermite_batch rosenbrock23 rosenbrock23_fd

Reason: the Ada library has no adaptive solver loop for DOP853 yet, so `dop853_solve*`, `dop853_error_norm` and `dop853_work_len` are open work, not a language limit. The functions `radau5_mass` and `radau5_mass_fd` need the Ada stiff solver base, which is not written (see the list of stiff solvers above).

## Example

The program `ada/examples/example.adb` prints the text of `Example_Run.Text`. It solves y' = -y with RK4 in 10 steps. Then it repeats the call with a step count of zero to show an error. An AUnit test keeps the code and the output below equal to the files.

<!-- code of ada/examples/example_run.adb -->
```ada
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Ode;
with Ricemath_Ode.Bdf;
with Ricemath_Ode.Control;
with Ricemath_Ode.Fixed;
with Ricemath_Ode.Solve;
with Ricemath_Ode.Step;

package body Example_Run is
   subtype Real is Long_Float;
   package Types is new Ricemath_Ode.Generic_Types (Real);
   package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package C is new Ricemath_Ode.Control (Real, Types, M.Sqrt, M."**");
   package Steps is new Ricemath_Ode.Step (Real, Types, C.Vector);
   package Solvers is new Ricemath_Ode.Solve (Real, Types, C, Steps);
   package Fixed is new Ricemath_Ode.Fixed (Real, Solvers);
   package Stiff is new Ricemath_Ode.Bdf (Real, Types, C.Vector);

   procedure Decay (T : Real; Y : C.Vector; DY : out C.Vector);
   procedure Decay (T : Real; Y : C.Vector; DY : out C.Vector) is
      pragma Unreferenced (T);
   begin
      DY (DY'First) := -Y (Y'First);
   end Decay;

   function Trim (Item : String) return String
   is (Ada.Strings.Fixed.Trim (Item, Ada.Strings.Left));

   function Text return String is
      LF   : constant Character := Character'Val (10);
      Y    : C.Vector (1 .. 1) := [1.0];
      Work : C.Vector (1 .. Solvers.Work_Len (4, 1) + 2) := [others => 0.0];
      R    : Solvers.Result;
      D    : constant C.Vector (1 .. 2) := [2.0, 0.5];
      Mid  : C.Vector (1 .. 1) := [0.0];
      B    : Stiff.Result;
   begin
      Fixed.Solve_Fixed (Fixed.RK4, Decay'Access, 0.0, 1.0, 10, Y, Work, R);
      if not R.Success then
         return "error: " & Types.Message (R.Fault) & LF;
      end if;
      Stiff.Bdf_Interp (-1.0, 1, D, Mid, B);
      if not B.Success then
         return "error: " & Types.Message (B.Fault) & LF;
      end if;
      declare
         Steps_Text : constant String := Trim (R.Value.Steps'Image);
         Scaled     : constant Long_Long_Integer :=
           Long_Long_Integer (Y (1) * 1.0E8);
         Head       : constant String :=
           "steps: " & Steps_Text & LF & "y(1) in 1e-8: "
           & Trim (Scaled'Image) & LF
           & "bdf work values, n = 2: "
           & Trim (Stiff.Bdf_Work_Len (2)'Image) & LF
           & "bdf_interp, s = -1: "
           & Trim (Long_Long_Integer (Mid (1) * 10.0)'Image) & " in 0.1" & LF;
      begin
         Fixed.Solve_Fixed (Fixed.RK4, Decay'Access, 0.0, 1.0, 0, Y, Work, R);
         if R.Success then
            return Head;
         end if;
         return Head & "error: " & Types.Message (R.Fault) & LF;
      end;
   end Text;
end Example_Run;
```

<!-- expected output of ada/examples/example.adb -->
```text
steps: 10
y(1) in 1e-8: 36787977
bdf work values, n = 2: 54
bdf_interp, s = -1: 15 in 0.1
error: invalid input steps: must be at least one
```

## Release notes

- 0.1.1: the Ada library has the solvers, dense output, events, fixed steps, linear algebra and the stiff Rosenbrock 2(3) step.

## Licence

MIT or Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
