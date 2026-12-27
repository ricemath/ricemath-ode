// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.
// The functions only pass their arguments to the Java package.

package com.ricemath.ode.kotlin

import com.ricemath.ode.Ode as JavaOde
import com.ricemath.ode.OdeException as JavaOdeException

/** The error of a failed call. */
typealias OdeException = JavaOdeException
/** The Java type `Ode.Options`. */
typealias Options = JavaOde.Options
/** The Java type `Ode.OptionsFloat`. */
typealias OptionsFloat = JavaOde.OptionsFloat
/** The Java type `Ode.Stats`. */
typealias Stats = JavaOde.Stats
/** The Java type `Ode.Event`. */
typealias Event = JavaOde.Event
/** The Java type `Ode.EventFloat`. */
typealias EventFloat = JavaOde.EventFloat
/** The Java type `Ode.Accepted`. */
typealias Accepted = JavaOde.Accepted
/** The Java type `Ode.AcceptedFloat`. */
typealias AcceptedFloat = JavaOde.AcceptedFloat
/** The Java type `Ode.ErrorDetail`. */
typealias ErrorDetail = JavaOde.ErrorDetail
/** The Java type `Ode.Rhs`. */
typealias Rhs = JavaOde.Rhs
/** The Java type `Ode.RhsFloat`. */
typealias RhsFloat = JavaOde.RhsFloat
/** The Java type `Ode.Jac`. */
typealias Jac = JavaOde.Jac
/** The Java type `Ode.JacFloat`. */
typealias JacFloat = JavaOde.JacFloat
/** The Java type `Ode.Jacobian`. */
typealias Jacobian = JavaOde.Jacobian
/** The Java type `Ode.JacobianFloat`. */
typealias JacobianFloat = JavaOde.JacobianFloat
/** The Java type `Ode.EventFn`. */
typealias EventFn = JavaOde.EventFn
/** The Java type `Ode.EventFnFloat`. */
typealias EventFnFloat = JavaOde.EventFnFloat
/** The Java type `Ode.Observer`. */
typealias Observer = JavaOde.Observer
/** The Java type `Ode.ObserverFloat`. */
typealias ObserverFloat = JavaOde.ObserverFloat
/** The Java type `Ode.Residual`. */
typealias Residual = JavaOde.Residual
/** The Java type `Ode.DaeJacobian`. */
typealias DaeJacobian = JavaOde.DaeJacobian
/** The Java type `Ode.ResidualFloat`. */
typealias ResidualFloat = JavaOde.ResidualFloat
/** The Java type `Ode.DaeJacobianFloat`. */
typealias DaeJacobianFloat = JavaOde.DaeJacobianFloat

/** The method ID BS23. */
const val BS23: Int = 0
/** The method ID DOPRI5. */
const val DOPRI5: Int = 1
/** The method ID RKF45. */
const val RKF45: Int = 2
/** The method ID CASH_KARP. */
const val CASH_KARP: Int = 3
/** The method ID RK4. */
const val RK4: Int = 4
/** The method ID EULER. */
const val EULER: Int = 5
/** The method ID MIDPOINT. */
const val MIDPOINT: Int = 6
/** The method ID HEUN. */
const val HEUN: Int = 7
/** The method ID RALSTON. */
const val RALSTON: Int = 8
/** The method ID SSPRK3. */
const val SSPRK3: Int = 9
/** The method ID RK38. */
const val RK38: Int = 10

/**
 * Calls `Ode.defaultOptions` of the Java package.
 * C function: `rm_ode_default_options`.
 * @return the value that the Java method returns
 */
fun defaultOptions(): Options =
    JavaOde.defaultOptions()

/**
 * Calls `Ode.defaultOptionsFloat` of the Java package.
 * C function: `rm_ode_default_options_f32`.
 * @return the value that the Java method returns
 */
fun defaultOptionsFloat(): OptionsFloat =
    JavaOde.defaultOptionsFloat()

/**
 * Calls `Ode.validateOptions` of the Java package.
 * C function: `rm_ode_validate_options`.
 * @param options see the page of this package
 */
fun validateOptions(options: Options = defaultOptions()): Unit =
    JavaOde.validateOptions(options)

/**
 * Calls `Ode.validateOptions` of the Java package.
 * C function: `rm_ode_validate_options_f32`.
 * @param options see the page of this package
 */
fun validateOptions(options: OptionsFloat = defaultOptionsFloat()): Unit =
    JavaOde.validateOptions(options)

/**
 * Calls `Ode.methodStages` of the Java package.
 * C function: `rm_ode_method_stages`.
 * @param method see the page of this package
 * @return the value that the Java method returns
 */
fun methodStages(method: Int = DOPRI5): Long =
    JavaOde.methodStages(method)

/**
 * Calls `Ode.workLen` of the Java package.
 * C function: `rm_ode_work_len`.
 * @param stages see the page of this package
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun workLen(stages: Long, n: Long): Long =
    JavaOde.workLen(stages, n)

/**
 * Calls `Ode.rosenbrock23WorkLen` of the Java package.
 * C function: `rm_ode_rosenbrock23_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun rosenbrock23WorkLen(n: Long): Long =
    JavaOde.rosenbrock23WorkLen(n)

/**
 * Calls `Ode.errorNorm` of the Java package.
 * C function: `rm_ode_error_norm`.
 * @param err see the page of this package
 * @param y0 see the page of this package
 * @param y1 see the page of this package
 * @param n see the page of this package
 * @param atol see the page of this package
 * @param rtol see the page of this package
 * @return the value that the Java method returns
 */
fun errorNorm(err: DoubleArray, y0: DoubleArray, y1: DoubleArray, n: Long, atol: Double, rtol: Double): Double =
    JavaOde.errorNorm(err, y0, y1, n, atol, rtol)

/**
 * Calls `Ode.errorNorm` of the Java package.
 * C function: `rm_ode_error_norm_f32`.
 * @param err see the page of this package
 * @param y0 see the page of this package
 * @param y1 see the page of this package
 * @param n see the page of this package
 * @param atol see the page of this package
 * @param rtol see the page of this package
 * @return the value that the Java method returns
 */
fun errorNorm(err: FloatArray, y0: FloatArray, y1: FloatArray, n: Long, atol: Float, rtol: Float): Float =
    JavaOde.errorNorm(err, y0, y1, n, atol, rtol)

