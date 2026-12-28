# RiceMath ODE for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-ode/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ode/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ode/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ode/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ode/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ode/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ode/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ode/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ode/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ode/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ode/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-ode/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ode/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ode/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ode/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ode/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ode/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ode/blob/main/vb/README.md)

Follow a system that changes with time. Supply its rate of change and its start state.
The library follows the state with adaptive or fixed steps. It also finds events,
integrates the state, solves stiff equations, and solves small linear systems.
The Swift package is a layer over the C library of this project. Its functions throw an error
when a call fails. It does the calculation in the C library.
It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
There is no registry package. Use a path dependency, as the install text shows.

## Install and run

Build the C library with cargo, then use the `swift/` folder as a path dependency.
Run these commands in a copy of this repository:

```sh
cargo build --release -p ricemath-ode-capi
swift build --package-path swift -Xlinker -L -Xlinker $PWD/target/release -Xlinker -rpath -Xlinker $PWD/target/release
```

In the `Package.swift` of your program, add the dependency and the product:

```sh
.package(path: "../ricemath-ode/swift")
.product(name: "RiceMathOde", package: "swift")
```

When you build your program, give the same `-Xlinker -L` and `-Xlinker -rpath` options with the
`target/release` folder. On macOS the library has the name `libricemath_ode_capi.dylib`.

## Example

Put this in `main.swift`. The value starts at 1 and decays at a rate equal to itself.
Time is in seconds. The state is a fraction of its start value. The second part shows an error.

```swift
import Foundation
import RiceMathOde

// The value starts at 1 and decays at a rate equal to itself.
let stages = try Ode.methodStages(method: .dopri5)
var work = [Double](repeating: 0, count: try Ode.workLen(stages: stages, n: 1))
var y = [1.0]
let stats = try Ode.solve(
    method: .dopri5,
    f: { _, state, rate in rate[0] = -state[0] },
    t0: 0, t1: 1, y: &y,
    options: try Ode.defaultOptions(), work: &work)
print(String(format: "y(1) = %.3f", y[0]))
print("accepted steps: \(stats.accepted > 0)")

// A bad option gives an error with a kind and the name of the field.
var options = try Ode.defaultOptions()
options.rtol = -1
do {
    try Ode.validateOptions(options: options)
} catch let error as OdeError {
    print("\(error.kind) \(error.field)")
}
```

Output:

```text
y(1) = 0.368
accepted steps: true
invalidInput rtol
```

## Read an error

Each call that can fail throws an `OdeError`. Its `kind` is a value of `OdeErrorKind`, for
example `invalidInput`. Its `field` is the name of the input at fault, `reason` is a text, and
`argument` is the place of the input at fault, counted from 0, when the library gives it.
The last two lines of the example catch an error and print its kind and field.
A status number is never a result of a solver.

## Values with a standard deviation

This library has no call that returns a value with a standard deviation and a note.
Each result is a plain number, an array, or a structure of counts.

## Functions

Each call is a static function of `Ode`. The inputs have the names of the C library in
lower camel case, and the arrays are Swift arrays. Give `method` as `OdeMethod`, for example
`.dopri5`. A callback gets the time and buffers; its output buffers start with zeros.
The calls with `Float` arrays have the same names as the calls with `Double` arrays, and take
`OdeOptionsFloat` for the options. When the two forms have the same inputs, the name of the
`Float` form ends in `Float`. You give your own `work` array; `workLen` tells its size.
There are no `bulk` or `batch` calls in the C headers.

<!-- generated: begin functions -->

