# RiceMath ODE for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ode/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ode/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ode/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ode/blob/main/vb/README.md)

Follow a system that changes with time. Supply its rate of change and its start state.
The library follows the state with adaptive or fixed steps. It also finds events,
integrates the state, solves stiff equations, and solves small linear systems.
The Kotlin package is a thin layer over the [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) package. It adds named arguments and default values. It does no calculation of its own.
It is for the desktop and server JVM, Java 22 or later. It is not for Android.

## Install and run

Build it from the source folder with `javac` and `kotlinc`. Use JDK 22 or later.
Run these commands in a copy of this repository. Build the C library, compile the Java
package, then compile the Kotlin package and your program:

```sh
cargo build --release -p ricemath-ode-capi
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/ode/*.java
kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/ode/kotlin/Ode.kt Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib=$PWD/target/release/libricemath_ode_capi.so -cp classes:$KOTLIN_HOME/lib/kotlin-stdlib.jar ExampleKt
```

`KOTLIN_HOME` is the folder of your Kotlin compiler. On macOS use `libricemath_ode_capi.dylib`.
On Windows use `ricemath_ode_capi.dll` and `;` between class path entries.
The loader of the Java package finds the C library from the `ricemath.ode.lib` property.

## Example

Save this as `Example.kt`. The value starts at 1 and decays at a rate equal to itself.
Time is in seconds. The state is a fraction of its start value.

```kotlin
import com.ricemath.ode.kotlin.DOPRI5
import com.ricemath.ode.kotlin.Rhs
import com.ricemath.ode.kotlin.methodStages
import com.ricemath.ode.kotlin.solve
import com.ricemath.ode.kotlin.workLen

fun main() {
    val y = doubleArrayOf(1.0)
    val work = DoubleArray(workLen(methodStages(DOPRI5), 1).toInt())
    solve(f = Rhs { _, state, rate -> rate[0] = -state[0] }, t0 = 0.0, t1 = 1.0, y = y, work = work)
    println("y(1) = %.3f".format(java.util.Locale.ROOT, y[0]))
}
```

Output:

```text
y(1) = 0.368
```

## Read an error

All fallible calls throw `OdeException` on failure. A numeric status is never a
solver result. `kind()` gives the category. `detail()` gives `code`, `set`,
`expected`, `found`, `index`, `expectedValue`, `foundValue`, `field`, and `reason`.

```kotlin
try {
    validateOptions(Options(-1.0, 1e-6, 0.0, Double.POSITIVE_INFINITY, 100000))
} catch (error: OdeException) {
    println("${error.kind()} ${error.detail().field()}")
}
```

Output:

```text
INVALID_INPUT rtol
```

## Values with a standard deviation

This library has no call that returns a value with a standard deviation and a note.
Each result is a plain number or an array.

## Functions

Each call takes the same arguments as the Java call of the same name. `n` and `options`
have default values, and `method` is `DOPRI5` (`RK4` for the fixed-step calls).
Pass your own array for `work`. The calls with `float` arrays have the same names.
There are no `bulk` or `batch` calls in the C headers.

<!-- generated: begin functions -->