/**
 * Calls `Ode.hermite` of the Java package.
 * C function: `rm_ode_hermite`.
 * @param step see the page of this package
 * @param t see the page of this package
 * @param out see the page of this package
 */
fun hermite(step: Accepted, t: Double, out: DoubleArray): Unit =
    JavaOde.hermite(step, t, out)

/**
 * Calls `Ode.hermite` of the Java package.
 * C function: `rm_ode_hermite_f32`.
 * @param step see the page of this package
 * @param t see the page of this package
 * @param out see the page of this package
 */
fun hermite(step: AcceptedFloat, t: Float, out: FloatArray): Unit =
    JavaOde.hermite(step, t, out)

/**
 * Calls `Ode.luFactor` of the Java package.
 * C function: `rm_ode_lu_factor`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @param pivots see the page of this package
 */
fun luFactor(a: DoubleArray, n: Long, pivots: LongArray): Unit =
    JavaOde.luFactor(a, n, pivots)

/**
 * Calls `Ode.luSolve` of the Java package.
 * C function: `rm_ode_lu_solve`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @param pivots see the page of this package
 * @param b see the page of this package
 */
fun luSolve(a: DoubleArray, n: Long, pivots: LongArray, b: DoubleArray): Unit =
    JavaOde.luSolve(a, n, pivots, b)

/**
 * Calls `Ode.step` of the Java package.
 * C function: `rm_ode_step`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t see the page of this package
 * @param h see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param k see the page of this package
 * @param yNew see the page of this package
 * @param err see the page of this package
 */
fun step(method: Int = DOPRI5, f: Rhs, t: Double, h: Double, y: DoubleArray, n: Long = y.size.toLong(), k: DoubleArray, yNew: DoubleArray, err: DoubleArray): Unit =
    JavaOde.step(method, f, t, h, y, n, k, yNew, err)

/**
 * Calls `Ode.initialStep` of the Java package.
 * C function: `rm_ode_initial_step`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param f0 see the page of this package
 * @param n see the page of this package
 * @param q see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun initialStep(f: Rhs, t0: Double, t1: Double, y: DoubleArray, f0: DoubleArray, n: Long = y.size.toLong(), q: Int, options: Options = defaultOptions(), work: DoubleArray): Double =
    JavaOde.initialStep(f, t0, t1, y, f0, n, q, options, work)

/**
 * Calls `Ode.solve` of the Java package.
 * C function: `rm_ode_solve`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solve(method: Int = DOPRI5, f: Rhs, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray): Stats =
    JavaOde.solve(method, f, t0, t1, y, n, options, work)

/**
 * Calls `Ode.solveWith` of the Java package.
 * C function: `rm_ode_solve_with`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param observe see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveWith(method: Int = DOPRI5, f: Rhs, observe: Observer, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray): Stats =
    JavaOde.solveWith(method, f, observe, t0, t1, y, n, options, work)

/**
 * Calls `Ode.solveFixed` of the Java package.
 * C function: `rm_ode_solve_fixed`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param steps see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveFixed(method: Int = RK4, f: Rhs, t0: Double, t1: Double, steps: Int, y: DoubleArray, n: Long = y.size.toLong(), work: DoubleArray): Stats =
    JavaOde.solveFixed(method, f, t0, t1, steps, y, n, work)

/**
 * Calls `Ode.luFactor` of the Java package.
 * C function: `rm_ode_lu_factor_f32`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @param pivots see the page of this package
 */
fun luFactor(a: FloatArray, n: Long, pivots: LongArray): Unit =
    JavaOde.luFactor(a, n, pivots)

/**
 * Calls `Ode.luSolve` of the Java package.
 * C function: `rm_ode_lu_solve_f32`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @param pivots see the page of this package
 * @param b see the page of this package
 */
fun luSolve(a: FloatArray, n: Long, pivots: LongArray, b: FloatArray): Unit =
    JavaOde.luSolve(a, n, pivots, b)

/**
 * Calls `Ode.step` of the Java package.
 * C function: `rm_ode_step_f32`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t see the page of this package
 * @param h see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param k see the page of this package
 * @param yNew see the page of this package
 * @param err see the page of this package
 */
fun step(method: Int = DOPRI5, f: RhsFloat, t: Float, h: Float, y: FloatArray, n: Long = y.size.toLong(), k: FloatArray, yNew: FloatArray, err: FloatArray): Unit =
    JavaOde.step(method, f, t, h, y, n, k, yNew, err)

/**
 * Calls `Ode.initialStep` of the Java package.
 * C function: `rm_ode_initial_step_f32`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param f0 see the page of this package
 * @param n see the page of this package
 * @param q see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun initialStep(f: RhsFloat, t0: Float, t1: Float, y: FloatArray, f0: FloatArray, n: Long = y.size.toLong(), q: Int, options: OptionsFloat = defaultOptionsFloat(), work: FloatArray): Float =
    JavaOde.initialStep(f, t0, t1, y, f0, n, q, options, work)

/**
 * Calls `Ode.solve` of the Java package.
 * C function: `rm_ode_solve_f32`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solve(method: Int = DOPRI5, f: RhsFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray): Stats =
    JavaOde.solve(method, f, t0, t1, y, n, options, work)

/**
 * Calls `Ode.solveWith` of the Java package.
 * C function: `rm_ode_solve_with_f32`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param observe see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveWith(method: Int = DOPRI5, f: RhsFloat, observe: ObserverFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray): Stats =
    JavaOde.solveWith(method, f, observe, t0, t1, y, n, options, work)

/**
 * Calls `Ode.solveFixed` of the Java package.
 * C function: `rm_ode_solve_fixed_f32`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param steps see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveFixed(method: Int = RK4, f: RhsFloat, t0: Float, t1: Float, steps: Int, y: FloatArray, n: Long = y.size.toLong(), work: FloatArray): Stats =
    JavaOde.solveFixed(method, f, t0, t1, steps, y, n, work)

/**
 * Calls `Ode.solveDense` of the Java package.
 * C function: `rm_ode_solve_dense`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param tOut see the page of this package
 * @param yOut see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveDense(method: Int = DOPRI5, f: Rhs, t0: Double, y: DoubleArray, n: Long = y.size.toLong(), tOut: DoubleArray, yOut: DoubleArray, options: Options = defaultOptions(), work: DoubleArray): Stats =
    JavaOde.solveDense(method, f, t0, y, n, tOut, yOut, options, work)

/**
 * Calls `Ode.solveEvent` of the Java package.
 * C function: `rm_ode_solve_event`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param g see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveEvent(method: Int = DOPRI5, f: Rhs, g: EventFn, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray): Event =
    JavaOde.solveEvent(method, f, g, t0, t1, y, n, options, work)

/**
 * Calls `Ode.rosenbrock23Step` of the Java package.
 * C function: `rm_ode_rosenbrock23_step`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t see the page of this package
 * @param h see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param out see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 */