| Function | Inputs | Result and forms |
| --- | --- | --- |
| `bandLen` | `n`, `kl`, `ku` | Int (count or text, no unit); double and float |
| `bandLuDet` | `ab`, `n`, `kl`, `ku`, `pivots` | number (unit of the state); double and float |
| `bandLuFactor` | `ab`, `n`, `kl`, `ku`, `pivots` | no value (arrays change); double and float |
| `bandLuSolve` | `ab`, `n`, `kl`, `ku`, `pivots`, `b` | no value (arrays change); double and float |
| `bdf` | `f`, `jac`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `bdfBand` | `f`, `jac`, `kl`, `ku`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `bdfBandWorkLen` | `n`, `kl`, `ku` | Int (count or text, no unit); double and float |
| `bdfFd` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `bdfFdWorkLen` | `n` | Int (count or text, no unit); double and float |
| `bdfFixed` | `order`, `steps`, `f`, `jac`, `t0` (time unit of the problem), `h` (time unit of the problem), `hist` (unit of the state), `y` (unit of the state), `work`, `pivots` | no value (arrays change); double and float |
| `bdfInterp` | `s` (time unit of the problem), `order`, `d`, `out` | no value (arrays change); double and float |
| `bdfWorkLen` | `n` | Int (count or text, no unit); double and float |
| `dae` | `f`, `jac`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `daeBand` | `f`, `jac`, `kl`, `ku`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `daeBandWorkLen` | `n`, `kl`, `ku` | Int (count or text, no unit); double and float |
| `daeConsistentStart` | `f`, `jac`, `t0` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `differential`, `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `daeConsistentStartFd` | `f`, `t0` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `differential`, `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `daeConsistentStartFdWorkLen` | `n` | Int (count or text, no unit); double and float |
| `daeConsistentStartWorkLen` | `n` | Int (count or text, no unit); double and float |
| `daeDifferential` | `f`, `jac`, `differential`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `daeFd` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `yp` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `daeFdWorkLen` | `n` | Int (count or text, no unit); double and float |
| `daeWorkLen` | `n` | Int (count or text, no unit); double and float |
| `defaultOptions` | none | OdeOptions (counts or values, see the type); double and float |
| `dop853DenseEval` | `t0` (time unit of the problem), `h` (time unit of the problem), `y0` (unit of the state), `rc`, `t` (time unit of the problem), `out` | no value (arrays change); double and float |
| `dop853DensePrepare` | `f`, `t` (time unit of the problem), `h` (time unit of the problem), `y` (unit of the state), `yNew`, `k`, `rc` | no value (arrays change); double and float |
| `dop853ErrorNorm` | `err5`, `err3`, `y0` (unit of the state), `y1` (unit of the state), `atol`, `rtol` | number (no unit); double and float |
| `dop853Solve` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work` | OdeStats (counts or values, see the type); double and float |
| `dop853SolveDense` | `f`, `t0` (time unit of the problem), `y` (unit of the state), `tOut` (time unit of the problem), `yOut` (unit of the state), `options`, `work` | OdeStats (counts or values, see the type); double and float |
| `dop853SolveEvent` | `f`, `g`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work` | OdeEvent (counts or values, see the type); double and float |
| `dop853Step` | `f`, `t` (time unit of the problem), `h` (time unit of the problem), `y` (unit of the state), `k`, `yNew`, `err5`, `err3` | no value (arrays change); double and float |
| `dop853WorkLen` | `n` | Int (count or text, no unit); one form |
| `errorKind` | `code` | Int32 (count or text, no unit); one form |
| `errorKindName` | `code` | String (count or text, no unit); one form |
| `errorNorm` | `err`, `y0` (unit of the state), `y1` (unit of the state), `atol`, `rtol` | number (no unit); double and float |
| `fdJacobian` | `f`, `t` (time unit of the problem), `y` (unit of the state), `f0` (unit of the state), `jy`, `jt`, `work` | no value (arrays change); double and float |
| `hermite` | `step`, `t` (time unit of the problem), `out` | no value (arrays change); double and float |
| `initialStep` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `f0` (unit of the state), `q`, `options`, `work` | number (unit of the state); double and float |
| `luDet` | `a`, `n`, `pivots` | number (unit of the state); double and float |
| `luFactor` | `a`, `n`, `pivots` | no value (arrays change); double and float |
| `luRcond1` | `a`, `n`, `pivots`, `anorm`, `work` | number (unit of the state); double and float |
| `luSolve` | `a`, `n`, `pivots`, `b` | no value (arrays change); double and float |
| `luSolveTranspose` | `a`, `n`, `pivots`, `b` | no value (arrays change); double and float |
| `matrixNorm1` | `a`, `n` | number (no unit); double and float |
| `methodStages` | `method` | Int (count or text, no unit); one form |
| `radau5` | `f`, `jac`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `radau5Fd` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `radau5FdWorkLen` | `n` | Int (count or text, no unit); double and float |
| `radau5Interp` | `theta` (time unit of the problem), `y0` (unit of the state), `z`, `out` | no value (arrays change); double and float |
| `radau5Mass` | `f`, `jac`, `mass`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `radau5MassFd` | `f`, `mass`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `radau5WorkLen` | `n` | Int (count or text, no unit); double and float |
| `richardsonWorkLen` | `stages`, `n` | Int (count or text, no unit); one form |
| `rosenbrock23` | `f`, `jac`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `rosenbrock23Fd` | `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work`, `pivots` | OdeStats (counts or values, see the type); double and float |
| `rosenbrock23FdWorkLen` | `n` | Int (count or text, no unit); double and float |
| `rosenbrock23Step` | `f`, `jac`, `t` (time unit of the problem), `h` (time unit of the problem), `y` (unit of the state), `out`, `work`, `pivots` | no value (arrays change); double and float |
| `rosenbrock23WorkLen` | `n` | Int (count or text, no unit); double and float |
| `solve` | `method`, `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work` | OdeStats (counts or values, see the type); double and float |
| `solveDense` | `method`, `f`, `t0` (time unit of the problem), `y` (unit of the state), `tOut` (time unit of the problem), `yOut` (unit of the state), `options`, `work` | OdeStats (counts or values, see the type); double and float |
| `solveEvent` | `method`, `f`, `g`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work` | OdeEvent (counts or values, see the type); double and float |
| `solveEventDir` | `method`, `f`, `g`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `direction`, `work` | OdeEvent (counts or values, see the type); double and float |
| `solveFixed` | `method`, `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `steps`, `y` (unit of the state), `work` | OdeStats (counts or values, see the type); double and float |
| `solveFixedRichardson` | `method`, `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `steps`, `y` (unit of the state), `err`, `work` | OdeStats (counts or values, see the type); double and float |
| `solveIntegral` | `method`, `f`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `integral`, `options`, `work` | OdeStats (counts or values, see the type); double and float |
| `solveWith` | `method`, `f`, `observe`, `t0` (time unit of the problem), `t1` (time unit of the problem), `y` (unit of the state), `options`, `work` | OdeStats (counts or values, see the type); double and float |
| `step` | `method`, `f`, `t` (time unit of the problem), `h` (time unit of the problem), `y` (unit of the state), `k`, `yNew`, `err` | no value (arrays change); double and float |
| `validateOptions` | `options` | no value (arrays change); double and float |
| `version` | none | String (count or text, no unit); one form |
| `workLen` | `stages`, `n` | Int (count or text, no unit); one form |

### Not in this package

| C function | Reason |
| --- | --- |
| `rm_ode_bdf_observe` | The observer form of this call has no wrapper in this package. |
| `rm_ode_bdf_observe_f32` | The observer form of this call has no wrapper in this package. |
| `rm_ode_dae_observe` | The observer form of this call has no wrapper in this package. |
| `rm_ode_dae_observe_f32` | The observer form of this call has no wrapper in this package. |
| `rm_ode_radau5_observe` | The observer form of this call has no wrapper in this package. |
| `rm_ode_radau5_observe_f32` | The observer form of this call has no wrapper in this package. |
| `rm_ode_radau5_tableau` | The tableau read of this call has no wrapper in this package. |
| `rm_ode_radau5_tableau_f32` | The tableau read of this call has no wrapper in this package. |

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

Release 0.1: the first release of the Swift package. It has a wrapper for each call of the C library, except the calls in the table "Not in this package". It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ode/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