| Function | Inputs | Result and forms |
| --- | --- | --- |
| `bandLen` | `n`, `kl`, `ku` | Long (count or text, no unit); double and float |
| `bandLuDet` | `ab`, `n`, `kl`, `ku`, `pivots` | number (unit of the state); double and float |
| `bandLuFactor` | `ab`, `n`, `kl`, `ku`, `pivots` | no value (arrays change); double and float |
| `bandLuSolve` | `ab`, `n`, `kl`, `ku`, `pivots`, `b` | no value (arrays change); double and float |
| `bdf` | `f`, `jac`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `bdfBand` | `f`, `jac`, `kl`, `ku`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `bdfBandWorkLen` | `n`, `kl`, `ku` | Long (count or text, no unit); double and float |
| `bdfFd` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `bdfFdWorkLen` | `n` | Long (count or text, no unit); double and float |
| `bdfFixed` | `order`, `steps`, `f`, `jac`, `t0` (time unit of the problem), `h` (time unit of the problem), `hist` (unit of the state), `y` (unit of the state), `n`, `work`, `pivots` | no value (arrays change); double and float |
| `bdfInterp` | `s` (time unit of the problem), `order`, `d`, `out` | no value (arrays change); double and float |
| `bdfWorkLen` | `n` | Long (count or text, no unit); double and float |
| `dae` | `f`, `jac`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `daeBand` | `f`, `jac`, `kl`, `ku`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `daeBandWorkLen` | `n`, `kl`, `ku` | Long (count or text, no unit); double and float |
| `daeConsistentStart` | `f`, `jac`, `differential`, `t0` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `daeConsistentStartFd` | `f`, `differential`, `t0` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `daeConsistentStartFdWorkLen` | `n` | Long (count or text, no unit); double and float |
| `daeConsistentStartWorkLen` | `n` | Long (count or text, no unit); double and float |
| `daeDifferential` | `f`, `jac`, `differential`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `daeFd` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `daeFdWorkLen` | `n` | Long (count or text, no unit); double and float |
| `daeWorkLen` | `n` | Long (count or text, no unit); double and float |
| `defaultOptions` | none | Options (count or text, no unit); double and float |
| `dop853DenseEval` | `t0` (time unit of the problem), `h` (time unit of the problem), `y0` (unit of the state), `n`, `rc`, `t` (time unit of the problem), `out` | no value (arrays change); double and float |
| `dop853DensePrepare` | `f`, `t` (time unit of the problem), `h` (time unit of the problem), `y` (unit of the state), `n`, `yNew`, `k`, `rc` | no value (arrays change); double and float |
| `dop853ErrorNorm` | `err5`, `err3`, `y0` (unit of the state), `y1` (unit of the state), `n`, `atol`, `rtol` | number (no unit); double and float |
| `dop853Solve` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work` | Stats (counts); double and float |
| `dop853SolveDense` | `f`, `t0` (time unit of the problem), `y` (unit of the state), `n`, `tOut` (time unit of the problem), `yOut` (unit of the state), `options`, `work` | Stats (counts); double and float |
| `dop853SolveEvent` | `f`, `g`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work` | Event (time, found, Stats); double and float |
| `dop853Step` | `f`, `t` (time unit of the problem), `h` (time unit of the problem), `y` (unit of the state), `n`, `k`, `yNew`, `err5`, `err3` | no value (arrays change); double and float |
| `dop853WorkLen` | `n` | Long (count or text, no unit); one form |
| `errorKind` | `code` | JavaOdeException.Kind (count or text, no unit); one form |
| `errorKindName` | `code` | String (count or text, no unit); one form |
| `errorNorm` | `err`, `y0` (unit of the state), `y1` (unit of the state), `n`, `atol`, `rtol` | number (no unit); double and float |
| `fdJacobian` | `f`, `t` (time unit of the problem), `y` (unit of the state), `n`, `f0` (unit of the state), `jy`, `jt`, `work` | no value (arrays change); double and float |
| `hermite` | `step`, `t` (time unit of the problem), `out` | no value (arrays change); double and float |
| `initialStep` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `f0` (unit of the state), `n`, `q`, `options`, `work` | number (unit of the state); double and float |
| `luDet` | `a`, `n`, `pivots` | number (unit of the state); double and float |
| `luFactor` | `a`, `n`, `pivots` | no value (arrays change); double and float |
| `luRcond1` | `a`, `n`, `pivots`, `anorm`, `work` | number (unit of the state); double and float |
| `luSolve` | `a`, `n`, `pivots`, `b` | no value (arrays change); double and float |
| `luSolveTranspose` | `a`, `n`, `pivots`, `b` | no value (arrays change); double and float |
| `matrixNorm1` | `a`, `n` | number (no unit); double and float |
| `methodStages` | `method` | Long (count or text, no unit); one form |
| `radau5` | `f`, `jac`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `radau5Fd` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `radau5FdWorkLen` | `n` | Long (count or text, no unit); double and float |
| `radau5Interp` | `theta` (time unit of the problem), `y0` (unit of the state), `z`, `out` | no value (arrays change); double and float |
| `radau5Mass` | `f`, `jac`, `mass`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `radau5MassFd` | `f`, `mass`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `radau5WorkLen` | `n` | Long (count or text, no unit); double and float |
| `richardsonWorkLen` | `stages`, `n` | Long (count or text, no unit); one form |
| `rosenbrock23` | `f`, `jac`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `rosenbrock23Fd` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work`, `pivots` | Stats (counts); double and float |
| `rosenbrock23FdWorkLen` | `n` | Long (count or text, no unit); double and float |
| `rosenbrock23Step` | `f`, `jac`, `t` (time unit of the problem), `h` (time unit of the problem), `y` (unit of the state), `n`, `out`, `work`, `pivots` | no value (arrays change); double and float |
| `rosenbrock23WorkLen` | `n` | Long (count or text, no unit); double and float |
| `solve` | `method`, `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work` | Stats (counts); double and float |
| `solveDense` | `method`, `f`, `t0` (time unit of the problem), `y` (unit of the state), `n`, `tOut` (time unit of the problem), `yOut` (unit of the state), `options`, `work` | Stats (counts); double and float |
| `solveEvent` | `method`, `f`, `g`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work` | Event (time, found, Stats); double and float |
| `solveEventDir` | `method`, `f`, `g`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `direction`, `work` | Event (time, found, Stats); double and float |
| `solveFixed` | `method`, `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `steps`, `y` (unit of the state), `n`, `work` | Stats (counts); double and float |
| `solveFixedRichardson` | `method`, `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `steps`, `y` (unit of the state), `n`, `err`, `work` | Stats (counts); double and float |
| `solveIntegral` | `method`, `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `integral`, `options`, `work` | Stats (counts); double and float |
| `solveWith` | `method`, `f`, `observe`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `n`, `options`, `work` | Stats (counts); double and float |
| `step` | `method`, `f`, `t` (time unit of the problem), `h` (time unit of the problem), `y` (unit of the state), `n`, `k`, `yNew`, `err` | no value (arrays change); double and float |
| `validateOptions` | `options` | no value (arrays change); double and float |
| `version` | none | String (count or text, no unit); one form |
| `workLen` | `stages`, `n` | Long (count or text, no unit); one form |

### Not in this package

| C function | Reason |
| --- | --- |
| `rm_ode_bdf_observe` | The Java package has no wrapper for the observer form of this call. |
| `rm_ode_bdf_observe_f32` | The Java package has no wrapper for the observer form of this call. |
| `rm_ode_dae_observe` | The Java package has no wrapper for the observer form of this call. |
| `rm_ode_dae_observe_f32` | The Java package has no wrapper for the observer form of this call. |
| `rm_ode_radau5_observe` | The Java package has no wrapper for the observer form of this call. |
| `rm_ode_radau5_observe_f32` | The Java package has no wrapper for the observer form of this call. |
| `rm_ode_radau5_tableau` | The Java package has no wrapper for the tableau read of this call. |
| `rm_ode_radau5_tableau_f32` | The Java package has no wrapper for the tableau read of this call. |

### bandLen

**In plain words:** Tells you how much storage a band matrix needs. A band matrix has numbers only near the main diagonal.

### bandLuDet

**In plain words:** Gives the determinant of a band matrix. Use it after `band_lu_factor`.

### bandLuFactor

**In plain words:** Splits a band matrix in two parts, so that you can solve equations with it fast and with little storage.

### bandLuSolve

**In plain words:** Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.

### bdf

**In plain words:** Gives you the state of a stiff system at a later time. You give the Jacobian.

### bdfBand

**In plain words:** The same as `bdf` for a Jacobian that has only a few diagonals.

### bdfBandWorkLen

**In plain words:** Tell you how many values `work` must hold: `2 n^2 + 23 n` for `bdf`, `bdf_observe` and `bdf_fixed`; plus `3 n` for `bdf_fd`; `2 band_len(n, kl, ku) + 23 n` for `bdf_band`. They saturate on overflow and cannot fail.

### bdfFd

**In plain words:** The same as `bdf`, but without a Jacobian: the Jacobian is estimated by small changes of each value.

### bdfFdWorkLen

**In plain words:** Tell you how many values `work` must hold: `2 n^2 + 23 n` for `bdf`, `bdf_observe` and `bdf_fixed`; plus `3 n` for `bdf_fd`; `2 band_len(n, kl, ku) + 23 n` for `bdf_band`. They saturate on overflow and cannot fail.

### bdfFixed

**In plain words:** Takes steps of one size with one order, to check the order of the method.

### bdfInterp

**In plain words:** Gives you the state inside an accepted step.

### bdfWorkLen

**In plain words:** Tell you how many values `work` must hold: `2 n^2 + 23 n` for `bdf`, `bdf_observe` and `bdf_fixed`; plus `3 n` for `bdf_fd`; `2 band_len(n, kl, ku) + 23 n` for `bdf_band`. They saturate on overflow and cannot fail.

### dae

**In plain words:** Follows `F(t, y, y') = 0` from `t0` to `t1` and gives `y` and `y'` at `t1`.

### daeBand

**In plain words:** The same as `dae` for a banded Jacobian.

### daeBandWorkLen

**In plain words:** Tell you how many values `work` must hold.

### daeConsistentStart

**In plain words:** Repairs start values that do not satisfy `F(t0, y, yp) = 0`.

### daeConsistentStartFd

**In plain words:** The same as `dae_consistent_start`, but without a Jacobian.

### daeConsistentStartFdWorkLen

**In plain words:** Tell you how many values `work` must hold.

### daeConsistentStartWorkLen

**In plain words:** Tell you how many values `work` must hold.

### daeDifferential

**In plain words:** The same as `dae`, and leaves the algebraic variables out of the error test.

### daeFd

**In plain words:** The same as `dae`, but without a Jacobian: each column is estimated by one change of `y_j` by `e` and of `yp_j` by `c e` together.

### daeFdWorkLen

**In plain words:** Tell you how many values `work` must hold.

### daeWorkLen

**In plain words:** Tell you how many values `work` must hold.

### dop853DenseEval

**In plain words:** Gives the state at a time inside a step, from the curve of `dop853_dense_prepare`.

### dop853DensePrepare

**In plain words:** Prepares the curve inside one DOP853 step, so you can ask for values between the two ends of the step.

### dop853ErrorNorm

**In plain words:** Turns the two error vectors of a DOP853 step into one number. A step is good when the number is at most 1.

### dop853Solve

**In plain words:** Gives you the state of your system at a later time, like `solve`, but with the eighth-order method. Use it when you need many correct digits of a smooth problem.

### dop853SolveDense

**In plain words:** Gives you the state at the times that you choose, with the dense output of order 7 of DOP853.

### dop853SolveEvent

**In plain words:** Runs the system until a function of the state changes sign, and tells you when.

### dop853Step

**In plain words:** Makes one step of DOP853 and gives the two error estimates. Use it to write your own loop.

### dop853WorkLen

**In plain words:** Tells you how much work space the DOP853 functions need.

### errorNorm

**In plain words:** Tells you how big the error of a step is, compared with what you accept. A value of 1 or less means the step is good.

### fdJacobian

**In plain words:** Estimates the Jacobian of your function by small changes of each value. Use it when you cannot write the Jacobian by hand.

### hermite

**In plain words:** Gives you the state at a time inside a step that the solver accepted. Use it in the `observe` function of `solve_with`.

### initialStep

**In plain words:** Suggests the size of the first step. Use it when you write your own solver. The function `solve` already calls it for you.

### luDet

**In plain words:** Gives the determinant of a matrix, a number that is 0 only when the matrix has no solution for all right-hand sides. Use it after `lu_factor`.

### luFactor

**In plain words:** Splits a square table of numbers in two parts, so that you can solve linear equations with it fast. Use it before `lu_solve`.

### luRcond1

**In plain words:** Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the data can give large errors in the answer.

### luSolve

**In plain words:** Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.

### luSolveTranspose

**In plain words:** Finds the unknown values `x` of the equations with the matrix turned on its diagonal (`A^T x = b`). Use it with the factors of `lu_factor`.

### matrixNorm1

**In plain words:** Gives the size of a matrix as the largest sum of the absolute values of one column. Use it before `lu_rcond1`.

### radau5

**In plain words:** Gives you the state of a stiff system at a later time with a method of order 5. You give the Jacobian.

### radau5Fd

**In plain words:** The same as `radau5`, but without a Jacobian: the Jacobian is estimated by small changes of each value.

### radau5FdWorkLen

**In plain words:** Tells you how much work space `radau5_fd` and `radau5_mass_fd` need.

### radau5Interp

**In plain words:** Gives the state inside one accepted step from the polynomial of the method.

### radau5Mass

**In plain words:** Solves `M y' = f(t, y)` with a mass matrix `M`, also a singular one (equations of index 1).

### radau5MassFd

**In plain words:** `radau5_mass` without a Jacobian.

### radau5WorkLen

**In plain words:** Tells you how much work space `radau5`, `radau5_mass` and `radau5_observe` need.

### richardsonWorkLen

**In plain words:** Tells you how big the work space must be for `solve_fixed_richardson`.

### rosenbrock23

**In plain words:** Follows a stiff system, one with very fast and very slow changes together. Use it when `solve` needs tiny steps or fails. You must give the Jacobian.

### rosenbrock23Fd

**In plain words:** Does the same as `rosenbrock23`, but you do not give the Jacobian. The library estimates it. Use it when the Jacobian is hard to write.

### rosenbrock23FdWorkLen

**In plain words:** Tells you how big the work space must be for `rosenbrock23_fd`.

### rosenbrock23Step

**In plain words:** Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.

### rosenbrock23WorkLen

**In plain words:** Tells you how big the work space must be for `rosenbrock23` and `rosenbrock23_step`.

### solve

**In plain words:** Gives you the state of your system at a later time, when you know the rule of change and the start state. Use it as your first choice. It picks the step size by itself and keeps the error small.

### solveDense

**In plain words:** Gives you the state at the times that you choose, for example every second. Use it when you want a table of values, not only the last one.

### solveEvent

**In plain words:** Follows the system until your value `g` changes sign, for example until a ball hits the floor. It tells you when this happens and where the system is then.

### solveEventDir

**In plain words:** Does the same as `solve_event`, but it stops only for a crossing in the direction that you choose. Use it to catch only a ball that falls, not a ball that rises.

### solveFixed

**In plain words:** Follows the system with a number of equal steps that you choose. Use it when you need the same work and the same answer on every run.

### solveFixedRichardson

**In plain words:** Follows the system with fixed steps, and also tells you how large the error is. Use it when the step count is fixed and you still want an error estimate.

### solveIntegral

**In plain words:** Gives you the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use it for a total, for example the total amount that flowed.

### solveWith

**In plain words:** Does the same work as `solve`, and also shows you each accepted step while it runs. Use it when you want to record the path, or to stop early.

### step

**In plain words:** Makes one single step of a Runge-Kutta method. Use it when you write your own loop. It does not decide if the step is good.

### workLen

**In plain words:** Tells you how big the work space must be for `solve` and `solve_fixed`.

Not in this language: batchkernel, bdfobserve, daeobserve, errornormbatch, hermitebatch, radau5observe, radau5tableau

<!-- generated: end functions -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