fun rosenbrock23Step(f: Rhs, jac: Jac, t: Double, h: Double, y: DoubleArray, n: Long = y.size.toLong(), out: DoubleArray, work: DoubleArray, pivots: LongArray): Unit =
    JavaOde.rosenbrock23Step(f, jac, t, h, y, n, out, work, pivots)

/**
 * Calls `Ode.rosenbrock23` of the Java package.
 * C function: `rm_ode_rosenbrock23`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun rosenbrock23(f: Rhs, jac: Jac, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.rosenbrock23(f, jac, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.solveDense` of the Java package.
 * C function: `rm_ode_solve_dense_f32`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param tOut see the page of this package
 * @param yOut see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveDense(method: Int = DOPRI5, f: RhsFloat, t0: Float, y: FloatArray, n: Long = y.size.toLong(), tOut: FloatArray, yOut: FloatArray, options: OptionsFloat = defaultOptionsFloat(), work: FloatArray): Stats =
    JavaOde.solveDense(method, f, t0, y, n, tOut, yOut, options, work)

/**
 * Calls `Ode.solveEvent` of the Java package.
 * C function: `rm_ode_solve_event_f32`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param g see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveEvent(method: Int = DOPRI5, f: RhsFloat, g: EventFnFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray): EventFloat =
    JavaOde.solveEvent(method, f, g, t0, t1, y, n, options, work)

/**
 * Calls `Ode.rosenbrock23Step` of the Java package.
 * C function: `rm_ode_rosenbrock23_step_f32`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t see the page of this package
 * @param h see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param out see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 */
fun rosenbrock23Step(f: RhsFloat, jac: JacFloat, t: Float, h: Float, y: FloatArray, n: Long = y.size.toLong(), out: FloatArray, work: FloatArray, pivots: LongArray): Unit =
    JavaOde.rosenbrock23Step(f, jac, t, h, y, n, out, work, pivots)

/**
 * Calls `Ode.rosenbrock23` of the Java package.
 * C function: `rm_ode_rosenbrock23_f32`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun rosenbrock23(f: RhsFloat, jac: JacFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.rosenbrock23(f, jac, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.solveIntegral` of the Java package.
 * C function: `rm_ode_solve_integral`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param integral see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveIntegral(method: Int = DOPRI5, f: Rhs, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), integral: DoubleArray, options: Options = defaultOptions(), work: DoubleArray): Stats =
    JavaOde.solveIntegral(method, f, t0, t1, y, n, integral, options, work)

/**
 * Calls `Ode.solveEventDir` of the Java package.
 * C function: `rm_ode_solve_event_dir`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param g see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param direction see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveEventDir(method: Int = DOPRI5, f: Rhs, g: EventFn, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), direction: Int, work: DoubleArray): Event =
    JavaOde.solveEventDir(method, f, g, t0, t1, y, n, options, direction, work)

/**
 * Calls `Ode.solveFixedRichardson` of the Java package.
 * C function: `rm_ode_solve_fixed_richardson`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param steps see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param err see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveFixedRichardson(method: Int = RK4, f: Rhs, t0: Double, t1: Double, steps: Int, y: DoubleArray, n: Long = y.size.toLong(), err: DoubleArray, work: DoubleArray): Stats =
    JavaOde.solveFixedRichardson(method, f, t0, t1, steps, y, n, err, work)

/**
 * Calls `Ode.solveIntegral` of the Java package.
 * C function: `rm_ode_solve_integral_f32`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param integral see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveIntegral(method: Int = DOPRI5, f: RhsFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), integral: FloatArray, options: OptionsFloat = defaultOptionsFloat(), work: FloatArray): Stats =
    JavaOde.solveIntegral(method, f, t0, t1, y, n, integral, options, work)

/**
 * Calls `Ode.solveEventDir` of the Java package.
 * C function: `rm_ode_solve_event_dir_f32`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param g see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param direction see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveEventDir(method: Int = DOPRI5, f: RhsFloat, g: EventFnFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), direction: Int, work: FloatArray): EventFloat =
    JavaOde.solveEventDir(method, f, g, t0, t1, y, n, options, direction, work)

/**
 * Calls `Ode.solveFixedRichardson` of the Java package.
 * C function: `rm_ode_solve_fixed_richardson_f32`.
 * @param method see the page of this package
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param steps see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param err see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun solveFixedRichardson(method: Int = RK4, f: RhsFloat, t0: Float, t1: Float, steps: Int, y: FloatArray, n: Long = y.size.toLong(), err: FloatArray, work: FloatArray): Stats =
    JavaOde.solveFixedRichardson(method, f, t0, t1, steps, y, n, err, work)

/**
 * Calls `Ode.richardsonWorkLen` of the Java package.
 * C function: `rm_ode_richardson_work_len`.
 * @param stages see the page of this package
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun richardsonWorkLen(stages: Long, n: Long): Long =
    JavaOde.richardsonWorkLen(stages, n)

/**
 * Calls `Ode.errorKind` of the Java package.
 * C function: `rm_ode_error_kind`.
 * @param code see the page of this package
 * @return the value that the Java method returns
 */
fun errorKind(code: Int): JavaOdeException.Kind =
    JavaOde.errorKind(code)

/**
 * Calls `Ode.errorKindName` of the Java package.
 * C function: `rm_ode_error_kind_name`.
 * @param code see the page of this package
 * @return the value that the Java method returns
 */
fun errorKindName(code: Int): String =
    JavaOde.errorKindName(code)

/**
 * Calls `Ode.version` of the Java package.
 * C function: `rm_ode_version`.
 * @return the value that the Java method returns
 */
fun version(): String =
    JavaOde.version()

