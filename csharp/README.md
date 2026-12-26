# RiceMath ODE for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ode/blob/main/docs/pages/under-construction.md#vb)

Follow a system that changes with time. Supply its rate of change and its start state.
The library follows the state with adaptive or fixed steps. It also finds events,
integrates the state, solves stiff equations, and solves small linear systems.

## Install

The package is not on NuGet yet. Until then, build it from the source. Run these commands in a copy of this repository. Step 1 builds the C library. Step 2 builds the assembly. Step 3 adds it to your project. Step 4 tells the loader where the C library is.

```sh
cargo build --release -p ricemath-ode-capi
dotnet build csharp/src/RiceMath.Ode.csproj -c Release
dotnet add reference csharp/src/RiceMath.Ode.csproj
export RICEMATH_ODE_LIB=$PWD/target/release/libricemath_ode_capi.so
```

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Ode
```

The package id is `RiceMath.Ode`. It targets `net10.0` and has no package dependency. It calls
the C library `ricemath_ode_capi` with source-generated P/Invoke. The package carries the library
in `runtimes/<rid>/native/` for these platforms: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64`
and `win-x64`. The platform `win-arm64` is not built (`.github/workflows/c-release.yml` has no
target for it), so the package has no library for it. On `win-arm64` set `RICEMATH_ODE_LIB` to a
library that you build.

The loader looks for the C library in this order: the file named by the environment variable
`RICEMATH_ODE_LIB`, the library of the package (under `runtimes/<rid>/native` or next to the
assembly), then the system search path. The file is `libricemath_ode_capi.so` on Linux,
`libricemath_ode_capi.dylib` on macOS and `ricemath_ode_capi.dll` on Windows. When none loads,
a `DllNotFoundException` names `RICEMATH_ODE_LIB` and the file that it expected.

## Example

The value starts at 1 and decays at a rate equal to itself. Time is in seconds.

```csharp
using RiceMath.Ode;

double[] y = { 1.0 };
var options = new Options(Rtol: 1e-8, Atol: 1e-10, FirstStep: 0.0, MaxStep: double.PositiveInfinity, MaxSteps: 100000);
var work = new double[Ode.WorkLen(Ode.MethodStages(Method.Dopri5), y.Length)];
var stats = Ode.Solve(Method.Dopri5, (t, state, rate) => rate[0] = -state[0], 0.0, 1.0, y, options, work);
Console.WriteLine($"y(1) = {y[0]:F6}, exact {Math.Exp(-1):F6}, accepted steps {stats.Accepted}");
```

Output:

```text
y(1) = 0.367879, exact 0.367879, accepted steps 12
```

## Read an error

A call that the C library rejects throws `OdeException`. A status code never reaches you as a
number. `Kind` is an `OdeErrorKind`. The other properties are `ArgumentIndex`, `Expected`,
`Found`, `Index`, `ExpectedValue`, `FoundValue`, `Field` and `Reason`; a number that the library
does not give is `null`. The process goes on, and you can make the next call.

```csharp
try
{
    Ode.ValidateOptions(new Options(-1.0, 1e-6, 0.0, double.PositiveInfinity, 100000));
}
catch (OdeException error)
{
    Console.WriteLine($"{error.Kind} {error.Field}");
}
```

Output:

```text
InvalidInput rtol
```

A span that is too short for an implicit length throws `ArgumentException` before the C call.

## Values and callbacks

Use `double` or `float`: each function that has a 32-bit form has an overload with `float` spans
(`OptionsF32`, `EventF32`, `AcceptedF32`, `RhsF32`, `JacF32`, `EventFnF32`, `ObserverF32`).
`DefaultOptionsF32`, `BandLenF32`, `Rosenbrock23WorkLenF32` and `Rosenbrock23FdWorkLenF32` have
their own names because C# cannot overload on the return type alone.
A slice is a `Span<T>` (output) or a `ReadOnlySpan<T>` (input). Its length is the length that the
C function gets. Matrices are row-major. `Options`, `Stats`, `Event` and `Accepted` are record
structs. `Method` is an enum: `Bs23`, `Dopri5`, `Rkf45`, `CashKarp`, `Rk4`, `Euler`, `Midpoint`,
`Heun`, `Ralston`, `Ssprk3` and `Rk38`.

`Rhs` gets `(t, y, dy)` and must write all of `dy`. `Jac` gets `(t, y, dfdy, dfdt)`; both arrays
are zero when it is called. `EventFn` gets `(t, y)` and returns a signed value. `Observer` gets
an `Accepted` record and returns `true` to stop. An exception in a callback does not cross the C
call: it is kept, the solve stops, and the same exception is thrown again after the call.
Independent calls can run on different threads.

## F# and Visual Basic

Both call the same assembly. Visual Basic cannot use spans, so `OdeSimple.Solve` takes arrays.

F#:

```fsharp
open RiceMath.Ode

let y = [| 1.0 |]
let options = Ode.DefaultOptions()
let stats = OdeSimple.Solve(Method.Dopri5, (fun t y dy -> dy.[0] <- -y.[0]), 0.0, 1.0, y, options)
printfn "y(1) = %.3f, accepted steps %d" y.[0] stats.Accepted
```

Visual Basic:

```vb
Imports RiceMath.Ode

Module Example
    Sub Main()
        Dim y() As Double = {1.0}
        Dim options = Ode.DefaultOptions()
        Dim stats = OdeSimple.Solve(Method.Dopri5, Sub(t, s, rate) rate(0) = -s(0), 0.0, 1.0, y, options)
        Console.WriteLine("y(1) = {0:F3}, accepted steps {1}", y(0), stats.Accepted)
    End Sub
End Module
```

Output of both:

```text
y(1) = 0.368, accepted steps 2
```

## Functions

Each C function has a static method of `Ode` in PascalCase. The C context pointer and the error
detail are not parameters: closures carry the context and `OdeException` carries the detail.

### Solve


**In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

**Inputs:**

- `method`: the method table, for example `Method.Dopri5`. It must have an error estimate.
- `f`: your function. It writes the rate of change of the state into its last argument.
- `t0`, `t1`: start time and end time, in your unit of time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances. `Rtol` and `Atol` finite and at least 0, and not both 0. `FirstStep` finite and at least 0. `MaxStep` above 0. `MaxSteps` at least 1.
- `work`: work space. At least `WorkLen(S, y.Length)` values, where `S` is the number of stages of the tableau.

**Result:** The statistics of the run (`Stats`: accepted steps, rejected steps, calls of `f`). The state `y` holds the value at `t1`.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `MaxSteps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`).

**Method:** It makes adaptive Runge-Kutta steps with an embedded pair and checks the error of each step against the tolerance.

