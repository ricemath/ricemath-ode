# ricemath-ode

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ode/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ode/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ode/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ode/blob/main/vb/README.md)

## In plain words

This library follows something that changes with time, when you know only the rule for how fast it changes. You give the rule and the start value, and the library gives you the value at a later time.

**What you can do with it:**

- Find the <abbr title="the list of values that you follow through time, for example the position and the speed of a ball">state</abbr> of a system at a later time, with the step size chosen for you: [`solve`](#solve).
- Watch every accepted step, or stop a run early: [`solve_with`](#solve_with).
- Get a table of values at times that you choose, or read a value inside a step: [`solve_dense`](#solve_dense), [`hermite`](#hermite).
- Add up a total over time, such as the total amount that flowed: [`solve_integral`](#solve_integral).
- Stop when a value crosses zero, for example when a ball hits the floor: [`solve_event`](#solve_event), [`solve_event_dir`](#solve_event_dir).
- Run a fixed number of equal steps, with or without an error estimate: [`solve_fixed`](#solve_fixed), [`solve_fixed_richardson`](#solve_fixed_richardson).
- Solve a [stiff](https://en.wikipedia.org/wiki/Stiff_equation) problem, one with very fast and very slow changes together: [`rosenbrock23`](#rosenbrock23), [`rosenbrock23_fd`](#rosenbrock23_fd).
- Solve linear equations and find a [determinant](https://en.wikipedia.org/wiki/Determinant), for a full matrix or for a [band matrix](https://en.wikipedia.org/wiki/Band_matrix): [`lu_factor`](#lu_factor), [`lu_solve`](#lu_solve), [`band_lu_factor`](#band_lu_factor).

**Who uses it:**

- Mechanical engineers, to follow a mass on a spring or to find when a falling ball reaches the floor.
- Pharmacologists, to follow how the amount of a drug in the body changes with time.
- Chemists and chemical engineers, to follow reactions where some parts are fast and some are slow. These are [stiff](https://en.wikipedia.org/wiki/Stiff_equation) problems.
- Electrical engineers, to simulate circuits that have fast and slow parts.
- Programmers of small devices. The library uses no heap memory and works in <abbr title="a Rust mode for small devices that have no operating system">no_std</abbr> mode.

**Main topics:**

- [Ordinary differential equation](https://en.wikipedia.org/wiki/Ordinary_differential_equation): a rule that gives the rate of change of a value from the time and the value itself.
- [Initial value problem](https://en.wikipedia.org/wiki/Initial_value_problem): the rule plus the start value. Every solver here solves this problem.
- [Runge–Kutta methods](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods): the family of step methods. The ready [tableau](https://en.wikipedia.org/wiki/Butcher_tableau)s include [Dormand–Prince](https://en.wikipedia.org/wiki/Dormand%E2%80%93Prince_method) (`DOPRI5`), [Runge–Kutta–Fehlberg](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta%E2%80%93Fehlberg_method) (`RKF45`), [Bogacki–Shampine](https://en.wikipedia.org/wiki/Bogacki%E2%80%93Shampine_method) (`BS23`) and [Cash–Karp](https://en.wikipedia.org/wiki/Cash%E2%80%93Karp_method) (`CASH_KARP`). `RK4` and others are for fixed steps.
- [Adaptive step size](https://en.wikipedia.org/wiki/Adaptive_step_size): the solver makes steps that are small where the answer changes fast and large where it is smooth, to keep the error inside your <abbr title="the size of error that you accept in the answer">tolerance</abbr>.
- [Cubic Hermite spline](https://en.wikipedia.org/wiki/Cubic_Hermite_spline): a cubic curve that gives values between the steps.
- [Root-finding algorithm](https://en.wikipedia.org/wiki/Root-finding_algorithm): finding the <abbr title="a moment when a value that you choose changes sign, for example the height of a ball when it reaches the floor">event</abbr> time with [bisection](https://en.wikipedia.org/wiki/Bisection_method).
- [Stiff equation](https://en.wikipedia.org/wiki/Stiff_equation) and [Rosenbrock methods](https://en.wikipedia.org/wiki/Rosenbrock_methods): the way to solve problems that make ordinary methods take tiny steps.
- [LU decomposition](https://en.wikipedia.org/wiki/LU_decomposition) and [band matrices](https://en.wikipedia.org/wiki/Band_matrix): the linear algebra that the stiff solver needs. You can also use it alone.
- [Richardson extrapolation](https://en.wikipedia.org/wiki/Richardson_extrapolation): a way to estimate the error of a fixed-step run by comparing two runs.
- [Condition number](https://en.wikipedia.org/wiki/Condition_number): a number that tells how much errors in the data grow in the answer.

**A small example.** The rule `y' = -y` with `y(0) = 1` has the exact answer `y(t) = e^(-t)`. This code asks for `y(1)` with `BS23`. The doc test checks that the result is within `1e-8` of `e^(-1)`, which is 0.3679:

```rust
use ricemath_ode::{BS23, Options, solve, work_len};
let mut y = [1.0_f64];                       // the start value y(0) = 1
let mut work = [0.0; work_len(4, 1)];        // room for the solver's own use
let mut options = Options::default();
options.rtol = 1e-8;
options.atol = 1e-10;
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];   // the rule y' = -y
solve(&BS23, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
assert!((y[0] - (-1.0_f64).exp()).abs() < 1e-8);
```

With the same rule, the event function `g = y - 0.5` and the call `solve_event` over 0 to 2, the library finds the event at a time within `1e-6` of `ln 2 = 0.6931`. The state there is within `1e-6` of 0.5.

![The solver makes small steps where the curve changes fast and large steps where it is flat. Each dot is an accepted step with its slope.](../images/ode-adaptive-steps.svg)

## Words to know

- **[Differential equation](https://en.wikipedia.org/wiki/Ordinary_differential_equation):** a rule that tells how fast a value changes at each moment.
- **[Initial value problem](https://en.wikipedia.org/wiki/Initial_value_problem):** a differential equation together with the value at the start time.
- **State:** the list of values that you follow, for example the position and the speed of a ball.
- **Right-hand side:** the function `f` that you write. It gives the rate of change of the state at time `t`.
- **Solver:** a function that follows the state from a start time to an end time.
- **Step:** one small move forward in time. A solver makes many steps.
- **Step size:** the length of one step in time. Small steps give a better answer but take more work.
- **Tolerance:** the error that you accept. `rtol` is the relative part. `atol` is the absolute part, in the unit of the state.
- **[Adaptive step size](https://en.wikipedia.org/wiki/Adaptive_step_size):** the solver changes the step size by itself to keep the error inside the tolerance. Such a solver is called adaptive.
- **[Tableau](https://en.wikipedia.org/wiki/Butcher_tableau):** a table of numbers that defines one Runge-Kutta method. The library has ready tables, for example `DOPRI5`, `RKF45`, `BS23` and `RK4`.
- **[Runge–Kutta methods](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods):** a common way to make steps. It calls `f` a few times for each step. Each call is a stage.
- **[Order](https://en.wikipedia.org/wiki/Order_of_accuracy):** a method of order `p` has an error that shrinks like `h^p` when the step size `h` shrinks. A higher order gives a better answer for the same step.
- **Embedded pair:** a Runge-Kutta method that also gives an estimate of the error of each step. It computes two answers of different order and compares them.
- **Dense output:** values of the state at times between the steps. This library gets them from a [cubic Hermite curve](https://en.wikipedia.org/wiki/Cubic_Hermite_spline).
- **[Event](https://en.wikipedia.org/wiki/Zero_crossing):** a moment when a value `g` that you choose changes sign, for example when a ball touches the floor.
- **[Stiff equation](https://en.wikipedia.org/wiki/Stiff_equation):** a problem with some very fast changes and some slow ones. An ordinary solver needs tiny steps for it. A stiff solver does not.
- **[Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant):** the table of rates of change of `f` with respect to each value of the state. A stiff solver uses it.
- **[Finite difference](https://en.wikipedia.org/wiki/Finite_difference):** an estimate of a rate of change from the change of a function over a small distance.
- **[LU decomposition](https://en.wikipedia.org/wiki/LU_decomposition):** a way to split a table of numbers (a matrix) in two triangular parts. Then you can solve linear equations fast.
- **[Pivot](https://en.wikipedia.org/wiki/Pivot_element):** the number that the LU method picks in each column. Row swaps are stored in a list of pivots.
- **[Determinant](https://en.wikipedia.org/wiki/Determinant):** a number that tells if a matrix can be inverted. It is 0 only when it cannot.
- **[Condition number](https://en.wikipedia.org/wiki/Condition_number):** a number that tells how much errors in the data of a linear system grow in the answer. The reciprocal is near 0 for a matrix that is almost singular.
- **[band matrices](https://en.wikipedia.org/wiki/Band_matrix):** a matrix with numbers only near the main diagonal. It needs much less storage.
- **[Richardson extrapolation](https://en.wikipedia.org/wiki/Richardson_extrapolation):** a way to improve a result and to estimate its error by combining runs with two step sizes.
- **Work space:** an array that you give to a function for its own use. The library never asks the system for memory.
- **[Row-major](https://en.wikipedia.org/wiki/Row-_and_column-major_order):** a matrix stored row after row in one array.

## How the parts fit together

![A map of the calls: what you give, the ordinary and the stiff solvers, the steps and the linear algebra inside, and what you get.](../images/ode-call-map.svg)

- **Set up.** Write the rule `f`. Pick a method table, for example `DOPRI5` (order 5), `BS23` (order 3) or `RK4` (fixed steps). Set the tolerances in `Options`. Size the work space with [`work_len`](#work_len).
- **Ordinary problem, adaptive step.** Call [`solve`](#solve) for the last state. Call [`solve_with`](#solve_with) to see each step, [`solve_dense`](#solve_dense) for values at chosen times, [`solve_integral`](#solve_integral) for areas, and [`solve_event`](#solve_event) or [`solve_event_dir`](#solve_event_dir) to stop at an event.
- **Inside an adaptive run.** [`initial_step`](#initial_step) picks the first step. [`step`](#step) makes each step. [`error_norm`](#error_norm) decides if the step is good. [`hermite`](#hermite) gives values between the steps. You call these yourself only in a custom loop.
- **Fixed steps.** [`solve_fixed`](#solve_fixed) uses a number of steps that you choose. [`solve_fixed_richardson`](#solve_fixed_richardson) adds an error estimate. Size its work space with [`richardson_work_len`](#richardson_work_len).
- **Stiff problem.** Use [`rosenbrock23`](#rosenbrock23) when you can write the Jacobian, or [`rosenbrock23_fd`](#rosenbrock23_fd) when you cannot. [`rosenbrock23_step`](#rosenbrock23_step) makes one step. [`fd_jacobian`](#fd_jacobian), [`lu_factor`](#lu_factor) and [`lu_solve`](#lu_solve) work inside. Size the work space with [`rosenbrock23_work_len`](#rosenbrock23_work_len) or [`rosenbrock23_fd_work_len`](#rosenbrock23_fd_work_len).
- **Linear equations on their own.** [`lu_factor`](#lu_factor) comes first. Then call [`lu_solve`](#lu_solve), [`lu_solve_transpose`](#lu_solve_transpose) or [`lu_det`](#lu_det). To check the matrix, call [`matrix_norm1`](#matrix_norm1) before the factoring and [`lu_rcond1`](#lu_rcond1) after it. For a band matrix, size the storage with [`band_len`](#band_len) and use [`band_lu_factor`](#band_lu_factor), [`band_lu_solve`](#band_lu_solve) and [`band_lu_det`](#band_lu_det).
- **Many at once.** [`error_norm_batch`](#error_norm_batch) and [`hermite_batch`](#hermite_batch) repeat [`error_norm`](#error_norm) and [`hermite`](#hermite) for many lanes. [`batch_kernel`](#batch_kernel) names the implementation.
- **Which one first?** Try [`solve`](#solve). If it needs tiny steps or fails, the problem is probably stiff: use [`rosenbrock23`](#rosenbrock23).

Each function takes `f32` or `f64` through its state type. The list `docs/number-forms.tsv` shows which forms each function has. Exact integers and ratios go through the `ExactNumber` trait: an integer that `f64` cannot hold, such as `9_007_199_254_740_993_i64`, gives `None` from `to_f64()`, and so does a ratio with the denominator 0. A `Fraction` result is exact, and its `f64` is one rounding of it, so `(1, 3).to_f64()` gives `Some(0.3333333333333333)`.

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

**Sources:** `solve`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** The answer is close to the true one, but not exact: its error stays within a small multiple of `atol + rtol * |y|`. In each step the method computes two answers of different order. The gap between them estimates the error of the step, and [`error_norm`](#error_norm) turns that gap into one number. The step is accepted when that number is at most 1, and a bad step is tried again with a smaller one. The method is an embedded [Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) with [adaptive step size](https://en.wikipedia.org/wiki/Adaptive_step_size). Use `f64` for tolerances below about `1e-5`.

**How it fits:** Call [`work_len`](#work_len) first to size `work`. Use [`solve_with`](#solve_with) to see each step, [`solve_dense`](#solve_dense) for values at chosen times, [`solve_event`](#solve_event) to stop at an event and [`solve_fixed`](#solve_fixed) for a fixed number of steps. For a [stiff](https://en.wikipedia.org/wiki/Stiff_equation) problem use [`rosenbrock23`](#rosenbrock23).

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

**Sources:** `solve_with`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** `observe` gets one `Accepted` value for each accepted step. It holds the times `t0` and `t1`, the states `y0` and `y1`, and the rates of change `f0` and `f1` at both ends. When `observe` returns true, the run stops and `y` holds the state at the end of that step. The step rule is the one of [`solve`](#solve): the error norm must be at most 1 and the new state must be finite. Copy what you need inside `observe`, because the slices are not valid after it returns. The method is an embedded [Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods).

**How it fits:** [`solve`](#solve) is this function with an observer that never stops the run. Use [`hermite`](#hermite) inside `observe` to read values between the two ends of a step. [`solve_dense`](#solve_dense), [`solve_integral`](#solve_integral) and [`solve_event`](#solve_event) are built on this function.

### work_len

**In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

**Inputs:**

- `stages`: the number of stages of the tableau. A whole number.
- `n`: the number of values in the state. A whole number.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

**Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.

**Sources:** `work_len`: its own method section; complete. See [sources](bibliography.md).

**More detail:** A solver keeps its stages and two more arrays, each as long as the state. So the length is `(stages + 2) * n`. For `BS23` (4 stages) and a state of 2 values it is 12. When the product does not fit in a whole number, the function gives the largest whole number instead of wrapping around.

**How it fits:** Call it before [`solve`](#solve), [`solve_with`](#solve_with) and [`solve_fixed`](#solve_fixed). Other functions have their own size rules: [`richardson_work_len`](#richardson_work_len), [`rosenbrock23_work_len`](#rosenbrock23_work_len) and [`rosenbrock23_fd_work_len`](#rosenbrock23_fd_work_len).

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

**Sources:** `step`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** A [Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) step computes several slopes of `y`, called stages, at points inside the step. The first stage is `f(t, y)`, which you must put in `k` before the call. The new state is `y + h * (b_1 k_1 + b_2 k_2 + ...)`, where the weights `b_j` come from the [tableau](https://en.wikipedia.org/wiki/Butcher_tableau). The error estimate uses a second set of weights `e_j` in the same way. It is zero for a table without an error estimate, such as `RK4`. The function calls `f` `S - 1` times and never accepts or rejects the step.

**How it fits:** [`solve`](#solve) and [`solve_fixed`](#solve_fixed) call it in a loop. Use [`error_norm`](#error_norm) to judge its `err` result. For a [stiff](https://en.wikipedia.org/wiki/Stiff_equation) problem use [`rosenbrock23_step`](#rosenbrock23_step) instead.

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

**Sources:** `error_norm`: hairer_ode1; complete. See [sources](bibliography.md).

**More detail:** The result is `sqrt(sum_i (err_i / sc_i)^2 / n)` with the scale `sc_i = atol + rtol * max(|y0_i|, |y1_i|)`. That is the [root mean square](https://en.wikipedia.org/wiki/Root_mean_square) of the errors, each divided by the error that you accept for that value. `atol` has the unit of the state. `rtol` has no unit. An empty `err` gives 0. A ratio above about `1e154` (for `f64`) gives infinity, and a solver rejects that step.

**How it fits:** [`solve_with`](#solve_with) calls it after each step. [`initial_step`](#initial_step) scales its values in the same way. The tolerances come from `Options`. Use [`error_norm_batch`](#error_norm_batch) for many steps at once.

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

**Sources:** `initial_step`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** A first step that is too large wastes a rejected step, and one that is too small wastes work. The rule looks at the size of the state and of its rate of change, and it uses a small test step scaled by the tolerances. The size is always positive, and the direction of the step is the sign of `t1 - t0`. The function calls `f` once. It is the usual start rule for embedded [Runge–Kutta methods](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods).

**How it fits:** [`solve`](#solve) and [`solve_with`](#solve_with) call it when `first_step` is 0. Use it with [`step`](#step) and [`error_norm`](#error_norm) when you write your own loop.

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

**Sources:** `solve_dense`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** The solver chooses its own steps by the error rule, not by your times. This function then fills each output time from the [cubic Hermite curve](https://en.wikipedia.org/wiki/Cubic_Hermite_spline) of the step that holds that time. That curve has local error of order `h^4`, one order below a fifth-order pair. So the values between steps are less exact than the values at the ends of steps. An output time equal to `t0` gets the start state exactly. A time may repeat, but the times must not turn back.

**How it fits:** It is built on [`solve_with`](#solve_with) and [`hermite`](#hermite). Use [`solve`](#solve) when you need only the last state. Use [`solve_event`](#solve_event) to stop at an event and [`solve_integral`](#solve_integral) for the area under the curve.

### hermite

**In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

**Inputs:**

- `step`: the accepted step, from `solve_with`. It holds the times, the states and the rates of change at both ends.
- `t`: the time to read, in your unit of time. It should lie inside the step.
- `out`: room for the state. It gets the smaller of `out.len()` and the state size.

**Result:** The state at `t` in `out`.

**It fails when:** It does not return an error. A time outside the step gives a guess that gets worse far from the step. A step of zero length gives values that are not numbers.

**Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.

**Sources:** `hermite`: hairer_ode1; complete. See [sources](bibliography.md).

**More detail:** The cubic matches the state and the rate of change at both ends of the step. With `h = t1 - t0` and `th = (t - t0) / h`, `th = 0` gives `y0` and `th = 1` gives `y1`, exactly. The local error is of order `h^4`. For `y = t^3` on `[0, 1]` (`y0 = 0`, `y1 = 1`, `f0 = 0`, `f1 = 3`) the cubic is exact, and at `t = 0.5` it gives 0.125. A time outside the step extrapolates, and the error grows fast.

**How it fits:** [`solve_with`](#solve_with) gives you the accepted steps. [`solve_dense`](#solve_dense), [`solve_integral`](#solve_integral) and [`solve_event`](#solve_event) use this function inside. [`hermite_batch`](#hermite_batch) does the same for many steps at once.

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

**Sources:** `solve_integral`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** The area comes from the same run as the state, with no extra calls of `f`. For each accepted step the function adds `h*(y0+y1)/2 + h*h*(f0-f1)/12`. This is the exact area under the [cubic Hermite curve](https://en.wikipedia.org/wiki/Cubic_Hermite_spline) of the step. For `y' = 3 t^2` and `y(0) = 0` the state is `y = t^3`, and its area over 0 to 2 is `t^4 / 4 = 4`. The doc test checks this to `1e-4`. When `t0` equals `t1`, the areas are 0 and `f` is not called.

**How it fits:** It makes the same steps as [`solve_dense`](#solve_dense). Use [`solve`](#solve) when you need only the state. [`solve_with`](#solve_with) shows the steps that it adds up.

## Stop at an event

![One accepted step with its cubic curve. The event function g changes sign inside the step, and the library halves the step until it finds the time where g is zero.](../images/ode-cubic-event.svg)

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

**Sources:** `solve_event`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** The event function `g(t, y)` is a number that you design, such as the height of the ball. The solver checks `g` at both ends of each accepted step. When the sign differs, it cuts the step in half again and again, on the [cubic Hermite curve](https://en.wikipedia.org/wiki/Cubic_Hermite_spline), at most 200 times. The event time is the left end of the last small piece, so its accuracy is that of the cubic. A zero of `g` at `t0` is not an event. A `g` that only touches zero without a sign change is not found.

**How it fits:** Use [`solve_event_dir`](#solve_event_dir) to catch only a rising or only a falling crossing. Use [`solve`](#solve) when there is no stop condition and [`solve_dense`](#solve_dense) for output at set times. The work space needs `n` more values than for [`solve`](#solve).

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

**Sources:** `solve_event_dir`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** Direction 1 accepts only a rising crossing: `g` goes from below 0 to 0 or more. Direction -1 accepts only a falling crossing: `g` goes from above 0 to 0 or less. Direction 0 gives the result of [`solve_event`](#solve_event). The direction follows the order of integration. In a backward run, a rising crossing is one that rises while the time falls. Any other direction value fails before any other check.

**How it fits:** It is [`solve_event`](#solve_event) with a filter. Build `event_options` with `EventOptions::new` and `EventOptions::with_direction`. [`solve_with`](#solve_with) gives the observer form.

## Order 8 with DOP853

These functions use the method DOP853: a Runge-Kutta method of order 8 with an error estimate that combines an order 5 and an order 3 method, and a dense output of order 7. They are new functions in the module `ricemath_ode::dop853`; the functions above are unchanged. Use them for smooth problems at strict tolerances (relative `1e-8` to `1e-13`).

**Other languages:** R, Perl, MATLAB and Octave, Java and C# have all eight (R: `ode_dop853_solve` and the others; Perl and MATLAB: `dop853_solve` and the others; Java: `dop853Solve`; C#: `Dop853Solve`), see their pages; R has no separate `work_len` because it makes the work space. Fortran has all eight calls, including `ode_dop853_work_len`, `ode_dop853_solve_dense` and `ode_dop853_solve_event` (see the Fortran page); COBOL calls `rm_ode_dop853_solve`, `_solve_dense`, `_step`, `_error_norm`, `_dense_prepare`, `_dense_eval` and `_solve_event` (event only with the invalid-input path, because a COBOL program cannot return a double). Go has all eight functions (`Dop853Solve` and the others, see the Go page). JavaScript and WebAssembly have all eight (`dop853Solve` and the others, see the JavaScript page). The Excel add-in has `DOP853_WORK_LEN`, `DOP853_ERROR_NORM` and `DOP853_DENSE_EVAL`; a cell cannot give the callback that the other five need, so they are named on the Excel page with this reason.

### dop853_solve

**In plain words:** Gives you the state of your system at a later time, like `solve`, but with the eighth-order method. Use it when you need many correct digits of a smooth problem.

**Inputs:**

- `f`: your function. It writes the rate of change of the state into its last argument.
- `t0`, `t1`: start time and end time, in your unit of time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances, as for `solve`.
- `work`: work space. At least `dop853_work_len(y.len())` values.

**Result:** The statistics of the run. The state `y` holds the value at `t1`.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`).

**Method:** It makes adaptive steps of DOP853. The error of a step is `e5 / sqrt((e5 + 0.01 * e3) * n)`, where `e5` and `e3` are the scaled squared sizes of the two error estimates and `n` is the number of values.

**Sources:** `dop853_solve`: hairer_ode1, scipy_dop853_coefficients; not complete yet (source not read: scipy_dop853_coefficients, hairer_ode1). See [sources](bibliography.md).

**More detail:** The answer stays within a small multiple of `atol + rtol * |y|`. The step rule is the one of `solve` with the exponent `-1/8`. It makes 12 calls of `f` for each step.

**How it fits:** Size `work` with [`dop853_work_len`](#dop853_work_len). Use [`dop853_solve_dense`](#dop853_solve_dense) for values at chosen times and [`dop853_solve_event`](#dop853_solve_event) to stop at an event. For a loose tolerance use [`solve`](#solve) with `DOPRI5`.

**Example:**

```rust
use ricemath_ode::Options;
use ricemath_ode::dop853::{dop853_solve, dop853_work_len};
let mut y = [1.0_f64];
let mut work = [0.0; dop853_work_len(1)];
let mut options = Options::default();
options.rtol = 1e-12;
options.atol = 1e-14;
dop853_solve(|_t, y, dy| dy[0] = -y[0], 0.0, 1.0, &mut y, &options, &mut work).unwrap();
assert!((y[0] - (-1.0_f64).exp()).abs() < 1e-10);
```

### dop853_work_len

**In plain words:** Tells you how much work space the DOP853 functions need.

**Inputs:**

- `n`: the number of values of the state.

**Result:** `26 * n` values.

**It fails when:** It does not fail.

**Method:** 16 stages, the new state, two error vectors and 7 vectors of the dense output, each of `n` values.

**Sources:** `dop853_work_len`: its own method section; complete. See [sources](bibliography.md).

**More detail:** The event function needs the value for `n + 1`.

**How it fits:** Give a slice of this length as `work` to [`dop853_solve`](#dop853_solve).

**Example:**

```rust
use ricemath_ode::dop853::dop853_work_len;
assert_eq!(dop853_work_len(2), 52);
```

### dop853_solve_dense

**In plain words:** Gives you the state at the times that you choose, with the dense output of order 7 of DOP853.

**Inputs:**

- `f`, `options`, `work`: as for `dop853_solve`.
- `t0`: the start time. Finite.
- `y`: the start state. It holds the state at the last output time at the end.
- `t_out`: the output times. Not empty, all finite, and in one direction from `t0`.
- `y_out`: room for the results. At least `y.len() * t_out.len()` values.

**Result:** The statistics of the run. `y_out` holds the state at each output time.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input), or for the reasons of `dop853_solve`.

**Method:** It runs `dop853_solve` and fills each output time from the polynomial of order 7 over the step that holds it.

**Sources:** `dop853_solve_dense`: hairer_ode1, scipy_dop853_coefficients; not complete yet (source not read: scipy_dop853_coefficients, hairer_ode1). See [sources](bibliography.md).

**More detail:** A step that holds an output time costs 3 more calls of `f`. A step with no output time costs none.

**How it fits:** Use [`dop853_solve`](#dop853_solve) when you need only the last state, and [`solve_dense`](#solve_dense) for the cubic curve of the other methods.

**Example:**

```rust
use ricemath_ode::Options;
use ricemath_ode::dop853::{dop853_solve_dense, dop853_work_len};
let mut y = [1.0_f64];
let t_out = [0.5, 1.0];
let mut y_out = [0.0; 2];
let mut work = [0.0; dop853_work_len(1)];
let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
dop853_solve_dense(f, 0.0, &mut y, &t_out, &mut y_out, &Options::default(), &mut work).unwrap();
assert!((y_out[0] - (-0.5_f64).exp()).abs() < 1e-5);
```

### dop853_solve_event

**In plain words:** Runs the system until a function of the state changes sign, and tells you when.

**Inputs:**

- `f`, `t0`, `t1`, `y`, `options`: as for `dop853_solve`.
- `g`: the event function `g(t, y)`. Only its sign matters.
- `work`: at least `dop853_work_len(y.len() + 1)` values.

**Result:** `found`, the event time `t` and the statistics. `y` holds the state at the event, or at `t1` when there is none.

**It fails when:** An input is not valid (`InvalidInput`), or for the reasons of `dop853_solve`.

**Method:** It checks the sign of `g` at the ends of each accepted step and bisects on the dense output of order 7.

**Sources:** `dop853_solve_event`: hairer_ode1, scipy_dop853_coefficients; not complete yet (source not read: scipy_dop853_coefficients, hairer_ode1). See [sources](bibliography.md).

**More detail:** Two sign changes inside one step can be missed. Use a smaller `max_step`.

**How it fits:** [`solve_event`](#solve_event) does the same for the other methods.

**Example:**

```rust
use ricemath_ode::Options;
use ricemath_ode::dop853::{dop853_solve_event, dop853_work_len};
let mut y = [0.0_f64];
let mut work = [0.0; dop853_work_len(2)];
let ev = dop853_solve_event(
    |_t, _y, dy| dy[0] = 1.0,
    |_t, y| y[0] - 0.5,
    0.0, 2.0, &mut y, &Options::default(), &mut work,
).unwrap();
assert!(ev.found && (ev.t - 0.5).abs() < 1e-12);
```

### dop853_step

**In plain words:** Makes one step of DOP853 and gives the two error estimates. Use it to write your own loop.

**Inputs:**

- `f`: your function.
- `t`, `h`: the time and the step size, in your unit of time. Both finite. A negative `h` steps back.
- `y`: the state at `t`. At least one value.
- `k`: stage memory, at least `13 * y.len()` values. The first `y.len()` values hold `f(t, y)` when you call.
- `y_new`, `err5`, `err3`: room for the new state and the two error vectors, at least `y.len()` values each.

**Result:** `y_new` holds the state at `t + h` (order 8). `k` ends with the stage `f(t + h, y_new)`, the first stage of the next step.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input).

**Method:** 12 stages, then the weights of the method, and the two error vectors from the 13 stages.

**Sources:** `dop853_step`: hairer_ode1, scipy_dop853_coefficients; not complete yet (source not read: scipy_dop853_coefficients, hairer_ode1). See [sources](bibliography.md).

**More detail:** It does not accept or reject the step. Use [`dop853_error_norm`](#dop853_error_norm).

**How it fits:** [`dop853_solve`](#dop853_solve) is a loop of this function.

**Example:**

```rust
use ricemath_ode::dop853::dop853_step;
let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut k = [0.0; 13];
k[0] = -1.0;
let (mut y_new, mut e5, mut e3) = ([0.0], [0.0], [0.0]);
dop853_step(&mut f, 0.0, 0.1, &[1.0], &mut k, &mut y_new, &mut e5, &mut e3).unwrap();
assert!((y_new[0] - (-0.1_f64).exp()).abs() < 1e-14);
```

### dop853_error_norm

**In plain words:** Turns the two error vectors of a DOP853 step into one number. A step is good when the number is at most 1.

**Inputs:**

- `err5`, `err3`: the error vectors of `dop853_step`.
- `y0`, `y1`: the state before and after the step.
- `atol`, `rtol`: the tolerances. Finite and at least 0.

**Result:** `e5 / sqrt((e5 + 0.01 * e3) * n)`, with the scaled squared sizes `e5` and `e3`. Zero for an empty vector or two zero estimates.

**It fails when:** It does not fail.

**Method:** The scale of value `i` is `atol + rtol * max(|y0_i|, |y1_i|)`.

**Sources:** `dop853_error_norm`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** This is the rule that makes the error of the two estimates behave like an estimate of order 8 for the step size.

**How it fits:** Use it with [`dop853_step`](#dop853_step).

**Example:**

```rust
use ricemath_ode::dop853::dop853_error_norm;
let n = dop853_error_norm(&[1e-9], &[1e-9], &[1.0], &[1.0], 1e-6, 1e-6);
assert!(n > 0.0 && n < 1.0);
```

### dop853_dense_prepare

**In plain words:** Prepares the curve inside one DOP853 step, so you can ask for values between the two ends of the step.

**Inputs:**

- `f`, `t`, `h`, `y`: as for `dop853_step`.
- `y_new`: the new state from `dop853_step`.
- `k`: stage memory, at least `16 * y.len()` values; the first 13 stages come from `dop853_step`.
- `rc`: room for the curve, at least `7 * y.len()` values.

**Result:** `rc` holds the curve. It makes 3 calls of `f`.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input).

**Method:** It computes 3 more stages and combines the 16 stages with the weights of the dense output.

**Sources:** `dop853_dense_prepare`: hairer_ode1, scipy_dop853_coefficients; not complete yet (source not read: scipy_dop853_coefficients, hairer_ode1). See [sources](bibliography.md).

**More detail:** Make it only when you need values inside the step.

**How it fits:** Read values with [`dop853_dense_eval`](#dop853_dense_eval).

**Example:**

```rust
use ricemath_ode::dop853::{dop853_dense_eval, dop853_dense_prepare, dop853_step};
let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut k = [0.0; 16];
k[0] = -1.0;
let (mut y_new, mut e5, mut e3) = ([0.0], [0.0], [0.0]);
dop853_step(&mut f, 0.0, 0.2, &[1.0], &mut k, &mut y_new, &mut e5, &mut e3).unwrap();
let mut rc = [0.0; 7];
dop853_dense_prepare(&mut f, 0.0, 0.2, &[1.0], &y_new, &mut k, &mut rc).unwrap();
let mut out = [0.0];
dop853_dense_eval(0.0, 0.2, &[1.0], &rc, 0.1, &mut out);
assert!((out[0] - (-0.1_f64).exp()).abs() < 1e-10);
```

### dop853_dense_eval

**In plain words:** Gives the state at a time inside a step, from the curve of `dop853_dense_prepare`.

**Inputs:**

- `t0`, `h`: the start time and the size of the step.
- `y0`: the state at `t0`.
- `rc`: the curve from `dop853_dense_prepare`.
- `t`: the time, between `t0` and `t0 + h`.
- `out`: room for `y0.len()` values.

**Result:** `out` holds the state at `t`. It makes no call of `f`.

**It fails when:** It does not fail. Outside the step the curve extrapolates and the error grows fast.

**Method:** A polynomial of degree 8 in `theta = (t - t0) / h`.

**Sources:** `dop853_dense_eval`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** The error inside a step is of order 8 in the step size (the dense output has order 7).

**How it fits:** See the example of [`dop853_dense_prepare`](#dop853_dense_prepare).

**Example:**

```rust
use ricemath_ode::dop853::dop853_dense_eval;
let mut out = [0.0];
dop853_dense_eval(0.0, 1.0, &[2.0], &[0.0; 7], 0.5, &mut out);
assert_eq!(out[0], 2.0);
```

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

**Sources:** `solve_fixed`: hairer_ode1, kutta1901; not complete yet (source not read: hairer_ode1, kutta1901). See [sources](bibliography.md).

**More detail:** Every step has the size `h = (t1 - t0) / steps`. In each step the state moves by `h` times a weighted sum of the stages of the table. There is no error control: double `steps` and compare to check the result. The count of calls of `f` is exactly `steps * S`. Pick the table that you want, for example `RK4`, `EULER` ([Euler method](https://en.wikipedia.org/wiki/Euler_method)), `MIDPOINT` ([midpoint method](https://en.wikipedia.org/wiki/Midpoint_method)) or `HEUN` ([Heun's method](https://en.wikipedia.org/wiki/Heun%27s_method)).

**How it fits:** [`solve`](#solve) chooses the step size from a tolerance instead. [`step`](#step) makes one such step. [`solve_fixed_richardson`](#solve_fixed_richardson) adds an error estimate to this function. Size `work` with [`work_len`](#work_len).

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

**Sources:** `solve_fixed_richardson`: hairer_ode1; not complete yet (source not read: hairer_ode1). See [sources](bibliography.md).

**More detail:** The function runs `steps` steps and then `2 * steps` steps. With `p` the order of the table and `d = 2^p - 1`, the error estimate is `err = (y2 - y1) / d`. The improved state is `y = y2 + err`, which has one order more. `err` estimates the error of `y2`. The cost is three times the calls of `f` of [`solve_fixed`](#solve_fixed) with `steps` steps. With `f32` the estimate cannot fall below the `f32` rounding level.

**How it fits:** Size `work` with [`richardson_work_len`](#richardson_work_len). Use [`solve_fixed`](#solve_fixed) when you do not need the error estimate. [`solve`](#solve) gives error control by tolerance instead.

### richardson_work_len

**In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

**Inputs:**

- `stages`: the number of stages of the tableau.
- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

**Method:** It adds the work space of one run to the room for the extra results.

**Sources:** `richardson_work_len`: its own method section; complete. See [sources](bibliography.md).

**More detail:** The length is `work_len(stages, n) + 2 n`. The extra `2 n` values hold copies of the start state and of the result of the first run. When the result does not fit in a whole number, it saturates at the largest whole number.

**How it fits:** Call it before [`solve_fixed_richardson`](#solve_fixed_richardson). [`work_len`](#work_len) gives the size for the other solvers.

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

**Sources:** `rosenbrock23`: shampine1997; not complete yet (source not read: shampine1997). See [sources](bibliography.md).

**More detail:** On a [stiff](https://en.wikipedia.org/wiki/Stiff_equation) problem an ordinary solver must take tiny steps to stay stable, even when the answer is smooth. A [Rosenbrock method](https://en.wikipedia.org/wiki/Rosenbrock_methods) solves a linear system in each step, with the [Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant), and so takes much larger steps. This one is of order 2 with an order 3 error estimate. Each attempt factors one matrix with [LU factorisation](https://en.wikipedia.org/wiki/LU_decomposition). The step size rule is that of [`solve`](#solve) with order 2, so a tight `rtol` costs many steps. The run fails when the step falls below `16 * EPSILON * |t|`.

**How it fits:** Use [`rosenbrock23_fd`](#rosenbrock23_fd) when you cannot write the Jacobian. Use [`solve`](#solve) first for problems that are not stiff, because it is cheaper per step. [`rosenbrock23_step`](#rosenbrock23_step) makes one step. [`lu_factor`](#lu_factor) and [`lu_solve`](#lu_solve) do the linear algebra inside.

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

**Sources:** `rosenbrock23_fd`: shampine1997; not complete yet (source not read: shampine1997). See [sources](bibliography.md).

**More detail:** In each attempt the library builds the [Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant) with [`fd_jacobian`](#fd_jacobian), from `n + 1` calls of `f`. These calls count in `Stats.evaluations`. The [finite difference](https://en.wikipedia.org/wiki/Finite_difference) has a relative error near `sqrt(EPSILON)`. The steps, the step size rule and the errors are those of [`rosenbrock23`](#rosenbrock23).

**How it fits:** It is [`rosenbrock23`](#rosenbrock23) without the Jacobian function. Size `work` with [`rosenbrock23_fd_work_len`](#rosenbrock23_fd_work_len). Write `jac` and use [`rosenbrock23`](#rosenbrock23) when you want a more exact Jacobian and fewer calls of `f`.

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

**Sources:** `rosenbrock23_step`: shampine1997; not complete yet (source not read: shampine1997). See [sources](bibliography.md).

**More detail:** The step solves one linear system with the matrix `W = I - h J / (2 + sqrt(2))`, where `J` is the [Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant). The result is a new state of order 2 and an error estimate of order 3. `out` holds the new state first and then the error, each `n` values long. A Jacobian with the wrong layout or sign gives a poor result and no error.

**How it fits:** [`rosenbrock23`](#rosenbrock23) is the adaptive loop built on it. Size `work` with [`rosenbrock23_work_len`](#rosenbrock23_work_len). [`step`](#step) is the same idea for an ordinary table.

### rosenbrock23_work_len

**In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

**Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.

**Sources:** `rosenbrock23_work_len`: its own method section; complete. See [sources](bibliography.md).

**More detail:** The length is `n * n + 9 * n`: `n * n` values for the matrix and `9 * n` values for the other arrays. When the result does not fit in a whole number, it saturates at the largest whole number.

**How it fits:** Call it before [`rosenbrock23`](#rosenbrock23) or [`rosenbrock23_step`](#rosenbrock23_step). [`rosenbrock23_fd_work_len`](#rosenbrock23_fd_work_len) gives the size for the version without a Jacobian.

### rosenbrock23_fd_work_len

**In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

**Method:** It adds the room for the finite difference Jacobian to the work space of `rosenbrock23`.

**Sources:** `rosenbrock23_fd_work_len`: its own method section; complete. See [sources](bibliography.md).

**More detail:** The length is `rosenbrock23_work_len(n) + 3 n`. The extra `3 n` values are room for the [finite difference](https://en.wikipedia.org/wiki/Finite_difference) Jacobian. When the result does not fit in a whole number, it saturates at the largest whole number.

**How it fits:** Call it before [`rosenbrock23_fd`](#rosenbrock23_fd). [`rosenbrock23_work_len`](#rosenbrock23_work_len) gives the size when you supply the Jacobian.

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

**Sources:** `fd_jacobian`: its own method section; not complete yet (no source named). See [sources](bibliography.md).

**More detail:** The [Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant) is the table of how each part of `f` changes when you change one value of the state. Column `j` uses the small change `h_j = sqrt(eps) * max(|y_j|, 1)` and the quotient `(f_i(t, y + h_j e_j) - f0_i) / h_j`. The time column `jt` uses `sqrt(eps) * max(|t|, 1)` in the same way. In all it makes `n + 1` calls of `f`. This is a forward [finite difference](https://en.wikipedia.org/wiki/Finite_difference), so it is not exact.

**How it fits:** [`rosenbrock23_fd`](#rosenbrock23_fd) calls it in each attempt. You may use it to make the `jac` input of [`rosenbrock23_step`](#rosenbrock23_step) or [`rosenbrock23`](#rosenbrock23).

## Stiff problems with Radau IIA (order 5)

**Other languages:** The C library has all `rm_ode_radau5*` functions in `double` and `float`, and C# has all of them (`Radau5` and the others, see the C# page). Java, Perl and R have every function except `radau5_tableau` and `radau5_observe`; each page names these two with the reason (constants and a per-step callback with native arrays). Fortran has `ode_radau5`, `ode_radau5_fd`, `ode_radau5_mass`, `ode_radau5_mass_fd`, `ode_radau5_interp`, `ode_radau5_observe` and `ode_radau5_tableau`; its work length functions are internal. MATLAB and Octave have `radau5`, `radau5_fd`, `radau5_mass`, `radau5_mass_fd` and `radau5_interp` (the page gives the reasons for the other calls). The Excel XLL has `ODE.RADAU5_INTERP` only: the other functions need a callback, and a cell cannot give one. Python does not offer them yet. Call the C library from those languages until then.

These functions use the method Radau IIA with 3 stages (order 5). They are new functions in the module `ricemath_ode::radau5`; the functions above are unchanged. Use them for stiff problems at strict tolerances. They also solve `M y' = f(t, y)` with a mass matrix `M`; a singular `M` gives equations of index 1. The Jacobian is dense (a banded form is not in this release). Time and state are in the units of your problem.

**Other languages:** Go has all nine functions (`Radau5`, `Radau5Fd`, `Radau5Mass`, `Radau5MassFd`, `Radau5Observe`, `Radau5Interp`, `Radau5Tableau`, `Radau5WorkLen`, `Radau5FdWorkLen`; see the Go page). JavaScript and WebAssembly have seven of the nine: `radau5`, `radau5Fd`, `radau5Mass`, `radau5MassFd`, `radau5Interp`, `radau5WorkLen`, `radau5FdWorkLen`; `radau5_observe` and `radau5_tableau` are named on the JavaScript page as not offered. The Excel add-in has `RADAU5_WORK_LEN`, `RADAU5_FD_WORK_LEN` and `RADAU5_INTERP`; a cell cannot give the callbacks that the solvers need, so they are named on the Excel page with this reason. Ada has native work lengths and `Radau5_Interp`; its optional `Ricemath_Ode.C_Api` package supplies `Radau5_Fd`, `Radau5_Mass`, `Radau5_Mass_Fd`, `Radau5_Observe` and `Radau5_Tableau` (see the Ada binding guide).

### radau5

**In plain words:** Gives you the state of a stiff system at a later time with a method of order 5. You give the Jacobian.

**Inputs:**

- `f`: your function. It writes the rate of change of the state into its last argument.
- `jac`: your Jacobian `df/dy`. It writes `n * n` values, row by row, into its last argument.
- `t0`, `t1`: start time and end time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances, as for `solve`.
- `work`: at least `radau5_work_len(y.len())` values. `pivots`: at least `3 * y.len()` values.

**Result:** The statistics of the run.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`); this is also the outcome when Newton fails again and again. The step size gets too small (`StepSizeTooSmall`).

**Method:** One real linear solve of order `n` and one of order `2 n` (the complex pair, stored as a real matrix) for each Newton iteration. A failed Newton iteration halves the step. The Jacobian is reused while Newton needs at most 3 iterations.

**Sources:** `radau5`: its own method section; not complete yet (no source named). See [sources](bibliography.md).

**More detail:** The error estimate has order 3; the step factor is `0.9 * err^(-1/4)`, limited to 0.2 and 8.

**How it fits:** Use [`rosenbrock23`](#rosenbrock23) for loose tolerances. Use [`radau5_fd`](#radau5_fd) without a Jacobian, [`radau5_mass`](#radau5_mass) with a mass matrix and [`radau5_observe`](#radau5_observe) for dense output.

**Example:**

```rust
use ricemath_ode::{Options, radau5::radau5};
let mut y = [1.0_f64];
let mut work = [0.0; 22];
radau5(|_, y, dy| dy[0] = -y[0], |_, _, j| j[0] = -1.0, 0.0, 1.0, &mut y,
    &Options::default(), &mut work, &mut [0; 3]).unwrap();
assert!((y[0] - (-1.0_f64).exp()).abs() < 1e-3);
```

### radau5_fd

**In plain words:** The same as `radau5`, but without a Jacobian: the Jacobian is estimated by small changes of each value.

**Inputs:** As for `radau5`, without `jac`. `work`: at least `radau5_fd_work_len(y.len())` values.

**Result:** The statistics of the run.

**It fails when:** As for `radau5`.

**Method:** Forward differences with `fd_jacobian`; each Jacobian costs `n + 1` calls of `f`.

**Sources:** `radau5_fd`: its own method section; not complete yet (no source named). See [sources](bibliography.md).

**More detail:** The Jacobian has about `sqrt(EPSILON)` relative error.

**How it fits:** Write `jac` and use [`radau5`](#radau5) for fewer calls of `f`.

**Example:**

```rust
use ricemath_ode::{Options, radau5::radau5_fd};
let mut y = [1.0_f64];
radau5_fd(|_, y, dy| dy[0] = -y[0], 0.0, 1.0, &mut y, &Options::default(),
    &mut [0.0; 25], &mut [0; 3]).unwrap();
assert!((y[0] - (-1.0_f64).exp()).abs() < 1e-3);
```

### radau5_mass

**In plain words:** Solves `M y' = f(t, y)` with a mass matrix `M`, also a singular one (equations of index 1).

**Inputs:** As for `radau5`, with `mass` (`n * n` finite values, row by row) after `jac`, and `(t0, t1)` as one pair. The start state must satisfy the algebraic rows.

**Result:** The statistics of the run.

**It fails when:** As for `radau5`, and `mass` is short or not finite (`InvalidInput`).

**Method:** `M` goes into the Newton matrices and the residual.

**Sources:** `radau5_mass`: its own method section; not complete yet (no source named). See [sources](bibliography.md).

**More detail:** The error estimate of the algebraic rows comes through the Newton matrix.

**How it fits:** [`radau5_mass_fd`](#radau5_mass_fd) estimates the Jacobian.

**Example:**

```rust
use ricemath_ode::{Options, radau5::radau5_mass};
let mut y = [1.0_f64, 1.0];
radau5_mass(|_, y, dy| { dy[0] = -y[0]; dy[1] = y[0] - y[1]; },
    |_, _, j| j.copy_from_slice(&[-1.0, 0.0, 1.0, -1.0]),
    &[1.0, 0.0, 0.0, 0.0], (0.0, 1.0), &mut y, &Options::default(),
    &mut [0.0; 56], &mut [0; 6]).unwrap();
assert!((y[1] - y[0]).abs() < 1e-6);
```

### radau5_mass_fd

**In plain words:** `radau5_mass` without a Jacobian.

**Inputs:** As for `radau5_mass`, without `jac`; `work`: at least `radau5_fd_work_len(y.len())` values.

**Result:** The statistics of the run.

**It fails when:** As for `radau5_mass`.

**Method:** Forward differences, as in `radau5_fd`.

**Sources:** `radau5_mass_fd`: its own method section; not complete yet (no source named). See [sources](bibliography.md).

**More detail:** None.

**How it fits:** [`radau5_mass`](#radau5_mass) takes your Jacobian.

**Example:**

```rust
use ricemath_ode::{Options, radau5::radau5_mass_fd};
let mut y = [1.0_f64, 1.0];
radau5_mass_fd(|_, y, dy| { dy[0] = -y[0]; dy[1] = y[0] - y[1]; },
    &[1.0, 0.0, 0.0, 0.0], (0.0, 1.0), &mut y, &Options::default(),
    &mut [0.0; 62], &mut [0; 6]).unwrap();
assert!((y[1] - y[0]).abs() < 1e-6);
```

### radau5_observe

**In plain words:** Like `radau5`, and tells your function about each accepted step so that you can read the solution between the steps.

**Inputs:** As for `radau5`, with `obs(t0, t1, y0, z)` after `jac` and `(t0, t1)` as one pair. `y0` is the state at the start of the step and `z` the `3 n` stage increments.

**Result:** The statistics of the run.

**It fails when:** As for `radau5`.

**Method:** Calls `obs` once for each accepted step.

**Sources:** `radau5_observe`: its own method section; not complete yet (no source named). See [sources](bibliography.md).

**More detail:** Give `y0` and `z` to `radau5_interp`.

**How it fits:** [`radau5_interp`](#radau5_interp) evaluates the polynomial.

**Example:**

```rust
use ricemath_ode::{Options, radau5::radau5_observe};
let mut y = [1.0_f64];
let mut steps = 0;
radau5_observe(|_, y, dy| dy[0] = -y[0], |_, _, j| j[0] = -1.0, &mut |_, _, _, _| steps += 1,
    (0.0, 1.0), &mut y, &Options::default(), &mut [0.0; 22], &mut [0; 3]).unwrap();
assert!(steps > 0);
```

### radau5_interp

**In plain words:** Gives the state inside one accepted step from the polynomial of the method.

**Inputs:**

- `theta`: `(t - t0) / (t1 - t0)`, finite, normally between 0 and 1.
- `y0`: the state at the start of the step. At least one value, all finite.
- `z`: the `3 * y.len()` stage increments of the step.
- `out`: the result, `y0.len()` values.

**Result:** `out` holds `y0 + sum_j L_j(theta) z_j`.

**It fails when:** `theta` is not finite, `y0` is empty or not finite, or `z` or `out` is too short (`InvalidInput`).

**Method:** The Lagrange form on the nodes `0, c1, c2, c3`.

**Sources:** `radau5_interp`: its own method section; complete. See [sources](bibliography.md).

**More detail:** The error inside the step is of order 3.

**How it fits:** Call it from the `obs` of [`radau5_observe`](#radau5_observe).

**Example:**

```rust
use ricemath_ode::radau5::radau5_interp;
let mut out = [0.0];
radau5_interp(0.0, &[2.0], &[0.0; 3], &mut out).unwrap();
assert_eq!(out[0], 2.0);
```

### radau5_tableau

**In plain words:** Gives the nodes and the matrix of the method, derived from the definition.

**Inputs:** None.

**Result:** The nodes `c` and the matrix `A` (3 by 3). The last row of `A` holds the weights.

**It fails when:** It does not fail.

**Method:** The nodes are the zeros of the right Radau polynomial; `A` is the integral of the Lagrange basis.

**Sources:** `radau5_tableau`: its own method section; complete. See [sources](bibliography.md).

**More detail:** Values are unit-free.

**How it fits:** The solvers derive the same values.

**Example:**

```rust
use ricemath_ode::radau5::radau5_tableau;
let (c, a) = radau5_tableau::<f64>();
assert_eq!(c[2], 1.0);
assert!((a[2].iter().sum::<f64>() - 1.0).abs() < 1e-14);
```

### radau5_work_len

**In plain words:** Tells you how much work space `radau5`, `radau5_mass` and `radau5_observe` need.

**Inputs:** `n`: the number of values of the state.

**Result:** `6 * n * n + 16 * n` values. The pivots need `3 * n`.

**It fails when:** It does not fail.

**Method:** Stage vectors, two Newton matrices of order `n` and `2 n`, and the Jacobian.

**Sources:** `radau5_work_len`: its own method section; complete. See [sources](bibliography.md).

**More detail:** None.

**How it fits:** Give a slice of this length as `work` to [`radau5`](#radau5).

**Example:**

```rust
use ricemath_ode::radau5::radau5_work_len;
assert_eq!(radau5_work_len(2), 56);
```

### radau5_fd_work_len

**In plain words:** Tells you how much work space `radau5_fd` and `radau5_mass_fd` need.

**Inputs:** `n`: the number of values of the state.

**Result:** `radau5_work_len(n) + 3 * n` values.

**It fails when:** It does not fail.

**Method:** The work space of `radau5` and the scratch of the difference Jacobian.

**Sources:** `radau5_fd_work_len`: its own method section; complete. See [sources](bibliography.md).

**More detail:** None.

**How it fits:** Give a slice of this length as `work` to [`radau5_fd`](#radau5_fd).

**Example:**

```rust
use ricemath_ode::radau5::radau5_fd_work_len;
assert_eq!(radau5_fd_work_len(2), 62);
```

## Stiff problems with BDF (order 1 to 5)

**Other languages:** The C library has all `rm_ode_bdf*` functions in `double` and `float`, and C# has all of them (`Bdf` and the others, see the C# page). Java, Perl and R have every function except `bdf_observe`; each page names it with the reason (a per-step callback with native arrays). Fortran has `ode_bdf`, `ode_bdf_fd`, `ode_bdf_band`, `ode_bdf_fixed`, `ode_bdf_interp` and `ode_bdf_observe`; its work length functions are internal. Python and MATLAB and Octave have `bdf`, `bdf_fd`, `bdf_band`, `bdf_fixed` and `bdf_interp` (the pages give the reasons for the other calls). The Excel XLL has `ODE.BDF_INTERP` only: the other functions need a callback, and a cell cannot give one. Call the C library from those languages until then.

These functions use backward differentiation formulas with variable step and variable order. They are new functions in the module `ricemath_ode::bdf`; the functions above are unchanged. Time and state are in the units of your problem.

**Other languages:** Go has all eight functions (`Bdf`, `BdfFd`, `BdfBand`, `BdfObserve`, `BdfInterp`, `BdfFixed`, `BdfWorkLen`, `BdfFdWorkLen`, `BdfBandWorkLen`; see the Go page). JavaScript and WebAssembly have eight of the nine: `bdf`, `bdfFd`, `bdfBand`, `bdfInterp`, `bdfFixed`, `bdfWorkLen`, `bdfFdWorkLen`, `bdfBandWorkLen`; `bdf_observe` is named on the JavaScript page as not offered. The Excel add-in has `BDF_WORK_LEN`, `BDF_FD_WORK_LEN`, `BDF_BAND_WORK_LEN` and `BDF_INTERP`; the solvers need callbacks, which a cell cannot give. Ada has `Bdf_Work_Len`, `Bdf_Fd_Work_Len`, `Bdf_Band_Work_Len`, `Bdf_Interp` and `Bdf_Fixed`; the optional `Ricemath_Ode.C_Api` package also supplies `Bdf_Fd`, `Bdf_Band` and `Bdf_Observe`.

**Which stiff method?** Use `bdf` for large systems (many values in `y`) with a cheap Jacobian, or a banded one, and moderate accuracy (`rtol` of `1e-3` to `1e-6`): one real solve of order `n` per step, a small number of calls of `f`, and the LU factors are reused over many steps. Use [`radau5`](#radau5) for small or medium systems, strict tolerances, mass matrices, or stiff modes that oscillate: it has order 5 for each step, but each step costs a solve of order `n` and one of order `2 n`. Use [`rosenbrock23`](#rosenbrock23) when the Jacobian is cheap, `n` is small and low accuracy is enough: it has no Newton iteration. A costly Jacobian (many calls of `f`) favours `bdf` and `radau5`, which reuse it, over `rosenbrock23`, which renews it in each step.

The method of order `k` is `sum_{j=1..k} (1/j) nabla^j y_{n+1} = h f(t_{n+1}, y_{n+1})` with the backward difference `nabla`. The order changes only after `k + 1` steps of equal size. No uncertainty versions (`_u`) exist: the crate has no `_u` function for any ODE solver, so no first-order rule exists to follow.

### bdf

**In plain words:** Gives you the state of a stiff system at a later time. You give the Jacobian.

**Inputs:**

- `f`: your function. It writes the rate of change of the state into its last argument.
- `jac`: your Jacobian `df/dy`. It writes `n * n` values, row by row, into its last argument.
- `t0`, `t1`: start time and end time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances, as for `solve`.
- `work`: at least `bdf_work_len(y.len())` values. `pivots`: at least `y.len()` values.

**Result:** The statistics of the run.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`).

**Method:** A simplified Newton iteration with `I - (h / gamma_k) J`, where `gamma_k = 1 + 1/2 + ... + 1/k`. A failed Newton iteration renews an old Jacobian, or halves the step. The factors are reused while the step changes by less than 25 percent.

**Sources:** `bdf`: its own method section; not complete yet (no source named). See [sources](bibliography.md).

**More detail:** The error of order `q` is `nabla^(q+1) y_{n+1} / ((q+1) gamma_q)`. It is computed for the orders `k - 1`, `k` and `k + 1`; the order with the largest step factor `0.9 err^(-1/(q+1))` is used, with the factor limited to 0.2 and 10.

**How it fits:** Use [`bdf_fd`](#bdf_fd) without a Jacobian, [`bdf_band`](#bdf_band) for a banded Jacobian and [`bdf_observe`](#bdf_observe) for dense output.

**Example:**

```rust
use ricemath_ode::{Options, bdf::bdf};
let mut y = [1.0_f64];
let mut work = [0.0; 25];
let stats = bdf(|_, y, dy| dy[0] = -y[0], |_, _, j| j[0] = -1.0, 0.0, 1.0, &mut y,
    &Options::default(), &mut work, &mut [0; 1]).unwrap();
assert!((y[0] - libm::exp(-1.0)).abs() < 1e-2 && stats.accepted > 0);
```

### bdf_fd

**In plain words:** The same as `bdf`, but without a Jacobian: the Jacobian is estimated by small changes of each value.

**Inputs:** As for `bdf`, without `jac`. `work`: at least `bdf_fd_work_len(y.len())` values.

**Result:** The statistics of the run.

**It fails when:** As for `bdf`.

**How it fits:** Write `jac` and use [`bdf`](#bdf) for fewer calls of `f`.

**Example:**

```rust
use ricemath_ode::{Options, bdf::bdf_fd};
let mut y = [1.0_f64];
bdf_fd(|_, y, dy| dy[0] = -y[0], 0.0, 1.0, &mut y, &Options::default(),
    &mut [0.0; 28], &mut [0; 1]).unwrap();
assert!((y[0] - libm::exp(-1.0)).abs() < 1e-2);
```

### bdf_band

**In plain words:** The same as `bdf` for a Jacobian that has only a few diagonals.

**Inputs:** As for `bdf`, with `band = (kl, ku)` (the numbers of lower and upper diagonals, each less than `y.len()`) after `jac`, and `(t0, t1)` as one pair. `jac` writes the band layout of `band_lu_factor`: `df_i/dy_j` at `ab[(kl + ku + i - j) + j * (2 kl + ku + 1)]`. `work`: at least `bdf_band_work_len(y.len(), kl, ku)` values.

**Result:** The statistics of the run.

**It fails when:** As for `bdf`; `kl` or `ku` too large gives `InvalidInput` with that name.

**How it fits:** The Newton matrix is factored with `band_lu_factor` and solved with `band_lu_solve`.

**Example:**

```rust
use ricemath_ode::{Options, bdf::bdf_band};
let mut y = [1.0_f64, 2.0];
bdf_band(|_, y, dy| { dy[0] = -y[0]; dy[1] = -2.0 * y[1]; },
    |_, _, ab| { ab[0] = -1.0; ab[1] = -2.0; }, (0, 0), (0.0, 1.0), &mut y,
    &Options::default(), &mut [0.0; 50], &mut [0; 2]).unwrap();
assert!((y[1] - 2.0 * libm::exp(-2.0)).abs() < 2e-2);
```

### bdf_observe

**In plain words:** The same as `bdf`, and it tells you about each accepted step so that you can sample the path.

**Inputs:** As for `bdf`, with `obs(t0, t1, order, d)` after `jac` and `(t0, t1)` as one pair. `d` holds `(order + 1) * n` backward differences at `t1`.

**Result:** The statistics of the run.

**It fails when:** As for `bdf`.

**How it fits:** Pass `s = (t - t1) / (t1 - t0)`, `order` and `d` to [`bdf_interp`](#bdf_interp).

**Example:**

```rust
use ricemath_ode::{Options, bdf::bdf_observe};
let mut y = [1.0_f64];
let mut steps = 0;
bdf_observe(|_, y, dy| dy[0] = -y[0], |_, _, j| j[0] = -1.0, &mut |_, _, _, _| steps += 1,
    (0.0, 1.0), &mut y, &Options::default(), &mut [0.0; 25], &mut [0; 1]).unwrap();
assert!(steps > 0);
```

### bdf_interp

**In plain words:** Gives you the state inside an accepted step.

**Inputs:** `s`: finite, `(t - t1) / (t1 - t0)`, normally in -1 to 0. `order`: 1 to 5. `d`: the differences from the observer, at least `(order + 1) * out.len()` values. `out`: the state, at least one value.

**Result:** `out` holds the state at that time. The error inside the step is of order `order + 1`.

**It fails when:** `s` is not finite, `order` is not 1 to 5, `out` is empty or `d` is short (`InvalidInput`).

**How it fits:** The observer of [`bdf_observe`](#bdf_observe) gives `order` and `d`.

**Example:**

```rust
use ricemath_ode::bdf::bdf_interp;
let mut out = [0.0];
bdf_interp(0.0, 1, &[2.0, 0.5], &mut out).unwrap();
assert_eq!(out[0], 2.0);
```

### bdf_fixed

**In plain words:** Takes steps of one size with one order, to check the order of the method.

**Inputs:** `plan = (order, steps)`, `f`, `jac`, `time = (t0, h)` (finite, `h` not 0), `hist` (the `order + 1` states at `t0, t0 + h, ...`, `n` values each), `y` (the result at `t0 + (order + steps) h`), `work` (at least `bdf_work_len(n)`) and `pivots` (at least `n`).

**Result:** `y` holds the end state.

**It fails when:** An input is not valid (`InvalidInput`: `t0`, `h`, `order`, `y`, `hist`, `work`, `pivots`), or the corrector does not converge (`TooManySteps`).

**How it fits:** The global error falls as `h^order`; the tests use it to measure the order 1 to 5.

**Example:**

```rust
use ricemath_ode::bdf::bdf_fixed;
let mut y = [0.0_f64];
let hist = [1.0, libm::exp(-0.1)];
bdf_fixed((1, 9), |_, y, dy| dy[0] = -y[0], |_, _, j| j[0] = -1.0, (0.0, 0.1), &hist, &mut y,
    &mut [0.0; 25], &mut [0; 1]).unwrap();
assert!((y[0] - libm::exp(-1.0)).abs() < 1e-2);
```

### bdf_work_len, bdf_fd_work_len, bdf_band_work_len

**In plain words:** Tell you how many values `work` must hold: `2 n^2 + 23 n` for `bdf`, `bdf_observe` and `bdf_fixed`; plus `3 n` for `bdf_fd`; `2 band_len(n, kl, ku) + 23 n` for `bdf_band`. They saturate on overflow and cannot fail.

**Example:**

```rust
use ricemath_ode::bdf::{bdf_fd_work_len, bdf_work_len};
assert_eq!(bdf_work_len(2), 54);
assert_eq!(bdf_fd_work_len(2), 60);
```

## Implicit equations with constraints (index 1)

**Other languages:** Go has all eight functions (`Dae`, `DaeObserve`, `DaeDifferential`, `DaeFd`, `DaeBand`, `DaeConsistentStart`, `DaeConsistentStartFd` and the five `Dae*WorkLen` functions; see the Go page). JavaScript and WebAssembly have all but `dae_observe` (`dae`, `daeFd`, `daeBand`, `daeDifferential`, `daeConsistentStart`, `daeConsistentStartFd` and the five work length functions); `dae_observe` needs a per-step callback and is named on the JavaScript page as not offered. Ada has `Dae_Work_Len`, `Dae_Fd_Work_Len`, `Dae_Band_Work_Len`, `Dae_Consistent_Start_Work_Len` and `Dae_Consistent_Start_Fd_Work_Len`; the optional `Ricemath_Ode.C_Api` package also supplies `Dae_Fd`, `Dae_Band`, `Dae_Observe`, `Dae_Differential`, `Dae_Consistent_Start` and `Dae_Consistent_Start_Fd`. The Excel add-in has the five work length functions `DAE_WORK_LEN` and the others; the solvers need callbacks, which a cell cannot give. The C library and the other language folders do not offer these functions yet; call the Rust crate, or write the problem as `M y' = f(t, y)` and use `rm_ode_radau5_mass`.

These functions solve `F(t, y, y') = 0`, where `y'` can sit inside a product and some lines can have no `y'` at all (algebraic constraints). They are new functions in the module `ricemath_ode::dae`; the functions above are unchanged. Only equations of index 1 are solved: when the constraint does not contain the algebraic variable, differentiate the constraint once or twice in time until it does (the page `docs/expansion/implicit-equations-with-constraints.md` shows how). When the equation has the form `M y' = f(t, y)`, use [`radau5_mass`](#radau5_mass). The method is BDF of order 1 to 5, as in [`bdf`](#bdf). Time and state are in the units of your problem. The call takes `span = (t0, t1)` as one pair. No uncertainty versions (`_u`) exist: the crate has no `_u` function for any ODE solver. The `f32` form is the same function with `T = f32`.

### dae

**In plain words:** Follows `F(t, y, y') = 0` from `t0` to `t1` and gives `y` and `y'` at `t1`.

**Inputs:** `residual(t, y, yp, out)` writes `F`. `jacobian(t, y, yp, c, out)` writes `dF/dy + c dF/dy'` (dense, row-major). `span = (t0, t1)`, finite. `y` and `yp` (the same length, finite) hold the start values and then the end values. `options` sets `rtol`, `atol`, `first_step`, `max_step` and `max_steps`. `work`: at least `dae_work_len(y.len())` values. `pivots`: at least `y.len()` values.

**Result:** The statistics of the run.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `F(t0, y, yp)` is not small against the tolerance: the error is an `InvalidInput` of `y` and its text names `dae_consistent_start`. `F` is not finite (`NonFiniteValue`). The solver makes `max_steps` steps (`TooManySteps`), or the step gets too small (`StepSizeTooSmall`); an equation of index above 1 ends this way and never gives a wrong result.

**Method:** The new point is `y_pred + d` with `y' = (psi + gamma_k d) / h`. A simplified Newton iteration solves for `d` with the matrix `dF/dy + c dF/dy'`, `c = gamma_k / h`. The error of order `k` is `d / ((k + 1) gamma_k)`.

**Sources:** `dae`: its own method section; not complete yet (no source named). See [sources](bibliography.md).

**How it fits:** Use [`dae_fd`](#dae_fd) without a Jacobian, [`dae_band`](#dae_band) for a banded one, [`dae_observe`](#dae_observe) for dense output, [`dae_differential`](#dae_differential) to leave the algebraic variables out of the error test and [`dae_consistent_start`](#dae_consistent_start) to repair the start values.

**Example:**

```rust
use ricemath_ode::{Options, dae::dae};
// y1' = -y1, 0 = y2 - 2 y1.
let (mut y, mut yp) = ([1.0_f64, 2.0], [-1.0, -2.0]);
let res = |_: f64, y: &[f64], yp: &[f64], f: &mut [f64]| { f[0] = yp[0] + y[0]; f[1] = y[1] - 2.0 * y[0]; };
let jac = |_: f64, _: &[f64], _: &[f64], c: f64, j: &mut [f64]| { j[0] = 1.0 + c; j[1] = 0.0; j[2] = -2.0; j[3] = 1.0; };
dae(res, jac, (0.0, 1.0), &mut y, &mut yp, &Options::default(), &mut [0.0; 52], &mut [0; 2]).unwrap();
assert!((y[0] - libm::exp(-1.0)).abs() < 1e-2);
```

### dae_fd

**In plain words:** The same as `dae`, but without a Jacobian: each column is estimated by one change of `y_j` by `e` and of `yp_j` by `c e` together.

**Inputs:** As for `dae`, without `jacobian`. `work`: at least `dae_fd_work_len(y.len())` values.

**Result:** The statistics of the run.

**It fails when:** As for `dae`.

**How it fits:** Write the Jacobian and use [`dae`](#dae) for fewer calls of `residual`.

**Example:**

```rust
use ricemath_ode::{Options, dae::dae_fd};
let (mut y, mut yp) = ([1.0_f64], [-1.0]);
dae_fd(|_, y, yp, f| f[0] = yp[0] + y[0], (0.0, 1.0), (&mut y, &mut yp), &Options::default(),
    (&mut [0.0; 29], &mut [0; 1])).unwrap();
assert!((y[0] - libm::exp(-1.0)).abs() < 1e-2);
```

### dae_band

**In plain words:** The same as `dae` for a banded Jacobian.

**Inputs:** As for `dae`, and `band = (kl, ku)`, both below `n`. `jacobian` writes the band layout of `band_lu_factor`. `work`: at least `dae_band_work_len(n, kl, ku)` values.

**Result:** The statistics of the run.

**It fails when:** As for `dae`, with `kl` and `ku` checked before the work.

**How it fits:** Use it for a discretised line, where each equation sees only its neighbours.

**Example:**

```rust
use ricemath_ode::{Options, dae::dae_band};
let (mut y, mut yp) = ([1.0_f64, 2.0], [-1.0, -4.0]);
dae_band(|_, y, yp, f| { f[0] = yp[0] + y[0]; f[1] = yp[1] + 2.0 * y[1]; },
    |_, _, _, c, ab| { ab[0] = 1.0 + c; ab[1] = 2.0 + c; }, (0, 0), (0.0, 1.0),
    (&mut y, &mut yp), &Options::default(), (&mut [0.0; 50], &mut [0; 2])).unwrap();
assert!((y[1] - 2.0 * libm::exp(-2.0)).abs() < 2e-2);
```

### dae_observe

**In plain words:** The same as `dae`, and calls `obs(t0, t1, order, d)` for each accepted step.

**Inputs:** As for `dae`, with `obs`, and `state = (y, yp)`, `mem = (work, pivots)`.

**Result:** The statistics of the run. `d` holds the `order + 1` rows of backward differences; give `s = (t - t1) / (t1 - t0)`, `order` and `d` to `bdf_interp` for dense output.

**It fails when:** As for `dae`.

**How it fits:** Use it to sample the solution at chosen times.

**Example:**

```rust
use ricemath_ode::{Options, dae::dae_observe};
let (mut y, mut yp) = ([1.0_f64], [-1.0]);
let mut steps = 0;
dae_observe(|_, y, yp, f| f[0] = yp[0] + y[0], |_, _, _, c, j| j[0] = 1.0 + c,
    &mut |_, _, _, _| steps += 1, (0.0, 1.0), (&mut y, &mut yp), &Options::default(),
    (&mut [0.0; 25], &mut [0; 1])).unwrap();
assert!(steps > 0);
```

### dae_differential

**In plain words:** The same as `dae`, and leaves the algebraic variables out of the error test.

**Inputs:** As for `dae_observe` without `obs`, and `differential` (`true` for a variable whose error counts, the length of `y`).

**Result:** The statistics of the run.

**It fails when:** As for `dae`, and `differential` has another length than `y` (`InvalidInput` of `differential`).

**How it fits:** Use it when the algebraic variables follow the differential ones and need no accuracy of their own.

**Example:**

```rust
use ricemath_ode::{Options, dae::dae_differential};
let (mut y, mut yp) = ([1.0_f64, 2.0], [-1.0, -2.0]);
let res = |_: f64, y: &[f64], yp: &[f64], f: &mut [f64]| { f[0] = yp[0] + y[0]; f[1] = y[1] - 2.0 * y[0]; };
let jac = |_: f64, _: &[f64], _: &[f64], c: f64, j: &mut [f64]| { j[0] = 1.0 + c; j[1] = 0.0; j[2] = -2.0; j[3] = 1.0; };
dae_differential(res, jac, &[true, false], (0.0, 1.0), (&mut y, &mut yp), &Options::default(),
    (&mut [0.0; 52], &mut [0; 2])).unwrap();
assert!((y[1] - 2.0 * y[0]).abs() < 1e-6);
```

### dae_consistent_start

**In plain words:** Repairs start values that do not satisfy `F(t0, y, yp) = 0`.

**Inputs:** `residual`, `jacobian` (as for `dae`), `t0`, `state = (y, yp)`, `differential` (`true` for a differential variable), `options` and `mem = (work, pivots)` with `work` of at least `dae_consistent_start_work_len(n)` values.

**Result:** The statistics. `y_j` of each differential variable stays; its `yp_j` and `y_j` of each algebraic variable change by Newton. The step halves while the residual norm grows, at most 50 iterations.

**It fails when:** An input is not valid (`InvalidInput`). The matrix is singular: the error says that the problem may have an index above 1 (`InvalidInput` of `jacobian`). `TooManySteps` after 50 iterations; `StepSizeTooSmall` when the residual does not fall.

**How it fits:** Call it before [`dae`](#dae) when the start does not satisfy `F = 0`. [`dae_consistent_start_fd`](#dae_consistent_start_fd) needs no Jacobian.

**Example:**

```rust
use ricemath_ode::{Options, dae::dae_consistent_start};
let (mut y, mut yp) = ([1.0_f64, 5.0], [0.0, 0.0]);
dae_consistent_start(|_, y, yp, f| { f[0] = yp[0] + y[0]; f[1] = y[1] - 2.0 * y[0]; },
    |_, _, _, c, j| { j[0] = 1.0 + c; j[1] = 0.0; j[2] = -2.0; j[3] = 1.0; }, 0.0,
    (&mut y, &mut yp), &[true, false], &Options::default(), (&mut [0.0; 20], &mut [0; 2])).unwrap();
assert!((y[1] - 2.0).abs() < 1e-9 && (yp[0] + 1.0).abs() < 1e-9);
```

### dae_consistent_start_fd

**In plain words:** The same as `dae_consistent_start`, but without a Jacobian.

**Inputs:** As for `dae_consistent_start`, without `jacobian`. `work`: at least `dae_consistent_start_fd_work_len(n)` values.

**Result:** The statistics.

**It fails when:** As for `dae_consistent_start`.

**How it fits:** Write the Jacobian and use [`dae_consistent_start`](#dae_consistent_start) for fewer calls of `residual`.

**Example:**

```rust
use ricemath_ode::{Options, dae::dae_consistent_start_fd};
let (mut y, mut yp) = ([1.0_f64, 5.0], [0.0, 0.0]);
dae_consistent_start_fd(|_, y, yp, f| { f[0] = yp[0] + y[0]; f[1] = y[1] - 2.0 * y[0]; }, 0.0,
    (&mut y, &mut yp), &[true, false], &Options::default(), (&mut [0.0; 28], &mut [0; 2])).unwrap();
assert!((y[1] - 2.0).abs() < 1e-6);
```

### dae_work_len, dae_fd_work_len, dae_band_work_len, dae_consistent_start_work_len, dae_consistent_start_fd_work_len

**In plain words:** Tell you how many values `work` must hold.

**Inputs:** `n` (the number of values in `y`); for the band form also `kl` and `ku`.

**Result:** `dae_work_len(n) = n^2 + 24 n`; `dae_fd_work_len(n) = dae_work_len(n) + 4 n`; `dae_band_work_len(n, kl, ku) = band_len(n, kl, ku) + 24 n`; `dae_consistent_start_work_len(n) = 2 n^2 + 6 n`; `dae_consistent_start_fd_work_len(n) = dae_consistent_start_work_len(n) + 4 n`. All saturate on overflow. Pivots need `n` values.

**It fails when:** Never.

**Example:**

```rust
use ricemath_ode::dae::{dae_band_work_len, dae_work_len};
assert_eq!(dae_work_len(2), 52);
assert_eq!(dae_band_work_len(4, 1, 1), 16 + 96);
```

## Linear equations

### lu_factor

**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

**Inputs:**

- `a`: the matrix. It holds the two parts when the function returns, row by row, `n * n` values.
- `n`: the size of the matrix. At least 1.
- `pivots`: room for `n` whole numbers.

**Result:** `Ok`. The matrix `a` and the `pivots` hold the factors.

**It fails when:** `n` is 0, or `a` or `pivots` is too short (`InvalidInput`). A column has no usable number (`SingularMatrix`, with the column).

**Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.

**Sources:** `lu_factor`: golub_matrix; not complete yet (source not read: golub_matrix). See [sources](bibliography.md).

**More detail:** After the row swaps, `A` equals `L * U`, where `L` is lower [triangular](https://en.wikipedia.org/wiki/Triangular_matrix) with ones on its diagonal and `U` is upper [triangular](https://en.wikipedia.org/wiki/Triangular_matrix). The function stores both in the place of `A`. In each column it picks the first row with the largest absolute value as the pivot and swaps that row up, and `pivots` records the swaps. Factor once, then solve for as many right-hand sides as you like. For a matrix with rows of very different size, `f32` can lose accuracy, so use `f64` then.

**How it fits:** Call [`lu_solve`](#lu_solve) or [`lu_solve_transpose`](#lu_solve_transpose) next. [`lu_det`](#lu_det) and [`lu_rcond1`](#lu_rcond1) also read the factors. [`band_lu_factor`](#band_lu_factor) does the same for a [band matrix](https://en.wikipedia.org/wiki/Band_matrix). [`rosenbrock23`](#rosenbrock23) factors a matrix in each step.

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

**Sources:** `lu_solve`: golub_matrix; not complete yet (source not read: golub_matrix). See [sources](bibliography.md).

**More detail:** First the function applies the row swaps to `b`. Then it solves forward through `L` and backward through `U`. This costs far less than a new factorisation. You can call it again with a new `b`, as long as `a` and `pivots` stay as [`lu_factor`](#lu_factor) left them. The answer replaces the first `n` values of `b`.

**How it fits:** Call [`lu_factor`](#lu_factor) first. [`lu_solve_transpose`](#lu_solve_transpose) solves with `A^T` instead. [`band_lu_solve`](#band_lu_solve) is the version for a [band matrix](https://en.wikipedia.org/wiki/Band_matrix).

### lu_solve_transpose

**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

**Inputs:**

As for `lu_solve`.

**Result:** The answer `x` in `b`.

**It fails when:** As for `lu_solve`.

**Method:** It solves with the two parts in the reverse order and then undoes the row swaps.

**Sources:** `lu_solve_transpose`: its own method section; complete. See [sources](bibliography.md).

**More detail:** The [transpose](https://en.wikipedia.org/wiki/Transpose) of `A` swaps rows and columns. You do not need a new factorisation. The function solves with the transpose of `U`, then with the transpose of `L`, and then undoes the row swaps in reverse order. The answer replaces the first `n` values of `b`.

**How it fits:** It uses the same factors as [`lu_solve`](#lu_solve). [`lu_rcond1`](#lu_rcond1) needs such solves inside it.

### lu_det

**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

**Inputs:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`.

**Result:** The determinant.

**It fails when:** `n` is 0, the factors are too short or a pivot is not less than `n` (`InvalidInput`).

**Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

**Sources:** `lu_det`: its own method section; complete. See [sources](bibliography.md).

**More detail:** The [determinant](https://en.wikipedia.org/wiki/Determinant) is the product of the diagonal of `U`. Each row swap changes its sign. The function reads the factors, so the cost is only `n` multiplications. Overflow follows the normal rules of the number type.

**How it fits:** Call [`lu_factor`](#lu_factor) first. [`band_lu_det`](#band_lu_det) is the version for a [band matrix](https://en.wikipedia.org/wiki/Band_matrix). [`lu_rcond1`](#lu_rcond1) tells you if the matrix is close to singular.

### matrix_norm1

**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

**Inputs:**

- `a`: the original matrix, before `lu_factor`, row by row, `n * n` values.
- `n`: the size of the original matrix, before `lu_factor`. At least 1.

**Result:** One number, the largest column sum.

**It fails when:** `n` is 0, or the storage is too short (`InvalidInput`).

**Method:** It adds the absolute values in each column and takes the largest sum.

**Sources:** `matrix_norm1`: its own method section; complete. See [sources](bibliography.md).

**More detail:** This is the [matrix 1-norm](https://en.wikipedia.org/wiki/Matrix_norm). You compute it for the original matrix, before `lu_factor` replaces it with the factors. Each column is summed in row order. The value is the `anorm` input of [`lu_rcond1`](#lu_rcond1).

**How it fits:** Call it on the matrix before [`lu_factor`](#lu_factor). Then pass the result to [`lu_rcond1`](#lu_rcond1).

### lu_rcond1

**In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

**Inputs:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`.
- `anorm`: the result of `matrix_norm1` for the original matrix. Finite and at least 0.
- `work`: work space of at least `2 * n` values.

**Result:** An estimate of one divided by the condition number, between 0 and 1.

**It fails when:** An input is not valid (`InvalidInput`), including `anorm` that is not finite or is negative. A diagonal number is 0 (`SingularMatrix`).

**Method:** It estimates the size of the inverse with at most five rounds of the Hager method.

**Sources:** `lu_rcond1`: hager1984; not complete yet (source not read: hager1984). See [sources](bibliography.md).

**More detail:** The result estimates `1 / (norm(A) * norm(inverse of A))` in the 1-norm. This is the reciprocal of the [condition number](https://en.wikipedia.org/wiki/Condition_number). A value near 1 is safe. A value near 0 means that the matrix is almost singular. The size of the inverse is estimated with at most five rounds of the <abbr title="A method that estimates the 1-norm of an inverse matrix by solving a few linear systems">Hager method</abbr>, so the matrix is never inverted. The reciprocal is an upper estimate.

**How it fits:** Compute `anorm` with [`matrix_norm1`](#matrix_norm1) before [`lu_factor`](#lu_factor). Then pass the factors and `anorm` here. Use [`lu_det`](#lu_det) for the determinant.

## Band matrices

### band_len

**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

**Inputs:**

- `n`: the size of the matrix.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.


**Result:** The number of values of the storage.

**It fails when:** It does not fail. A very large input can overflow the whole number.

**Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.

**Sources:** `band_len`: its own method section; complete. See [sources](bibliography.md).

**More detail:** A [band matrix](https://en.wikipedia.org/wiki/Band_matrix) with `kl` diagonals below and `ku` above the main diagonal needs `(2 * kl + ku + 1) * n` values. The extra `kl` rows per column leave room for the fill that row swaps create. The layout is the LAPACK band layout. When the product does not fit in a whole number, it saturates, and then no slice can hold the matrix.

**How it fits:** Size the `ab` slice of [`band_lu_factor`](#band_lu_factor) and [`band_lu_solve`](#band_lu_solve) with it. [`lu_factor`](#lu_factor) is the version for a full matrix.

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

**Sources:** `band_lu_factor`: golub_matrix; not complete yet (source not read: golub_matrix). See [sources](bibliography.md).

**More detail:** It works like [`lu_factor`](#lu_factor), but it keeps only the entries inside the band. With `w = 2 * kl + ku + 1`, the entry `A[i][j]` is at `ab[(kl + ku + i - j) + j * w]`. The first `kl` entries of each column are room for fill, and the function ignores their input. `pivots[j]` is the first row with the largest absolute value in column `j`.

**How it fits:** Size `ab` with [`band_len`](#band_len). Call [`band_lu_solve`](#band_lu_solve) or [`band_lu_det`](#band_lu_det) next. [`lu_factor`](#lu_factor) is the version for a full matrix.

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

**Sources:** `band_lu_solve`: golub_matrix; not complete yet (source not read: golub_matrix). See [sources](bibliography.md).

**More detail:** It applies the row swaps, then solves forward and backward inside the band. Use the same `n`, `kl` and `ku` as for the factorisation, and leave `ab` and `pivots` unchanged. You can call it again with a new `b`. The answer replaces the first `n` values of `b`. On an error `b` does not change.

**How it fits:** Call [`band_lu_factor`](#band_lu_factor) first. [`lu_solve`](#lu_solve) is the version for a full matrix, with a different storage layout.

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

**Sources:** `band_lu_det`: its own method section; complete. See [sources](bibliography.md).

**More detail:** The [determinant](https://en.wikipedia.org/wiki/Determinant) is the product of the diagonal of `U`. Each row swap changes its sign. Use the same `n`, `kl` and `ku` as for the factorisation. Entries after the band storage are ignored.

**How it fits:** Call [`band_lu_factor`](#band_lu_factor) first. [`lu_det`](#lu_det) is the version for a full matrix.


## Release notes

See [CHANGELOG.md](https://github.com/ricemath/ricemath-ode/blob/main/CHANGELOG.md) for the list of changes in each release.

### `error_norm_batch`

**In plain words:** Computes one error norm for each lane with the same result as a separate scalar call. All outer slices, including the output, must have the error slice's length. Inner vectors and numerical inputs follow `error_norm`. Empty batches succeed. Outputs have scalar bits.

**More detail:** Each lane gets the same result, bit for bit, as a call of [`error_norm`](#error_norm). The function works in groups of at most 64 lanes and allocates nothing. A wrong outer length gives a `BatchError` before any output changes. No lane gives an error of its own.

**How it fits:** It repeats [`error_norm`](#error_norm) for many steps. [`batch_kernel`](#batch_kernel) tells you which implementation runs. [`hermite_batch`](#hermite_batch) is the same idea for [`hermite`](#hermite).

### `hermite_batch`

**In plain words:** Samples one accepted step per lane with the same result as a separate scalar call. The times and output slices must have the accepted steps slice's length. Inner vectors and numerical inputs follow `hermite`. Empty batches succeed. Outputs have scalar bits; unwritten components stay unchanged.

**More detail:** Each lane gets the same result, bit for bit, as a call of [`hermite`](#hermite). The function works in groups of at most 64 lanes and allocates nothing. It checks the lengths of `t` and then `out` before any write. A step with equal times can give NaN or infinity in its lane, as in the scalar call.

**How it fits:** It repeats [`hermite`](#hermite) for many steps. [`batch_kernel`](#batch_kernel) tells you which implementation runs. [`error_norm_batch`](#error_norm_batch) is the same idea for [`error_norm`](#error_norm).

### `batch_kernel`

**In plain words:** Tells you which implementation runs the batch calls. Returns `scalar` and cannot fail. Both batch functions use groups of at most 64 lanes without allocation. A wrong outer length returns `BatchError` with the argument name, expected length and found length before any output changes.

**More detail:** It returns the text `scalar` in this version. Both batch functions use groups of at most 64 lanes. A wrong outer length returns `BatchError` with the argument name, the expected length and the found length.

**How it fits:** It describes the implementation of [`error_norm_batch`](#error_norm_batch) and [`hermite_batch`](#hermite_batch).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