/**
 * Calls `Ode.bandLen` of the Java package.
 * C function: `rm_ode_band_len`.
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @return the value that the Java method returns
 */
fun bandLen(n: Long, kl: Long, ku: Long): Long =
    JavaOde.bandLen(n, kl, ku)

/**
 * Calls `Ode.rosenbrock23FdWorkLen` of the Java package.
 * C function: `rm_ode_rosenbrock23_fd_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun rosenbrock23FdWorkLen(n: Long): Long =
    JavaOde.rosenbrock23FdWorkLen(n)

/**
 * Calls `Ode.bandLuFactor` of the Java package.
 * C function: `rm_ode_band_lu_factor`.
 * @param ab see the page of this package
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @param pivots see the page of this package
 */
fun bandLuFactor(ab: DoubleArray, n: Long, kl: Long, ku: Long, pivots: LongArray): Unit =
    JavaOde.bandLuFactor(ab, n, kl, ku, pivots)

/**
 * Calls `Ode.bandLuSolve` of the Java package.
 * C function: `rm_ode_band_lu_solve`.
 * @param ab see the page of this package
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @param pivots see the page of this package
 * @param b see the page of this package
 */
fun bandLuSolve(ab: DoubleArray, n: Long, kl: Long, ku: Long, pivots: LongArray, b: DoubleArray): Unit =
    JavaOde.bandLuSolve(ab, n, kl, ku, pivots, b)

/**
 * Calls `Ode.luDet` of the Java package.
 * C function: `rm_ode_lu_det`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun luDet(a: DoubleArray, n: Long, pivots: LongArray): Double =
    JavaOde.luDet(a, n, pivots)

/**
 * Calls `Ode.luSolveTranspose` of the Java package.
 * C function: `rm_ode_lu_solve_transpose`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @param pivots see the page of this package
 * @param b see the page of this package
 */
fun luSolveTranspose(a: DoubleArray, n: Long, pivots: LongArray, b: DoubleArray): Unit =
    JavaOde.luSolveTranspose(a, n, pivots, b)

/**
 * Calls `Ode.bandLuDet` of the Java package.
 * C function: `rm_ode_band_lu_det`.
 * @param ab see the page of this package
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun bandLuDet(ab: DoubleArray, n: Long, kl: Long, ku: Long, pivots: LongArray): Double =
    JavaOde.bandLuDet(ab, n, kl, ku, pivots)

/**
 * Calls `Ode.matrixNorm1` of the Java package.
 * C function: `rm_ode_matrix_norm1`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun matrixNorm1(a: DoubleArray, n: Long): Double =
    JavaOde.matrixNorm1(a, n)

/**
 * Calls `Ode.luRcond1` of the Java package.
 * C function: `rm_ode_lu_rcond1`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @param pivots see the page of this package
 * @param anorm see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun luRcond1(a: DoubleArray, n: Long, pivots: LongArray, anorm: Double, work: DoubleArray): Double =
    JavaOde.luRcond1(a, n, pivots, anorm, work)

/**
 * Calls `Ode.fdJacobian` of the Java package.
 * C function: `rm_ode_fd_jacobian`.
 * @param f see the page of this package
 * @param t see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param f0 see the page of this package
 * @param jy see the page of this package
 * @param jt see the page of this package
 * @param work see the page of this package
 */
fun fdJacobian(f: Rhs, t: Double, y: DoubleArray, n: Long = y.size.toLong(), f0: DoubleArray, jy: DoubleArray, jt: DoubleArray, work: DoubleArray): Unit =
    JavaOde.fdJacobian(f, t, y, n, f0, jy, jt, work)

/**
 * Calls `Ode.rosenbrock23Fd` of the Java package.
 * C function: `rm_ode_rosenbrock23_fd`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun rosenbrock23Fd(f: Rhs, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.rosenbrock23Fd(f, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.bandLenFloat` of the Java package.
 * C function: `rm_ode_band_len_f32`.
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @return the value that the Java method returns
 */
fun bandLenFloat(n: Long, kl: Long, ku: Long): Long =
    JavaOde.bandLenFloat(n, kl, ku)

/**
 * Calls `Ode.rosenbrock23FdWorkLenFloat` of the Java package.
 * C function: `rm_ode_rosenbrock23_fd_work_len_f32`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun rosenbrock23FdWorkLenFloat(n: Long): Long =
    JavaOde.rosenbrock23FdWorkLenFloat(n)

/**
 * Calls `Ode.bandLuFactor` of the Java package.
 * C function: `rm_ode_band_lu_factor_f32`.
 * @param ab see the page of this package
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @param pivots see the page of this package
 */
fun bandLuFactor(ab: FloatArray, n: Long, kl: Long, ku: Long, pivots: LongArray): Unit =
    JavaOde.bandLuFactor(ab, n, kl, ku, pivots)

/**
 * Calls `Ode.bandLuSolve` of the Java package.
 * C function: `rm_ode_band_lu_solve_f32`.
 * @param ab see the page of this package
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @param pivots see the page of this package
 * @param b see the page of this package
 */
fun bandLuSolve(ab: FloatArray, n: Long, kl: Long, ku: Long, pivots: LongArray, b: FloatArray): Unit =
    JavaOde.bandLuSolve(ab, n, kl, ku, pivots, b)

/**
 * Calls `Ode.luDet` of the Java package.
 * C function: `rm_ode_lu_det_f32`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun luDet(a: FloatArray, n: Long, pivots: LongArray): Float =
    JavaOde.luDet(a, n, pivots)

/**
 * Calls `Ode.luSolveTranspose` of the Java package.
 * C function: `rm_ode_lu_solve_transpose_f32`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @param pivots see the page of this package
 * @param b see the page of this package
 */
fun luSolveTranspose(a: FloatArray, n: Long, pivots: LongArray, b: FloatArray): Unit =
    JavaOde.luSolveTranspose(a, n, pivots, b)

