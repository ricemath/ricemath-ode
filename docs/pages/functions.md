# ricemath-ode

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Many things change with time. A hot cup of tea cools down. A ball falls and bounces. A drug spreads in the body. A rule says how fast the thing changes at each moment. This library finds the whole path from that rule. It is a set of tools for a program that must predict such a path. Engineers, scientists and students use it. For example, you know that a tea cup loses heat faster when it is hotter. You give the library that rule and the first temperature. The library tells you the temperature of the tea after ten minutes. The library works on small devices too, because it does not use extra memory by itself.

## Words to know

- **Differential equation:** a rule that tells how fast a value changes at each moment.
- **State:** the list of values that you follow, for example the position and the speed of a ball.
- **Right-hand side:** the function `f` that you write. It gives the rate of change of the state at time `t`.
- **Solver:** a function that follows the state from a start time to an end time.
- **Step:** one small move forward in time. A solver makes many steps.
- **Step size:** the length of one step in time. Small steps give a better answer but take more work.
- **Tolerance:** the error that you accept. `rtol` is the relative part. `atol` is the absolute part, in the unit of the state.
- **Adaptive:** the solver changes the step size by itself to keep the error inside the tolerance.
- **Tableau:** a table of numbers that defines one Runge-Kutta method. The library has ready tables, for example `DOPRI5`, `RKF45`, `BS23` and `RK4`.
- **Runge-Kutta method:** a common way to make steps. It calls `f` a few times for each step.
- **Embedded pair:** a Runge-Kutta method that also gives an estimate of the error of each step.
- **Dense output:** values of the state at times between the steps.
- **Event:** a moment when a value `g` that you choose changes sign, for example when a ball touches the floor.
- **Stiff problem:** a problem with some very fast changes and some slow ones. An ordinary solver needs tiny steps for it. A stiff solver does not.
- **Jacobian:** the table of rates of change of `f` with respect to each value of the state. A stiff solver uses it.
- **LU factorisation:** a way to split a table of numbers (a matrix) in two parts. Then you can solve linear equations fast.
- **Pivot:** the number that the LU method picks in each column. Row swaps are stored in a list of pivots.
- **Work space:** an array that you give to a function for its own use. The library never asks the system for memory.
- **Row-major:** a matrix stored row after row in one array.

## Set up and run

Add the library to your Rust program with `cargo add ricemath-ode`. You write the rule of change as a function. You pick a method table, the tolerances and a work space. Then you call a solver. The other pages show the same functions for each language.

## Solve a problem with an adaptive step

### solve

**In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

**Inputs:**

- `tableau`: the method table, for example `DOPRI5`. It must have an error estimate.
- `f`: your function. It writes the rate of change of the state into its last argument.
- `t0`, `t1`: start time and end time, in your unit of time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances. `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1.
- `work`: work space. At least `work_len(S, y.len())` values, where `S` is the number of stages of the tableau.

**Result:** The statistics of the run (`Stats`: accepted steps, rejected steps, calls of `f`). The state `y` holds the value at `t1`.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`).

**Method:** It makes adaptive Runge-Kutta steps with an embedded pair and checks the error of each step against the tolerance.

### solve_with

**In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

**Inputs:**

- `tableau`: the method table, for example `DOPRI5`. It must have an error estimate.
- `f`: your function. It writes the rate of change of the state into its last argument.
- `t0`, `t1`: start time and end time, in your unit of time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances. `rtol` and `atol` finite and at least 0, and not both 0. `first_step` finite and at least 0. `max_step` above 0. `max_steps` at least 1.
- `work`: work space. At least `work_len(S, y.len())` values, where `S` is the number of stages of the tableau.
- `observe`: your function. It gets each accepted step. When it returns true, the run stops.

**Result:** The statistics of the run. `y` holds the state at the end of the last accepted step.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). The tableau has no error estimate (`InvalidInput`, name `tableau`).

**Method:** It makes the same steps as `solve` and calls `observe` after each accepted step.

### work_len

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

**Method:** It computes each stage of the tableau, then adds the weighted stages to the state.

### error_norm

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

### initial_step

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

## Sample the path and measure it

### solve_dense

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

### solve_integral

**In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

**Inputs:**

- `tableau`, `f`, `options`, `work`: as for `solve`.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state. At least one value, all finite.
- `integral`: room for the areas. At least `y.len()` values. The function sets them to 0 first.

**Result:** The statistics of the run. `y` holds the state at `t1`. `integral` holds the areas.

**It fails when:** An input is not valid (`InvalidInput`), including an `integral` that is too short. The other failures are those of `solve`. When `t0` equals `t1`, the areas are 0 and `f` is not called.

**Method:** It adds the area of the cubic curve of each accepted step.

## Stop at an event

### solve_event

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

### solve_event_dir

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

## Fixed steps

### solve_fixed

**In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

**Inputs:**

- `tableau`: the method table. The error estimate is not used.
- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite.
- `steps`: the number of steps. At least 1.
- `y`: the state. At least one value, all finite.
- `work`: work space of at least `work_len(S, y.len())` values.

**Result:** The statistics of the run. `y` holds the state at `t1`.

**It fails when:** An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short.

**Method:** It takes `steps` steps of the size `(t1 - t0) / steps` with the table that you give.

### solve_fixed_richardson

**In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

**Inputs:**

