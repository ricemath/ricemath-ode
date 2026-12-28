# RiceMath ODE for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ode/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ode/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ode/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ode/blob/main/vb/README.md)

Follow a system that changes with time. Give the rule of change and the start state. The package gives the state at a later time. It is a PHP wrapper over the C library of this project, and it uses the FFI extension of PHP. It has no other package.

## Install

The package is not in a public package index. Use the source:

1. Use PHP 8.2 or later with the `ffi` extension. In `php.ini` set `ffi.enable=1` (or start PHP with `-d ffi.enable=1`).
2. Copy the `php/` folder of this repository into your project.
3. Build the C library in a copy of this repository: `cargo build --release -p ricemath-ode-capi`. This makes `target/release/libricemath_ode_capi.so` (on macOS `libricemath_ode_capi.dylib`, on Windows `ricemath_ode_capi.dll`).
4. In the `composer.json` of your project, add the folder as a path repository, and require the package:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/ode": "*@dev"}
}
```

5. Run `composer update`. Composer makes `vendor/autoload.php`.

The loader looks for the C library in this order: the environment variable `RICEMATH_ODE_LIB` (the full path of the file), then the folder `php/lib/` of the package, then the library search of the system. If all three fail, `OdeException` names each place that it tried.

## Example

The value starts at 1 and decays at a rate equal to itself. Time is in seconds. The state is a fraction of its start value. Save this as `example.php`:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Ode\Ode;

$y = [1.0];
$work = array_fill(0, Ode::workLen(Ode::methodStages(Ode::DOPRI5), 1), 0.0);
Ode::solve(Ode::DOPRI5, function (float $t, array $y, array &$dy): void {
    $dy[0] = -$y[0];
}, 0.0, 1.0, $y, 1, Ode::defaultOptions(), $work);
printf("y(1) = %.3f\n", $y[0]);
```

Run it with `RICEMATH_ODE_LIB=$PWD/target/release/libricemath_ode_capi.so php -d ffi.enable=1 example.php`. Output:

```text
y(1) = 0.368
```

## Read an error

Each call that can fail throws `RiceMath\Ode\OdeException`. A status number is never a result. The exception has these fields:

- `kind`: an `ErrorKind` value (`InvalidInput`, `StepSizeTooSmall`, `TooManySteps`, `NonFiniteValue`, `SingularMatrix`, `NullPointer`, `Panic`, `UnknownError`, or `LibraryNotLoaded`).
- `status`: the C code. The low 8 bits are the kind. The next bits name the argument at fault.
- `field`: the name of the input at fault, for example `rtol`.
- `reason`: a short text.
- `set`: bits 1, 2, 4, 8 and 16 tell which of `expected`, `found`, `index`, `expectedValue` and `foundValue` have a value.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Ode\Ode;
use RiceMath\Ode\OdeException;
use RiceMath\Ode\Options;