/**
 * Calls `Ode.bandLuDet` of the Java package.
 * C function: `rm_ode_band_lu_det_f32`.
 * @param ab see the page of this package
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun bandLuDet(ab: FloatArray, n: Long, kl: Long, ku: Long, pivots: LongArray): Float =
    JavaOde.bandLuDet(ab, n, kl, ku, pivots)

/**
 * Calls `Ode.matrixNorm1` of the Java package.
 * C function: `rm_ode_matrix_norm1_f32`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun matrixNorm1(a: FloatArray, n: Long): Float =
    JavaOde.matrixNorm1(a, n)

/**
 * Calls `Ode.luRcond1` of the Java package.
 * C function: `rm_ode_lu_rcond1_f32`.
 * @param a see the page of this package
 * @param n see the page of this package
 * @param pivots see the page of this package
 * @param anorm see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun luRcond1(a: FloatArray, n: Long, pivots: LongArray, anorm: Float, work: FloatArray): Float =
    JavaOde.luRcond1(a, n, pivots, anorm, work)

/**
 * Calls `Ode.fdJacobian` of the Java package.
 * C function: `rm_ode_fd_jacobian_f32`.
 * @param f see the page of this package
 * @param t see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param f0 see the page of this package
 * @param jy see the page of this package
 * @param jt see the page of this package
 * @param work see the page of this package
 */
fun fdJacobian(f: RhsFloat, t: Float, y: FloatArray, n: Long = y.size.toLong(), f0: FloatArray, jy: FloatArray, jt: FloatArray, work: FloatArray): Unit =
    JavaOde.fdJacobian(f, t, y, n, f0, jy, jt, work)

/**
 * Calls `Ode.rosenbrock23Fd` of the Java package.
 * C function: `rm_ode_rosenbrock23_fd_f32`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun rosenbrock23Fd(f: RhsFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.rosenbrock23Fd(f, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.rosenbrock23WorkLenFloat` of the Java package.
 * C function: `rm_ode_rosenbrock23_work_len_f32`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun rosenbrock23WorkLenFloat(n: Long): Long =
    JavaOde.rosenbrock23WorkLenFloat(n)

/**
 * Calls `Ode.dop853WorkLen` of the Java package.
 * C function: `rm_ode_dop853_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun dop853WorkLen(n: Long): Long =
    JavaOde.dop853WorkLen(n)

/**
 * Calls `Ode.dop853Step` of the Java package.
 * C function: `rm_ode_dop853_step`.
 * @param f see the page of this package
 * @param t see the page of this package
 * @param h see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param k see the page of this package
 * @param yNew see the page of this package
 * @param err5 see the page of this package
 * @param err3 see the page of this package
 */
fun dop853Step(f: Rhs, t: Double, h: Double, y: DoubleArray, n: Long = y.size.toLong(), k: DoubleArray, yNew: DoubleArray, err5: DoubleArray, err3: DoubleArray): Unit =
    JavaOde.dop853Step(f, t, h, y, n, k, yNew, err5, err3)

/**
 * Calls `Ode.dop853ErrorNorm` of the Java package.
 * C function: `rm_ode_dop853_error_norm`.
 * @param err5 see the page of this package
 * @param err3 see the page of this package
 * @param y0 see the page of this package
 * @param y1 see the page of this package
 * @param n see the page of this package
 * @param atol see the page of this package
 * @param rtol see the page of this package
 * @return the value that the Java method returns
 */
fun dop853ErrorNorm(err5: DoubleArray, err3: DoubleArray, y0: DoubleArray, y1: DoubleArray, n: Long, atol: Double, rtol: Double): Double =
    JavaOde.dop853ErrorNorm(err5, err3, y0, y1, n, atol, rtol)

/**
 * Calls `Ode.dop853DensePrepare` of the Java package.
 * C function: `rm_ode_dop853_dense_prepare`.
 * @param f see the page of this package
 * @param t see the page of this package
 * @param h see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param yNew see the page of this package
 * @param k see the page of this package
 * @param rc see the page of this package
 */
fun dop853DensePrepare(f: Rhs, t: Double, h: Double, y: DoubleArray, n: Long = y.size.toLong(), yNew: DoubleArray, k: DoubleArray, rc: DoubleArray): Unit =
    JavaOde.dop853DensePrepare(f, t, h, y, n, yNew, k, rc)

/**
 * Calls `Ode.dop853DenseEval` of the Java package.
 * C function: `rm_ode_dop853_dense_eval`.
 * @param t0 see the page of this package
 * @param h see the page of this package
 * @param y0 see the page of this package
 * @param n see the page of this package
 * @param rc see the page of this package
 * @param t see the page of this package
 * @param out see the page of this package
 */
fun dop853DenseEval(t0: Double, h: Double, y0: DoubleArray, n: Long, rc: DoubleArray, t: Double, out: DoubleArray): Unit =
    JavaOde.dop853DenseEval(t0, h, y0, n, rc, t, out)

/**
 * Calls `Ode.dop853Solve` of the Java package.
 * C function: `rm_ode_dop853_solve`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun dop853Solve(f: Rhs, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray): Stats =
    JavaOde.dop853Solve(f, t0, t1, y, n, options, work)

/**
 * Calls `Ode.dop853SolveDense` of the Java package.
 * C function: `rm_ode_dop853_solve_dense`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param tOut see the page of this package
 * @param yOut see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun dop853SolveDense(f: Rhs, t0: Double, y: DoubleArray, n: Long = y.size.toLong(), tOut: DoubleArray, yOut: DoubleArray, options: Options = defaultOptions(), work: DoubleArray): Stats =
    JavaOde.dop853SolveDense(f, t0, y, n, tOut, yOut, options, work)

/**
 * Calls `Ode.dop853SolveEvent` of the Java package.
 * C function: `rm_ode_dop853_solve_event`.
 * @param f see the page of this package
 * @param g see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun dop853SolveEvent(f: Rhs, g: EventFn, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray): Event =
    JavaOde.dop853SolveEvent(f, g, t0, t1, y, n, options, work)

/**
 * Calls `Ode.dop853Step` of the Java package.
 * C function: `rm_ode_dop853_step_f32`.
 * @param f see the page of this package
 * @param t see the page of this package
 * @param h see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param k see the page of this package
 * @param yNew see the page of this package
 * @param err5 see the page of this package
 * @param err3 see the page of this package
 */
fun dop853Step(f: RhsFloat, t: Float, h: Float, y: FloatArray, n: Long = y.size.toLong(), k: FloatArray, yNew: FloatArray, err5: FloatArray, err3: FloatArray): Unit =
    JavaOde.dop853Step(f, t, h, y, n, k, yNew, err5, err3)