**More detail:** The answer is close to the true one, but not exact: its error stays within a small multiple of `atol + rtol * |y|`. In each step the method computes two answers of different order. The gap between them estimates the error of the step, and [`ErrorNorm`](#errornorm) turns that gap into one number. The step is accepted when that number is at most 1, and a bad step is tried again with a smaller one. The method is an embedded [Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) with [adaptive step size](https://en.wikipedia.org/wiki/Adaptive_step_size). Use `f64` for tolerances below about `1e-5`.

**How it fits:** Call [`WorkLen`](#worklen) first to size `work`. Use [`SolveWith`](#solvewith) to see each step, [`SolveDense`](#solvedense) for values at chosen times, [`SolveEvent`](#solveevent) to stop at an event and [`SolveFixed`](#solvefixed) for a fixed number of steps. For a [stiff](https://en.wikipedia.org/wiki/Stiff_equation) problem use [`Rosenbrock23`](#rosenbrock23).

### SolveWith


**In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

**Inputs:**

- `method`: the method table, for example `Method.Dopri5`. It must have an error estimate.
- `f`: your function. It writes the rate of change of the state into its last argument.
- `t0`, `t1`: start time and end time, in your unit of time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances. `Rtol` and `Atol` finite and at least 0, and not both 0. `FirstStep` finite and at least 0. `MaxStep` above 0. `MaxSteps` at least 1.
- `work`: work space. At least `WorkLen(S, y.Length)` values, where `S` is the number of stages of the tableau.
- `observe`: your function. It gets each accepted step. When it returns true, the run stops.

**Result:** The statistics of the run. `y` holds the state at the end of the last accepted step.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `MaxSteps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). The tableau has no error estimate (`InvalidInput`, name `method`).

**Method:** It makes the same steps as `Solve` and calls `observe` after each accepted step.

**More detail:** `observe` gets one `Accepted` value for each accepted step. It holds the times `t0` and `t1`, the states `y0` and `y1`, and the rates of change `f0` and `f1` at both ends. When `observe` returns true, the run stops and `y` holds the state at the end of that step. The step rule is the one of [`Solve`](#solve): the error norm must be at most 1 and the new state must be finite. Copy what you need inside `observe`, because the slices are not valid after it returns. The method is an embedded [Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods).

**How it fits:** [`Solve`](#solve) is this function with an observer that never stops the run. Use [`Hermite`](#hermite) inside `observe` to read values between the two ends of a step. [`SolveDense`](#solvedense), [`SolveIntegral`](#solveintegral) and [`SolveEvent`](#solveevent) are built on this function.

### WorkLen


**In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

**Inputs:**

- `stages`: the number of stages of the tableau. A whole number.
- `n`: the number of values in the state. A whole number.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

**Method:** It multiplies the number of stages by the size of the state and adds the room for the other arrays.

**More detail:** A solver keeps its stages and two more arrays, each as long as the state. So the length is `(stages + 2) * n`. For `BS23` (4 stages) and a state of 2 values it is 12. When the product does not fit in a whole number, the function gives the largest whole number instead of wrapping around.

**How it fits:** Call it before [`Solve`](#solve), [`SolveWith`](#solvewith) and [`SolveFixed`](#solvefixed). Other functions have their own size rules: [`RichardsonWorkLen`](#richardsonworklen), [`Rosenbrock23WorkLen`](#rosenbrock23worklen) and [`Rosenbrock23FdWorkLen`](#rosenbrock23fdworklen).

### Step


**In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

**Inputs:**

- `method`: the method table.
- `f`: your function for the rate of change.
- `t`: the time at the start of the step. Finite.
- `h`: the step size, in your unit of time. Finite. A negative value steps back in time.
- `y`: the state at `t`. At least one value.
- `k`: work space for the stages. It holds `S * n` values. The first `n` values must hold `f(t, y)` when you call.
- `yNew`: the new state. At least `n` values.
- `err`: the error estimate. At least `n` values.

**Result:** The new state in `yNew` and the error estimate in `err`.

**It fails when:** An input is not valid (`InvalidInput`): `t` or `h` is not finite, `y` is empty, or `k`, `yNew` or `err` is too short.

**Method:** It computes each stage of the tableau, then adds the weighted stages to the state.

**More detail:** A [Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) step computes several slopes of `y`, called stages, at points inside the step. The first stage is `f(t, y)`, which you must put in `k` before the call. The new state is `y + h * (b_1 k_1 + b_2 k_2 + ...)`, where the weights `b_j` come from the [tableau](https://en.wikipedia.org/wiki/Butcher_tableau). The error estimate uses a second set of weights `e_j` in the same way. It is zero for a table without an error estimate, such as `RK4`. The function calls `f` `S - 1` times and never accepts or rejects the step.

**How it fits:** [`Solve`](#solve) and [`SolveFixed`](#solvefixed) call it in a loop. Use [`ErrorNorm`](#errornorm) to judge its `err` result. For a [stiff](https://en.wikipedia.org/wiki/Stiff_equation) problem use [`Rosenbrock23Step`](#rosenbrock23step) instead.

### ErrorNorm


**In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

**Inputs:**

- `err`: the error estimate of the step.
- `y0`: the state at the start of the step.
- `y1`: the state at the end of the step.
- `Atol`: the absolute tolerance, in the unit of the state. At least 0.
- `Rtol`: the relative tolerance. At least 0.

**Result:** One number: the root mean square of the scaled error.

**It fails when:** It does not return an error. The result is not a number when a tolerance makes the scale zero.

**Method:** It divides each error by `atol + rtol * max(|y0|, |y1|)` and takes the root mean square.

**More detail:** The result is `sqrt(sum_i (err_i / sc_i)^2 / n)` with the scale `sc_i = atol + rtol * max(|y0_i|, |y1_i|)`. That is the [root mean square](https://en.wikipedia.org/wiki/Root_mean_square) of the errors, each divided by the error that you accept for that value. `Atol` has the unit of the state. `Rtol` has no unit. An empty `err` gives 0. A ratio above about `1e154` (for `f64`) gives infinity, and a solver rejects that step.

**How it fits:** [`SolveWith`](#solvewith) calls it after each step. [`InitialStep`](#initialstep) scales its values in the same way. The tolerances come from `Options`. Use [`error_norm_batch`](#error_norm_batch) for many steps at once.

### InitialStep


**In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

**Inputs:**

- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite and not equal.
- `y0`: the start state. At least one value, all finite.
- `f0`: the rate of change at the start. You must compute it first. At least as many values as `y0`.
- `q`: the order of the step size rule of the tableau.
- `options`: the tolerances, as for `Solve`.
- `work`: work space of at least `2 * y0.len()` values.

**Result:** A positive step size.

**It fails when:** An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `t1` equals `t0`, `y0` is empty or not finite, `f0` is too short, an option is wrong or `work` is too short.

**Method:** It uses the usual start step rule: it tries a small test step and scales the size from the size of `y0` and of the rates of change.

**More detail:** A first step that is too large wastes a rejected step, and one that is too small wastes work. The rule looks at the size of the state and of its rate of change, and it uses a small test step scaled by the tolerances. The size is always positive, and the direction of the step is the sign of `t1 - t0`. The function calls `f` once. It is the usual start rule for embedded [Runge–Kutta methods](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods).

**How it fits:** [`Solve`](#solve) and [`SolveWith`](#solvewith) call it when `FirstStep` is 0. Use it with [`Step`](#step) and [`ErrorNorm`](#errornorm) when you write your own loop.

### SolveDense


**In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

**Inputs:**

- `method`, `f`, `options`, `work`: as for `Solve`.
- `t0`: the start time. Finite.
- `y`: the start state. It holds the state at the last output time at the end.
- `t_out`: the output times. Not empty, all finite, and in one direction from `t0`. A time may repeat.
- `y_out`: room for the results. At least `y.Length * t_out.len()` values, one group for each output time.

**Result:** The statistics of the run. `y_out` holds the state at each output time.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `MaxSteps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). `t_out` is empty or not in order (`InvalidInput`).

**Method:** It runs the adaptive solver and fills each output time with a cubic curve over the step that holds it.

**More detail:** The solver chooses its own steps by the error rule, not by your times. This function then fills each output time from the [cubic Hermite curve](https://en.wikipedia.org/wiki/Cubic_Hermite_spline) of the step that holds that time. That curve has local error of order `h^4`, one order below a fifth-order pair. So the values between steps are less exact than the values at the ends of steps. An output time equal to `t0` gets the start state exactly. A time may repeat, but the times must not turn back.

**How it fits:** It is built on [`SolveWith`](#solvewith) and [`Hermite`](#hermite). Use [`Solve`](#solve) when you need only the last state. Use [`SolveEvent`](#solveevent) to stop at an event and [`SolveIntegral`](#solveintegral) for the area under the curve.

### Hermite


**In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

**Inputs:**

- `Step`: the accepted step, from `SolveWith`. It holds the times, the states and the rates of change at both ends.
- `t`: the time to read, in your unit of time. It should lie inside the step.
- `out`: room for the state. It gets the smaller of `out.len()` and the state size.

**Result:** The state at `t` in `out`.

**It fails when:** It does not return an error. A time outside the step gives a guess that gets worse far from the step. A step of zero length gives values that are not numbers.

**Method:** It fits a cubic curve through the states and the rates of change at both ends of the step.

**More detail:** The cubic matches the state and the rate of change at both ends of the step. With `h = t1 - t0` and `th = (t - t0) / h`, `th = 0` gives `y0` and `th = 1` gives `y1`, exactly. The local error is of order `h^4`. For `y = t^3` on `[0, 1]` (`y0 = 0`, `y1 = 1`, `f0 = 0`, `f1 = 3`) the cubic is exact, and at `t = 0.5` it gives 0.125. A time outside the step extrapolates, and the error grows fast.

**How it fits:** [`SolveWith`](#solvewith) gives you the accepted steps. [`SolveDense`](#solvedense), [`SolveIntegral`](#solveintegral) and [`SolveEvent`](#solveevent) use this function inside. [`hermite_batch`](#hermite_batch) does the same for many steps at once.

### SolveIntegral


**In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

**Inputs:**

- `method`, `f`, `options`, `work`: as for `Solve`.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state. At least one value, all finite.
- `integral`: room for the areas. At least `y.Length` values. The function sets them to 0 first.

**Result:** The statistics of the run. `y` holds the state at `t1`. `integral` holds the areas.

**It fails when:** An input is not valid (`InvalidInput`), including an `integral` that is too short. The other failures are those of `Solve`. When `t0` equals `t1`, the areas are 0 and `f` is not called.

**Method:** It adds the area of the cubic curve of each accepted step.

**More detail:** The area comes from the same run as the state, with no extra calls of `f`. For each accepted step the function adds `h*(y0+y1)/2 + h*h*(f0-f1)/12`. This is the exact area under the [cubic Hermite curve](https://en.wikipedia.org/wiki/Cubic_Hermite_spline) of the step. For `y' = 3 t^2` and `y(0) = 0` the state is `y = t^3`, and its area over 0 to 2 is `t^4 / 4 = 4`. The doc test checks this to `1e-4`. When `t0` equals `t1`, the areas are 0 and `f` is not called.

**How it fits:** It makes the same steps as [`SolveDense`](#solvedense). Use [`Solve`](#solve) when you need only the state. [`SolveWith`](#solvewith) shows the steps that it adds up.

### SolveEvent


**In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

**Inputs:**

- `method`, `f`, `options`: as for `Solve`.
- `g`: your event function. It gives a number. The event is where the sign changes.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state. It holds the state at the event, or at `t1`, when you return.
- `work`: work space of at least `WorkLen(S, n) + n` values.

**Result:** An `Event`: whether the event was found, the time of it, and the statistics. `y` holds the state at the event.

**It fails when:** As for `Solve`. A zero of `g` at `t0` is not an event.

**Method:** It runs the adaptive solver, then finds the sign change inside the step with a bisection of the cubic curve.

**More detail:** The event function `g(t, y)` is a number that you design, such as the height of the ball. The solver checks `g` at both ends of each accepted step. When the sign differs, it cuts the step in half again and again, on the [cubic Hermite curve](https://en.wikipedia.org/wiki/Cubic_Hermite_spline), at most 200 times. The event time is the left end of the last small piece, so its accuracy is that of the cubic. A zero of `g` at `t0` is not an event. A `g` that only touches zero without a sign change is not found.

**How it fits:** Use [`SolveEventDir`](#solveeventdir) to catch only a rising or only a falling crossing. Use [`Solve`](#solve) when there is no stop condition and [`SolveDense`](#solvedense) for output at set times. The work space needs `n` more values than for [`Solve`](#solve).

### SolveEventDir


**In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

**Inputs:**

- `method`, `f`: as for `Solve`.
- `g`: your event function. It gives a number. The event is where the sign changes.
- `t0`, `t1`: start time and end time. Finite.
- `event_options`: the tolerances and the direction, made with `EventOptions::new` and `EventOptions::with_direction`. The direction is 1 (rising), -1 (falling) or 0 (both).
- `y`: the state. It holds the state at the event, or at `t1`, when you return.
- `work`: work space of at least `WorkLen(S, n) + n` values.

**Result:** An `Event`, as for `SolveEvent`.

**It fails when:** The direction is not 1, -1 or 0 (`InvalidInput`, name `direction`). The other failures are those of `SolveEvent`.

**Method:** It does the work of `SolveEvent`, and it accepts a sign change only in the direction that you ask for.

**More detail:** Direction 1 accepts only a rising crossing: `g` goes from below 0 to 0 or more. Direction -1 accepts only a falling crossing: `g` goes from above 0 to 0 or less. Direction 0 gives the result of [`SolveEvent`](#solveevent). The direction follows the order of integration. In a backward run, a rising crossing is one that rises while the time falls. Any other direction value fails before any other check.

**How it fits:** It is [`SolveEvent`](#solveevent) with a filter. Build `event_options` with `EventOptions::new` and `EventOptions::with_direction`. [`SolveWith`](#solvewith) gives the observer form.

### Dop853Solve


**In plain words:** Gives you the state of your system at a later time, like `solve`, but with the eighth-order method. Use it when you need many correct digits of a smooth problem.

**Call:** `public static Stats Dop853Solve(Rhs f, double t0, double t1, Span<double> y, Options options, Span<double> work)`

**Inputs:**

- `f`: your function. It writes the rate of change of the state into its last argument.
- `t0`, `t1`: start time and end time, in your unit of time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances, as for `Solve`.
- `work`: work space. At least `Dop853WorkLen(y.Length)` values.

**Result:** The statistics of the run. The state `y` holds the value at `t1`.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `MaxSteps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`).

**Method:** It makes adaptive steps of DOP853. The error of a step is `e5 / sqrt((e5 + 0.01 * e3) * n)`, where `e5` and `e3` are the scaled squared sizes of the two error estimates and `n` is the number of values.

**More detail:** The answer stays within a small multiple of `atol + rtol * |y|`. The step rule is the one of `Solve` with the exponent `-1/8`. It makes 12 calls of `f` for each step.

**How it fits:** Size `work` with [`Dop853WorkLen`](#dop853worklen). Use [`Dop853SolveDense`](#dop853solvedense) for values at chosen times and [`Dop853SolveEvent`](#dop853solveevent) to stop at an event. For a loose tolerance use [`Solve`](#solve) with `Method.Dopri5`.

### Dop853WorkLen


**In plain words:** Tells you how much work space the DOP853 functions need.

**Call:** `public static long Dop853WorkLen(int n)`

**Inputs:**

- `n`: the number of values of the state.

**Result:** `26 * n` values.

**It fails when:** It does not fail.

**Method:** 16 stages, the new state, two error vectors and 7 vectors of the dense output, each of `n` values.

**More detail:** The event function needs the value for `n + 1`.

**How it fits:** Give a slice of this length as `work` to [`Dop853Solve`](#dop853solve).

### Dop853SolveDense


**In plain words:** Gives you the state at the times that you choose, with the dense output of order 7 of DOP853.

**Call:** `public static Stats Dop853SolveDense(Rhs f, double t0, Span<double> y, ReadOnlySpan<double> tOut, Span<double> yOut, Options options, Span<double> work)`

**Inputs:**

- `f`, `options`, `work`: as for `Dop853Solve`.
- `t0`: the start time. Finite.
- `y`: the start state. It holds the state at the last output time at the end.
- `tOut`: the output times. Not empty, all finite, and in one direction from `t0`.
- `yOut`: room for the results. At least `y.Length * tOut.Length` values.

**Result:** The statistics of the run. `yOut` holds the state at each output time.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input), or for the reasons of `Dop853Solve`.

**Method:** It runs `Dop853Solve` and fills each output time from the polynomial of order 7 over the step that holds it.

**More detail:** A step that holds an output time costs 3 more calls of `f`. A step with no output time costs none.

**How it fits:** Use [`Dop853Solve`](#dop853solve) when you need only the last state, and [`SolveDense`](#solvedense) for the cubic curve of the other methods.

### Dop853SolveEvent


**In plain words:** Runs the system until a function of the state changes sign, and tells you when.

**Call:** `public static Event Dop853SolveEvent(Rhs f, EventFn g, double t0, double t1, Span<double> y, Options options, Span<double> work)`

**Inputs:**

- `f`, `t0`, `t1`, `y`, `options`: as for `Dop853Solve`.
- `g`: the event function `g(t, y)`. Only its sign matters.
- `work`: at least `Dop853WorkLen(y.Length + 1)` values.

**Result:** `found`, the event time `t` and the statistics. `y` holds the state at the event, or at `t1` when there is none.

**It fails when:** An input is not valid (`InvalidInput`), or for the reasons of `Dop853Solve`.

**Method:** It checks the sign of `g` at the ends of each accepted step and bisects on the dense output of order 7.

**More detail:** Two sign changes inside one step can be missed. Use a smaller `MaxStep`.

**How it fits:** [`SolveEvent`](#solveevent) does the same for the other methods.

### Dop853Step


**In plain words:** Makes one step of DOP853 and gives the two error estimates. Use it to write your own loop.

**Call:** `public static void Dop853Step(Rhs f, double t, double h, ReadOnlySpan<double> y, Span<double> k, Span<double> yNew, Span<double> err5, Span<double> err3)`

**Inputs:**

- `f`: your function.
- `t`, `h`: the time and the step size, in your unit of time. Both finite. A negative `h` steps back.
- `y`: the state at `t`. At least one value.
- `k`: stage memory, at least `13 * y.Length` values. The first `y.Length` values hold `f(t, y)` when you call.
- `yNew`, `err5`, `err3`: room for the new state and the two error vectors, at least `y.Length` values each.

**Result:** `yNew` holds the state at `t + h` (order 8). `k` ends with the stage `f(t + h, yNew)`, the first stage of the next step.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input).

**Method:** 12 stages, then the weights of the method, and the two error vectors from the 13 stages.

**More detail:** It does not accept or reject the step. Use [`Dop853ErrorNorm`](#dop853errornorm).

**How it fits:** [`Dop853Solve`](#dop853solve) is a loop of this function.

### Dop853ErrorNorm


**In plain words:** Turns the two error vectors of a DOP853 step into one number. A step is good when the number is at most 1.

**Call:** `public static double Dop853ErrorNorm(ReadOnlySpan<double> err5, ReadOnlySpan<double> err3, ReadOnlySpan<double> y0, ReadOnlySpan<double> y1, double atol, double rtol)`

**Inputs:**

- `err5`, `err3`: the error vectors of `Dop853Step`.
- `y0`, `y1`: the state before and after the step.
- `Atol`, `Rtol`: the tolerances. Finite and at least 0.

**Result:** `e5 / sqrt((e5 + 0.01 * e3) * n)`, with the scaled squared sizes `e5` and `e3`. Zero for an empty vector or two zero estimates.

**It fails when:** It does not fail.

**Method:** The scale of value `i` is `atol + rtol * max(|y0_i|, |y1_i|)`.

**More detail:** This is the rule that makes the error of the two estimates behave like an estimate of order 8 for the step size.

**How it fits:** Use it with [`Dop853Step`](#dop853step).

### Dop853DensePrepare


**In plain words:** Prepares the curve inside one DOP853 step, so you can ask for values between the two ends of the step.

**Call:** `public static void Dop853DensePrepare(Rhs f, double t, double h, ReadOnlySpan<double> y, ReadOnlySpan<double> yNew, Span<double> k, Span<double> rc)`

**Inputs:**

- `f`, `t`, `h`, `y`: as for `Dop853Step`.
- `yNew`: the new state from `Dop853Step`.
- `k`: stage memory, at least `16 * y.Length` values; the first 13 stages come from `Dop853Step`.
- `rc`: room for the curve, at least `7 * y.Length` values.

**Result:** `rc` holds the curve. It makes 3 calls of `f`.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input).

**Method:** It computes 3 more stages and combines the 16 stages with the weights of the dense output.

**More detail:** Make it only when you need values inside the step.

**How it fits:** Read values with [`Dop853DenseEval`](#dop853denseeval).

### Dop853DenseEval


**In plain words:** Gives the state at a time inside a step, from the curve of `dop853_dense_prepare`.

**Call:** `public static void Dop853DenseEval(double t0, double h, ReadOnlySpan<double> y0, ReadOnlySpan<double> rc, double t, Span<double> output)`

**Inputs:**

- `t0`, `h`: the start time and the size of the step.
- `y0`: the state at `t0`.
- `rc`: the curve from `Dop853DensePrepare`.
- `t`: the time, between `t0` and `t0 + h`.
- `output`: room for `y0.Length` values.

**Result:** `output` holds the state at `t`. It makes no call of `f`.

**It fails when:** It does not fail. Outside the step the curve extrapolates and the error grows fast.

**Method:** A polynomial of degree 8 in `theta = (t - t0) / h`.

**More detail:** The error inside a step is of order 8 in the step size (the dense output has order 7).

**How it fits:** See the example of [`Dop853DensePrepare`](#dop853denseprepare).

### SolveFixed


**In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

**Inputs:**

- `method`: the method table. The error estimate is not used.
- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite.
- `steps`: the number of steps. At least 1.
- `y`: the state. At least one value, all finite.
- `work`: work space of at least `WorkLen(S, y.Length)` values.

**Result:** The statistics of the run. `y` holds the state at `t1`.

**It fails when:** An input is not valid (`InvalidInput`): `t0` or `t1` is not finite, `steps` is 0, `y` is wrong, or `work` is too short.

**Method:** It takes `steps` steps of the size `(t1 - t0) / steps` with the table that you give.

**More detail:** Every step has the size `h = (t1 - t0) / steps`. In each step the state moves by `h` times a weighted sum of the stages of the table. There is no error control: double `steps` and compare to check the result. The count of calls of `f` is exactly `steps * S`. Pick the table that you want, for example `RK4`, `EULER` ([Euler method](https://en.wikipedia.org/wiki/Euler_method)), `MIDPOINT` ([midpoint method](https://en.wikipedia.org/wiki/Midpoint_method)) or `HEUN` ([Heun's method](https://en.wikipedia.org/wiki/Heun%27s_method)).

**How it fits:** [`Solve`](#solve) chooses the step size from a tolerance instead. [`Step`](#step) makes one such step. [`SolveFixedRichardson`](#solvefixedrichardson) adds an error estimate to this function. Size `work` with [`WorkLen`](#worklen).

### SolveFixedRichardson


**In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

**Inputs:**

- `method`: the method table. The error estimate is not used.
- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite.
- `steps`: the number of steps. At least 1.
- `y`: the state. At least one value, all finite.
- `err`: room for the error estimate. At least `y.Length` values.
- `work`: work space of at least `RichardsonWorkLen(S, y.Length)` values.

**Result:** The statistics of the run. `y` holds the improved state. `err` holds the estimate of the error.

**It fails when:** An input is not valid (`InvalidInput`): as for `SolveFixed`, or twice `steps` does not fit in a 32-bit number, or the method has order 0, or `err` or `work` is too short.

**Method:** It runs with `steps` and with `2 * steps` steps and uses the difference of the two results to estimate and remove the error.

**More detail:** The function runs `steps` steps and then `2 * steps` steps. With `p` the order of the table and `d = 2^p - 1`, the error estimate is `err = (y2 - y1) / d`. The improved state is `y = y2 + err`, which has one order more. `err` estimates the error of `y2`. The cost is three times the calls of `f` of [`SolveFixed`](#solvefixed) with `steps` steps. With `f32` the estimate cannot fall below the `f32` rounding level.

**How it fits:** Size `work` with [`RichardsonWorkLen`](#richardsonworklen). Use [`SolveFixed`](#solvefixed) when you do not need the error estimate. [`Solve`](#solve) gives error control by tolerance instead.

### RichardsonWorkLen


**In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

**Inputs:**

- `stages`: the number of stages of the tableau.
- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

**Method:** It adds the work space of one run to the room for the extra results.

**More detail:** The length is `WorkLen(stages, n) + 2 n`. The extra `2 n` values hold copies of the start state and of the result of the first run. When the result does not fit in a whole number, it saturates at the largest whole number.

**How it fits:** Call it before [`SolveFixedRichardson`](#solvefixedrichardson). [`WorkLen`](#worklen) gives the size for the other solvers.

### Rosenbrock23


**In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

**Inputs:**

- `f`: your function for the rate of change.
- `jac`: your function for the Jacobian. It writes the table of rates (row by row, `n * n` values) and the rate of change with time.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state.
- `options`: the tolerances, as for `Solve`.
- `work`: work space of at least `Rosenbrock23WorkLen(n)` values.
- `pivots`: room for `n` whole numbers.

**Result:** The statistics of the run, with the count of Jacobians. `y` holds the state at `t1`.

**It fails when:** As for `Solve`. A matrix of a step is singular (`SingularMatrix`).

**Method:** It makes adaptive steps of the Rosenbrock 2(3) method and solves a linear system with LU factorisation in each step.

**More detail:** On a [stiff](https://en.wikipedia.org/wiki/Stiff_equation) problem an ordinary solver must take tiny steps to stay stable, even when the answer is smooth. A [Rosenbrock method](https://en.wikipedia.org/wiki/Rosenbrock_methods) solves a linear system in each step, with the [Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant), and so takes much larger steps. This one is of order 2 with an order 3 error estimate. Each attempt factors one matrix with [LU factorisation](https://en.wikipedia.org/wiki/LU_decomposition). The step size rule is that of [`Solve`](#solve) with order 2, so a tight `Rtol` costs many steps. The run fails when the step falls below `16 * EPSILON * |t|`.

**How it fits:** Use [`Rosenbrock23Fd`](#rosenbrock23fd) when you cannot write the Jacobian. Use [`Solve`](#solve) first for problems that are not stiff, because it is cheaper per step. [`Rosenbrock23Step`](#rosenbrock23step) makes one step. [`LuFactor`](#lufactor) and [`LuSolve`](#lusolve) do the linear algebra inside.

### Rosenbrock23Fd


**In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

**Inputs:**

- `f`: your function for the rate of change.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state.
- `options`: the tolerances, as for `Solve`.
- `work`: work space of at least `Rosenbrock23FdWorkLen(n)` values.
- `pivots`: room for `n` whole numbers.

**Result:** The statistics of the run. `y` holds the state at `t1`.

**It fails when:** As for `Rosenbrock23`.

**Method:** It builds the Jacobian with small changes of each value (`FdJacobian`) and then runs the same method as `Rosenbrock23`.

**More detail:** In each attempt the library builds the [Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant) with [`FdJacobian`](#fdjacobian), from `n + 1` calls of `f`. These calls count in `Stats.evaluations`. The [finite difference](https://en.wikipedia.org/wiki/Finite_difference) has a relative error near `sqrt(EPSILON)`. The steps, the step size rule and the errors are those of [`Rosenbrock23`](#rosenbrock23).

**How it fits:** It is [`Rosenbrock23`](#rosenbrock23) without the Jacobian function. Size `work` with [`Rosenbrock23FdWorkLen`](#rosenbrock23fdworklen). Write `jac` and use [`Rosenbrock23`](#rosenbrock23) when you want a more exact Jacobian and fewer calls of `f`.

### Rosenbrock23Step


**In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

**Inputs:**

- `f`, `jac`: as for `Rosenbrock23`.
- `t`: the time at the start. Finite.
- `h`: the step size. Finite and not 0.
- `y`: the state at `t`.
- `out`: room for the new state and then the error estimate. `2 * n` values.
- `work`: work space of at least `Rosenbrock23WorkLen(n)` values.
- `pivots`: room for `n` whole numbers.

**Result:** The new state and the error estimate in `out`.

**It fails when:** An input is not valid (`InvalidInput`). A matrix is singular (`SingularMatrix`). `f` is not finite (`NonFiniteValue`).

**Method:** It solves one linear system with the matrix `I - h J / (2 + sqrt(2))` and combines the results into a second order answer and an error estimate.

**More detail:** The step solves one linear system with the matrix `W = I - h J / (2 + sqrt(2))`, where `J` is the [Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant). The result is a new state of order 2 and an error estimate of order 3. `out` holds the new state first and then the error, each `n` values long. A Jacobian with the wrong layout or sign gives a poor result and no error.

**How it fits:** [`Rosenbrock23`](#rosenbrock23) is the adaptive loop built on it. Size `work` with [`Rosenbrock23WorkLen`](#rosenbrock23worklen). [`Step`](#step) is the same idea for an ordinary table.

### Rosenbrock23WorkLen


**In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

**Method:** It gives a fixed number of arrays of size `n` and one matrix of size `n * n`.

**More detail:** The length is `n * n + 9 * n`: `n * n` values for the matrix and `9 * n` values for the other arrays. When the result does not fit in a whole number, it saturates at the largest whole number.

**How it fits:** Call it before [`Rosenbrock23`](#rosenbrock23) or [`Rosenbrock23Step`](#rosenbrock23step). [`Rosenbrock23FdWorkLen`](#rosenbrock23fdworklen) gives the size for the version without a Jacobian.

### Rosenbrock23FdWorkLen


**In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

**Method:** It adds the room for the finite difference Jacobian to the work space of `Rosenbrock23`.

**More detail:** The length is `Rosenbrock23WorkLen(n) + 3 n`. The extra `3 n` values are room for the [finite difference](https://en.wikipedia.org/wiki/Finite_difference) Jacobian. When the result does not fit in a whole number, it saturates at the largest whole number.

**How it fits:** Call it before [`Rosenbrock23Fd`](#rosenbrock23fd). [`Rosenbrock23WorkLen`](#rosenbrock23worklen) gives the size when you supply the Jacobian.

### FdJacobian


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

**More detail:** The [Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant) is the table of how each part of `f` changes when you change one value of the state. Column `j` uses the small change `h_j = sqrt(eps) * max(|y_j|, 1)` and the quotient `(f_i(t, y + h_j e_j) - f0_i) / h_j`. The time column `jt` uses `sqrt(eps) * max(|t|, 1)` in the same way. In all it makes `n + 1` calls of `f`. This is a forward [finite difference](https://en.wikipedia.org/wiki/Finite_difference), so it is not exact.

**How it fits:** [`Rosenbrock23Fd`](#rosenbrock23fd) calls it in each attempt. You may use it to make the `jac` input of [`Rosenbrock23Step`](#rosenbrock23step) or [`Rosenbrock23`](#rosenbrock23).

### Radau5


**In plain words:** Gives you the state of a stiff system at a later time with a method of order 5. You give the Jacobian.

**Call:** `public static Stats Radau5(Rhs f, Jacobian jac, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:**

- `f`: your function. It writes the rate of change of the state into its last argument.
- `jac`: your Jacobian `df/dy`. It writes `n * n` values, row by row, into its last argument.
- `t0`, `t1`: start time and end time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances, as for `Solve`.
- `work`: at least `Radau5WorkLen(y.Length)` values. `pivots`: at least `3 * y.Length` values.

**Result:** The statistics of the run.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `MaxSteps` steps before the end (`TooManySteps`); this is also the outcome when Newton fails again and again. The step size gets too small (`StepSizeTooSmall`).

**Method:** One real linear solve of order `n` and one of order `2 n` (the complex pair, stored as a real matrix) for each Newton iteration. A failed Newton iteration halves the step. The Jacobian is reused while Newton needs at most 3 iterations.

**More detail:** The error estimate has order 3; the step factor is `0.9 * err^(-1/4)`, limited to 0.2 and 8.

**How it fits:** Use [`Rosenbrock23`](#rosenbrock23) for loose tolerances. Use [`Radau5Fd`](#radau5fd) without a Jacobian, [`Radau5Mass`](#radau5mass) with a mass matrix and [`Radau5Observe`](#radau5observe) for dense output.

**Example:** The stiff solvers `Radau5` and `Bdf` take the Jacobian. Both follow `y' = -y` from 0 to 1.

```csharp
using RiceMath.Ode;

var options = Ode.DefaultOptions();
var y = new[] { 1.0 };
Ode.Radau5((t, s, rate) => rate[0] = -s[0], (t, s, jac) => jac[0] = -1.0, 0.0, 1.0, y, options,
    new double[Ode.Radau5WorkLen(1)], new nuint[3]);
var z = new[] { 1.0 };
Ode.Bdf((t, s, rate) => rate[0] = -s[0], (t, s, jac) => jac[0] = -1.0, 0.0, 1.0, z, options,
    new double[Ode.BdfWorkLen(1)], new nuint[1]);
Console.WriteLine($"{Math.Abs(y[0] - Math.Exp(-1)) < 1e-3} {Math.Abs(z[0] - Math.Exp(-1)) < 1e-2}");
Console.WriteLine($"{Ode.Radau5WorkLen(2)} {Ode.Radau5FdWorkLen(2)} {Ode.BdfWorkLen(2)} {Ode.BdfFdWorkLen(2)}");
```

Output:

```text
True True
56 62 54 60
```

### Radau5Fd


**In plain words:** The same as `radau5`, but without a Jacobian: the Jacobian is estimated by small changes of each value.

**Call:** `public static Stats Radau5Fd(Rhs f, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `Radau5`, without `jac`. `work`: at least `Radau5FdWorkLen(y.Length)` values.

**Result:** The statistics of the run.

**It fails when:** As for `Radau5`.

**Method:** Forward differences with `FdJacobian`; each Jacobian costs `n + 1` calls of `f`.

**More detail:** The Jacobian has about `sqrt(EPSILON)` relative error.

**How it fits:** Write `jac` and use [`Radau5`](#radau5) for fewer calls of `f`.

### Radau5Mass


**In plain words:** Solves `M y' = f(t, y)` with a mass matrix `M`, also a singular one (equations of index 1).

**Call:** `public static Stats Radau5Mass(Rhs f, Jacobian jac, ReadOnlySpan<double> mass, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `Radau5`, with `mass` (`n * n` finite values, row by row) after `jac`. The start state must satisfy the algebraic rows.

**Result:** The statistics of the run.

**It fails when:** As for `Radau5`, and `mass` is short or not finite (`InvalidInput`).

**Method:** `M` goes into the Newton matrices and the residual.

**More detail:** The error estimate of the algebraic rows comes through the Newton matrix.

**How it fits:** [`Radau5MassFd`](#radau5massfd) estimates the Jacobian.

### Radau5MassFd


**In plain words:** `radau5_mass` without a Jacobian.

**Call:** `public static Stats Radau5MassFd(Rhs f, ReadOnlySpan<double> mass, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `Radau5Mass`, without `jac`; `work`: at least `Radau5FdWorkLen(y.Length)` values.

**Result:** The statistics of the run.

**It fails when:** As for `Radau5Mass`.

**Method:** Forward differences, as in `Radau5Fd`.

**More detail:** None.

**How it fits:** [`Radau5Mass`](#radau5mass) takes your Jacobian.

### Radau5Observe


**In plain words:** Like `radau5`, and tells your function about each accepted step so that you can read the solution between the steps.

**Call:** `public static Stats Radau5Observe(Rhs f, Jacobian jac, RadauObserver observe, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `Radau5`, with `observe(t0, t1, y0, z)` after `jac`. `y0` is the state at the start of the step and `z` the `3 n` stage increments.

**Result:** The statistics of the run.

**It fails when:** As for `Radau5`.

**Method:** Calls `obs` once for each accepted step.

**More detail:** Give `y0` and `z` to `Radau5Interp`.

**How it fits:** [`Radau5Interp`](#radau5interp) evaluates the polynomial.

### Radau5Interp


**In plain words:** Gives the state inside one accepted step from the polynomial of the method.

**Call:** `public static void Radau5Interp(double theta, ReadOnlySpan<double> y0, ReadOnlySpan<double> z, Span<double> output)`

**Inputs:**

- `theta`: `(t - t0) / (t1 - t0)`, finite, normally between 0 and 1.
- `y0`: the state at the start of the step. At least one value, all finite.
- `z`: the `3 * y.Length` stage increments of the step.
- `output`: the result, `y0.Length` values.

**Result:** `output` holds `y0 + sum_j L_j(theta) z_j`.

**It fails when:** `theta` is not finite, `y0` is empty or not finite, or `z` or `output` is too short (`InvalidInput`).

**Method:** The Lagrange form on the nodes `0, c1, c2, c3`.

**More detail:** The error inside the step is of order 3.

**How it fits:** Call it from the `observe` of [`Radau5Observe`](#radau5observe).

### Radau5Tableau


**In plain words:** Gives the nodes and the matrix of the method, derived from the definition.

**Call:** `public static void Radau5Tableau(Span<double> c, Span<double> a)`

**Inputs:** None.

**Result:** The nodes `c` and the matrix `A` (3 by 3). The last row of `A` holds the weights.

**It fails when:** It does not fail.

**Method:** The nodes are the zeros of the right Radau polynomial; `A` is the integral of the Lagrange basis.

**More detail:** Values are unit-free.

**How it fits:** The solvers derive the same values.

### Radau5WorkLen


**In plain words:** Tells you how much work space `radau5`, `radau5_mass` and `radau5_observe` need.

**Call:** `public static long Radau5WorkLen(int n)`

**Inputs:** `n`: the number of values of the state.

**Result:** `6 * n * n + 16 * n` values. The pivots need `3 * n`.

**It fails when:** It does not fail.

**Method:** Stage vectors, two Newton matrices of order `n` and `2 n`, and the Jacobian.

**More detail:** None.

**How it fits:** Give a slice of this length as `work` to [`Radau5`](#radau5).

### Radau5FdWorkLen


**In plain words:** Tells you how much work space `radau5_fd` and `radau5_mass_fd` need.

**Call:** `public static long Radau5FdWorkLen(int n)`

**Inputs:** `n`: the number of values of the state.

**Result:** `Radau5WorkLen(n) + 3 * n` values.

**It fails when:** It does not fail.

**Method:** The work space of `Radau5` and the scratch of the difference Jacobian.

**More detail:** None.

**How it fits:** Give a slice of this length as `work` to [`Radau5Fd`](#radau5fd).

### Bdf


**In plain words:** Gives you the state of a stiff system at a later time. You give the Jacobian.

**Call:** `public static Stats Bdf(Rhs f, Jacobian jac, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:**

- `f`: your function. It writes the rate of change of the state into its last argument.
- `jac`: your Jacobian `df/dy`. It writes `n * n` values, row by row, into its last argument.
- `t0`, `t1`: start time and end time. Both finite. `t1` may be less than `t0`.
- `y`: the state. It holds the start state when you call, and the end state when the function returns. At least one value, all finite.
- `options`: the tolerances, as for `Solve`.
- `work`: at least `BdfWorkLen(y.Length)` values. `pivots`: at least `y.Length` values.

**Result:** The statistics of the run.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `MaxSteps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`).

**Method:** A simplified Newton iteration with `I - (h / gamma_k) J`, where `gamma_k = 1 + 1/2 + ... + 1/k`. A failed Newton iteration renews an old Jacobian, or halves the step. The factors are reused while the step changes by less than 25 percent.

**More detail:** The error of order `q` is `nabla^(q+1) y_{n+1} / ((q+1) gamma_q)`. It is computed for the orders `k - 1`, `k` and `k + 1`; the order with the largest step factor `0.9 err^(-1/(q+1))` is used, with the factor limited to 0.2 and 10.

**How it fits:** Use [`BdfFd`](#bdffd) without a Jacobian, [`BdfBand`](#bdfband) for a banded Jacobian and [`BdfObserve`](#bdfobserve) for dense output.

### BdfFd


**In plain words:** The same as `bdf`, but without a Jacobian: the Jacobian is estimated by small changes of each value.

**Call:** `public static Stats BdfFd(Rhs f, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `Bdf`, without `jac`. `work`: at least `BdfFdWorkLen(y.Length)` values.

**Result:** The statistics of the run.

**It fails when:** As for `Bdf`.

**How it fits:** Write `jac` and use [`Bdf`](#bdf) for fewer calls of `f`.

### BdfBand


**In plain words:** The same as `bdf` for a Jacobian that has only a few diagonals.

**Call:** `public static Stats BdfBand(Rhs f, Jacobian jac, int kl, int ku, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `Bdf`, with `kl` and `ku` (the numbers of lower and upper diagonals, each less than `y.Length`) after `jac`. `jac` writes the band layout of `BandLuFactor`: `df_i/dy_j` at `ab[(kl + ku + i - j) + j * (2 kl + ku + 1)]`. `work`: at least `BdfBandWorkLen(y.Length, kl, ku)` values.

**Result:** The statistics of the run.

**It fails when:** As for `Bdf`; `kl` or `ku` too large gives `InvalidInput` with that name.

**How it fits:** The Newton matrix is factored with `BandLuFactor` and solved with `BandLuSolve`.

### BdfObserve


**In plain words:** The same as `bdf`, and it tells you about each accepted step so that you can sample the path.

**Call:** `public static Stats BdfObserve(Rhs f, Jacobian jac, BdfObserver observe, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `Bdf`, with `obs(t0, t1, order, d)` after `jac` and `(t0, t1)` as one pair. `d` holds `(order + 1) * n` backward differences at `t1`.

**Result:** The statistics of the run.

**It fails when:** As for `Bdf`.

**How it fits:** Pass `s = (t - t1) / (t1 - t0)`, `order` and `d` to [`BdfInterp`](#bdfinterp).

### BdfInterp


**In plain words:** Gives you the state inside an accepted step.

**Call:** `public static void BdfInterp(double s, int order, ReadOnlySpan<double> d, Span<double> output)`

**Inputs:** `s`: finite, `(t - t1) / (t1 - t0)`, normally in -1 to 0. `order`: 1 to 5. `d`: the differences from the observer, at least `(order + 1) * output.Length` values. `output`: the state, at least one value.

**Result:** `output` holds the state at that time. The error inside the step is of order `order + 1`.

**It fails when:** `s` is not finite, `order` is not 1 to 5, `output` is empty or `d` is short (`InvalidInput`).

**How it fits:** The observer of [`BdfObserve`](#bdfobserve) gives `order` and `d`.

### BdfFixed


**In plain words:** Takes steps of one size with one order, to check the order of the method.

**Call:** `public static void BdfFixed(int order, uint steps, Rhs f, Jacobian jac, double t0, double h, ReadOnlySpan<double> hist, Span<double> y, Span<double> work, Span<nuint> pivots)`

**Inputs:** `order`, `steps`, `f`, `jac`, `t0` and `h` (finite, `h` not 0), `hist` (the `order + 1` states at `t0, t0 + h, ...`, `n` values each), `y` (the result at `t0 + (order + steps) h`), `work` (at least `BdfWorkLen(n)`) and `pivots` (at least `n`).

**Result:** `y` holds the end state.

**It fails when:** An input is not valid (`InvalidInput`: `t0`, `h`, `order`, `y`, `hist`, `work`, `pivots`), or the corrector does not converge (`TooManySteps`).

**How it fits:** The global error falls as `h^order`; the tests use it to measure the order 1 to 5.

### BdfWorkLen


**In plain words:** Tells you how many values `work` must hold for `Bdf`, `BdfObserve` and `BdfFixed`.

**Call:** `public static long BdfWorkLen(int n)`

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values: `2 n^2 + 23 n`.

**It fails when:** It does not fail. It saturates at the largest whole number on overflow.

### BdfFdWorkLen


**In plain words:** Tells you how many values `work` must hold for `BdfFd`.

**Call:** `public static long BdfFdWorkLen(int n)`

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values: `2 n^2 + 26 n`.

**It fails when:** It does not fail. It saturates at the largest whole number on overflow.

### BdfBandWorkLen


**In plain words:** Tells you how many values `work` must hold for `BdfBand`.

**Call:** `public static long BdfBandWorkLen(int n, int kl, int ku)`

**Inputs:**

- `n`: the number of values in the state. `kl`, `ku`: the number of lower and upper bands.

**Result:** The number of values: `2 BandLen(n, kl, ku) + 23 n`.

**It fails when:** It does not fail. It saturates at the largest whole number on overflow.

### Dae


**In plain words:** Follows `F(t, y, y') = 0` from `t0` to `t1` and gives `y` and `y'` at `t1`.

**Call:** `public static Stats Dae(Residual f, DaeJacobian jac, double t0, double t1, Span<double> y, Span<double> yp, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** `residual(t, y, yp, out)` writes `F`. `jacobian(t, y, yp, c, out)` writes `dF/dy + c dF/dy'` (dense, row-major). `span = (t0, t1)`, finite. `y` and `yp` (the same length, finite) hold the start values and then the end values. `options` sets `Rtol`, `Atol`, `FirstStep`, `MaxStep` and `MaxSteps`. `work`: at least `dae_work_len(y.Length)` values. `pivots`: at least `y.Length` values.

**Result:** The statistics of the run.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `F(t0, y, yp)` is not small against the tolerance: the error is an `InvalidInput` of `y` and its text names `DaeConsistentStart`. `F` is not finite (`NonFiniteValue`). The solver makes `MaxSteps` steps (`TooManySteps`), or the step gets too small (`StepSizeTooSmall`); an equation of index above 1 ends this way and never gives a wrong result.

**Method:** The new point is `y_pred + d` with `y' = (psi + gamma_k d) / h`. A simplified Newton iteration solves for `d` with the matrix `dF/dy + c dF/dy'`, `c = gamma_k / h`. The error of order `k` is `d / ((k + 1) gamma_k)`.

**How it fits:** Use [`DaeFd`](#daefd) without a Jacobian, [`DaeBand`](#daeband) for a banded one, [`DaeObserve`](#daeobserve) for dense output, [`DaeDifferential`](#daedifferential) to leave the algebraic variables out of the error test and [`DaeConsistentStart`](#daeconsistentstart) to repair the start values.

**Example:** `y1' = -y1` with the constraint `0 = y2 - 2 y1`. The start values are consistent.

```csharp
using RiceMath.Ode;

var y = new[] { 1.0, 2.0 };
var yp = new[] { -1.0, -2.0 };
Ode.Dae(
    (t, y, yp, r) => { r[0] = yp[0] + y[0]; r[1] = y[1] - (2 * y[0]); },
    (t, y, yp, c, m) => { m[0] = 1.0 + c; m[1] = 0.0; m[2] = -2.0; m[3] = 1.0; },
    0.0, 1.0, y, yp, Ode.DefaultOptions(), new double[Ode.DaeWorkLen(2)], new nuint[2]);
Console.WriteLine($"{Math.Abs(y[0] - Math.Exp(-1)) < 1e-2} {Math.Abs(y[1] - (2 * y[0])) < 1e-6}");
Console.WriteLine(Ode.DaeWorkLen(2));
```

Output:

```text
True True
52
```

### DaeFd


**In plain words:** The same as `dae`, but without a Jacobian: each column is estimated by one change of `y_j` by `e` and of `yp_j` by `c e` together.

**Call:** `public static Stats DaeFd(Residual f, double t0, double t1, Span<double> y, Span<double> yp, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `Dae`, without `jacobian`. `work`: at least `dae_fd_work_len(y.Length)` values.

**Result:** The statistics of the run.

**It fails when:** As for `Dae`.

**How it fits:** Write the Jacobian and use [`Dae`](#dae) for fewer calls of `residual`.

### DaeBand


**In plain words:** The same as `dae` for a banded Jacobian.

**Call:** `public static Stats DaeBand(Residual f, DaeJacobian jac, int kl, int ku, double t0, double t1, Span<double> y, Span<double> yp, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `Dae`, and `band = (kl, ku)`, both below `n`. `jacobian` writes the band layout of `BandLuFactor`. `work`: at least `dae_band_work_len(n, kl, ku)` values.

**Result:** The statistics of the run.

**It fails when:** As for `Dae`, with `kl` and `ku` checked before the work.

**How it fits:** Use it for a discretised line, where each equation sees only its neighbours.

### DaeWorkLen


**In plain words:** Tells you how many values `work` must hold for `Dae`, `DaeObserve` and `DaeDifferential`.

**Call:** `public static long DaeWorkLen(int n)`

**Inputs:** The sizes of the problem: `n` is the number of variables.

**Result:** The number of values: `n^2 + 24 n`. The `F32` form gives the same count for `float`.

**It fails when:** It does not fail. It saturates at the largest whole number on overflow.

### DaeFdWorkLen


**In plain words:** Tells you how many values `work` must hold for `DaeFd`.

**Call:** `public static long DaeFdWorkLen(int n)`

**Inputs:** The sizes of the problem: `n` is the number of variables.

**Result:** The number of values: `DaeWorkLen(n) + 4 n`. The `F32` form gives the same count for `float`.

**It fails when:** It does not fail. It saturates at the largest whole number on overflow.

### DaeBandWorkLen


**In plain words:** Tells you how many values `work` must hold for `DaeBand`.

**Call:** `public static long DaeBandWorkLen(int n, int kl, int ku)`

**Inputs:** The sizes of the problem: `n` is the number of variables, and `kl` and `ku` are the band widths.

**Result:** The number of values: `BandLen(n, kl, ku) + 24 n`. The `F32` form gives the same count for `float`.

**It fails when:** It does not fail. It saturates at the largest whole number on overflow.

### DaeConsistentStartWorkLen


**In plain words:** Tells you how many values `work` must hold for `DaeConsistentStart`.

**Call:** `public static long DaeConsistentStartWorkLen(int n)`

**Inputs:** The sizes of the problem: `n` is the number of variables.

**Result:** The number of values: `2 n^2 + 6 n`. The `F32` form gives the same count for `float`.

**It fails when:** It does not fail. It saturates at the largest whole number on overflow.

### DaeConsistentStartFdWorkLen


**In plain words:** Tells you how many values `work` must hold for `DaeConsistentStartFd`.

**Call:** `public static long DaeConsistentStartFdWorkLen(int n)`

**Inputs:** The sizes of the problem: `n` is the number of variables.

**Result:** The number of values: `DaeConsistentStartWorkLen(n) + 4 n`. The `F32` form gives the same count for `float`.

**It fails when:** It does not fail. It saturates at the largest whole number on overflow.

### DaeObserve


**In plain words:** The same as `dae`, and calls `obs(t0, t1, order, d)` for each accepted step.

**Call:** `public static Stats DaeObserve(Residual f, DaeJacobian jac, BdfObserver observe, double t0, double t1, Span<double> y, Span<double> yp, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `Dae`, with `obs`, and `state = (y, yp)`, `mem = (work, pivots)`.

**Result:** The statistics of the run. `d` holds the `order + 1` rows of backward differences; give `s = (t - t1) / (t1 - t0)`, `order` and `d` to `BdfInterp` for dense output.

**It fails when:** As for `Dae`.

**How it fits:** Use it to sample the solution at chosen times.

### DaeDifferential


**In plain words:** The same as `dae`, and leaves the algebraic variables out of the error test.

**Call:** `public static Stats DaeDifferential(Residual f, DaeJacobian jac, ReadOnlySpan<byte> differential, double t0, double t1, Span<double> y, Span<double> yp, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `DaeObserve` without `obs`, and `differential` (`true` for a variable whose error counts, the length of `y`).

**Result:** The statistics of the run.

**It fails when:** As for `Dae`, and `differential` has another length than `y` (`InvalidInput` of `differential`).

**How it fits:** Use it when the algebraic variables follow the differential ones and need no accuracy of their own.

### DaeConsistentStart


**In plain words:** Repairs start values that do not satisfy `F(t0, y, yp) = 0`.

**Call:** `public static Stats DaeConsistentStart(Residual f, DaeJacobian jac, double t0, Span<double> y, Span<double> yp, ReadOnlySpan<byte> differential, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** `residual`, `jacobian` (as for `Dae`), `t0`, `state = (y, yp)`, `differential` (`true` for a differential variable), `options` and `mem = (work, pivots)` with `work` of at least `dae_consistent_start_work_len(n)` values.

**Result:** The statistics. `y_j` of each differential variable stays; its `yp_j` and `y_j` of each algebraic variable change by Newton. The step halves while the residual norm grows, at most 50 iterations.

**It fails when:** An input is not valid (`InvalidInput`). The matrix is singular: the error says that the problem may have an index above 1 (`InvalidInput` of `jacobian`). `TooManySteps` after 50 iterations; `StepSizeTooSmall` when the residual does not fall.

**How it fits:** Call it before [`Dae`](#dae) when the start does not satisfy `F = 0`. [`DaeConsistentStartFd`](#daeconsistentstartfd) needs no Jacobian.

### DaeConsistentStartFd


**In plain words:** The same as `dae_consistent_start`, but without a Jacobian.

**Call:** `public static Stats DaeConsistentStartFd(Residual f, double t0, Span<double> y, Span<double> yp, ReadOnlySpan<byte> differential, Options options, Span<double> work, Span<nuint> pivots)`

**Inputs:** As for `DaeConsistentStart`, without `jacobian`. `work`: at least `dae_consistent_start_fd_work_len(n)` values.

**Result:** The statistics.

**It fails when:** As for `DaeConsistentStart`.

**How it fits:** Write the Jacobian and use [`DaeConsistentStart`](#daeconsistentstart) for fewer calls of `residual`.

### LuFactor


**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

**Inputs:**

- `a`: the matrix. It holds the two parts when the function returns, row by row, `n * n` values.
- `n`: the size of the matrix. At least 1.
- `pivots`: room for `n` whole numbers.

**Result:** `Ok`. The matrix `a` and the `pivots` hold the factors.

**It fails when:** `n` is 0, or `a` or `pivots` is too short (`InvalidInput`). A column has no usable number (`SingularMatrix`, with the column).

**Method:** It does Doolittle elimination in place and swaps rows to take the largest number of each column.

**More detail:** After the row swaps, `A` equals `L * U`, where `L` is lower [triangular](https://en.wikipedia.org/wiki/Triangular_matrix) with ones on its diagonal and `U` is upper [triangular](https://en.wikipedia.org/wiki/Triangular_matrix). The function stores both in the place of `A`. In each column it picks the first row with the largest absolute value as the pivot and swaps that row up, and `pivots` records the swaps. Factor once, then solve for as many right-hand sides as you like. For a matrix with rows of very different size, `f32` can lose accuracy, so use `f64` then.

**How it fits:** Call [`LuSolve`](#lusolve) or [`LuSolveTranspose`](#lusolvetranspose) next. [`LuDet`](#ludet) and [`LuRcond1`](#lurcond1) also read the factors. [`BandLuFactor`](#bandlufactor) does the same for a [band matrix](https://en.wikipedia.org/wiki/Band_matrix). [`Rosenbrock23`](#rosenbrock23) factors a matrix in each step.

### LuSolve


**In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

**Inputs:**

- `a`: the factors from `LuFactor`, row by row, `n * n` values.
- `n`: the size of the factors from `LuFactor`. At least 1.
- `pivots`: the pivots from `LuFactor`. Each less than `n`.
- `b`: the right-hand side. At least `n` values. It holds the answer `x` when the function returns.

**Result:** The answer `x` in `b`.

**It fails when:** An input is not valid (`InvalidInput`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`SingularMatrix`).

**Method:** It applies the row swaps, then solves forward and then backward.

**More detail:** First the function applies the row swaps to `b`. Then it solves forward through `L` and backward through `U`. This costs far less than a new factorisation. You can call it again with a new `b`, as long as `a` and `pivots` stay as [`LuFactor`](#lufactor) left them. The answer replaces the first `n` values of `b`.

**How it fits:** Call [`LuFactor`](#lufactor) first. [`LuSolveTranspose`](#lusolvetranspose) solves with `A^T` instead. [`BandLuSolve`](#bandlusolve) is the version for a [band matrix](https://en.wikipedia.org/wiki/Band_matrix).

### LuSolveTranspose


**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

**Inputs:**

As for `LuSolve`.

**Result:** The answer `x` in `b`.

**It fails when:** As for `LuSolve`.

**Method:** It solves with the two parts in the reverse order and then undoes the row swaps.

**More detail:** The [transpose](https://en.wikipedia.org/wiki/Transpose) of `A` swaps rows and columns. You do not need a new factorisation. The function solves with the transpose of `U`, then with the transpose of `L`, and then undoes the row swaps in reverse order. The answer replaces the first `n` values of `b`.

**How it fits:** It uses the same factors as [`LuSolve`](#lusolve). [`LuRcond1`](#lurcond1) needs such solves inside it.

### LuDet


**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

**Inputs:**

- `a`: the factors from `LuFactor`, row by row, `n * n` values.
- `n`: the size of the factors from `LuFactor`. At least 1.
- `pivots`: the pivots from `LuFactor`.

**Result:** The determinant.

**It fails when:** `n` is 0, the factors are too short or a pivot is not less than `n` (`InvalidInput`).

**Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

**More detail:** The [determinant](https://en.wikipedia.org/wiki/Determinant) is the product of the diagonal of `U`. Each row swap changes its sign. The function reads the factors, so the cost is only `n` multiplications. Overflow follows the normal rules of the number type.

**How it fits:** Call [`LuFactor`](#lufactor) first. [`BandLuDet`](#bandludet) is the version for a [band matrix](https://en.wikipedia.org/wiki/Band_matrix). [`LuRcond1`](#lurcond1) tells you if the matrix is close to singular.

### MatrixNorm1


**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

**Inputs:**

- `a`: the original matrix, before `LuFactor`, row by row, `n * n` values.
- `n`: the size of the original matrix, before `LuFactor`. At least 1.

**Result:** One number, the largest column sum.

**It fails when:** `n` is 0, or the storage is too short (`InvalidInput`).

**Method:** It adds the absolute values in each column and takes the largest sum.

**More detail:** This is the [matrix 1-norm](https://en.wikipedia.org/wiki/Matrix_norm). You compute it for the original matrix, before `LuFactor` replaces it with the factors. Each column is summed in row order. The value is the `anorm` input of [`LuRcond1`](#lurcond1).

**How it fits:** Call it on the matrix before [`LuFactor`](#lufactor). Then pass the result to [`LuRcond1`](#lurcond1).

### LuRcond1


**In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

**Inputs:**

- `a`: the factors from `LuFactor`, row by row, `n * n` values.
- `n`: the size of the factors from `LuFactor`. At least 1.
- `pivots`: the pivots from `LuFactor`.
- `anorm`: the result of `MatrixNorm1` for the original matrix. Finite and at least 0.
- `work`: work space of at least `2 * n` values.

**Result:** An estimate of one divided by the condition number, between 0 and 1.

**It fails when:** An input is not valid (`InvalidInput`), including `anorm` that is not finite or is negative. A diagonal number is 0 (`SingularMatrix`).

**Method:** It estimates the size of the inverse with at most five rounds of the Hager method.

**More detail:** The result estimates `1 / (norm(A) * norm(inverse of A))` in the 1-norm. This is the reciprocal of the [condition number](https://en.wikipedia.org/wiki/Condition_number). A value near 1 is safe. A value near 0 means that the matrix is almost singular. The size of the inverse is estimated with at most five rounds of the <abbr title="A method that estimates the 1-norm of an inverse matrix by solving a few linear systems">Hager method</abbr>, so the matrix is never inverted. The reciprocal is an upper estimate.

**How it fits:** Compute `anorm` with [`MatrixNorm1`](#matrixnorm1) before [`LuFactor`](#lufactor). Then pass the factors and `anorm` here. Use [`LuDet`](#ludet) for the determinant.

### BandLen


**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

**Inputs:**

- `n`: the size of the matrix.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.


**Result:** The number of values of the storage.

**It fails when:** It does not fail. A very large input can overflow the whole number.

**Method:** It multiplies `n` by the width `2 * kl + ku + 1` of the band storage.

**More detail:** A [band matrix](https://en.wikipedia.org/wiki/Band_matrix) with `kl` diagonals below and `ku` above the main diagonal needs `(2 * kl + ku + 1) * n` values. The extra `kl` rows per column leave room for the fill that row swaps create. The layout is the LAPACK band layout. When the product does not fit in a whole number, it saturates, and then no slice can hold the matrix.

**How it fits:** Size the `ab` slice of [`BandLuFactor`](#bandlufactor) and [`BandLuSolve`](#bandlusolve) with it. [`LuFactor`](#lufactor) is the version for a full matrix.

### BandLuFactor


**In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the matrix in band storage. At least `BandLen(n, kl, ku)` values. It holds the factors when the function returns.
- `pivots`: room for `n` whole numbers.

**Result:** `Ok`. `ab` and `pivots` hold the factors.

**It fails when:** `n` is 0 or a storage is too short (`InvalidInput`). A pivot is 0 (`SingularMatrix`, with the column).

**Method:** It does Gaussian elimination with row swaps, inside the band.

**More detail:** It works like [`LuFactor`](#lufactor), but it keeps only the entries inside the band. With `w = 2 * kl + ku + 1`, the entry `A[i][j]` is at `ab[(kl + ku + i - j) + j * w]`. The first `kl` entries of each column are room for fill, and the function ignores their input. `pivots[j]` is the first row with the largest absolute value in column `j`.

**How it fits:** Size `ab` with [`BandLen`](#bandlen). Call [`BandLuSolve`](#bandlusolve) or [`BandLuDet`](#bandludet) next. [`LuFactor`](#lufactor) is the version for a full matrix.

### BandLuSolve


**In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the factors of `BandLuFactor`.
- `pivots`: the pivots of `BandLuFactor`.
- `b`: the right-hand side, at least `n` values. It holds `x` when the function returns.

**Result:** The answer `x` in `b`.

**It fails when:** An input is not valid (`InvalidInput`): `n` is 0, a storage is too short, a pivot is out of its band. A diagonal number is 0 (`SingularMatrix`).

**Method:** It applies the row swaps and solves forward and then backward inside the band.

**More detail:** It applies the row swaps, then solves forward and backward inside the band. Use the same `n`, `kl` and `ku` as for the factorisation, and leave `ab` and `pivots` unchanged. You can call it again with a new `b`. The answer replaces the first `n` values of `b`. On an error `b` does not change.

**How it fits:** Call [`BandLuFactor`](#bandlufactor) first. [`LuSolve`](#lusolve) is the version for a full matrix, with a different storage layout.

### BandLuDet


**In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the factors of `BandLuFactor`.
- `pivots`: the pivots of `BandLuFactor`.

**Result:** The determinant.

**It fails when:** `n` is 0, a storage is too short or a pivot is out of its band (`InvalidInput`).

**Method:** It multiplies the diagonal numbers and changes the sign for each row swap.

**More detail:** The [determinant](https://en.wikipedia.org/wiki/Determinant) is the product of the diagonal of `U`. Each row swap changes its sign. Use the same `n`, `kl` and `ku` as for the factorisation. Entries after the band storage are ignored.

**How it fits:** Call [`BandLuFactor`](#bandlufactor) first. [`LuDet`](#ludet) is the version for a full matrix.

### DefaultOptions

Takes no input. Returns the options record of the C library: relative tolerance, absolute tolerance, automatic first step, no limit on the step size, and the step limit. `DefaultOptionsF32()` returns the float record.

### ValidateOptions

Takes an options record. Checks the tolerances and step settings and returns nothing. It throws `OdeException` when a value is not valid. `Atol` is in state units, step sizes are in time units, and `Rtol` has no unit.

### MethodStages

Takes a `Method`. Returns its number of stages as a `long`, without unit. Use it with `WorkLen` to size `work`.

### Version

Takes no input. Returns the version text of the C library as a string. The C# method is `Ode.Version()`.

Not in this language: error_norm_batch, hermite_batch, batch_kernel

These SIMD helpers have no entry in the C library.

### Functions with no method

- `rm_ode_error_kind`: A status code of the C library never reaches your code as a number. `OdeException.Kind` gives the kind.
- `rm_ode_error_kind_name`: The same reason: use `OdeException.Kind.ToString()` for the name of the kind.

## Exact signatures

- `rm_ode_default_options`: `Options DefaultOptions()`
- `rm_ode_default_options_f32`: `OptionsF32 DefaultOptionsF32()`
- `rm_ode_validate_options`: `void ValidateOptions(Options options)`
- `rm_ode_validate_options_f32`: `void ValidateOptions(OptionsF32 options)`
- `rm_ode_method_stages`: `long MethodStages(Method method)`
- `rm_ode_work_len`: `long WorkLen(int stages, int n)`
- `rm_ode_rosenbrock23_work_len`: `long Rosenbrock23WorkLen(int n)`
- `rm_ode_error_norm`: `double ErrorNorm(ReadOnlySpan<double> err, ReadOnlySpan<double> y0, ReadOnlySpan<double> y1, double atol, double rtol)`
- `rm_ode_error_norm_f32`: `float ErrorNorm(ReadOnlySpan<float> err, ReadOnlySpan<float> y0, ReadOnlySpan<float> y1, float atol, float rtol)`
- `rm_ode_hermite`: `void Hermite(Accepted step, double t, Span<double> output)`
- `rm_ode_hermite_f32`: `void Hermite(AcceptedF32 step, float t, Span<float> output)`
- `rm_ode_lu_factor`: `void LuFactor(Span<double> a, int n, Span<nuint> pivots)`
- `rm_ode_lu_solve`: `void LuSolve(ReadOnlySpan<double> a, int n, ReadOnlySpan<nuint> pivots, Span<double> b)`
- `rm_ode_step`: `void Step(Method method, Rhs f, double t, double h, ReadOnlySpan<double> y, Span<double> k, Span<double> yNew, Span<double> err)`
- `rm_ode_initial_step`: `double InitialStep(Rhs f, double t0, double t1, ReadOnlySpan<double> y, ReadOnlySpan<double> f0, uint q, Options options, Span<double> work)`
- `rm_ode_solve`: `Stats Solve(Method method, Rhs f, double t0, double t1, Span<double> y, Options options, Span<double> work)`
- `rm_ode_solve_with`: `Stats SolveWith(Method method, Rhs f, Observer observe, double t0, double t1, Span<double> y, Options options, Span<double> work)`
- `rm_ode_solve_fixed`: `Stats SolveFixed(Method method, Rhs f, double t0, double t1, uint steps, Span<double> y, Span<double> work)`
- `rm_ode_lu_factor_f32`: `void LuFactor(Span<float> a, int n, Span<nuint> pivots)`
- `rm_ode_lu_solve_f32`: `void LuSolve(ReadOnlySpan<float> a, int n, ReadOnlySpan<nuint> pivots, Span<float> b)`
- `rm_ode_step_f32`: `void Step(Method method, RhsF32 f, float t, float h, ReadOnlySpan<float> y, Span<float> k, Span<float> yNew, Span<float> err)`
- `rm_ode_initial_step_f32`: `float InitialStep(RhsF32 f, float t0, float t1, ReadOnlySpan<float> y, ReadOnlySpan<float> f0, uint q, OptionsF32 options, Span<float> work)`
- `rm_ode_solve_f32`: `Stats Solve(Method method, RhsF32 f, float t0, float t1, Span<float> y, OptionsF32 options, Span<float> work)`
- `rm_ode_solve_with_f32`: `Stats SolveWith(Method method, RhsF32 f, ObserverF32 observe, float t0, float t1, Span<float> y, OptionsF32 options, Span<float> work)`
- `rm_ode_solve_fixed_f32`: `Stats SolveFixed(Method method, RhsF32 f, float t0, float t1, uint steps, Span<float> y, Span<float> work)`
- `rm_ode_solve_dense`: `Stats SolveDense(Method method, Rhs f, double t0, Span<double> y, ReadOnlySpan<double> tOut, Span<double> yOut, Options options, Span<double> work)`
- `rm_ode_solve_event`: `Event SolveEvent(Method method, Rhs f, EventFn g, double t0, double t1, Span<double> y, Options options, Span<double> work)`
- `rm_ode_rosenbrock23_step`: `void Rosenbrock23Step(Rhs f, Jac jac, double t, double h, ReadOnlySpan<double> y, Span<double> output, Span<double> work, Span<nuint> pivots)`
- `rm_ode_rosenbrock23`: `Stats Rosenbrock23(Rhs f, Jac jac, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`
- `rm_ode_solve_dense_f32`: `Stats SolveDense(Method method, RhsF32 f, float t0, Span<float> y, ReadOnlySpan<float> tOut, Span<float> yOut, OptionsF32 options, Span<float> work)`
- `rm_ode_solve_event_f32`: `EventF32 SolveEvent(Method method, RhsF32 f, EventFnF32 g, float t0, float t1, Span<float> y, OptionsF32 options, Span<float> work)`
- `rm_ode_rosenbrock23_step_f32`: `void Rosenbrock23Step(RhsF32 f, JacF32 jac, float t, float h, ReadOnlySpan<float> y, Span<float> output, Span<float> work, Span<nuint> pivots)`
- `rm_ode_rosenbrock23_f32`: `Stats Rosenbrock23(RhsF32 f, JacF32 jac, float t0, float t1, Span<float> y, OptionsF32 options, Span<float> work, Span<nuint> pivots)`
- `rm_ode_solve_integral`: `Stats SolveIntegral(Method method, Rhs f, double t0, double t1, Span<double> y, Span<double> integral, Options options, Span<double> work)`
- `rm_ode_solve_event_dir`: `Event SolveEventDir(Method method, Rhs f, EventFn g, double t0, double t1, Span<double> y, Options options, int direction, Span<double> work)`
- `rm_ode_solve_fixed_richardson`: `Stats SolveFixedRichardson(Method method, Rhs f, double t0, double t1, uint steps, Span<double> y, Span<double> err, Span<double> work)`
- `rm_ode_solve_integral_f32`: `Stats SolveIntegral(Method method, RhsF32 f, float t0, float t1, Span<float> y, Span<float> integral, OptionsF32 options, Span<float> work)`
- `rm_ode_solve_event_dir_f32`: `EventF32 SolveEventDir(Method method, RhsF32 f, EventFnF32 g, float t0, float t1, Span<float> y, OptionsF32 options, int direction, Span<float> work)`
- `rm_ode_solve_fixed_richardson_f32`: `Stats SolveFixedRichardson(Method method, RhsF32 f, float t0, float t1, uint steps, Span<float> y, Span<float> err, Span<float> work)`
- `rm_ode_richardson_work_len`: `long RichardsonWorkLen(int stages, int n)`
- `rm_ode_band_len`: `long BandLen(int n, int kl, int ku)`
- `rm_ode_rosenbrock23_fd_work_len`: `long Rosenbrock23FdWorkLen(int n)`
- `rm_ode_band_lu_factor`: `void BandLuFactor(Span<double> ab, int n, int kl, int ku, Span<nuint> pivots)`
- `rm_ode_band_lu_solve`: `void BandLuSolve(ReadOnlySpan<double> ab, int n, int kl, int ku, ReadOnlySpan<nuint> pivots, Span<double> b)`
- `rm_ode_lu_det`: `double LuDet(ReadOnlySpan<double> a, int n, ReadOnlySpan<nuint> pivots)`
- `rm_ode_lu_solve_transpose`: `void LuSolveTranspose(ReadOnlySpan<double> a, int n, ReadOnlySpan<nuint> pivots, Span<double> b)`
- `rm_ode_band_lu_det`: `double BandLuDet(ReadOnlySpan<double> ab, int n, int kl, int ku, ReadOnlySpan<nuint> pivots)`
- `rm_ode_matrix_norm1`: `double MatrixNorm1(ReadOnlySpan<double> a, int n)`
- `rm_ode_lu_rcond1`: `double LuRcond1(ReadOnlySpan<double> a, int n, ReadOnlySpan<nuint> pivots, double anorm, Span<double> work)`
- `rm_ode_fd_jacobian`: `void FdJacobian(Rhs f, double t, ReadOnlySpan<double> y, ReadOnlySpan<double> f0, Span<double> jy, Span<double> jt, Span<double> work)`
- `rm_ode_rosenbrock23_fd`: `Stats Rosenbrock23Fd(Rhs f, double t0, double t1, Span<double> y, Options options, Span<double> work, Span<nuint> pivots)`
- `rm_ode_band_len_f32`: `long BandLenF32(int n, int kl, int ku)`
- `rm_ode_rosenbrock23_fd_work_len_f32`: `long Rosenbrock23FdWorkLenF32(int n)`
- `rm_ode_band_lu_factor_f32`: `void BandLuFactor(Span<float> ab, int n, int kl, int ku, Span<nuint> pivots)`
- `rm_ode_band_lu_solve_f32`: `void BandLuSolve(ReadOnlySpan<float> ab, int n, int kl, int ku, ReadOnlySpan<nuint> pivots, Span<float> b)`
- `rm_ode_lu_det_f32`: `float LuDet(ReadOnlySpan<float> a, int n, ReadOnlySpan<nuint> pivots)`
- `rm_ode_lu_solve_transpose_f32`: `void LuSolveTranspose(ReadOnlySpan<float> a, int n, ReadOnlySpan<nuint> pivots, Span<float> b)`
- `rm_ode_band_lu_det_f32`: `float BandLuDet(ReadOnlySpan<float> ab, int n, int kl, int ku, ReadOnlySpan<nuint> pivots)`
- `rm_ode_matrix_norm1_f32`: `float MatrixNorm1(ReadOnlySpan<float> a, int n)`
- `rm_ode_lu_rcond1_f32`: `float LuRcond1(ReadOnlySpan<float> a, int n, ReadOnlySpan<nuint> pivots, float anorm, Span<float> work)`
- `rm_ode_fd_jacobian_f32`: `void FdJacobian(RhsF32 f, float t, ReadOnlySpan<float> y, ReadOnlySpan<float> f0, Span<float> jy, Span<float> jt, Span<float> work)`
- `rm_ode_rosenbrock23_fd_f32`: `Stats Rosenbrock23Fd(RhsF32 f, float t0, float t1, Span<float> y, OptionsF32 options, Span<float> work, Span<nuint> pivots)`
- `rm_ode_rosenbrock23_work_len_f32`: `long Rosenbrock23WorkLenF32(int n)`
- `rm_ode_version`: `string Version()`
- `rm_ode_dae_work_len`: `long DaeWorkLen(int n)`
- `rm_ode_dae_fd_work_len`: `long DaeFdWorkLen(int n)`
- `rm_ode_dae_band_work_len`: `long DaeBandWorkLen(int n, int kl, int ku)`
- `rm_ode_dae_consistent_start_work_len`: `long DaeConsistentStartWorkLen(int n)`
- `rm_ode_dae_consistent_start_fd_work_len`: `long DaeConsistentStartFdWorkLen(int n)`
- `rm_ode_dae`: `Stats Dae(Residual f, DaeJacobian jac, double t0, double t1, Span<double> y, Span<double> yp, Options options, Span<double> work, Span<nuint> pivots)`
- `rm_ode_dae_observe`: `Stats DaeObserve(Residual f, DaeJacobian jac, BdfObserver observe, double t0, double t1, Span<double> y, Span<double> yp, Options options, Span<double> work, Span<nuint> pivots)`
- `rm_ode_dae_differential`: `Stats DaeDifferential(Residual f, DaeJacobian jac, ReadOnlySpan<byte> differential, double t0, double t1, Span<double> y, Span<double> yp, Options options, Span<double> work, Span<nuint> pivots)`
- `rm_ode_dae_fd`: `Stats DaeFd(Residual f, double t0, double t1, Span<double> y, Span<double> yp, Options options, Span<double> work, Span<nuint> pivots)`
- `rm_ode_dae_band`: `Stats DaeBand(Residual f, DaeJacobian jac, int kl, int ku, double t0, double t1, Span<double> y, Span<double> yp, Options options, Span<double> work, Span<nuint> pivots)`
- `rm_ode_dae_consistent_start`: `Stats DaeConsistentStart(Residual f, DaeJacobian jac, double t0, Span<double> y, Span<double> yp, ReadOnlySpan<byte> differential, Options options, Span<double> work, Span<nuint> pivots)`
- `rm_ode_dae_consistent_start_fd`: `Stats DaeConsistentStartFd(Residual f, double t0, Span<double> y, Span<double> yp, ReadOnlySpan<byte> differential, Options options, Span<double> work, Span<nuint> pivots)`
- `rm_ode_dae_work_len_f32`: `long DaeWorkLenF32(int n)`
- `rm_ode_dae_fd_work_len_f32`: `long DaeFdWorkLenF32(int n)`
- `rm_ode_dae_band_work_len_f32`: `long DaeBandWorkLenF32(int n, int kl, int ku)`
- `rm_ode_dae_consistent_start_work_len_f32`: `long DaeConsistentStartWorkLenF32(int n)`
- `rm_ode_dae_consistent_start_fd_work_len_f32`: `long DaeConsistentStartFdWorkLenF32(int n)`
- `rm_ode_dae_f32`: `Stats Dae(ResidualF32 f, DaeJacobianF32 jac, float t0, float t1, Span<float> y, Span<float> yp, OptionsF32 options, Span<float> work, Span<nuint> pivots)`
- `rm_ode_dae_observe_f32`: `Stats DaeObserve(ResidualF32 f, DaeJacobianF32 jac, BdfObserverF32 observe, float t0, float t1, Span<float> y, Span<float> yp, OptionsF32 options, Span<float> work, Span<nuint> pivots)`
- `rm_ode_dae_differential_f32`: `Stats DaeDifferential(ResidualF32 f, DaeJacobianF32 jac, ReadOnlySpan<byte> differential, float t0, float t1, Span<float> y, Span<float> yp, OptionsF32 options, Span<float> work, Span<nuint> pivots)`
- `rm_ode_dae_fd_f32`: `Stats DaeFd(ResidualF32 f, float t0, float t1, Span<float> y, Span<float> yp, OptionsF32 options, Span<float> work, Span<nuint> pivots)`
- `rm_ode_dae_band_f32`: `Stats DaeBand(ResidualF32 f, DaeJacobianF32 jac, int kl, int ku, float t0, float t1, Span<float> y, Span<float> yp, OptionsF32 options, Span<float> work, Span<nuint> pivots)`
- `rm_ode_dae_consistent_start_f32`: `Stats DaeConsistentStart(ResidualF32 f, DaeJacobianF32 jac, float t0, Span<float> y, Span<float> yp, ReadOnlySpan<byte> differential, OptionsF32 options, Span<float> work, Span<nuint> pivots)`
- `rm_ode_dae_consistent_start_fd_f32`: `Stats DaeConsistentStartFd(ResidualF32 f, float t0, Span<float> y, Span<float> yp, ReadOnlySpan<byte> differential, OptionsF32 options, Span<float> work, Span<nuint> pivots)`

## Release notes

Version 0.1.2: .NET binding of both precisions with source-generated P/Invoke, callbacks,
structured errors, and independent concurrent calls.

[C# source](https://github.com/ricemath/ricemath-ode/tree/main/csharp)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Dormand-Prince 8(5,3) functions

C# has all eight DOP853 functions as methods of `Ode`. Each has a `double` form and a `float` form (the `float` form takes `RhsF32`, `OptionsF32`, `EventFnF32` and returns `EventF32`); `Dop853WorkLen` has one form. Times and states have the unit of your problem. A callback that throws does not cross the C call: the exception is stored and thrown again from the method. An invalid input throws `OdeException` with kind `InvalidInput` and the name of the field.

The method is order 8 with an error estimate that combines order 5 and order 3, and a dense output of order 7. Work space for `Dop853Solve` and `Dop853SolveDense`: at least `Dop853WorkLen(n)` values (26 per state value). `Dop853SolveEvent` needs 39 per state value.

Example (decay `y' = -y`, tolerance `1e-12`):

```csharp
var y = new[] { 1.0 };
var stats = Ode.Dop853Solve((t, yy, dy) => dy[0] = -yy[0], 0.0, 1.0, y,
    new Options(1e-12, 1e-14, 0.0, double.PositiveInfinity, 100000), new double[(int)Ode.Dop853WorkLen(1)]);
Console.WriteLine($"{y[0]:F12} {Math.Exp(-1):F12} {stats.Accepted}");
```

Output: `0.367879441171 0.367879441171 7` (result, exact value, accepted steps).

Signatures:

- `rm_ode_dop853_work_len`: `long Dop853WorkLen(int n)`
- `rm_ode_dop853_step`: `void Dop853Step(Rhs f, double t, double h, ReadOnlySpan<double> y, Span<double> k, Span<double> yNew, Span<double> err5, Span<double> err3)`
- `rm_ode_dop853_step_f32`: `void Dop853Step(RhsF32 f, float t, float h, ReadOnlySpan<float> y, Span<float> k, Span<float> yNew, Span<float> err5, Span<float> err3)`
- `rm_ode_dop853_error_norm`: `double Dop853ErrorNorm(ReadOnlySpan<double> err5, ReadOnlySpan<double> err3, ReadOnlySpan<double> y0, ReadOnlySpan<double> y1, double atol, double rtol)`
- `rm_ode_dop853_error_norm_f32`: `float Dop853ErrorNorm(ReadOnlySpan<float> err5, ReadOnlySpan<float> err3, ReadOnlySpan<float> y0, ReadOnlySpan<float> y1, float atol, float rtol)`
- `rm_ode_dop853_dense_prepare`: `void Dop853DensePrepare(Rhs f, double t, double h, ReadOnlySpan<double> y, ReadOnlySpan<double> yNew, Span<double> k, Span<double> rc)`
- `rm_ode_dop853_dense_prepare_f32`: `void Dop853DensePrepare(RhsF32 f, float t, float h, ReadOnlySpan<float> y, ReadOnlySpan<float> yNew, Span<float> k, Span<float> rc)`
- `rm_ode_dop853_dense_eval`: `void Dop853DenseEval(double t0, double h, ReadOnlySpan<double> y0, ReadOnlySpan<double> rc, double t, Span<double> output)`
- `rm_ode_dop853_dense_eval_f32`: `void Dop853DenseEval(float t0, float h, ReadOnlySpan<float> y0, ReadOnlySpan<float> rc, float t, Span<float> output)`
- `rm_ode_dop853_solve`: `Stats Dop853Solve(Rhs f, double t0, double t1, Span<double> y, Options options, Span<double> work)`
- `rm_ode_dop853_solve_f32`: `Stats Dop853Solve(RhsF32 f, float t0, float t1, Span<float> y, OptionsF32 options, Span<float> work)`
- `rm_ode_dop853_solve_dense`: `Stats Dop853SolveDense(Rhs f, double t0, Span<double> y, ReadOnlySpan<double> tOut, Span<double> yOut, Options options, Span<double> work)`
- `rm_ode_dop853_solve_dense_f32`: `Stats Dop853SolveDense(RhsF32 f, float t0, Span<float> y, ReadOnlySpan<float> tOut, Span<float> yOut, OptionsF32 options, Span<float> work)`
- `rm_ode_dop853_solve_event`: `Event Dop853SolveEvent(Rhs f, EventFn g, double t0, double t1, Span<double> y, Options options, Span<double> work)`
- `rm_ode_dop853_solve_event_f32`: `EventF32 Dop853SolveEvent(RhsF32 f, EventFnF32 g, float t0, float t1, Span<float> y, OptionsF32 options, Span<float> work)`