try {
    Ode::validateOptions(new Options(-1.0, 1e-6, 0.0, INF, 100000));
} catch (OdeException $error) {
    echo $error->kind->name, ' ', $error->field, "\n";
}
```

Output:

```text
InvalidInput rtol
```

The same process can make another call after an error. An array that a call changes (a `array &` argument) changes only when the call succeeds.

## Read a result with a standard deviation

The library has no call that gives a result with a standard deviation and a note. So this package has none. A solve gives a `Stats` value (counts of steps and calls) and changes the state array `y`.

## Values and callbacks

- Numbers are PHP `float` and `int`. A state is a PHP list of `float`. A matrix is a list in row-major order.
- Every function that has a float form in C has a second method with the end `F32`. It uses the 32-bit C float; PHP shows its values as `float`.
- `Options` has `rtol`, `atol`, `firstStep`, `maxStep` and `maxSteps`. `Ode::defaultOptions()` gives the defaults.
- `Stats` has `steps`, `accepted`, `rejected`, `evaluations` and `jacobians`. `Event` has `t`, `found` and `stats`. `Accepted` has `t0`, `t1`, `y0`, `y1`, `f0`, `f1` and `n`.
- An argument with `array &` is an array that the call changes. Make it as long as the call needs, for example with `array_fill`. The length of each array goes to C. Keep `n` (the number of state values) in step with the arrays.
- A callback gets its inputs in the order of the C callback, without `n` and the context. A callback writes its outputs into the arrays that it gets by reference. The right-hand side is `function (float $t, array $y, array &$dy): void`. A Jacobian is `function (float $t, array $y, array &$dfdy, array &$dfdt): void`. An event function is `function (float $t, array $y): float`. An observer gets an `Accepted` value and returns `true` to stop.
- An exception that a callback throws stops the call, and is thrown again after the C call returns.
- Method numbers are the constants `Ode::BS23`, `Ode::DOPRI5`, `Ode::RKF45`, `Ode::CASH_KARP`, `Ode::RK4`, `Ode::EULER`, `Ode::MIDPOINT`, `Ode::HEUN`, `Ode::RALSTON`, `Ode::SSPRK3` and `Ode::RK38`.

## Use a web server

PHP blocks the FFI extension in a web request when `ffi.enable` has its default value `preload`. For a web server, set `ffi.enable=1` in `php.ini` (not `preload`). This package calls `FFI::cdef` when the first call is made, so the `preload` mode cannot work with it. Use `opcache.preload` only to load the class files of the package at the start of the server; this is not needed for the package to work. Give the full path of the C library in `RICEMATH_ODE_LIB` (for example with `SetEnv` or `env[RICEMATH_ODE_LIB]` in the pool of PHP-FPM), or put the library in `php/lib/`. The library has no state, so calls may run at the same time, each with its own arrays.

## Functions

Each C function has one line in the table. The inputs of the float form are the same as the inputs of the double form. Units: `time` is your unit of time; `state` is the unit of the state values; `state per time` is the unit of the rate of change; `count` and `none` have no unit. Each input that is an array has the length of its list. The `*_len` inputs of C are not in PHP: the package gives them.

<!-- functions:begin -->
| Function (and float form) | Inputs, with units | Result, with unit |
|---|---|---|
| `defaultOptions`, `defaultOptionsF32` | none | `Options` (tolerances) |
| `validateOptions`, `validateOptionsF32` | `options` (see Values and callbacks) | no value; array arguments change |
| `methodStages` | `method` (none) | count (no unit) |
| `workLen` | `stages` (count), `n` (count) | count (no unit) |
| `rosenbrock23WorkLen`, `rosenbrock23WorkLenF32` | `n` (count) | count (no unit) |
| `errorNorm`, `errorNormF32` | `err` (none), `y0` (state), `y1` (state), `n` (count), `atol` (state), `rtol` (none) | number (unit of the quantity) |
| `hermite`, `hermiteF32` | `step` (see Values and callbacks), `t` (time), `out` (none) | no value; array arguments change |
| `luFactor`, `luFactorF32` | `a` (none), `n` (count), `pivots` (count) | no value; array arguments change |
| `luSolve`, `luSolveF32` | `a` (none), `n` (count), `pivots` (count), `b` (none) | no value; array arguments change |
| `step`, `stepF32` | `method` (none), `f` (callback), `t` (time), `h` (time), `y` (state), `n` (count), `k` (none), `y_new` (none), `err` (none) | no value; array arguments change |
| `initialStep`, `initialStepF32` | `f` (callback), `t0` (time), `t1` (time), `y` (state), `f0` (state per time), `n` (count), `q` (count), `options` (see Values and callbacks), `work` (state, work space) | number (unit of the quantity) |
| `solve`, `solveF32` | `method` (none), `f` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space) | `Stats` (counts, no unit) |
| `solveWith`, `solveWithF32` | `method` (none), `f` (callback), `observe` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space) | `Stats` (counts, no unit) |
| `solveFixed`, `solveFixedF32` | `method` (none), `f` (callback), `t0` (time), `t1` (time), `steps` (count), `y` (state), `n` (count), `work` (state, work space) | `Stats` (counts, no unit) |
| `solveDense`, `solveDenseF32` | `method` (none), `f` (callback), `t0` (time), `y` (state), `n` (count), `t_out` (time), `y_out` (none), `options` (see Values and callbacks), `work` (state, work space) | `Stats` (counts, no unit) |
| `solveEvent`, `solveEventF32` | `method` (none), `f` (callback), `g` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space) | `Event` (time in your time unit, found flag, `Stats`) |
| `rosenbrock23Step`, `rosenbrock23StepF32` | `f` (callback), `jac` (callback), `t` (time), `h` (time), `y` (state), `n` (count), `out` (none), `work` (state, work space), `pivots` (count) | no value; array arguments change |
| `rosenbrock23`, `rosenbrock23F32` | `f` (callback), `jac` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `solveIntegral`, `solveIntegralF32` | `method` (none), `f` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `integral` (none), `options` (see Values and callbacks), `work` (state, work space) | `Stats` (counts, no unit) |
| `solveEventDir`, `solveEventDirF32` | `method` (none), `f` (callback), `g` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `direction` (none), `work` (state, work space) | `Event` (time in your time unit, found flag, `Stats`) |
| `solveFixedRichardson`, `solveFixedRichardsonF32` | `method` (none), `f` (callback), `t0` (time), `t1` (time), `steps` (count), `y` (state), `n` (count), `err` (none), `work` (state, work space) | `Stats` (counts, no unit) |
| `dop853WorkLen` | `n` (count) | count (no unit) |
| `dop853Step`, `dop853StepF32` | `f` (callback), `t` (time), `h` (time), `y` (state), `n` (count), `k` (none), `y_new` (none), `err5` (none), `err3` (none) | no value; array arguments change |
| `dop853ErrorNorm`, `dop853ErrorNormF32` | `err5` (none), `err3` (none), `y0` (state), `y1` (state), `n` (count), `atol` (state), `rtol` (none) | number (unit of the quantity) |
| `dop853DensePrepare`, `dop853DensePrepareF32` | `f` (callback), `t` (time), `h` (time), `y` (state), `n` (count), `y_new` (none), `k` (none), `rc` (none) | no value; array arguments change |
| `dop853DenseEval`, `dop853DenseEvalF32` | `t0` (time), `h` (time), `y0` (state), `n` (count), `rc` (none), `t` (time), `out` (none) | no value; array arguments change |
| `dop853Solve`, `dop853SolveF32` | `f` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space) | `Stats` (counts, no unit) |
| `dop853SolveDense`, `dop853SolveDenseF32` | `f` (callback), `t0` (time), `y` (state), `n` (count), `t_out` (time), `y_out` (none), `options` (see Values and callbacks), `work` (state, work space) | `Stats` (counts, no unit) |
| `dop853SolveEvent`, `dop853SolveEventF32` | `f` (callback), `g` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space) | `Event` (time in your time unit, found flag, `Stats`) |
| `radau5WorkLen`, `radau5WorkLenF32` | `n` (count) | count (no unit) |
| `radau5FdWorkLen`, `radau5FdWorkLenF32` | `n` (count) | count (no unit) |
| `radau5Tableau`, `radau5TableauF32` | `c` (none), `a` (none) | no value; array arguments change |
| `radau5Interp`, `radau5InterpF32` | `theta` (none), `y0` (state), `z` (none), `out` (none) | no value; array arguments change |
| `radau5`, `radau5F32` | `f` (callback), `jac` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `radau5Observe`, `radau5ObserveF32` | `f` (callback), `jac` (callback), `observe` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `radau5Mass`, `radau5MassF32` | `f` (callback), `jac` (callback), `mass` (none), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `radau5Fd`, `radau5FdF32` | `f` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `radau5MassFd`, `radau5MassFdF32` | `f` (callback), `mass` (none), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `bdfWorkLen`, `bdfWorkLenF32` | `n` (count) | count (no unit) |
| `bdfFdWorkLen`, `bdfFdWorkLenF32` | `n` (count) | count (no unit) |
| `bdfBandWorkLen`, `bdfBandWorkLenF32` | `n` (count), `kl` (count), `ku` (count) | count (no unit) |
| `bdfInterp`, `bdfInterpF32` | `s` (none), `order` (count), `d` (none), `out` (none) | no value; array arguments change |
| `bdf`, `bdfF32` | `f` (callback), `jac` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `bdfObserve`, `bdfObserveF32` | `f` (callback), `jac` (callback), `observe` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `bdfFd`, `bdfFdF32` | `f` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `bdfBand`, `bdfBandF32` | `f` (callback), `jac` (callback), `kl` (count), `ku` (count), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `bdfFixed`, `bdfFixedF32` | `order` (count), `steps` (count), `f` (callback), `jac` (callback), `t0` (time), `h` (time), `hist` (none), `y` (state), `n` (count), `work` (state, work space), `pivots` (count) | no value; array arguments change |
| `daeWorkLen`, `daeWorkLenF32` | `n` (count) | count (no unit) |
| `daeFdWorkLen`, `daeFdWorkLenF32` | `n` (count) | count (no unit) |
| `daeBandWorkLen`, `daeBandWorkLenF32` | `n` (count), `kl` (count), `ku` (count) | count (no unit) |
| `daeConsistentStartWorkLen`, `daeConsistentStartWorkLenF32` | `n` (count) | count (no unit) |
| `daeConsistentStartFdWorkLen`, `daeConsistentStartFdWorkLenF32` | `n` (count) | count (no unit) |
| `dae`, `daeF32` | `f` (callback), `jac` (callback), `t0` (time), `t1` (time), `y` (state), `yp` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `daeObserve`, `daeObserveF32` | `f` (callback), `jac` (callback), `observe` (callback), `t0` (time), `t1` (time), `y` (state), `yp` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `daeDifferential`, `daeDifferentialF32` | `f` (callback), `jac` (callback), `differential` (none), `t0` (time), `t1` (time), `y` (state), `yp` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `daeFd`, `daeFdF32` | `f` (callback), `t0` (time), `t1` (time), `y` (state), `yp` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `daeBand`, `daeBandF32` | `f` (callback), `jac` (callback), `kl` (count), `ku` (count), `t0` (time), `t1` (time), `y` (state), `yp` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `daeConsistentStart`, `daeConsistentStartF32` | `f` (callback), `jac` (callback), `t0` (time), `y` (state), `yp` (state), `n` (count), `differential` (none), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `daeConsistentStartFd`, `daeConsistentStartFdF32` | `f` (callback), `t0` (time), `y` (state), `yp` (state), `n` (count), `differential` (none), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
| `richardsonWorkLen` | `stages` (count), `n` (count) | count (no unit) |
| `errorKind` | `code` (none) | count (no unit) |
| `errorKindName` | `code` (none) | text |
| `version` | none | text |
| `bandLen`, `bandLenF32` | `n` (count), `kl` (count), `ku` (count) | count (no unit) |
| `rosenbrock23FdWorkLen`, `rosenbrock23FdWorkLenF32` | `n` (count) | count (no unit) |
| `bandLuFactor`, `bandLuFactorF32` | `ab` (none), `n` (count), `kl` (count), `ku` (count), `pivots` (count) | no value; array arguments change |
| `bandLuSolve`, `bandLuSolveF32` | `ab` (none), `n` (count), `kl` (count), `ku` (count), `pivots` (count), `b` (none) | no value; array arguments change |
| `luDet`, `luDetF32` | `a` (none), `n` (count), `pivots` (count) | number (unit of the quantity) |
| `luSolveTranspose`, `luSolveTransposeF32` | `a` (none), `n` (count), `pivots` (count), `b` (none) | no value; array arguments change |
| `bandLuDet`, `bandLuDetF32` | `ab` (none), `n` (count), `kl` (count), `ku` (count), `pivots` (count) | number (unit of the quantity) |
| `matrixNorm1`, `matrixNorm1F32` | `a` (none), `n` (count) | number (unit of the quantity) |
| `luRcond1`, `luRcond1F32` | `a` (none), `n` (count), `pivots` (count), `anorm` (matrix), `work` (state, work space) | number (unit of the quantity) |
| `fdJacobian`, `fdJacobianF32` | `f` (callback), `t` (time), `y` (state), `n` (count), `f0` (state per time), `jy` (none), `jt` (none), `work` (state, work space) | no value; array arguments change |
| `rosenbrock23Fd`, `rosenbrock23FdF32` | `f` (callback), `t0` (time), `t1` (time), `y` (state), `n` (count), `options` (see Values and callbacks), `work` (state, work space), `pivots` (count) | `Stats` (counts, no unit) |
<!-- functions:end -->
<!-- sections:begin -->
### bandLen

**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

The PHP call is `Ode::bandLen`; the float form has the end `F32`.

### bandLuDet

**In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

The PHP call is `Ode::bandLuDet`; the float form has the end `F32`.

### bandLuFactor

**In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

The PHP call is `Ode::bandLuFactor`; the float form has the end `F32`.

### bandLuSolve

**In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

The PHP call is `Ode::bandLuSolve`; the float form has the end `F32`.

### errorNorm

**In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

The PHP call is `Ode::errorNorm`; the float form has the end `F32`.

### fdJacobian

**In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

The PHP call is `Ode::fdJacobian`; the float form has the end `F32`.

### hermite

**In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

The PHP call is `Ode::hermite`; the float form has the end `F32`.

### initialStep

**In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

The PHP call is `Ode::initialStep`; the float form has the end `F32`.

### luDet

**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

The PHP call is `Ode::luDet`; the float form has the end `F32`.

### luFactor

**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

The PHP call is `Ode::luFactor`; the float form has the end `F32`.

### luRcond1

**In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

The PHP call is `Ode::luRcond1`; the float form has the end `F32`.

### luSolve

**In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

The PHP call is `Ode::luSolve`; the float form has the end `F32`.

### luSolveTranspose

**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

The PHP call is `Ode::luSolveTranspose`; the float form has the end `F32`.

### matrixNorm1

**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

The PHP call is `Ode::matrixNorm1`; the float form has the end `F32`.

### richardsonWorkLen

**In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

The PHP call is `Ode::richardsonWorkLen`; the float form has the end `F32`.

### rosenbrock23

**In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

The PHP call is `Ode::rosenbrock23`; the float form has the end `F32`.

### rosenbrock23Fd

**In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

The PHP call is `Ode::rosenbrock23Fd`; the float form has the end `F32`.

### rosenbrock23FdWorkLen

**In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

The PHP call is `Ode::rosenbrock23FdWorkLen`; the float form has the end `F32`.

### rosenbrock23Step

**In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

The PHP call is `Ode::rosenbrock23Step`; the float form has the end `F32`.

### rosenbrock23WorkLen

**In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

The PHP call is `Ode::rosenbrock23WorkLen`; the float form has the end `F32`.

### solve

**In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

The PHP call is `Ode::solve`; the float form has the end `F32`.

### solveDense

**In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

The PHP call is `Ode::solveDense`; the float form has the end `F32`.

### solveEvent

**In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

The PHP call is `Ode::solveEvent`; the float form has the end `F32`.

### solveEventDir

**In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

The PHP call is `Ode::solveEventDir`; the float form has the end `F32`.

### solveFixed

**In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

The PHP call is `Ode::solveFixed`; the float form has the end `F32`.

### solveFixedRichardson

**In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

The PHP call is `Ode::solveFixedRichardson`; the float form has the end `F32`.

### solveIntegral

**In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

The PHP call is `Ode::solveIntegral`; the float form has the end `F32`.

### solveWith

**In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

The PHP call is `Ode::solveWith`; the float form has the end `F32`.

### step

**In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

The PHP call is `Ode::step`; the float form has the end `F32`.

### workLen

**In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

The PHP call is `Ode::workLen`; the float form has the end `F32`.

Not in this language: batch_kernel, error_norm_batch, hermite_batch
<!-- sections:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