/**
 * Calls `Ode.dop853ErrorNorm` of the Java package.
 * C function: `rm_ode_dop853_error_norm_f32`.
 * @param err5 see the page of this package
 * @param err3 see the page of this package
 * @param y0 see the page of this package
 * @param y1 see the page of this package
 * @param n see the page of this package
 * @param atol see the page of this package
 * @param rtol see the page of this package
 * @return the value that the Java method returns
 */
fun dop853ErrorNorm(err5: FloatArray, err3: FloatArray, y0: FloatArray, y1: FloatArray, n: Long, atol: Float, rtol: Float): Float =
    JavaOde.dop853ErrorNorm(err5, err3, y0, y1, n, atol, rtol)

/**
 * Calls `Ode.dop853DensePrepare` of the Java package.
 * C function: `rm_ode_dop853_dense_prepare_f32`.
 * @param f see the page of this package
 * @param t see the page of this package
 * @param h see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param yNew see the page of this package
 * @param k see the page of this package
 * @param rc see the page of this package
 */
fun dop853DensePrepare(f: RhsFloat, t: Float, h: Float, y: FloatArray, n: Long = y.size.toLong(), yNew: FloatArray, k: FloatArray, rc: FloatArray): Unit =
    JavaOde.dop853DensePrepare(f, t, h, y, n, yNew, k, rc)

/**
 * Calls `Ode.dop853DenseEval` of the Java package.
 * C function: `rm_ode_dop853_dense_eval_f32`.
 * @param t0 see the page of this package
 * @param h see the page of this package
 * @param y0 see the page of this package
 * @param n see the page of this package
 * @param rc see the page of this package
 * @param t see the page of this package
 * @param out see the page of this package
 */
fun dop853DenseEval(t0: Float, h: Float, y0: FloatArray, n: Long, rc: FloatArray, t: Float, out: FloatArray): Unit =
    JavaOde.dop853DenseEval(t0, h, y0, n, rc, t, out)

/**
 * Calls `Ode.dop853Solve` of the Java package.
 * C function: `rm_ode_dop853_solve_f32`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun dop853Solve(f: RhsFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray): Stats =
    JavaOde.dop853Solve(f, t0, t1, y, n, options, work)

/**
 * Calls `Ode.dop853SolveDense` of the Java package.
 * C function: `rm_ode_dop853_solve_dense_f32`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param tOut see the page of this package
 * @param yOut see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun dop853SolveDense(f: RhsFloat, t0: Float, y: FloatArray, n: Long = y.size.toLong(), tOut: FloatArray, yOut: FloatArray, options: OptionsFloat = defaultOptionsFloat(), work: FloatArray): Stats =
    JavaOde.dop853SolveDense(f, t0, y, n, tOut, yOut, options, work)

/**
 * Calls `Ode.dop853SolveEvent` of the Java package.
 * C function: `rm_ode_dop853_solve_event_f32`.
 * @param f see the page of this package
 * @param g see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @return the value that the Java method returns
 */
fun dop853SolveEvent(f: RhsFloat, g: EventFnFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray): EventFloat =
    JavaOde.dop853SolveEvent(f, g, t0, t1, y, n, options, work)

/**
 * Calls `Ode.radau5WorkLen` of the Java package.
 * C function: `rm_ode_radau5_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun radau5WorkLen(n: Long): Long =
    JavaOde.radau5WorkLen(n)

/**
 * Calls `Ode.radau5FdWorkLen` of the Java package.
 * C function: `rm_ode_radau5_fd_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun radau5FdWorkLen(n: Long): Long =
    JavaOde.radau5FdWorkLen(n)

/**
 * Calls `Ode.bdfWorkLen` of the Java package.
 * C function: `rm_ode_bdf_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun bdfWorkLen(n: Long): Long =
    JavaOde.bdfWorkLen(n)

/**
 * Calls `Ode.bdfFdWorkLen` of the Java package.
 * C function: `rm_ode_bdf_fd_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun bdfFdWorkLen(n: Long): Long =
    JavaOde.bdfFdWorkLen(n)

/**
 * Calls `Ode.bdfBandWorkLen` of the Java package.
 * C function: `rm_ode_bdf_band_work_len`.
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @return the value that the Java method returns
 */
fun bdfBandWorkLen(n: Long, kl: Long, ku: Long): Long =
    JavaOde.bdfBandWorkLen(n, kl, ku)

/**
 * Calls `Ode.radau5Interp` of the Java package.
 * C function: `rm_ode_radau5_interp`.
 * @param theta see the page of this package
 * @param y0 see the page of this package
 * @param z see the page of this package
 * @param out see the page of this package
 */
fun radau5Interp(theta: Double, y0: DoubleArray, z: DoubleArray, out: DoubleArray): Unit =
    JavaOde.radau5Interp(theta, y0, z, out)

/**
 * Calls `Ode.bdfInterp` of the Java package.
 * C function: `rm_ode_bdf_interp`.
 * @param s see the page of this package
 * @param order see the page of this package
 * @param d see the page of this package
 * @param out see the page of this package
 */
fun bdfInterp(s: Double, order: Long, d: DoubleArray, out: DoubleArray): Unit =
    JavaOde.bdfInterp(s, order, d, out)

/**
 * Calls `Ode.radau5` of the Java package.
 * C function: `rm_ode_radau5`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun radau5(f: Rhs, jac: Jacobian, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.radau5(f, jac, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.radau5Fd` of the Java package.
 * C function: `rm_ode_radau5_fd`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun radau5Fd(f: Rhs, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.radau5Fd(f, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.radau5Mass` of the Java package.
 * C function: `rm_ode_radau5_mass`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param mass see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun radau5Mass(f: Rhs, jac: Jacobian, mass: DoubleArray, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.radau5Mass(f, jac, mass, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.radau5MassFd` of the Java package.
 * C function: `rm_ode_radau5_mass_fd`.
 * @param f see the page of this package
 * @param mass see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun radau5MassFd(f: Rhs, mass: DoubleArray, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.radau5MassFd(f, mass, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.bdf` of the Java package.
 * C function: `rm_ode_bdf`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun bdf(f: Rhs, jac: Jacobian, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.bdf(f, jac, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.bdfFd` of the Java package.
 * C function: `rm_ode_bdf_fd`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun bdfFd(f: Rhs, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.bdfFd(f, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.bdfBand` of the Java package.
 * C function: `rm_ode_bdf_band`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun bdfBand(f: Rhs, jac: Jacobian, kl: Long, ku: Long, t0: Double, t1: Double, y: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.bdfBand(f, jac, kl, ku, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.bdfFixed` of the Java package.
 * C function: `rm_ode_bdf_fixed`.
 * @param order see the page of this package
 * @param steps see the page of this package
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t0 see the page of this package
 * @param h see the page of this package
 * @param hist see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 */
