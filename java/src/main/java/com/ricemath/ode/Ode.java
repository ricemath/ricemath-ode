package com.ricemath.ode;

/** Ordinary differential equation solvers over the RiceMath C library.
 * Every call owns a confined arena. Arrays are copied in and updated on success.
 * Times and state values use the units selected by the caller.
 */
public final class Ode {
    private Ode() {}
    /** Method identifier for BS23.
     */
    public static final int BS23 = 0;
    /** Method identifier for DOPRI5.
     */
    public static final int DOPRI5 = 1;
    /** Method identifier for RKF45.
     */
    public static final int RKF45 = 2;
    /** Method identifier for CASH_KARP.
     */
    public static final int CASH_KARP = 3;
    /** Method identifier for RK4.
     */
    public static final int RK4 = 4;
    /** Method identifier for EULER.
     */
    public static final int EULER = 5;
    /** Method identifier for MIDPOINT.
     */
    public static final int MIDPOINT = 6;
    /** Method identifier for HEUN.
     */
    public static final int HEUN = 7;
    /** Method identifier for RALSTON.
     */
    public static final int RALSTON = 8;
    /** Method identifier for SSPRK3.
     */
    public static final int SSPRK3 = 9;
    /** Method identifier for RK38.
     */
    public static final int RK38 = 10;
    /** Value of the C rm_ode_options structure.
     * @param rtol the rtol value
     * @param atol the atol value
     * @param firstStep the firstStep value
     * @param maxStep the maxStep value
     * @param maxSteps the maxSteps value
     */
    public record Options(double rtol, double atol, double firstStep, double maxStep, int maxSteps) {}
    /** Value of the C rm_ode_options_f32 structure.
     * @param rtol the rtol value
     * @param atol the atol value
     * @param firstStep the firstStep value
     * @param maxStep the maxStep value
     * @param maxSteps the maxSteps value
     */
    public record OptionsFloat(float rtol, float atol, float firstStep, float maxStep, int maxSteps) {}
    /** Value of the C rm_ode_stats structure.
     * @param steps the steps value
     * @param accepted the accepted value
     * @param rejected the rejected value
     * @param evaluations the evaluations value
     * @param jacobians the jacobians value
     */
    public record Stats(int steps, int accepted, int rejected, int evaluations, int jacobians) {}
    /** Value of the C rm_ode_event structure.
     * @param t the t value
     * @param found the found value
     * @param stats the stats value
     */
    public record Event(double t, int found, Stats stats) {}
    /** Value of the C rm_ode_event_f32 structure.
     * @param t the t value
     * @param found the found value
     * @param stats the stats value
     */
    public record EventFloat(float t, int found, Stats stats) {}
    /** Value of the C rm_ode_accepted structure.
     * @param t0 the t0 value
     * @param t1 the t1 value
     * @param y0 the y0 value
     * @param y1 the y1 value
     * @param f0 the f0 value
     * @param f1 the f1 value
     * @param n the n value
     */
    public record Accepted(double t0, double t1, double[] y0, double[] y1, double[] f0, double[] f1, long n) {}
    /** Value of the C rm_ode_accepted_f32 structure.
     * @param t0 the t0 value
     * @param t1 the t1 value
     * @param y0 the y0 value
     * @param y1 the y1 value
     * @param f0 the f0 value
     * @param f1 the f1 value
     * @param n the n value
     */
    public record AcceptedFloat(float t0, float t1, float[] y0, float[] y1, float[] f0, float[] f1, long n) {}
    /** Value of the C rm_ode_error_detail structure.
     * @param code the code value
     * @param set the set value
     * @param expected the expected value
     * @param found the found value
     * @param index the index value
     * @param expectedValue the expectedValue value
     * @param foundValue the foundValue value
     * @param field the field value
     * @param reason the reason value
     */
    public record ErrorDetail(int code, int set, long expected, long found, long index, double expectedValue, double foundValue, String field, String reason) implements java.io.Serializable {}
    /** Callback for rm_ode_rhs. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface Rhs {
    /** Evaluates the callback.
     * @param t the t input or output
     * @param y the y input or output
     * @param dy the dy input or output
     */
        void apply(double t, double[] y, double[] dy);
    }
    /** Callback for rm_ode_rhs_f32. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface RhsFloat {
    /** Evaluates the callback.
     * @param t the t input or output
     * @param y the y input or output
     * @param dy the dy input or output
     */
        void apply(float t, float[] y, float[] dy);
    }
    /** Callback for rm_ode_jac. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface Jac {
    /** Evaluates the callback.
     * @param t the t input or output
     * @param y the y input or output
     * @param dfdy the dfdy input or output
     * @param dfdt the dfdt input or output
     */
        void apply(double t, double[] y, double[] dfdy, double[] dfdt);
    }
    /** Callback for rm_ode_jac_f32. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface JacFloat {
    /** Evaluates the callback.
     * @param t the t input or output
     * @param y the y input or output
     * @param dfdy the dfdy input or output
     * @param dfdt the dfdt input or output
     */
        void apply(float t, float[] y, float[] dfdy, float[] dfdt);
    }
    /** Callback for rm_ode_jacobian. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface Jacobian {
    /** Evaluates the callback.
     * @param t the t input or output
     * @param y the y input or output
     * @param dfdy the dfdy input or output
     */
        void apply(double t, double[] y, double[] dfdy);
    }
    /** Callback for rm_ode_jacobian_f32. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface JacobianFloat {
    /** Evaluates the callback.
     * @param t the t input or output
     * @param y the y input or output
     * @param dfdy the dfdy input or output
     */
        void apply(float t, float[] y, float[] dfdy);
    }
    /** Callback for rm_ode_event_fn. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface EventFn {
    /** Evaluates the callback.
     * @param t the t input or output
     * @param y the y input or output
     * @return the event value, or true to stop
     */
        double apply(double t, double[] y);
    }
    /** Callback for rm_ode_event_fn_f32. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface EventFnFloat {
    /** Evaluates the callback.
     * @param t the t input or output
     * @param y the y input or output
     * @return the event value, or true to stop
     */
        float apply(float t, float[] y);
    }
    /** Callback for rm_ode_observer. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface Observer {
    /** Evaluates the callback.
     * @param step the step input or output
     * @return the event value, or true to stop
     */
        boolean apply(Accepted step);
    }
    /** Callback for rm_ode_observer_f32. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface ObserverFloat {
    /** Evaluates the callback.
     * @param step the step input or output
     * @return the event value, or true to stop
     */
        boolean apply(AcceptedFloat step);
    }
    /** Calls rm_ode_default_options. See the user page for units and array dimensions.
     * @return the C result as a Java value
     */
    public static Options defaultOptions() {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.S_rm_ode_options);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_default_options", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P}, out, detail);
            c.check(status, detail);
            return Native.readOptions(out);
        }
    }
    /** Calls rm_ode_default_options_f32. See the user page for units and array dimensions.
     * @return the C result as a Java value
     */
    public static OptionsFloat defaultOptionsFloat() {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.S_rm_ode_options_f32);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_default_options_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P}, out, detail);
            c.check(status, detail);
            return Native.readOptionsFloat(out);
        }
    }
    /** Calls rm_ode_validate_options. See the user page for units and array dimensions.
     * @param options the options input or output
     */
    public static void validateOptions(Options options) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_validate_options", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P}, Native.pack(c, options), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_validate_options_f32. See the user page for units and array dimensions.
     * @param options the options input or output
     */
    public static void validateOptions(OptionsFloat options) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_validate_options_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P}, Native.pack(c, options), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_method_stages. See the user page for units and array dimensions.
     * @param method the method input or output
     * @return the C result as a Java value
     */
    public static long methodStages(int method) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_method_stages", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P}, method, out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_work_len. See the user page for units and array dimensions.
     * @param stages the stages input or output
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long workLen(long stages, long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.Z, Native.P, Native.P}, Native.sizeArg(stages), Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_rosenbrock23_work_len. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long rosenbrock23WorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_rosenbrock23_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_error_norm. See the user page for units and array dimensions.
     * @param err the err input or output
     * @param y0 the y0 input or output
     * @param y1 the y1 input or output
     * @param n the n input or output
     * @param atol the atol input or output
     * @param rtol the rtol input or output
     * @return the C result as a Java value
     */
    public static double errorNorm(double[] err, double[] y0, double[] y1, long n, double atol, double rtol) {
        try (var c = new Native.Call()) {
            Native.requireLength(err.length, n);
            Native.requireLength(y0.length, n);
            Native.requireLength(y1.length, n);
            var out = c.allocate(Native.D);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_error_norm", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.Z, Native.D, Native.D, Native.P, Native.P}, c.buffer(err), c.buffer(y0), c.buffer(y1), Native.sizeArg(n), atol, rtol, out, detail);
            c.check(status, detail);
            return out.get(Native.D, 0);
        }
    }
    /** Calls rm_ode_error_norm_f32. See the user page for units and array dimensions.
     * @param err the err input or output
     * @param y0 the y0 input or output
     * @param y1 the y1 input or output
     * @param n the n input or output
     * @param atol the atol input or output
     * @param rtol the rtol input or output
     * @return the C result as a Java value
     */
    public static float errorNorm(float[] err, float[] y0, float[] y1, long n, float atol, float rtol) {
        try (var c = new Native.Call()) {
            Native.requireLength(err.length, n);
            Native.requireLength(y0.length, n);
            Native.requireLength(y1.length, n);
            var out = c.allocate(Native.F);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_error_norm_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.Z, Native.F, Native.F, Native.P, Native.P}, c.buffer(err), c.buffer(y0), c.buffer(y1), Native.sizeArg(n), atol, rtol, out, detail);
            c.check(status, detail);
            return out.get(Native.F, 0);
        }
    }
    /** Calls rm_ode_hermite. See the user page for units and array dimensions.
     * @param step the step input or output
     * @param t the t input or output
     * @param out the out input or output
     */
    public static void hermite(Accepted step, double t, double[] out) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_hermite", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.D, Native.P, Native.Z, Native.P}, Native.pack(c, step), t, c.buffer(out), Native.sizeArg(out.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_hermite_f32. See the user page for units and array dimensions.
     * @param step the step input or output
     * @param t the t input or output
     * @param out the out input or output
     */
    public static void hermite(AcceptedFloat step, float t, float[] out) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_hermite_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.F, Native.P, Native.Z, Native.P}, Native.pack(c, step), t, c.buffer(out), Native.sizeArg(out.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_lu_factor. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @param pivots the pivots input or output
     */
    public static void luFactor(double[] a, long n, long[] pivots) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_lu_factor", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.Z, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), c.buffer(pivots), Native.sizeArg(pivots.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_lu_solve. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @param pivots the pivots input or output
     * @param b the b input or output
     */
    public static void luSolve(double[] a, long n, long[] pivots, double[] b) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_lu_solve", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), c.buffer(pivots), Native.sizeArg(pivots.length), c.buffer(b), Native.sizeArg(b.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_step. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t the t input or output
     * @param h the h input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param k the k input or output
     * @param yNew the yNew input or output
     * @param err the err input or output
     */
    public static void step(int method, Rhs f, double t, double h, double[] y, long n, double[] k, double[] yNew, double[] err) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yNew.length, n);
            Native.requireLength(err.length, n);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_step", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.P}, method, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t, h, c.buffer(y), Native.sizeArg(n), c.buffer(k), Native.sizeArg(k.length), c.buffer(yNew), c.buffer(err), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_initial_step. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param f0 the f0 input or output
     * @param n the n input or output
     * @param q the q input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static double initialStep(Rhs f, double t0, double t1, double[] y, double[] f0, long n, int q, Options options, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(f0.length, n);
            var out = c.allocate(Native.D);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_initial_step", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.D, Native.P, Native.P, Native.Z, Native.I, Native.P, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), c.buffer(f0), Native.sizeArg(n), q, Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return out.get(Native.D, 0);
        }
    }
    /** Calls rm_ode_solve. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solve(int method, Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_with. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param observe the observe input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solveWith(int method, Rhs f, Observer observe, double t0, double t1, double[] y, long n, Options options, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_with", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhs(f), c.callbackObserver(observe), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_fixed. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param steps the steps input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solveFixed(int method, Rhs f, double t0, double t1, int steps, double[] y, long n, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_fixed", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.D, Native.D, Native.I, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, t1, steps, c.buffer(y), Native.sizeArg(n), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_lu_factor_f32. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @param pivots the pivots input or output
     */
    public static void luFactor(float[] a, long n, long[] pivots) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_lu_factor_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.Z, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), c.buffer(pivots), Native.sizeArg(pivots.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_lu_solve_f32. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @param pivots the pivots input or output
     * @param b the b input or output
     */
    public static void luSolve(float[] a, long n, long[] pivots, float[] b) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_lu_solve_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), c.buffer(pivots), Native.sizeArg(pivots.length), c.buffer(b), Native.sizeArg(b.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_step_f32. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t the t input or output
     * @param h the h input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param k the k input or output
     * @param yNew the yNew input or output
     * @param err the err input or output
     */
    public static void step(int method, RhsFloat f, float t, float h, float[] y, long n, float[] k, float[] yNew, float[] err) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yNew.length, n);
            Native.requireLength(err.length, n);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_step_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.P}, method, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t, h, c.buffer(y), Native.sizeArg(n), c.buffer(k), Native.sizeArg(k.length), c.buffer(yNew), c.buffer(err), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_initial_step_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param f0 the f0 input or output
     * @param n the n input or output
     * @param q the q input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static float initialStep(RhsFloat f, float t0, float t1, float[] y, float[] f0, long n, int q, OptionsFloat options, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(f0.length, n);
            var out = c.allocate(Native.F);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_initial_step_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.F, Native.P, Native.P, Native.Z, Native.I, Native.P, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), c.buffer(f0), Native.sizeArg(n), q, Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return out.get(Native.F, 0);
        }
    }
    /** Calls rm_ode_solve_f32. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solve(int method, RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_with_f32. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param observe the observe input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solveWith(int method, RhsFloat f, ObserverFloat observe, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_with_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhsFloat(f), c.callbackObserverFloat(observe), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_fixed_f32. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param steps the steps input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solveFixed(int method, RhsFloat f, float t0, float t1, int steps, float[] y, long n, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_fixed_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.F, Native.F, Native.I, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, t1, steps, c.buffer(y), Native.sizeArg(n), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_dense. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param tOut the tOut input or output
     * @param yOut the yOut input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solveDense(int method, Rhs f, double t0, double[] y, long n, double[] tOut, double[] yOut, Options options, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_dense", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.D, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, c.buffer(y), Native.sizeArg(n), c.buffer(tOut), Native.sizeArg(tOut.length), c.buffer(yOut), Native.sizeArg(yOut.length), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_event. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param g the g input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Event solveEvent(int method, Rhs f, EventFn g, double t0, double t1, double[] y, long n, Options options, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_event);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_event", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhs(f), c.callbackEventFn(g), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readEvent(out);
        }
    }
    /** Calls rm_ode_rosenbrock23_step. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param t the t input or output
     * @param h the h input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param out the out input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     */
    public static void rosenbrock23Step(Rhs f, Jac jac, double t, double h, double[] y, long n, double[] out, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_rosenbrock23_step", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.callbackRhs(f), c.callbackJac(jac), java.lang.foreign.MemorySegment.NULL, t, h, c.buffer(y), Native.sizeArg(n), c.buffer(out), Native.sizeArg(out.length), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_rosenbrock23. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats rosenbrock23(Rhs f, Jac jac, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_rosenbrock23", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), c.callbackJac(jac), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_dense_f32. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param tOut the tOut input or output
     * @param yOut the yOut input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solveDense(int method, RhsFloat f, float t0, float[] y, long n, float[] tOut, float[] yOut, OptionsFloat options, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_dense_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.F, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, c.buffer(y), Native.sizeArg(n), c.buffer(tOut), Native.sizeArg(tOut.length), c.buffer(yOut), Native.sizeArg(yOut.length), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_event_f32. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param g the g input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static EventFloat solveEvent(int method, RhsFloat f, EventFnFloat g, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_event_f32);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_event_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhsFloat(f), c.callbackEventFnFloat(g), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readEventFloat(out);
        }
    }
    /** Calls rm_ode_rosenbrock23_step_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param t the t input or output
     * @param h the h input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param out the out input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     */
    public static void rosenbrock23Step(RhsFloat f, JacFloat jac, float t, float h, float[] y, long n, float[] out, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_rosenbrock23_step_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.callbackRhsFloat(f), c.callbackJacFloat(jac), java.lang.foreign.MemorySegment.NULL, t, h, c.buffer(y), Native.sizeArg(n), c.buffer(out), Native.sizeArg(out.length), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_rosenbrock23_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats rosenbrock23(RhsFloat f, JacFloat jac, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_rosenbrock23_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), c.callbackJacFloat(jac), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_integral. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param integral the integral input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solveIntegral(int method, Rhs f, double t0, double t1, double[] y, long n, double[] integral, Options options, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_integral", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), c.buffer(integral), Native.sizeArg(integral.length), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_event_dir. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param g the g input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param direction the direction input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Event solveEventDir(int method, Rhs f, EventFn g, double t0, double t1, double[] y, long n, Options options, int direction, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_event);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_event_dir", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.I, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhs(f), c.callbackEventFn(g), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), direction, c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readEvent(out);
        }
    }
    /** Calls rm_ode_solve_fixed_richardson. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param steps the steps input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param err the err input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solveFixedRichardson(int method, Rhs f, double t0, double t1, int steps, double[] y, long n, double[] err, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_fixed_richardson", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.D, Native.D, Native.I, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, t1, steps, c.buffer(y), Native.sizeArg(n), c.buffer(err), Native.sizeArg(err.length), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_integral_f32. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param integral the integral input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solveIntegral(int method, RhsFloat f, float t0, float t1, float[] y, long n, float[] integral, OptionsFloat options, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_integral_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), c.buffer(integral), Native.sizeArg(integral.length), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_solve_event_dir_f32. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param g the g input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param direction the direction input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static EventFloat solveEventDir(int method, RhsFloat f, EventFnFloat g, float t0, float t1, float[] y, long n, OptionsFloat options, int direction, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_event_f32);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_event_dir_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.I, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhsFloat(f), c.callbackEventFnFloat(g), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), direction, c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readEventFloat(out);
        }
    }
    /** Calls rm_ode_solve_fixed_richardson_f32. See the user page for units and array dimensions.
     * @param method the method input or output
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param steps the steps input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param err the err input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats solveFixedRichardson(int method, RhsFloat f, float t0, float t1, int steps, float[] y, long n, float[] err, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_solve_fixed_richardson_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I, Native.P, Native.P, Native.F, Native.F, Native.I, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, method, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, t1, steps, c.buffer(y), Native.sizeArg(n), c.buffer(err), Native.sizeArg(err.length), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_richardson_work_len. See the user page for units and array dimensions.
     * @param stages the stages input or output
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long richardsonWorkLen(long stages, long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_richardson_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.Z, Native.P, Native.P}, Native.sizeArg(stages), Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_error_kind. See the user page for units and array dimensions.
     * @param code the code input or output
     * @return the C error kind
     */
    public static OdeException.Kind errorKind(int code) {
        try (var c = new Native.Call()) {
            int status = (int)c.invoke("rm_ode_error_kind", Native.I, new java.lang.foreign.MemoryLayout[]{Native.I}, code);
            return OdeException.kindOf(status);
        }
    }
    /** Calls rm_ode_error_kind_name. See the user page for units and array dimensions.
     * @param code the code input or output
     * @return the C result as a Java value
     */
    // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
    @SuppressWarnings("restricted")
    public static String errorKindName(int code) {
        try (var c = new Native.Call()) {
            return ((java.lang.foreign.MemorySegment)c.invoke("rm_ode_error_kind_name", Native.P, new java.lang.foreign.MemoryLayout[]{Native.I}, code)).reinterpret(1024).getString(0);
        }
    }
    /** Calls rm_ode_version. See the user page for units and array dimensions.
     * @return the C result as a Java value
     */
    // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
    @SuppressWarnings("restricted")
    public static String version() {
        try (var c = new Native.Call()) {
            return ((java.lang.foreign.MemorySegment)c.invoke("rm_ode_version", Native.P, new java.lang.foreign.MemoryLayout[]{})).reinterpret(1024).getString(0);
        }
    }
    /** Calls rm_ode_band_len. See the user page for units and array dimensions.
     * @param n the n input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @return the C result as a Java value
     */
    public static long bandLen(long n, long kl, long ku) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_band_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.Z, Native.Z, Native.P, Native.P}, Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_rosenbrock23_fd_work_len. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long rosenbrock23FdWorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_rosenbrock23_fd_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_band_lu_factor. See the user page for units and array dimensions.
     * @param ab the ab input or output
     * @param n the n input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @param pivots the pivots input or output
     */
    public static void bandLuFactor(double[] ab, long n, long kl, long ku, long[] pivots) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_band_lu_factor", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.Z, Native.Z, Native.P, Native.Z, Native.P}, c.buffer(ab), Native.sizeArg(ab.length), Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), c.buffer(pivots), Native.sizeArg(pivots.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_band_lu_solve. See the user page for units and array dimensions.
     * @param ab the ab input or output
     * @param n the n input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @param pivots the pivots input or output
     * @param b the b input or output
     */
    public static void bandLuSolve(double[] ab, long n, long kl, long ku, long[] pivots, double[] b) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_band_lu_solve", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.Z, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.buffer(ab), Native.sizeArg(ab.length), Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), c.buffer(pivots), Native.sizeArg(pivots.length), c.buffer(b), Native.sizeArg(b.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_lu_det. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static double luDet(double[] a, long n, long[] pivots) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.D);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_lu_det", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return out.get(Native.D, 0);
        }
    }
    /** Calls rm_ode_lu_solve_transpose. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @param pivots the pivots input or output
     * @param b the b input or output
     */
    public static void luSolveTranspose(double[] a, long n, long[] pivots, double[] b) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_lu_solve_transpose", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), c.buffer(pivots), Native.sizeArg(pivots.length), c.buffer(b), Native.sizeArg(b.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_band_lu_det. See the user page for units and array dimensions.
     * @param ab the ab input or output
     * @param n the n input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static double bandLuDet(double[] ab, long n, long kl, long ku, long[] pivots) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.D);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_band_lu_det", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.Z, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.buffer(ab), Native.sizeArg(ab.length), Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return out.get(Native.D, 0);
        }
    }
    /** Calls rm_ode_matrix_norm1. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static double matrixNorm1(double[] a, long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.D);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_matrix_norm1", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return out.get(Native.D, 0);
        }
    }
    /** Calls rm_ode_lu_rcond1. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @param pivots the pivots input or output
     * @param anorm the anorm input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static double luRcond1(double[] a, long n, long[] pivots, double anorm, double[] work) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.D);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_lu_rcond1", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.Z, Native.D, Native.P, Native.Z, Native.P, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), c.buffer(pivots), Native.sizeArg(pivots.length), anorm, c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return out.get(Native.D, 0);
        }
    }
    /** Calls rm_ode_fd_jacobian. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t the t input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param f0 the f0 input or output
     * @param jy the jy input or output
     * @param jt the jt input or output
     * @param work the work input or output
     */
    public static void fdJacobian(Rhs f, double t, double[] y, long n, double[] f0, double[] jy, double[] jt, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_fd_jacobian", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t, c.buffer(y), Native.sizeArg(n), c.buffer(f0), Native.sizeArg(f0.length), c.buffer(jy), Native.sizeArg(jy.length), c.buffer(jt), Native.sizeArg(jt.length), c.buffer(work), Native.sizeArg(work.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_rosenbrock23_fd. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats rosenbrock23Fd(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_rosenbrock23_fd", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_band_len_f32. See the user page for units and array dimensions.
     * @param n the n input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @return the C result as a Java value
     */
    public static long bandLenFloat(long n, long kl, long ku) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_band_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.Z, Native.Z, Native.P, Native.P}, Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_rosenbrock23_fd_work_len_f32. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long rosenbrock23FdWorkLenFloat(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_rosenbrock23_fd_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_band_lu_factor_f32. See the user page for units and array dimensions.
     * @param ab the ab input or output
     * @param n the n input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @param pivots the pivots input or output
     */
    public static void bandLuFactor(float[] ab, long n, long kl, long ku, long[] pivots) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_band_lu_factor_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.Z, Native.Z, Native.P, Native.Z, Native.P}, c.buffer(ab), Native.sizeArg(ab.length), Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), c.buffer(pivots), Native.sizeArg(pivots.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_band_lu_solve_f32. See the user page for units and array dimensions.
     * @param ab the ab input or output
     * @param n the n input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @param pivots the pivots input or output
     * @param b the b input or output
     */
    public static void bandLuSolve(float[] ab, long n, long kl, long ku, long[] pivots, float[] b) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_band_lu_solve_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.Z, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.buffer(ab), Native.sizeArg(ab.length), Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), c.buffer(pivots), Native.sizeArg(pivots.length), c.buffer(b), Native.sizeArg(b.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_lu_det_f32. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static float luDet(float[] a, long n, long[] pivots) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.F);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_lu_det_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return out.get(Native.F, 0);
        }
    }
    /** Calls rm_ode_lu_solve_transpose_f32. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @param pivots the pivots input or output
     * @param b the b input or output
     */
    public static void luSolveTranspose(float[] a, long n, long[] pivots, float[] b) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_lu_solve_transpose_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), c.buffer(pivots), Native.sizeArg(pivots.length), c.buffer(b), Native.sizeArg(b.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_band_lu_det_f32. See the user page for units and array dimensions.
     * @param ab the ab input or output
     * @param n the n input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static float bandLuDet(float[] ab, long n, long kl, long ku, long[] pivots) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.F);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_band_lu_det_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.Z, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.buffer(ab), Native.sizeArg(ab.length), Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return out.get(Native.F, 0);
        }
    }
    /** Calls rm_ode_matrix_norm1_f32. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static float matrixNorm1(float[] a, long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.F);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_matrix_norm1_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return out.get(Native.F, 0);
        }
    }
    /** Calls rm_ode_lu_rcond1_f32. See the user page for units and array dimensions.
     * @param a the a input or output
     * @param n the n input or output
     * @param pivots the pivots input or output
     * @param anorm the anorm input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static float luRcond1(float[] a, long n, long[] pivots, float anorm, float[] work) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.F);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_lu_rcond1_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.Z, Native.Z, Native.P, Native.Z, Native.F, Native.P, Native.Z, Native.P, Native.P}, c.buffer(a), Native.sizeArg(a.length), Native.sizeArg(n), c.buffer(pivots), Native.sizeArg(pivots.length), anorm, c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return out.get(Native.F, 0);
        }
    }
    /** Calls rm_ode_fd_jacobian_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t the t input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param f0 the f0 input or output
     * @param jy the jy input or output
     * @param jt the jt input or output
     * @param work the work input or output
     */
    public static void fdJacobian(RhsFloat f, float t, float[] y, long n, float[] f0, float[] jy, float[] jt, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_fd_jacobian_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t, c.buffer(y), Native.sizeArg(n), c.buffer(f0), Native.sizeArg(f0.length), c.buffer(jy), Native.sizeArg(jy.length), c.buffer(jt), Native.sizeArg(jt.length), c.buffer(work), Native.sizeArg(work.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_rosenbrock23_fd_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats rosenbrock23Fd(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_rosenbrock23_fd_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_rosenbrock23_work_len_f32. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long rosenbrock23WorkLenFloat(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_rosenbrock23_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }

    /** Calls rm_ode_dop853_work_len. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long dop853WorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dop853_step. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t the t input or output
     * @param h the h input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param k the k input or output
     * @param yNew the yNew input or output
     * @param err5 the err5 input or output
     * @param err3 the err3 input or output
     */
    public static void dop853Step(Rhs f, double t, double h, double[] y, long n, double[] k, double[] yNew, double[] err5, double[] err3) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yNew.length, n);
            Native.requireLength(err5.length, n);
            Native.requireLength(err3.length, n);

            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_step", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.P, Native.P}, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t, h, c.buffer(y), Native.sizeArg(n), c.buffer(k), Native.sizeArg(k.length), c.buffer(yNew), c.buffer(err5), c.buffer(err3), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_dop853_error_norm. See the user page for units and array dimensions.
     * @param err5 the err5 input or output
     * @param err3 the err3 input or output
     * @param y0 the y0 input or output
     * @param y1 the y1 input or output
     * @param n the n input or output
     * @param atol the atol input or output
     * @param rtol the rtol input or output
     * @return the C result as a Java value
     */
    public static double dop853ErrorNorm(double[] err5, double[] err3, double[] y0, double[] y1, long n, double atol, double rtol) {
        try (var c = new Native.Call()) {
            Native.requireLength(err5.length, n);
            Native.requireLength(err3.length, n);
            Native.requireLength(y0.length, n);
            Native.requireLength(y1.length, n);
            var out = c.allocate(Native.D);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_error_norm", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.P, Native.Z, Native.D, Native.D, Native.P, Native.P}, c.buffer(err5), c.buffer(err3), c.buffer(y0), c.buffer(y1), Native.sizeArg(n), atol, rtol, out, detail);
            c.check(status, detail);
            return out.get(Native.D, 0);
        }
    }
    /** Calls rm_ode_dop853_dense_prepare. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t the t input or output
     * @param h the h input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param yNew the yNew input or output
     * @param k the k input or output
     * @param rc the rc input or output
     */
    public static void dop853DensePrepare(Rhs f, double t, double h, double[] y, long n, double[] yNew, double[] k, double[] rc) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yNew.length, n);

            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_dense_prepare", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t, h, c.buffer(y), Native.sizeArg(n), c.buffer(yNew), c.buffer(k), Native.sizeArg(k.length), c.buffer(rc), Native.sizeArg(rc.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_dop853_dense_eval. See the user page for units and array dimensions.
     * @param t0 the t0 input or output
     * @param h the h input or output
     * @param y0 the y0 input or output
     * @param n the n input or output
     * @param rc the rc input or output
     * @param t the t input or output
     * @param out the out input or output
     */
    public static void dop853DenseEval(double t0, double h, double[] y0, long n, double[] rc, double t, double[] out) {
        try (var c = new Native.Call()) {
            Native.requireLength(y0.length, n);

            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_dense_eval", Native.I, new java.lang.foreign.MemoryLayout[]{Native.D, Native.D, Native.P, Native.Z, Native.P, Native.Z, Native.D, Native.P, Native.Z, Native.P}, t0, h, c.buffer(y0), Native.sizeArg(n), c.buffer(rc), Native.sizeArg(rc.length), t, c.buffer(out), Native.sizeArg(out.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_dop853_solve. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats dop853Solve(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_solve", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dop853_solve_dense. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param tOut the tOut input or output
     * @param yOut the yOut input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats dop853SolveDense(Rhs f, double t0, double[] y, long n, double[] tOut, double[] yOut, Options options, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_solve_dense", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, c.buffer(y), Native.sizeArg(n), c.buffer(tOut), Native.sizeArg(tOut.length), c.buffer(yOut), Native.sizeArg(yOut.length), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dop853_solve_event. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param g the g input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Event dop853SolveEvent(Rhs f, EventFn g, double t0, double t1, double[] y, long n, Options options, double[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_event);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_solve_event", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), c.callbackEventFn(g), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readEvent(out);
        }
    }
    /** Calls rm_ode_dop853_step_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t the t input or output
     * @param h the h input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param k the k input or output
     * @param yNew the yNew input or output
     * @param err5 the err5 input or output
     * @param err3 the err3 input or output
     */
    public static void dop853Step(RhsFloat f, float t, float h, float[] y, long n, float[] k, float[] yNew, float[] err5, float[] err3) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yNew.length, n);
            Native.requireLength(err5.length, n);
            Native.requireLength(err3.length, n);

            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_step_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.P, Native.P}, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t, h, c.buffer(y), Native.sizeArg(n), c.buffer(k), Native.sizeArg(k.length), c.buffer(yNew), c.buffer(err5), c.buffer(err3), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_dop853_error_norm_f32. See the user page for units and array dimensions.
     * @param err5 the err5 input or output
     * @param err3 the err3 input or output
     * @param y0 the y0 input or output
     * @param y1 the y1 input or output
     * @param n the n input or output
     * @param atol the atol input or output
     * @param rtol the rtol input or output
     * @return the C result as a Java value
     */
    public static float dop853ErrorNorm(float[] err5, float[] err3, float[] y0, float[] y1, long n, float atol, float rtol) {
        try (var c = new Native.Call()) {
            Native.requireLength(err5.length, n);
            Native.requireLength(err3.length, n);
            Native.requireLength(y0.length, n);
            Native.requireLength(y1.length, n);
            var out = c.allocate(Native.F);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_error_norm_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.P, Native.Z, Native.F, Native.F, Native.P, Native.P}, c.buffer(err5), c.buffer(err3), c.buffer(y0), c.buffer(y1), Native.sizeArg(n), atol, rtol, out, detail);
            c.check(status, detail);
            return out.get(Native.F, 0);
        }
    }
    /** Calls rm_ode_dop853_dense_prepare_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t the t input or output
     * @param h the h input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param yNew the yNew input or output
     * @param k the k input or output
     * @param rc the rc input or output
     */
    public static void dop853DensePrepare(RhsFloat f, float t, float h, float[] y, long n, float[] yNew, float[] k, float[] rc) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yNew.length, n);

            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_dense_prepare_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P}, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t, h, c.buffer(y), Native.sizeArg(n), c.buffer(yNew), c.buffer(k), Native.sizeArg(k.length), c.buffer(rc), Native.sizeArg(rc.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_dop853_dense_eval_f32. See the user page for units and array dimensions.
     * @param t0 the t0 input or output
     * @param h the h input or output
     * @param y0 the y0 input or output
     * @param n the n input or output
     * @param rc the rc input or output
     * @param t the t input or output
     * @param out the out input or output
     */
    public static void dop853DenseEval(float t0, float h, float[] y0, long n, float[] rc, float t, float[] out) {
        try (var c = new Native.Call()) {
            Native.requireLength(y0.length, n);

            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_dense_eval_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.F, Native.F, Native.P, Native.Z, Native.P, Native.Z, Native.F, Native.P, Native.Z, Native.P}, t0, h, c.buffer(y0), Native.sizeArg(n), c.buffer(rc), Native.sizeArg(rc.length), t, c.buffer(out), Native.sizeArg(out.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_dop853_solve_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats dop853Solve(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_solve_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dop853_solve_dense_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param tOut the tOut input or output
     * @param yOut the yOut input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static Stats dop853SolveDense(RhsFloat f, float t0, float[] y, long n, float[] tOut, float[] yOut, OptionsFloat options, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_solve_dense_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, c.buffer(y), Native.sizeArg(n), c.buffer(tOut), Native.sizeArg(tOut.length), c.buffer(yOut), Native.sizeArg(yOut.length), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dop853_solve_event_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param g the g input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @return the C result as a Java value
     */
    public static EventFloat dop853SolveEvent(RhsFloat f, EventFnFloat g, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_event_f32);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dop853_solve_event_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), c.callbackEventFnFloat(g), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), out, detail);
            c.check(status, detail);
            return Native.readEventFloat(out);
        }
    }
    /** Calls rm_ode_radau5_work_len. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long radau5WorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_radau5_fd_work_len. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long radau5FdWorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_fd_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_bdf_work_len. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long bdfWorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_bdf_fd_work_len. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long bdfFdWorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_fd_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_bdf_band_work_len. See the user page for units and array dimensions.
     * @param n the n input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @return the C result as a Java value
     */
    public static long bdfBandWorkLen(long n, long kl, long ku) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_band_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.Z, Native.Z, Native.P, Native.P}, Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_radau5_interp. See the user page for units and array dimensions.
     * @param theta the theta input or output
     * @param y0 the y0 input or output
     * @param z the z input or output
     * @param out the out input or output
     */
    public static void radau5Interp(double theta, double[] y0, double[] z, double[] out) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_interp", Native.I, new java.lang.foreign.MemoryLayout[]{Native.D, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, theta, c.buffer(y0), Native.sizeArg(y0.length), c.buffer(z), Native.sizeArg(z.length), c.buffer(out), Native.sizeArg(out.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_bdf_interp. See the user page for units and array dimensions.
     * @param s the s input or output
     * @param order the order input or output
     * @param d the d input or output
     * @param out the out input or output
     */
    public static void bdfInterp(double s, long order, double[] d, double[] out) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_interp", Native.I, new java.lang.foreign.MemoryLayout[]{Native.D, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, s, Native.sizeArg(order), c.buffer(d), Native.sizeArg(d.length), c.buffer(out), Native.sizeArg(out.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_radau5. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats radau5(Rhs f, Jacobian jac, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), c.callbackJacobian(jac), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_radau5_fd. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats radau5Fd(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_fd", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_radau5_mass. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param mass the mass input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats radau5Mass(Rhs f, Jacobian jac, double[] mass, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_mass", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.Z, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), c.callbackJacobian(jac), c.buffer(mass), Native.sizeArg(mass.length), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_radau5_mass_fd. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param mass the mass input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats radau5MassFd(Rhs f, double[] mass, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_mass_fd", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.Z, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), c.buffer(mass), Native.sizeArg(mass.length), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_bdf. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats bdf(Rhs f, Jacobian jac, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), c.callbackJacobian(jac), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_bdf_fd. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats bdfFd(Rhs f, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_fd", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_bdf_band. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats bdfBand(Rhs f, Jacobian jac, long kl, long ku, double t0, double t1, double[] y, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_band", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.Z, Native.Z, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhs(f), c.callbackJacobian(jac), java.lang.foreign.MemorySegment.NULL, Native.sizeArg(kl), Native.sizeArg(ku), t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_bdf_fixed. See the user page for units and array dimensions.
     * @param order the order input or output
     * @param steps the steps input or output
     * @param f the f input or output
     * @param jac the jac input or output
     * @param t0 the t0 input or output
     * @param h the h input or output
     * @param hist the hist input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     */
    public static void bdfFixed(long order, int steps, Rhs f, Jacobian jac, double t0, double h, double[] hist, double[] y, long n, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_fixed", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.I, Native.P, Native.P, Native.P, Native.D, Native.D, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, Native.sizeArg(order), steps, c.callbackRhs(f), c.callbackJacobian(jac), java.lang.foreign.MemorySegment.NULL, t0, h, c.buffer(hist), Native.sizeArg(hist.length), c.buffer(y), Native.sizeArg(n), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_radau5_work_len_f32. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long radau5WorkLenFloat(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_radau5_fd_work_len_f32. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long radau5FdWorkLenFloat(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_fd_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_bdf_work_len_f32. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long bdfWorkLenFloat(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_bdf_fd_work_len_f32. See the user page for units and array dimensions.
     * @param n the n input or output
     * @return the C result as a Java value
     */
    public static long bdfFdWorkLenFloat(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_fd_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_bdf_band_work_len_f32. See the user page for units and array dimensions.
     * @param n the n input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @return the C result as a Java value
     */
    public static long bdfBandWorkLenFloat(long n, long kl, long ku) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_band_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.Z, Native.Z, Native.P, Native.P}, Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_radau5_interp_f32. See the user page for units and array dimensions.
     * @param theta the theta input or output
     * @param y0 the y0 input or output
     * @param z the z input or output
     * @param out the out input or output
     */
    public static void radau5Interp(float theta, float[] y0, float[] z, float[] out) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_interp_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.F, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, theta, c.buffer(y0), Native.sizeArg(y0.length), c.buffer(z), Native.sizeArg(z.length), c.buffer(out), Native.sizeArg(out.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_bdf_interp_f32. See the user page for units and array dimensions.
     * @param s the s input or output
     * @param order the order input or output
     * @param d the d input or output
     * @param out the out input or output
     */
    public static void bdfInterp(float s, long order, float[] d, float[] out) {
        try (var c = new Native.Call()) {
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_interp_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.F, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, s, Native.sizeArg(order), c.buffer(d), Native.sizeArg(d.length), c.buffer(out), Native.sizeArg(out.length), detail);
            c.check(status, detail);
        }
    }
    /** Calls rm_ode_radau5_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats radau5(RhsFloat f, JacobianFloat jac, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), c.callbackJacobianFloat(jac), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_radau5_fd_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats radau5Fd(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_fd_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_radau5_mass_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param mass the mass input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats radau5Mass(RhsFloat f, JacobianFloat jac, float[] mass, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_mass_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.Z, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), c.callbackJacobianFloat(jac), c.buffer(mass), Native.sizeArg(mass.length), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_radau5_mass_fd_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param mass the mass input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats radau5MassFd(RhsFloat f, float[] mass, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_radau5_mass_fd_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.Z, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), c.buffer(mass), Native.sizeArg(mass.length), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_bdf_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats bdf(RhsFloat f, JacobianFloat jac, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), c.callbackJacobianFloat(jac), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_bdf_fd_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats bdfFd(RhsFloat f, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_fd_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_bdf_band_f32. See the user page for units and array dimensions.
     * @param f the f input or output
     * @param jac the jac input or output
     * @param kl the kl input or output
     * @param ku the ku input or output
     * @param t0 the t0 input or output
     * @param t1 the t1 input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param options the options input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     * @return the C result as a Java value
     */
    public static Stats bdfBand(RhsFloat f, JacobianFloat jac, long kl, long ku, float t0, float t1, float[] y, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_band_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.Z, Native.Z, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackRhsFloat(f), c.callbackJacobianFloat(jac), java.lang.foreign.MemorySegment.NULL, Native.sizeArg(kl), Native.sizeArg(ku), t0, t1, c.buffer(y), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_bdf_fixed_f32. See the user page for units and array dimensions.
     * @param order the order input or output
     * @param steps the steps input or output
     * @param f the f input or output
     * @param jac the jac input or output
     * @param t0 the t0 input or output
     * @param h the h input or output
     * @param hist the hist input or output
     * @param y the y input or output
     * @param n the n input or output
     * @param work the work input or output
     * @param pivots the pivots input or output
     */
    public static void bdfFixed(long order, int steps, RhsFloat f, JacobianFloat jac, float t0, float h, float[] hist, float[] y, long n, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_bdf_fixed_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.I, Native.P, Native.P, Native.P, Native.F, Native.F, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.Z, Native.P}, Native.sizeArg(order), steps, c.callbackRhsFloat(f), c.callbackJacobianFloat(jac), java.lang.foreign.MemorySegment.NULL, t0, h, c.buffer(hist), Native.sizeArg(hist.length), c.buffer(y), Native.sizeArg(n), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), detail);
            c.check(status, detail);
        }
    }
    /** Callback for rm_ode_residual. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface Residual {
    /** Evaluates the residual F(t, y, y') into out.
     * @param t the time
     * @param y the state
     * @param yp the derivative
     * @param out the residual, one entry per variable
     */
        void apply(double t, double[] y, double[] yp, double[] out);
    }
    /** Callback for rm_ode_dae_jacobian. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface DaeJacobian {
    /** Evaluates dF/dy + c dF/dy' into out (row-major).
     * @param t the time
     * @param y the state
     * @param yp the derivative
     * @param c the scale of dF/dy'
     * @param out the matrix, row-major
     */
        void apply(double t, double[] y, double[] yp, double c, double[] out);
    }
    /** Callback for rm_ode_residual_f32. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface ResidualFloat {
    /** Evaluates the residual F(t, y, y') into out.
     * @param t the time
     * @param y the state
     * @param yp the derivative
     * @param out the residual, one entry per variable
     */
        void apply(float t, float[] y, float[] yp, float[] out);
    }
    /** Callback for rm_ode_dae_jacobian_f32. Arrays are Java copies; write every output entry.
     */
    @FunctionalInterface
    public interface DaeJacobianFloat {
    /** Evaluates dF/dy + c dF/dy' into out (row-major).
     * @param t the time
     * @param y the state
     * @param yp the derivative
     * @param c the scale of dF/dy'
     * @param out the matrix, row-major
     */
        void apply(float t, float[] y, float[] yp, float c, float[] out);
    }
    /** Calls rm_ode_dae_work_len. See the user page for units and array dimensions.
     * @param n the n size
     * @return the number of elements the work array needs
     */
    public static long daeWorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dae_fd_work_len. See the user page for units and array dimensions.
     * @param n the n size
     * @return the number of elements the work array needs
     */
    public static long daeFdWorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_fd_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dae_band_work_len. See the user page for units and array dimensions.
     * @param n the n size
     * @param kl the kl size
     * @param ku the ku size
     * @return the number of elements the work array needs
     */
    public static long daeBandWorkLen(long n, long kl, long ku) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_band_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.Z, Native.Z, Native.P, Native.P}, Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dae_consistent_start_work_len. See the user page for units and array dimensions.
     * @param n the n size
     * @return the number of elements the work array needs
     */
    public static long daeConsistentStartWorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_consistent_start_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dae_consistent_start_fd_work_len. See the user page for units and array dimensions.
     * @param n the n size
     * @return the number of elements the work array needs
     */
    public static long daeConsistentStartFdWorkLen(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_consistent_start_fd_work_len", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dae. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param jac the matrix dF/dy + c dF/dy'
     * @param t0 start time
     * @param t1 end time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats dae(Residual f, DaeJacobian jac, double t0, double t1, double[] y, double[] yp, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.D, Native.D, Native.P, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidual(f), c.callbackDaeJacobian(jac), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), c.buffer(yp), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_differential. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param jac the matrix dF/dy + c dF/dy'
     * @param differential one flag per variable, true when y' is differential
     * @param t0 start time
     * @param t1 end time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats daeDifferential(Residual f, DaeJacobian jac, boolean[] differential, double t0, double t1, double[] y, double[] yp, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_differential", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.P, Native.Z, Native.D, Native.D, Native.P, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidual(f), c.callbackDaeJacobian(jac), java.lang.foreign.MemorySegment.NULL, c.buffer(differential), Native.sizeArg(differential.length), t0, t1, c.buffer(y), c.buffer(yp), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_fd. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param t0 start time
     * @param t1 end time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats daeFd(Residual f, double t0, double t1, double[] y, double[] yp, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_fd", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.D, Native.P, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidual(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), c.buffer(yp), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_band. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param jac the matrix dF/dy + c dF/dy'
     * @param kl lower band width
     * @param ku upper band width
     * @param t0 start time
     * @param t1 end time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats daeBand(Residual f, DaeJacobian jac, long kl, long ku, double t0, double t1, double[] y, double[] yp, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            long bandSize = bandLen(n, kl, ku);
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_band", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.Z, Native.Z, Native.D, Native.D, Native.P, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidual(f), c.callbackDaeJacobian(jac, bandSize), java.lang.foreign.MemorySegment.NULL, Native.sizeArg(kl), Native.sizeArg(ku), t0, t1, c.buffer(y), c.buffer(yp), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_consistent_start. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param jac the matrix dF/dy + c dF/dy'
     * @param differential one flag per variable, true when y' is differential
     * @param t0 start time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats daeConsistentStart(Residual f, DaeJacobian jac, boolean[] differential, double t0, double[] y, double[] yp, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_consistent_start", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.D, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidual(f), c.callbackDaeJacobian(jac), java.lang.foreign.MemorySegment.NULL, t0, c.buffer(y), c.buffer(yp), Native.sizeArg(n), c.buffer(differential), Native.sizeArg(differential.length), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_consistent_start_fd. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param differential one flag per variable, true when y' is differential
     * @param t0 start time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats daeConsistentStartFd(Residual f, boolean[] differential, double t0, double[] y, double[] yp, long n, Options options, double[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_consistent_start_fd", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.D, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidual(f), java.lang.foreign.MemorySegment.NULL, t0, c.buffer(y), c.buffer(yp), Native.sizeArg(n), c.buffer(differential), Native.sizeArg(differential.length), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_work_len_f32. See the user page for units and array dimensions.
     * @param n the n size
     * @return the number of elements the work array needs
     */
    public static long daeWorkLenFloat(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dae_fd_work_len_f32. See the user page for units and array dimensions.
     * @param n the n size
     * @return the number of elements the work array needs
     */
    public static long daeFdWorkLenFloat(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_fd_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dae_band_work_len_f32. See the user page for units and array dimensions.
     * @param n the n size
     * @param kl the kl size
     * @param ku the ku size
     * @return the number of elements the work array needs
     */
    public static long daeBandWorkLenFloat(long n, long kl, long ku) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_band_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.Z, Native.Z, Native.P, Native.P}, Native.sizeArg(n), Native.sizeArg(kl), Native.sizeArg(ku), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dae_consistent_start_work_len_f32. See the user page for units and array dimensions.
     * @param n the n size
     * @return the number of elements the work array needs
     */
    public static long daeConsistentStartWorkLenFloat(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_consistent_start_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dae_consistent_start_fd_work_len_f32. See the user page for units and array dimensions.
     * @param n the n size
     * @return the number of elements the work array needs
     */
    public static long daeConsistentStartFdWorkLenFloat(long n) {
        try (var c = new Native.Call()) {
            var out = c.allocate(Native.Z);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_consistent_start_fd_work_len_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.Z, Native.P, Native.P}, Native.sizeArg(n), out, detail);
            c.check(status, detail);
            return Native.size(out, 0);
        }
    }
    /** Calls rm_ode_dae_f32. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param jac the matrix dF/dy + c dF/dy'
     * @param t0 start time
     * @param t1 end time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats dae(ResidualFloat f, DaeJacobianFloat jac, float t0, float t1, float[] y, float[] yp, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.F, Native.F, Native.P, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidualFloat(f), c.callbackDaeJacobianFloat(jac), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), c.buffer(yp), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_differential_f32. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param jac the matrix dF/dy + c dF/dy'
     * @param differential one flag per variable, true when y' is differential
     * @param t0 start time
     * @param t1 end time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats daeDifferential(ResidualFloat f, DaeJacobianFloat jac, boolean[] differential, float t0, float t1, float[] y, float[] yp, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_differential_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.P, Native.Z, Native.F, Native.F, Native.P, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidualFloat(f), c.callbackDaeJacobianFloat(jac), java.lang.foreign.MemorySegment.NULL, c.buffer(differential), Native.sizeArg(differential.length), t0, t1, c.buffer(y), c.buffer(yp), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_fd_f32. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param t0 start time
     * @param t1 end time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats daeFd(ResidualFloat f, float t0, float t1, float[] y, float[] yp, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_fd_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.F, Native.P, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidualFloat(f), java.lang.foreign.MemorySegment.NULL, t0, t1, c.buffer(y), c.buffer(yp), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_band_f32. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param jac the matrix dF/dy + c dF/dy'
     * @param kl lower band width
     * @param ku upper band width
     * @param t0 start time
     * @param t1 end time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats daeBand(ResidualFloat f, DaeJacobianFloat jac, long kl, long ku, float t0, float t1, float[] y, float[] yp, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            long bandSize = bandLenFloat(n, kl, ku);
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_band_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.Z, Native.Z, Native.F, Native.F, Native.P, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidualFloat(f), c.callbackDaeJacobianFloat(jac, bandSize), java.lang.foreign.MemorySegment.NULL, Native.sizeArg(kl), Native.sizeArg(ku), t0, t1, c.buffer(y), c.buffer(yp), Native.sizeArg(n), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_consistent_start_f32. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param jac the matrix dF/dy + c dF/dy'
     * @param differential one flag per variable, true when y' is differential
     * @param t0 start time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats daeConsistentStart(ResidualFloat f, DaeJacobianFloat jac, boolean[] differential, float t0, float[] y, float[] yp, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_consistent_start_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.P, Native.F, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidualFloat(f), c.callbackDaeJacobianFloat(jac), java.lang.foreign.MemorySegment.NULL, t0, c.buffer(y), c.buffer(yp), Native.sizeArg(n), c.buffer(differential), Native.sizeArg(differential.length), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
    /** Calls rm_ode_dae_consistent_start_fd_f32. See the user page for units and array dimensions.
     * @param f the residual F(t, y, y')
     * @param differential one flag per variable, true when y' is differential
     * @param t0 start time
     * @param y state, read and written
     * @param yp derivative, read and written
     * @param n number of variables
     * @param options solver options
     * @param work work array
     * @param pivots pivot array
     * @return the step counts of the run
     */
    public static Stats daeConsistentStartFd(ResidualFloat f, boolean[] differential, float t0, float[] y, float[] yp, long n, OptionsFloat options, float[] work, long[] pivots) {
        try (var c = new Native.Call()) {
            Native.requireLength(y.length, n);
            Native.requireLength(yp.length, n);
            var out = c.allocate(Native.S_rm_ode_stats);
            var detail = c.allocate(Native.S_rm_ode_error_detail);
            int status = (int)c.invoke("rm_ode_dae_consistent_start_fd_f32", Native.I, new java.lang.foreign.MemoryLayout[]{Native.P, Native.P, Native.F, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P, Native.Z, Native.P, Native.Z, Native.P, Native.P}, c.callbackResidualFloat(f), java.lang.foreign.MemorySegment.NULL, t0, c.buffer(y), c.buffer(yp), Native.sizeArg(n), c.buffer(differential), Native.sizeArg(differential.length), Native.pack(c, options), c.buffer(work), Native.sizeArg(work.length), c.buffer(pivots), Native.sizeArg(pivots.length), out, detail);
            c.check(status, detail);
            return Native.readStats(out);
        }
    }
}
