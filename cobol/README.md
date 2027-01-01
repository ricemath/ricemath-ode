# ricemath-ode for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ode/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ode/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ode/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ode/blob/main/vb/README.md)

This library solves differential equations. You give it a rule that says how fast your values change, and the values at the start. It gives you the values at a later time. You call it from GnuCOBOL with `CALL`. The [source folder](https://github.com/ricemath/ricemath-ode/tree/main/cobol) holds the copybooks, the example and the tests.

## Install

You need GnuCOBOL 3 or later (`cobc`) and Rust (`cargo`). Get the source and build the C library from the top folder of the source:

```sh
git clone https://github.com/ricemath/ricemath-ode
cd ricemath-ode
cargo build --release -p ricemath-ode-capi
```

Copy the folder `cobol/copy` to your project. Compile your program with the path of the copybooks and the static C library:

```sh
cobc -x -free -I cobol/copy -o myprog myprog.cob \
  -Ltarget/release -l:libricemath_ode_capi.a -ldl -lpthread -lm
```

You can use the shared library `libricemath_ode_capi.so` in the same place. Then use `CALL "rm_ode_solve"` and put the folder of the library in `LD_LIBRARY_PATH`. The examples use `CALL STATIC`.

## Example

The program solves y' = -y from time 0 to time 1. Then it gives the library an end time that is not finite, and shows the error.

```cobol
*> Solves y' = -y from t = 0 to t = 1, then shows the status of a call that is not valid.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "RMODE-STATUS".
COPY "RMODE-STRUCTS".
01 STATUS-CODE   BINARY-LONG.
01 NO-POINTER    USAGE POINTER VALUE NULL.
01 RATE-FN       USAGE PROCEDURE-POINTER.
01 NAME-PTR      USAGE POINTER.
01 KIND-NAME     PIC X(40) BASED.
01 START-T       COMP-2 VALUE 0.
01 END-T         COMP-2 VALUE 1.
01 STATE.
   05 Y          COMP-2 OCCURS 1.
01 WORK.
   05 WORK-V     COMP-2 OCCURS 32.
01 SIZE-ONE      BINARY-C-LONG UNSIGNED VALUE 1.
01 WORK-LEN      BINARY-C-LONG UNSIGNED VALUE 32.
01 SHOWN         PIC 9.999999.
01 NAME-OUT      PIC X(40).
01 INF-BYTES.
   05 INF-VALUE  COMP-2.
01 INF-X REDEFINES INF-BYTES PIC X(8).
PROCEDURE DIVISION.
MAIN.
    SET RATE-FN TO ENTRY "DECAY"
    CALL STATIC "rm_ode_default_options" USING BY REFERENCE RM-ODE-OPTIONS
        BY VALUE NO-POINTER RETURNING STATUS-CODE
    MOVE 1.0E-8 TO RM-OPT-RTOL
    MOVE 1.0E-10 TO RM-OPT-ATOL
    MOVE 1 TO Y(1)
    CALL STATIC "rm_ode_solve" USING BY VALUE RM-ODE-METHOD-DOPRI5 RATE-FN NO-POINTER
        START-T END-T BY REFERENCE STATE BY VALUE SIZE-ONE
        BY REFERENCE RM-ODE-OPTIONS BY REFERENCE WORK BY VALUE WORK-LEN
        BY REFERENCE RM-ODE-STATS BY VALUE NO-POINTER RETURNING STATUS-CODE
    IF STATUS-CODE NOT = RM-ODE-OK
        DISPLAY "error: " STATUS-CODE
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    MOVE Y(1) TO SHOWN
    DISPLAY "y(1) = " SHOWN
    *> An end time that is not finite is not valid. The call gives a status. The run goes on.
    MOVE X"000000000000F07F" TO INF-X
    MOVE INF-VALUE TO END-T
    MOVE 1 TO Y(1)
    CALL STATIC "rm_ode_solve" USING BY VALUE RM-ODE-METHOD-DOPRI5 RATE-FN NO-POINTER
        START-T END-T BY REFERENCE STATE BY VALUE SIZE-ONE
        BY REFERENCE RM-ODE-OPTIONS BY REFERENCE WORK BY VALUE WORK-LEN
        BY REFERENCE RM-ODE-STATS BY VALUE NO-POINTER RETURNING STATUS-CODE
    CALL STATIC "rm_ode_error_kind_name" USING BY VALUE STATUS-CODE
        RETURNING NAME-PTR
    SET ADDRESS OF KIND-NAME TO NAME-PTR
    UNSTRING KIND-NAME DELIMITED BY X"00" INTO NAME-OUT
    DISPLAY "error: " FUNCTION TRIM(NAME-OUT)
    STOP RUN.
END PROGRAM EXAMPLE.

*> The rate of change. The library calls this program with y, dy, n and ctx.
IDENTIFICATION DIVISION.
PROGRAM-ID. DECAY.
DATA DIVISION.
LINKAGE SECTION.
01 Y   COMP-2.
01 DY  COMP-2.
01 N   BINARY-C-LONG UNSIGNED.
01 CTX USAGE POINTER.
PROCEDURE DIVISION USING BY REFERENCE Y DY BY VALUE N BY REFERENCE CTX.
    COMPUTE DY = 0 - Y
    GOBACK.
END PROGRAM DECAY.
```

Output:

```text
y(1) = 0.367879
error: invalid_input
```

## Copybooks

- `RMODE-STATUS`: the status codes, the method numbers and the detail bits, as constants.
- `RMODE-STRUCTS`: the options, the statistics, the event result and the error detail, with the byte layout of the C structs.
- `RMODE-ACCEPTED` and `RMODE-ACCEPTED-F32`: the accepted step that an observer receives. Copy it into the LINKAGE SECTION of the observer.
- `RMODE-FLOAT-ARG`: a float value for a `BY VALUE` argument (see below).

## How the types map

| C type | COBOL type |
| --- | --- |
| `double` | `COMP-2` |
| `float` | `COMP-1` (in a table or a struct) |
| `int32_t` | `BINARY-LONG` |
| `uint32_t` | `BINARY-LONG UNSIGNED` |
| `size_t` | `BINARY-C-LONG UNSIGNED` |
| `uint64_t` | `BINARY-DOUBLE UNSIGNED` |
| pointer to a value or an array | `BY REFERENCE` |
| pointer that may be null | a `USAGE POINTER` item with `VALUE NULL`, `BY VALUE` |
| callback | a `PROCEDURE-POINTER` set with `SET ... TO ENTRY "PROGRAM"`, `BY VALUE` |

Pass scalars `BY VALUE` where the C function takes them by value: the method, the times, the step, the counts and the lengths. Write the arrays and the structs `BY REFERENCE`. Put the arrays in a group item, for example `01 STATE. 05 Y COMP-2 OCCURS 4.`.

GnuCOBOL calls a C function without a prototype, so C widens a `COMP-1` argument that you pass `BY VALUE` to a double. The float functions need a real float. For each float argument, copy `RMODE-FLOAT-ARG` with `REPLACING ==:N:== BY ==NAME==`, move the value to `NAME`, and pass `NAME-ARG`. This works on a little-endian system.

## Your rate function

Write the rate function as a COBOL program and give its entry to the library:

```cobol
SET RATE-FN TO ENTRY "DECAY"
```

The library calls it with `y`, `dy`, `n` and `ctx`. Write the program with `USING BY REFERENCE Y DY BY VALUE N BY REFERENCE CTX`, as in the example. The same holds for the Jacobian (`y`, `dfdy`, `dfdt`, `n`, `ctx`) and for an observer (`step`, `ctx`; set `RETURN-CODE` to 0 to go on).

Limits of the callbacks in COBOL:

- The time `t` is the first argument of the C callback, and it goes in a floating-point register that a COBOL program cannot read. A rate function in COBOL cannot use `t`. Write your rule without `t` (an autonomous rule, such as y' = -y).
- A callback cannot return a floating-point number. The functions `solve_event` and `solve_event_dir` need an event function that returns a double, so you cannot use them from COBOL. They give a status for a null event function, and that is all.

## Read an error

Each function returns a status as an integer, with `RETURNING`. `RM-ODE-OK` (0) means that all went well. Any other value is an error, and your program goes on. The kind of the error is the status modulo 256, or `rm_ode_error_kind(status)`. If an argument is at fault, the status holds its position (from 0) as `kind + 256 * (k + 1)`. `rm_ode_error_kind_name(status)` gives the name of the kind as text, for example `invalid_input`. The kinds are: 1 invalid input, 2 step size too small, 3 too many steps, 4 non-finite value, 5 singular matrix, 6 null pointer, 7 caught panic, 8 unknown error.

For more, pass an `RM-ODE-ERROR-DETAIL` item `BY REFERENCE` as the last argument. It holds the code, the name of the field and the reason as text. Pass a null pointer when you do not need it.

## Common inputs

- `method`: a constant `RM-ODE-METHOD-DOPRI5` or another `RM-ODE-METHOD-` name.
- `t0`, `t1`: start time and end time, in your unit of time.
- `y`: the start values, in your own units. The call replaces them with the values at `t1`.
- `options`: `RM-ODE-OPTIONS`, filled by `rm_ode_default_options`: `rtol` (no unit), `atol` (unit of `y`), `first_step` and `max_step` (unit of time) and `max_steps` (a count).
- `stats`: `RM-ODE-STATS` with the counts of steps and of calls.
- `work`: work space of `COMP-2` values. Its size comes from `rm_ode_work_len` and the other `_work_len` functions.

## Functions

### solve

Call: `rm_ode_solve` (the float version is `rm_ode_solve_f32` where the library has one).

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

### solve_fixed

Call: `rm_ode_solve_fixed` (the float version is `rm_ode_solve_fixed_f32` where the library has one).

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

### solve_with

Call: `rm_ode_solve_with` (the float version is `rm_ode_solve_with_f32` where the library has one).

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

### solve_dense

Call: `rm_ode_solve_dense` (the float version is `rm_ode_solve_dense_f32` where the library has one).

**In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

**Inputs:**

- `tableau`, `f`, `options`, `work`: as for `solve`.
- `t0`: the start time. Finite.
- `y`: the start state. It holds the state at the last output time at the end.
- `t_out`: the output times. Not empty, all finite, and in one direction from `t0`. A time may repeat.
- `y_out`: room for the results. At least `y.len() * t_out.len()` values, one group for each output time.

**Result:** The statistics of the run. `y_out` holds the state at each output time.

**It fails when:** An input is not valid (`InvalidInput`, with the name of the first wrong input). `f` is not finite at the start (`NonFiniteValue`). The solver makes `max_steps` steps before the end (`TooManySteps`). The step size gets too small (`StepSizeTooSmall`). `t_out` is empty or not in order (`InvalidInput`).

### solve_integral

Call: `rm_ode_solve_integral` (the float version is `rm_ode_solve_integral_f32` where the library has one).

**In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

**Inputs:**

- `tableau`, `f`, `options`, `work`: as for `solve`.
- `t0`, `t1`: start time and end time. Finite.
- `y`: the state. At least one value, all finite.
- `integral`: room for the areas. At least `y.len()` values. The function sets them to 0 first.

**Result:** The statistics of the run. `y` holds the state at `t1`. `integral` holds the areas.

**It fails when:** An input is not valid (`InvalidInput`), including an `integral` that is too short. The other failures are those of `solve`. When `t0` equals `t1`, the areas are 0 and `f` is not called.

### solve_fixed_richardson

Call: `rm_ode_solve_fixed_richardson` (the float version is `rm_ode_solve_fixed_richardson_f32` where the library has one).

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

### initial_step

Call: `rm_ode_initial_step` (the float version is `rm_ode_initial_step_f32` where the library has one).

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

### step

Call: `rm_ode_step` (the float version is `rm_ode_step_f32` where the library has one).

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

### error_norm

Call: `rm_ode_error_norm` (the float version is `rm_ode_error_norm_f32` where the library has one).

**In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

**Inputs:**

- `err`: the error estimate of the step.
- `y0`: the state at the start of the step.
- `y1`: the state at the end of the step.
- `atol`: the absolute tolerance, in the unit of the state. At least 0.
- `rtol`: the relative tolerance. At least 0.

**Result:** One number: the root mean square of the scaled error.

**It fails when:** It does not return an error. The result is not a number when a tolerance makes the scale zero.

### hermite

Call: `rm_ode_hermite` (the float version is `rm_ode_hermite_f32` where the library has one).

**In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

**Inputs:**

- `step`: the accepted step, from `solve_with`. It holds the times, the states and the rates of change at both ends.
- `t`: the time to read, in your unit of time. It should lie inside the step.
- `out`: room for the state. It gets the smaller of `out.len()` and the state size.

**Result:** The state at `t` in `out`.

**It fails when:** It does not return an error. A time outside the step gives a guess that gets worse far from the step. A step of zero length gives values that are not numbers.

### work_len

Call: `rm_ode_work_len` (the float version is `rm_ode_work_len_f32` where the library has one).

**In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

**Inputs:**

- `stages`: the number of stages of the tableau. A whole number.
- `n`: the number of values in the state. A whole number.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

### richardson_work_len

Call: `rm_ode_richardson_work_len` (the float version is `rm_ode_richardson_work_len_f32` where the library has one).

**In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

**Inputs:**

- `stages`: the number of stages of the tableau.
- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. Very large inputs can overflow the whole number.

### rosenbrock23

Call: `rm_ode_rosenbrock23` (the float version is `rm_ode_rosenbrock23_f32` where the library has one).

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

### rosenbrock23_fd

Call: `rm_ode_rosenbrock23_fd` (the float version is `rm_ode_rosenbrock23_fd_f32` where the library has one).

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

### rosenbrock23_step

Call: `rm_ode_rosenbrock23_step` (the float version is `rm_ode_rosenbrock23_step_f32` where the library has one).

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

### fd_jacobian

Call: `rm_ode_fd_jacobian` (the float version is `rm_ode_fd_jacobian_f32` where the library has one).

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

### rosenbrock23_work_len

Call: `rm_ode_rosenbrock23_work_len` (the float version is `rm_ode_rosenbrock23_work_len_f32` where the library has one).

**In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

### rosenbrock23_fd_work_len

Call: `rm_ode_rosenbrock23_fd_work_len` (the float version is `rm_ode_rosenbrock23_fd_work_len_f32` where the library has one).

**In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

**Inputs:**

- `n`: the number of values in the state.

**Result:** The number of values that the work space must hold.

**It fails when:** It does not fail. A very large `n` can overflow the whole number.

### band_len

Call: `rm_ode_band_len` (the float version is `rm_ode_band_len_f32` where the library has one).

**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

**Inputs:**

- `n`: the size of the matrix.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.


**Result:** The number of values of the storage.

**It fails when:** It does not fail. A very large input can overflow the whole number.

### band_lu_det

Call: `rm_ode_band_lu_det` (the float version is `rm_ode_band_lu_det_f32` where the library has one).

**In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the factors of `band_lu_factor`.
- `pivots`: the pivots of `band_lu_factor`.

**Result:** The determinant.

**It fails when:** `n` is 0, a storage is too short or a pivot is out of its band (`InvalidInput`).

### band_lu_factor

Call: `rm_ode_band_lu_factor` (the float version is `rm_ode_band_lu_factor_f32` where the library has one).

**In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the matrix in band storage. At least `band_len(n, kl, ku)` values. It holds the factors when the function returns.
- `pivots`: room for `n` whole numbers.

**Result:** `Ok`. `ab` and `pivots` hold the factors.

**It fails when:** `n` is 0 or a storage is too short (`InvalidInput`). A pivot is 0 (`SingularMatrix`, with the column).

### band_lu_solve

Call: `rm_ode_band_lu_solve` (the float version is `rm_ode_band_lu_solve_f32` where the library has one).

**In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

**Inputs:**

- `n`: the size of the matrix. At least 1.
- `kl`, `ku`: the number of diagonals below and above the main diagonal.
- `ab`: the factors of `band_lu_factor`.
- `pivots`: the pivots of `band_lu_factor`.
- `b`: the right-hand side, at least `n` values. It holds `x` when the function returns.

**Result:** The answer `x` in `b`.

**It fails when:** An input is not valid (`InvalidInput`): `n` is 0, a storage is too short, a pivot is out of its band. A diagonal number is 0 (`SingularMatrix`).

### lu_det

Call: `rm_ode_lu_det` (the float version is `rm_ode_lu_det_f32` where the library has one).

**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

**Inputs:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`.

**Result:** The determinant.

**It fails when:** `n` is 0, the factors are too short or a pivot is not less than `n` (`InvalidInput`).

### lu_factor

Call: `rm_ode_lu_factor` (the float version is `rm_ode_lu_factor_f32` where the library has one).

**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

**Inputs:**

- `a`: the matrix. It holds the two parts when the function returns, row by row, `n * n` values.
- `n`: the size of the matrix. It holds the two parts when the function returns. At least 1.
- `pivots`: room for `n` whole numbers.

**Result:** `Ok`. The matrix `a` and the `pivots` hold the factors.

**It fails when:** `n` is 0, or `a` or `pivots` is too short (`InvalidInput`). A column has no usable number (`SingularMatrix`, with the column).

### lu_rcond1

Call: `rm_ode_lu_rcond1` (the float version is `rm_ode_lu_rcond1_f32` where the library has one).

**In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

**Inputs:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`.
- `anorm`: the result of `matrix_norm1` for the original matrix. Finite and at least 0.
- `work`: work space. Read the rustdoc for the size.

**Result:** An estimate of one divided by the condition number, between 0 and 1.

**It fails when:** An input is not valid (`InvalidInput`), including `anorm` that is not finite or is negative. A diagonal number is 0 (`SingularMatrix`).

### lu_solve

Call: `rm_ode_lu_solve` (the float version is `rm_ode_lu_solve_f32` where the library has one).

**In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

**Inputs:**

- `a`: the factors from `lu_factor`, row by row, `n * n` values.
- `n`: the size of the factors from `lu_factor`. At least 1.
- `pivots`: the pivots from `lu_factor`. Each less than `n`.
- `b`: the right-hand side. At least `n` values. It holds the answer `x` when the function returns.

**Result:** The answer `x` in `b`.

**It fails when:** An input is not valid (`InvalidInput`): `n` is 0, the factors or `b` are too short, or a pivot is not less than `n`. A diagonal number is 0 (`SingularMatrix`).

### lu_solve_transpose

Call: `rm_ode_lu_solve_transpose` (the float version is `rm_ode_lu_solve_transpose_f32` where the library has one).

**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

**Inputs:**

As for `lu_solve`.

**Result:** The answer `x` in `b`.

**It fails when:** As for `lu_solve`.

### matrix_norm1

Call: `rm_ode_matrix_norm1` (the float version is `rm_ode_matrix_norm1_f32` where the library has one).

**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

**Inputs:**

- `a`: the original matrix, before `lu_factor`, row by row, `n * n` values.
- `n`: the size of the original matrix, before `lu_factor`. At least 1.

**Result:** One number, the largest column sum.

**It fails when:** `n` is 0, or the storage is too short (`InvalidInput`).

## Method and option helpers

The declarations below use `RMODE-STATUS` and `RMODE-STRUCTS`. Declare `ST`
as `BINARY-LONG`, `PNULL` as `USAGE POINTER VALUE NULL`, and `STAGES`, `N`
and `OUTLEN` as `BINARY-C-LONG UNSIGNED`. Initialize `N` with the state size.

### method_stages

**In plain words:** Gives the number of stages of the selected method.

Call: `rm_ode_method_stages`. Pass the method by value and the result by
reference. An unknown method returns an invalid-input status.

```cobol
CALL STATIC "rm_ode_method_stages"
    USING BY VALUE RM-ODE-METHOD-DOPRI5
    BY REFERENCE STAGES BY VALUE PNULL RETURNING ST
```

### validate_options

**In plain words:** Checks the tolerances and step limits before a solve.

Call: `rm_ode_validate_options`. Fill `RM-ODE-OPTIONS` with
`rm_ode_default_options` before setting your tolerances. The options go by
reference; an invalid field returns a status and, when supplied, error detail.

```cobol
CALL STATIC "rm_ode_validate_options"
    USING BY REFERENCE RM-ODE-OPTIONS
    BY VALUE PNULL RETURNING ST
```

### dop853_work_len

**In plain words:** Tells you how much work space the DOP853 functions need.

Call: `rm_ode_dop853_work_len`. Pass the state size by value and the result by
reference. `OUTLEN` is a count of `COMP-2` values, not bytes. Check `ST` before
using it. The length saturates at the largest `size_t` when it overflows.

```cobol
CALL STATIC "rm_ode_dop853_work_len"
    USING BY VALUE N BY REFERENCE OUTLEN
    BY VALUE PNULL RETURNING ST
```

`cobol/tests/test_ode.cob` already checks these three calls in `T-LENGTHS`,
`T-OPTIONS` and `T-DOP853`; the DOP853 test also replays `tests/data/dop853.tsv`.

## DOP853 calls

The C library has seven DOP853 calls with a callback or a pointer result; COBOL calls them with `CALL STATIC`, the same way as the calls above, and `cobol/tests/test_ode.cob` replays `tests/data/dop853.tsv` against `rm_ode_dop853_solve` (relative `1e-13`, absolute `1e-15`; the check is within `1e-10`).

- `rm_ode_dop853_solve`, `rm_ode_dop853_solve_dense`: solve with DOP853. `work` holds 26 times `n` numbers. The result is the state in `y` and the record `RM-ODE-STATS`. Dense output gives the state at each time of a list.
- `rm_ode_dop853_step`: one step. `k` holds 16 times `n` numbers; `k(1..n)` holds `f(t, y)` on entry. Results: `y_new`, `err5`, `err3`.
- `rm_ode_dop853_error_norm`: from `err5`, `err3`, `y0`, `y1`, `atol`, `rtol` gives one number; a value below 1 means the step is accepted.
- `rm_ode_dop853_dense_prepare` and `rm_ode_dop853_dense_eval`: prepare after a step (`rc` holds 7 times `n` numbers), then give the state at a time inside the step.
- `rm_ode_dop853_solve_event`: tested with the record `RM-ODE-EVENT`; COBOL cannot write an event function that returns a double, so only the invalid-input path (null `g`) is tested.

Errors: a bad input (a NaN step, a negative tolerance) gives the status `RM-ODE-INVALID-INPUT`. Checked: a step of 0.1 on `y' = -y` gives `exp(-0.1)` and the dense value at 0.05 gives `exp(-0.05)`, both within `1e-10`.

## Functions that cannot be called from COBOL

- `solve_event` and `solve_event_dir`: they need an event function that returns a double, and a COBOL program cannot return one.
- `batch_kernel`, `error_norm_batch` and `hermite_batch`: the C library has no function for them.

Not in this language: batch_kernel, error_norm_batch, hermite_batch, solve_event, solve_event_dir

## Release notes

- 0.1.1: first version of the COBOL copybooks.

## Radau IIA and BDF functions (not in COBOL yet)

COBOL does not offer the Radau IIA and BDF functions yet. They need a function pointer for the right-hand side and the Jacobian, and the COBOL copybooks have no callback type for them. The C library has them, for `double` and `float`.

- `rm_ode_radau5`, `rm_ode_radau5_fd`, `rm_ode_radau5_mass`, `rm_ode_radau5_mass_fd`, `rm_ode_radau5_observe`, `rm_ode_radau5_interp`, `rm_ode_radau5_tableau`, `rm_ode_radau5_work_len` and `rm_ode_radau5_fd_work_len`, each with its `_f32` form: not offered in COBOL yet.
- `rm_ode_bdf`, `rm_ode_bdf_band`, `rm_ode_bdf_fd`, `rm_ode_bdf_fixed`, `rm_ode_bdf_interp`, `rm_ode_bdf_observe`, `rm_ode_bdf_work_len`, `rm_ode_bdf_band_work_len` and `rm_ode_bdf_fd_work_len`, each with its `_f32` form: not offered in COBOL yet.

## Implicit equations with algebraic constraints (not in the COBOL)

The COBOL does not offer the functions for `F(t, y, y') = 0` of index 1. They need function pointers for the residual and the Jacobian, and the COBOL copybooks have no callback type for them. The C library has them, for `double` and `float`. Each function has its reason in this list.

- `rm_ode_dae`, `rm_ode_dae_band`, `rm_ode_dae_consistent_start`, `rm_ode_dae_consistent_start_fd`, `rm_ode_dae_differential`, `rm_ode_dae_fd` and `rm_ode_dae_observe`, each with its `_f32` form: not offered in the COBOL (they take a function pointer).
- `rm_ode_dae_work_len`, `rm_ode_dae_fd_work_len`, `rm_ode_dae_band_work_len`, `rm_ode_dae_consistent_start_work_len` and `rm_ode_dae_consistent_start_fd_work_len`, each with its `_f32` form: not offered (they give the work length of a solver that takes a function pointer).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