fun bdfFixed(order: Long, steps: Int, f: Rhs, jac: Jacobian, t0: Double, h: Double, hist: DoubleArray, y: DoubleArray, n: Long = y.size.toLong(), work: DoubleArray, pivots: LongArray): Unit =
    JavaOde.bdfFixed(order, steps, f, jac, t0, h, hist, y, n, work, pivots)

/**
 * Calls `Ode.radau5WorkLenFloat` of the Java package.
 * C function: `rm_ode_radau5_work_len_f32`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun radau5WorkLenFloat(n: Long): Long =
    JavaOde.radau5WorkLenFloat(n)

/**
 * Calls `Ode.radau5FdWorkLenFloat` of the Java package.
 * C function: `rm_ode_radau5_fd_work_len_f32`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun radau5FdWorkLenFloat(n: Long): Long =
    JavaOde.radau5FdWorkLenFloat(n)

/**
 * Calls `Ode.bdfWorkLenFloat` of the Java package.
 * C function: `rm_ode_bdf_work_len_f32`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun bdfWorkLenFloat(n: Long): Long =
    JavaOde.bdfWorkLenFloat(n)

/**
 * Calls `Ode.bdfFdWorkLenFloat` of the Java package.
 * C function: `rm_ode_bdf_fd_work_len_f32`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun bdfFdWorkLenFloat(n: Long): Long =
    JavaOde.bdfFdWorkLenFloat(n)

/**
 * Calls `Ode.bdfBandWorkLenFloat` of the Java package.
 * C function: `rm_ode_bdf_band_work_len_f32`.
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @return the value that the Java method returns
 */
fun bdfBandWorkLenFloat(n: Long, kl: Long, ku: Long): Long =
    JavaOde.bdfBandWorkLenFloat(n, kl, ku)

/**
 * Calls `Ode.radau5Interp` of the Java package.
 * C function: `rm_ode_radau5_interp_f32`.
 * @param theta see the page of this package
 * @param y0 see the page of this package
 * @param z see the page of this package
 * @param out see the page of this package
 */
fun radau5Interp(theta: Float, y0: FloatArray, z: FloatArray, out: FloatArray): Unit =
    JavaOde.radau5Interp(theta, y0, z, out)

/**
 * Calls `Ode.bdfInterp` of the Java package.
 * C function: `rm_ode_bdf_interp_f32`.
 * @param s see the page of this package
 * @param order see the page of this package
 * @param d see the page of this package
 * @param out see the page of this package
 */
fun bdfInterp(s: Float, order: Long, d: FloatArray, out: FloatArray): Unit =
    JavaOde.bdfInterp(s, order, d, out)

/**
 * Calls `Ode.radau5` of the Java package.
 * C function: `rm_ode_radau5_f32`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun radau5(f: RhsFloat, jac: JacobianFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.radau5(f, jac, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.radau5Fd` of the Java package.
 * C function: `rm_ode_radau5_fd_f32`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun radau5Fd(f: RhsFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.radau5Fd(f, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.radau5Mass` of the Java package.
 * C function: `rm_ode_radau5_mass_f32`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param mass see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun radau5Mass(f: RhsFloat, jac: JacobianFloat, mass: FloatArray, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.radau5Mass(f, jac, mass, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.radau5MassFd` of the Java package.
 * C function: `rm_ode_radau5_mass_fd_f32`.
 * @param f see the page of this package
 * @param mass see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun radau5MassFd(f: RhsFloat, mass: FloatArray, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.radau5MassFd(f, mass, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.bdf` of the Java package.
 * C function: `rm_ode_bdf_f32`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun bdf(f: RhsFloat, jac: JacobianFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.bdf(f, jac, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.bdfFd` of the Java package.
 * C function: `rm_ode_bdf_fd_f32`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun bdfFd(f: RhsFloat, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.bdfFd(f, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.bdfBand` of the Java package.
 * C function: `rm_ode_bdf_band_f32`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun bdfBand(f: RhsFloat, jac: JacobianFloat, kl: Long, ku: Long, t0: Float, t1: Float, y: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.bdfBand(f, jac, kl, ku, t0, t1, y, n, options, work, pivots)

/**
 * Calls `Ode.bdfFixed` of the Java package.
 * C function: `rm_ode_bdf_fixed_f32`.
 * @param order see the page of this package
 * @param steps see the page of this package
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t0 see the page of this package
 * @param h see the page of this package
 * @param hist see the page of this package
 * @param y see the page of this package
 * @param n see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 */
fun bdfFixed(order: Long, steps: Int, f: RhsFloat, jac: JacobianFloat, t0: Float, h: Float, hist: FloatArray, y: FloatArray, n: Long = y.size.toLong(), work: FloatArray, pivots: LongArray): Unit =
    JavaOde.bdfFixed(order, steps, f, jac, t0, h, hist, y, n, work, pivots)

/**
 * Calls `Ode.daeWorkLen` of the Java package.
 * C function: `rm_ode_dae_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun daeWorkLen(n: Long): Long =
    JavaOde.daeWorkLen(n)

/**
 * Calls `Ode.daeFdWorkLen` of the Java package.
 * C function: `rm_ode_dae_fd_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun daeFdWorkLen(n: Long): Long =
    JavaOde.daeFdWorkLen(n)

/**
 * Calls `Ode.daeBandWorkLen` of the Java package.
 * C function: `rm_ode_dae_band_work_len`.
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @return the value that the Java method returns
 */
fun daeBandWorkLen(n: Long, kl: Long, ku: Long): Long =
    JavaOde.daeBandWorkLen(n, kl, ku)