- `tableau`: the method table. The error estimate is not used.
- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite.
- `steps`: the number of steps. At least 1.
- `y`: the state. At least one value, all finite.
- `err`: room for the error estimate. At least `y.len()` values.
- `work`: work space of at least `richardson_work_len(S, y.len())` values.

**Result:** The statistics of the run. `y` holds the improved state. `err` holds the estimate of the error.

**It fails when:** An input is not valid (`InvalidInput`): as for `solve_fixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short.

**Method:** It runs with `steps` and with `2 * steps` steps and uses the difference of the two results to estimate and remove the error.

### richardson_work_len

**In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

**Inputs:**

- `stages`: the number of stages of the tableau.
- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

**Method:** It adds the work space of one run to the room for the extra results.

## Stiff problems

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

### rosenbrock23_fd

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

### rosenbrock23_step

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

### rosenbrock23_work_len

**In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

**Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.

### rosenbrock23_fd_work_len

**In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

**Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.

### fd_jacobian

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

## Linear equations

### lu_factor

**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

**Inputs:**

- `a`: the matrix. It holds the two parts when the function returns, row by row, `n * n` values.
- `n`: the size of the matrix. It holds the two parts when the function returns. At least 1.
- `pivots`: room for `n` whole numbers.

**Result:** `Ok`. The matrix `a` and the `pivots` hold the factors.

**It fails when:** `n` is 0, or `a` or `pivots` is too short (`InvalidInput`). A column has no usable number (`SingularMatrix`, with the column).

**Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.

### lu_solve

**In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

**Inputs:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`. Each less than `n`.
- `b`: the right-hand side. At least `n` values. It holds the answer `x` when the function returns.

**Result:** The answer `x` in `b`.

**It fails when:** An input is not valid (`InvalidInput`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`SingularMatrix`).

**Method:** It applies the row swaps, then solves forward and then backward.

### lu_solve_transpose

**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

**Inputs:**

As for `lu_solve`.

**Result:** The answer `x` in `b`.

**It fails when:** As for `lu_solve`.

**Method:** It solves with the two parts in the reverse order and then undoes the row swaps.

### lu_det

**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

**Inputs:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`.

**Result:** The determinant.

**It fails when:** `n` is 0, the factors are too short or a pivot is not less than `n` (`InvalidInput`).

**Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

### matrix_norm1

**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

**Inputs:**

- `a`: the original matrix, before `lu_factor`, row by row, `n * n` values.
- `n`: the size of the original matrix, before `lu_factor`. At least 1.

**Result:** One number, the largest column sum.

**It fails when:** `n` is 0, or the storage is too short (`InvalidInput`).

**Method:** It adds the absolute values in each column and takes the largest sum.

### lu_rcond1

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

## Band matrices

### band_len

**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

**Inputs:**

- `n`: the size of the matrix.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.


**Result:** The number of values of the storage.

**It fails when:** It does not fail. A very large input can overflow the whole number.

**Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.

### band_lu_factor

**In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the matrix in band storage. At least `band_len(n, kl, ku)` values. It holds the factors when the function returns.
- `pivots`: room for `n` whole numbers.

**Result:** `Ok`. `ab` and `pivots` hold the factors.

**It fails when:** `n` is 0 or a storage is too short (`InvalidInput`). A pivot is 0 (`SingularMatrix`, with the column).

**Method:** It does Gaussian elimination with row swaps, inside the band.

### band_lu_solve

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

### band_lu_det

**In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the factors of `band_lu_factor`.
- `pivots`: the pivots of `band_lu_factor`.

**Result:** The determinant.

**It fails when:** `n` is 0, a storage is too short or a pivot is out of its band (`InvalidInput`).

**Method:** It multiplies the diagonal numbers and changes the sign for each row swap.


## Release notes

See [CHANGELOG.md](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md) for the list of changes in each release.

## Batch calls (Rust only)

### `error_norm_batch`

**In plain words:** Computes one error norm for each lane with the same result as a separate scalar call.

**Inputs:** Slices of error vectors, start states, end states, absolute tolerances and relative tolerances, plus an output slice. All outer lengths must equal the number of error vectors. Inner vectors follow `error_norm`.

**Result:** Each output lane has the bits of `error_norm` for that lane. An empty batch succeeds.

**It fails when:** An outer length differs. `BatchError` gives the argument name, expected length and found length. No output changes on this error. Invalid numerical inputs keep the scalar behavior.

**Method:** Scalar calls in groups of at most 64 lanes. No allocation.

### `hermite_batch`

**In plain words:** Samples one accepted step per lane with the same result as a separate scalar call.

**Inputs:** A slice of accepted steps, a slice of sample times and a slice of output slices. All outer lengths must equal the number of steps. Inner vectors follow `hermite`.

**Result:** Each output lane has the bits of `hermite` for that lane. Unwritten inner components stay unchanged. An empty batch succeeds.

**It fails when:** An outer length differs. `BatchError` gives the argument name, expected length and found length. No output changes on this error. Equal step times keep the scalar behavior.

**Method:** Scalar calls in groups of at most 64 lanes. No allocation.

### `batch_kernel`

**In plain words:** Tells you which implementation runs the batch calls.

**Inputs:** None.

**Result:** The string `scalar`.

**It fails when:** It cannot fail.

**Method:** Returns the implementation name.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