/**
 * Calls `Ode.daeConsistentStartWorkLen` of the Java package.
 * C function: `rm_ode_dae_consistent_start_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun daeConsistentStartWorkLen(n: Long): Long =
    JavaOde.daeConsistentStartWorkLen(n)

/**
 * Calls `Ode.daeConsistentStartFdWorkLen` of the Java package.
 * C function: `rm_ode_dae_consistent_start_fd_work_len`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun daeConsistentStartFdWorkLen(n: Long): Long =
    JavaOde.daeConsistentStartFdWorkLen(n)

/**
 * Calls `Ode.dae` of the Java package.
 * C function: `rm_ode_dae`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun dae(f: Residual, jac: DaeJacobian, t0: Double, t1: Double, y: DoubleArray, yp: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.dae(f, jac, t0, t1, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeDifferential` of the Java package.
 * C function: `rm_ode_dae_differential`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param differential see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun daeDifferential(f: Residual, jac: DaeJacobian, differential: BooleanArray, t0: Double, t1: Double, y: DoubleArray, yp: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.daeDifferential(f, jac, differential, t0, t1, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeFd` of the Java package.
 * C function: `rm_ode_dae_fd`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun daeFd(f: Residual, t0: Double, t1: Double, y: DoubleArray, yp: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.daeFd(f, t0, t1, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeBand` of the Java package.
 * C function: `rm_ode_dae_band`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun daeBand(f: Residual, jac: DaeJacobian, kl: Long, ku: Long, t0: Double, t1: Double, y: DoubleArray, yp: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.daeBand(f, jac, kl, ku, t0, t1, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeConsistentStart` of the Java package.
 * C function: `rm_ode_dae_consistent_start`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param differential see the page of this package
 * @param t0 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun daeConsistentStart(f: Residual, jac: DaeJacobian, differential: BooleanArray, t0: Double, y: DoubleArray, yp: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.daeConsistentStart(f, jac, differential, t0, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeConsistentStartFd` of the Java package.
 * C function: `rm_ode_dae_consistent_start_fd`.
 * @param f see the page of this package
 * @param differential see the page of this package
 * @param t0 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun daeConsistentStartFd(f: Residual, differential: BooleanArray, t0: Double, y: DoubleArray, yp: DoubleArray, n: Long = y.size.toLong(), options: Options = defaultOptions(), work: DoubleArray, pivots: LongArray): Stats =
    JavaOde.daeConsistentStartFd(f, differential, t0, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeWorkLenFloat` of the Java package.
 * C function: `rm_ode_dae_work_len_f32`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun daeWorkLenFloat(n: Long): Long =
    JavaOde.daeWorkLenFloat(n)

/**
 * Calls `Ode.daeFdWorkLenFloat` of the Java package.
 * C function: `rm_ode_dae_fd_work_len_f32`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun daeFdWorkLenFloat(n: Long): Long =
    JavaOde.daeFdWorkLenFloat(n)

/**
 * Calls `Ode.daeBandWorkLenFloat` of the Java package.
 * C function: `rm_ode_dae_band_work_len_f32`.
 * @param n see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @return the value that the Java method returns
 */
fun daeBandWorkLenFloat(n: Long, kl: Long, ku: Long): Long =
    JavaOde.daeBandWorkLenFloat(n, kl, ku)

/**
 * Calls `Ode.daeConsistentStartWorkLenFloat` of the Java package.
 * C function: `rm_ode_dae_consistent_start_work_len_f32`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun daeConsistentStartWorkLenFloat(n: Long): Long =
    JavaOde.daeConsistentStartWorkLenFloat(n)

/**
 * Calls `Ode.daeConsistentStartFdWorkLenFloat` of the Java package.
 * C function: `rm_ode_dae_consistent_start_fd_work_len_f32`.
 * @param n see the page of this package
 * @return the value that the Java method returns
 */
fun daeConsistentStartFdWorkLenFloat(n: Long): Long =
    JavaOde.daeConsistentStartFdWorkLenFloat(n)

/**
 * Calls `Ode.dae` of the Java package.
 * C function: `rm_ode_dae_f32`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun dae(f: ResidualFloat, jac: DaeJacobianFloat, t0: Float, t1: Float, y: FloatArray, yp: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.dae(f, jac, t0, t1, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeDifferential` of the Java package.
 * C function: `rm_ode_dae_differential_f32`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param differential see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun daeDifferential(f: ResidualFloat, jac: DaeJacobianFloat, differential: BooleanArray, t0: Float, t1: Float, y: FloatArray, yp: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.daeDifferential(f, jac, differential, t0, t1, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeFd` of the Java package.
 * C function: `rm_ode_dae_fd_f32`.
 * @param f see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun daeFd(f: ResidualFloat, t0: Float, t1: Float, y: FloatArray, yp: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.daeFd(f, t0, t1, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeBand` of the Java package.
 * C function: `rm_ode_dae_band_f32`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param kl see the page of this package
 * @param ku see the page of this package
 * @param t0 see the page of this package
 * @param t1 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun daeBand(f: ResidualFloat, jac: DaeJacobianFloat, kl: Long, ku: Long, t0: Float, t1: Float, y: FloatArray, yp: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.daeBand(f, jac, kl, ku, t0, t1, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeConsistentStart` of the Java package.
 * C function: `rm_ode_dae_consistent_start_f32`.
 * @param f see the page of this package
 * @param jac see the page of this package
 * @param differential see the page of this package
 * @param t0 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun daeConsistentStart(f: ResidualFloat, jac: DaeJacobianFloat, differential: BooleanArray, t0: Float, y: FloatArray, yp: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.daeConsistentStart(f, jac, differential, t0, y, yp, n, options, work, pivots)

/**
 * Calls `Ode.daeConsistentStartFd` of the Java package.
 * C function: `rm_ode_dae_consistent_start_fd_f32`.
 * @param f see the page of this package
 * @param differential see the page of this package
 * @param t0 see the page of this package
 * @param y see the page of this package
 * @param yp see the page of this package
 * @param n see the page of this package
 * @param options see the page of this package
 * @param work see the page of this package
 * @param pivots see the page of this package
 * @return the value that the Java method returns
 */
fun daeConsistentStartFd(f: ResidualFloat, differential: BooleanArray, t0: Float, y: FloatArray, yp: FloatArray, n: Long = y.size.toLong(), options: OptionsFloat = defaultOptionsFloat(), work: FloatArray, pivots: LongArray): Stats =
    JavaOde.daeConsistentStartFd(f, differential, t0, y, yp, n, options, work, pivots)

