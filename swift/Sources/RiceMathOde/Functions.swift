// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_ode.h.

import CRiceMathOde

extension Ode {
    /// Calls the C function `rm_ode_default_options`.
    public static func defaultOptions() throws -> OdeOptions {
        var out_c = rm_ode_options()
        var detail = rm_ode_error_detail()
        let rc = rm_ode_default_options(&out_c, &detail)
        try odeCheck(rc, &detail)
        return OdeOptions(out_c)
    }

    /// Calls the C function `rm_ode_default_options_f32`.
    public static func defaultOptionsFloat() throws -> OdeOptionsFloat {
        var out_c = rm_ode_options_f32()
        var detail = rm_ode_error_detail()
        let rc = rm_ode_default_options_f32(&out_c, &detail)
        try odeCheck(rc, &detail)
        return OdeOptionsFloat(out_c)
    }

    /// Calls the C function `rm_ode_validate_options`.
    public static func validateOptions(options: OdeOptions) throws {
        var options_c = options.c
        var detail = rm_ode_error_detail()
        let rc = rm_ode_validate_options(&options_c, &detail)
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_validate_options_f32`.
    public static func validateOptions(options: OdeOptionsFloat) throws {
        var options_c = options.c
        var detail = rm_ode_error_detail()
        let rc = rm_ode_validate_options_f32(&options_c, &detail)
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_method_stages`.
    public static func methodStages(method: OdeMethod) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_method_stages(method.rawValue, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_work_len`.
    public static func workLen(stages: Int, n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_work_len(stages, n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_rosenbrock23_work_len`.
    public static func rosenbrock23WorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_rosenbrock23_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_error_norm`.
    public static func errorNorm(err: [Double], y0: [Double], y1: [Double], atol: Double, rtol: Double) throws -> Double {
        guard y0.count >= err.count else { throw OdeError.shortArray("y0") }
        guard y1.count >= err.count else { throw OdeError.shortArray("y1") }
        var out_c: Double = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = err.withUnsafeBufferPointer { err_p -> Int32 in
            y0.withUnsafeBufferPointer { y0_p -> Int32 in
                y1.withUnsafeBufferPointer { y1_p -> Int32 in
                    return rm_ode_error_norm(err_p.baseAddress, y0_p.baseAddress, y1_p.baseAddress, err_p.count, atol, rtol, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_error_norm_f32`.
    public static func errorNorm(err: [Float], y0: [Float], y1: [Float], atol: Float, rtol: Float) throws -> Float {
        guard y0.count >= err.count else { throw OdeError.shortArray("y0") }
        guard y1.count >= err.count else { throw OdeError.shortArray("y1") }
        var out_c: Float = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = err.withUnsafeBufferPointer { err_p -> Int32 in
            y0.withUnsafeBufferPointer { y0_p -> Int32 in
                y1.withUnsafeBufferPointer { y1_p -> Int32 in
                    return rm_ode_error_norm_f32(err_p.baseAddress, y0_p.baseAddress, y1_p.baseAddress, err_p.count, atol, rtol, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_hermite`.
    public static func hermite(step: OdeAccepted, t: Double, out: inout [Double]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = step.y0.withUnsafeBufferPointer { y0_s -> Int32 in
            step.y1.withUnsafeBufferPointer { y1_s -> Int32 in
                step.f0.withUnsafeBufferPointer { f0_s -> Int32 in
                    step.f1.withUnsafeBufferPointer { f1_s -> Int32 in
                        var step_c = rm_ode_accepted(t0: step.t0, t1: step.t1, y0: y0_s.baseAddress, y1: y1_s.baseAddress, f0: f0_s.baseAddress, f1: f1_s.baseAddress, n: step.y0.count)
                        return out.withUnsafeMutableBufferPointer { out_p -> Int32 in
                            return rm_ode_hermite(&step_c, t, out_p.baseAddress, out_p.count, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_hermite_f32`.
    public static func hermite(step: OdeAcceptedFloat, t: Float, out: inout [Float]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = step.y0.withUnsafeBufferPointer { y0_s -> Int32 in
            step.y1.withUnsafeBufferPointer { y1_s -> Int32 in
                step.f0.withUnsafeBufferPointer { f0_s -> Int32 in
                    step.f1.withUnsafeBufferPointer { f1_s -> Int32 in
                        var step_c = rm_ode_accepted_f32(t0: step.t0, t1: step.t1, y0: y0_s.baseAddress, y1: y1_s.baseAddress, f0: f0_s.baseAddress, f1: f1_s.baseAddress, n: step.y0.count)
                        return out.withUnsafeMutableBufferPointer { out_p -> Int32 in
                            return rm_ode_hermite_f32(&step_c, t, out_p.baseAddress, out_p.count, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_lu_factor`.
    public static func luFactor(a: inout [Double], n: Int, pivots: inout [Int]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeMutableBufferPointer { a_p -> Int32 in
            pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                return rm_ode_lu_factor(a_p.baseAddress, a_p.count, n, pivots_p.baseAddress, pivots_p.count, &detail)
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_lu_solve`.
    public static func luSolve(a: [Double], n: Int, pivots: [Int], b: inout [Double]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeBufferPointer { a_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                b.withUnsafeMutableBufferPointer { b_p -> Int32 in
                    return rm_ode_lu_solve(a_p.baseAddress, a_p.count, n, pivots_p.baseAddress, pivots_p.count, b_p.baseAddress, b_p.count, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_step`.
    public static func step(method: OdeMethod, f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t: Double, h: Double, y: [Double], k: inout [Double], yNew: inout [Double], err: inout [Double]) throws {
        guard yNew.count >= y.count else { throw OdeError.shortArray("y_new") }
        guard err.count >= y.count else { throw OdeError.shortArray("err") }
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            k.withUnsafeMutableBufferPointer { k_p -> Int32 in
                yNew.withUnsafeMutableBufferPointer { yNew_p -> Int32 in
                    err.withUnsafeMutableBufferPointer { err_p -> Int32 in
                        return rm_ode_step(method.rawValue, thunk_rhs, ctxPointer, t, h, y_p.baseAddress, y_p.count, k_p.baseAddress, k_p.count, yNew_p.baseAddress, err_p.baseAddress, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_initial_step`.
    public static func initialStep(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: [Double], f0: [Double], q: UInt32, options: OdeOptions, work: inout [Double]) throws -> Double {
        guard f0.count >= y.count else { throw OdeError.shortArray("f0") }
        var options_c = options.c
        var out_c: Double = 0
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            f0.withUnsafeBufferPointer { f0_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    return rm_ode_initial_step(thunk_rhs, ctxPointer, t0, t1, y_p.baseAddress, f0_p.baseAddress, y_p.count, q, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_solve`.
    public static func solve(method: OdeMethod, f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_solve(method.rawValue, thunk_rhs, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_with`.
    public static func solveWith(method: OdeMethod, f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, observe: @escaping (OdeAccepted) -> Bool, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        box.observer = observe
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_solve_with(method.rawValue, thunk_rhs, thunk_observer, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_fixed`.
    public static func solveFixed(method: OdeMethod, f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, steps: UInt32, y: inout [Double], work: inout [Double]) throws -> OdeStats {
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_solve_fixed(method.rawValue, thunk_rhs, ctxPointer, t0, t1, steps, y_p.baseAddress, y_p.count, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_lu_factor_f32`.
    public static func luFactor(a: inout [Float], n: Int, pivots: inout [Int]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeMutableBufferPointer { a_p -> Int32 in
            pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                return rm_ode_lu_factor_f32(a_p.baseAddress, a_p.count, n, pivots_p.baseAddress, pivots_p.count, &detail)
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_lu_solve_f32`.
    public static func luSolve(a: [Float], n: Int, pivots: [Int], b: inout [Float]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeBufferPointer { a_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                b.withUnsafeMutableBufferPointer { b_p -> Int32 in
                    return rm_ode_lu_solve_f32(a_p.baseAddress, a_p.count, n, pivots_p.baseAddress, pivots_p.count, b_p.baseAddress, b_p.count, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_step_f32`.
    public static func step(method: OdeMethod, f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t: Float, h: Float, y: [Float], k: inout [Float], yNew: inout [Float], err: inout [Float]) throws {
        guard yNew.count >= y.count else { throw OdeError.shortArray("y_new") }
        guard err.count >= y.count else { throw OdeError.shortArray("err") }
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            k.withUnsafeMutableBufferPointer { k_p -> Int32 in
                yNew.withUnsafeMutableBufferPointer { yNew_p -> Int32 in
                    err.withUnsafeMutableBufferPointer { err_p -> Int32 in
                        return rm_ode_step_f32(method.rawValue, thunk_rhsF32, ctxPointer, t, h, y_p.baseAddress, y_p.count, k_p.baseAddress, k_p.count, yNew_p.baseAddress, err_p.baseAddress, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_initial_step_f32`.
    public static func initialStep(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: [Float], f0: [Float], q: UInt32, options: OdeOptionsFloat, work: inout [Float]) throws -> Float {
        guard f0.count >= y.count else { throw OdeError.shortArray("f0") }
        var options_c = options.c
        var out_c: Float = 0
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            f0.withUnsafeBufferPointer { f0_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    return rm_ode_initial_step_f32(thunk_rhsF32, ctxPointer, t0, t1, y_p.baseAddress, f0_p.baseAddress, y_p.count, q, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_solve_f32`.
    public static func solve(method: OdeMethod, f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_solve_f32(method.rawValue, thunk_rhsF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_with_f32`.
    public static func solveWith(method: OdeMethod, f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, observe: @escaping (OdeAcceptedFloat) -> Bool, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        box.observerF32 = observe
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_solve_with_f32(method.rawValue, thunk_rhsF32, thunk_observerF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_fixed_f32`.
    public static func solveFixed(method: OdeMethod, f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, steps: UInt32, y: inout [Float], work: inout [Float]) throws -> OdeStats {
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_solve_fixed_f32(method.rawValue, thunk_rhsF32, ctxPointer, t0, t1, steps, y_p.baseAddress, y_p.count, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_dense`.
    public static func solveDense(method: OdeMethod, f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, y: inout [Double], tOut: [Double], yOut: inout [Double], options: OdeOptions, work: inout [Double]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            tOut.withUnsafeBufferPointer { tOut_p -> Int32 in
                yOut.withUnsafeMutableBufferPointer { yOut_p -> Int32 in
                    work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                        return rm_ode_solve_dense(method.rawValue, thunk_rhs, ctxPointer, t0, y_p.baseAddress, y_p.count, tOut_p.baseAddress, tOut_p.count, yOut_p.baseAddress, yOut_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_event`.
    public static func solveEvent(method: OdeMethod, f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, g: @escaping (Double, UnsafeBufferPointer<Double>) -> Double, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double]) throws -> OdeEvent {
        var options_c = options.c
        var out_c = rm_ode_event()
        let box = CallbackBox()
        box.rhs = f
        box.event_fn = g
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_solve_event(method.rawValue, thunk_rhs, thunk_event_fn, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeEvent(out_c)
    }

    /// Calls the C function `rm_ode_rosenbrock23_step`.
    public static func rosenbrock23Step(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t: Double, h: Double, y: [Double], out: inout [Double], work: inout [Double], pivots: inout [Int]) throws {
        let box = CallbackBox()
        box.rhs = f
        box.jac = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            out.withUnsafeMutableBufferPointer { out_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_rosenbrock23_step(thunk_rhs, thunk_jac, ctxPointer, t, h, y_p.baseAddress, y_p.count, out_p.baseAddress, out_p.count, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_rosenbrock23`.
    public static func rosenbrock23(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        box.jac = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_rosenbrock23(thunk_rhs, thunk_jac, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_dense_f32`.
    public static func solveDense(method: OdeMethod, f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, y: inout [Float], tOut: [Float], yOut: inout [Float], options: OdeOptionsFloat, work: inout [Float]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            tOut.withUnsafeBufferPointer { tOut_p -> Int32 in
                yOut.withUnsafeMutableBufferPointer { yOut_p -> Int32 in
                    work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                        return rm_ode_solve_dense_f32(method.rawValue, thunk_rhsF32, ctxPointer, t0, y_p.baseAddress, y_p.count, tOut_p.baseAddress, tOut_p.count, yOut_p.baseAddress, yOut_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_event_f32`.
    public static func solveEvent(method: OdeMethod, f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, g: @escaping (Float, UnsafeBufferPointer<Float>) -> Float, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float]) throws -> OdeEventFloat {
        var options_c = options.c
        var out_c = rm_ode_event_f32()
        let box = CallbackBox()
        box.rhsF32 = f
        box.event_fnF32 = g
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_solve_event_f32(method.rawValue, thunk_rhsF32, thunk_event_fnF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeEventFloat(out_c)
    }

    /// Calls the C function `rm_ode_rosenbrock23_step_f32`.
    public static func rosenbrock23Step(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t: Float, h: Float, y: [Float], out: inout [Float], work: inout [Float], pivots: inout [Int]) throws {
        let box = CallbackBox()
        box.rhsF32 = f
        box.jacF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            out.withUnsafeMutableBufferPointer { out_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_rosenbrock23_step_f32(thunk_rhsF32, thunk_jacF32, ctxPointer, t, h, y_p.baseAddress, y_p.count, out_p.baseAddress, out_p.count, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_rosenbrock23_f32`.
    public static func rosenbrock23(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        box.jacF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_rosenbrock23_f32(thunk_rhsF32, thunk_jacF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_integral`.
    public static func solveIntegral(method: OdeMethod, f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], integral: inout [Double], options: OdeOptions, work: inout [Double]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            integral.withUnsafeMutableBufferPointer { integral_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    return rm_ode_solve_integral(method.rawValue, thunk_rhs, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, integral_p.baseAddress, integral_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_event_dir`.
    public static func solveEventDir(method: OdeMethod, f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, g: @escaping (Double, UnsafeBufferPointer<Double>) -> Double, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, direction: Int32, work: inout [Double]) throws -> OdeEvent {
        var options_c = options.c
        var out_c = rm_ode_event()
        let box = CallbackBox()
        box.rhs = f
        box.event_fn = g
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_solve_event_dir(method.rawValue, thunk_rhs, thunk_event_fn, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, direction, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeEvent(out_c)
    }

    /// Calls the C function `rm_ode_solve_fixed_richardson`.
    public static func solveFixedRichardson(method: OdeMethod, f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, steps: UInt32, y: inout [Double], err: inout [Double], work: inout [Double]) throws -> OdeStats {
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            err.withUnsafeMutableBufferPointer { err_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    return rm_ode_solve_fixed_richardson(method.rawValue, thunk_rhs, ctxPointer, t0, t1, steps, y_p.baseAddress, y_p.count, err_p.baseAddress, err_p.count, work_p.baseAddress, work_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_integral_f32`.
    public static func solveIntegral(method: OdeMethod, f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], integral: inout [Float], options: OdeOptionsFloat, work: inout [Float]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            integral.withUnsafeMutableBufferPointer { integral_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    return rm_ode_solve_integral_f32(method.rawValue, thunk_rhsF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, integral_p.baseAddress, integral_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_solve_event_dir_f32`.
    public static func solveEventDir(method: OdeMethod, f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, g: @escaping (Float, UnsafeBufferPointer<Float>) -> Float, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, direction: Int32, work: inout [Float]) throws -> OdeEventFloat {
        var options_c = options.c
        var out_c = rm_ode_event_f32()
        let box = CallbackBox()
        box.rhsF32 = f
        box.event_fnF32 = g
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_solve_event_dir_f32(method.rawValue, thunk_rhsF32, thunk_event_fnF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, direction, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeEventFloat(out_c)
    }

    /// Calls the C function `rm_ode_solve_fixed_richardson_f32`.
    public static func solveFixedRichardson(method: OdeMethod, f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, steps: UInt32, y: inout [Float], err: inout [Float], work: inout [Float]) throws -> OdeStats {
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            err.withUnsafeMutableBufferPointer { err_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    return rm_ode_solve_fixed_richardson_f32(method.rawValue, thunk_rhsF32, ctxPointer, t0, t1, steps, y_p.baseAddress, y_p.count, err_p.baseAddress, err_p.count, work_p.baseAddress, work_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dop853_work_len`.
    public static func dop853WorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dop853_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dop853_step`.
    public static func dop853Step(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t: Double, h: Double, y: [Double], k: inout [Double], yNew: inout [Double], err5: inout [Double], err3: inout [Double]) throws {
        guard yNew.count >= y.count else { throw OdeError.shortArray("y_new") }
        guard err5.count >= y.count else { throw OdeError.shortArray("err5") }
        guard err3.count >= y.count else { throw OdeError.shortArray("err3") }
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            k.withUnsafeMutableBufferPointer { k_p -> Int32 in
                yNew.withUnsafeMutableBufferPointer { yNew_p -> Int32 in
                    err5.withUnsafeMutableBufferPointer { err5_p -> Int32 in
                        err3.withUnsafeMutableBufferPointer { err3_p -> Int32 in
                            return rm_ode_dop853_step(thunk_rhs, ctxPointer, t, h, y_p.baseAddress, y_p.count, k_p.baseAddress, k_p.count, yNew_p.baseAddress, err5_p.baseAddress, err3_p.baseAddress, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_dop853_error_norm`.
    public static func dop853ErrorNorm(err5: [Double], err3: [Double], y0: [Double], y1: [Double], atol: Double, rtol: Double) throws -> Double {
        guard err3.count >= err5.count else { throw OdeError.shortArray("err3") }
        guard y0.count >= err5.count else { throw OdeError.shortArray("y0") }
        guard y1.count >= err5.count else { throw OdeError.shortArray("y1") }
        var out_c: Double = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = err5.withUnsafeBufferPointer { err5_p -> Int32 in
            err3.withUnsafeBufferPointer { err3_p -> Int32 in
                y0.withUnsafeBufferPointer { y0_p -> Int32 in
                    y1.withUnsafeBufferPointer { y1_p -> Int32 in
                        return rm_ode_dop853_error_norm(err5_p.baseAddress, err3_p.baseAddress, y0_p.baseAddress, y1_p.baseAddress, err5_p.count, atol, rtol, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dop853_dense_prepare`.
    public static func dop853DensePrepare(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t: Double, h: Double, y: [Double], yNew: [Double], k: inout [Double], rc: inout [Double]) throws {
        guard yNew.count >= y.count else { throw OdeError.shortArray("y_new") }
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            yNew.withUnsafeBufferPointer { yNew_p -> Int32 in
                k.withUnsafeMutableBufferPointer { k_p -> Int32 in
                    rc.withUnsafeMutableBufferPointer { rc_p -> Int32 in
                        return rm_ode_dop853_dense_prepare(thunk_rhs, ctxPointer, t, h, y_p.baseAddress, y_p.count, yNew_p.baseAddress, k_p.baseAddress, k_p.count, rc_p.baseAddress, rc_p.count, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_dop853_dense_eval`.
    public static func dop853DenseEval(t0: Double, h: Double, y0: [Double], rc: [Double], t: Double, out: inout [Double]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = y0.withUnsafeBufferPointer { y0_p -> Int32 in
            rc.withUnsafeBufferPointer { rc_p -> Int32 in
                out.withUnsafeMutableBufferPointer { out_p -> Int32 in
                    return rm_ode_dop853_dense_eval(t0, h, y0_p.baseAddress, y0_p.count, rc_p.baseAddress, rc_p.count, t, out_p.baseAddress, out_p.count, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_dop853_solve`.
    public static func dop853Solve(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_dop853_solve(thunk_rhs, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dop853_solve_dense`.
    public static func dop853SolveDense(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, y: inout [Double], tOut: [Double], yOut: inout [Double], options: OdeOptions, work: inout [Double]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            tOut.withUnsafeBufferPointer { tOut_p -> Int32 in
                yOut.withUnsafeMutableBufferPointer { yOut_p -> Int32 in
                    work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                        return rm_ode_dop853_solve_dense(thunk_rhs, ctxPointer, t0, y_p.baseAddress, y_p.count, tOut_p.baseAddress, tOut_p.count, yOut_p.baseAddress, yOut_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dop853_solve_event`.
    public static func dop853SolveEvent(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, g: @escaping (Double, UnsafeBufferPointer<Double>) -> Double, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double]) throws -> OdeEvent {
        var options_c = options.c
        var out_c = rm_ode_event()
        let box = CallbackBox()
        box.rhs = f
        box.event_fn = g
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_dop853_solve_event(thunk_rhs, thunk_event_fn, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeEvent(out_c)
    }

    /// Calls the C function `rm_ode_dop853_step_f32`.
    public static func dop853Step(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t: Float, h: Float, y: [Float], k: inout [Float], yNew: inout [Float], err5: inout [Float], err3: inout [Float]) throws {
        guard yNew.count >= y.count else { throw OdeError.shortArray("y_new") }
        guard err5.count >= y.count else { throw OdeError.shortArray("err5") }
        guard err3.count >= y.count else { throw OdeError.shortArray("err3") }
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            k.withUnsafeMutableBufferPointer { k_p -> Int32 in
                yNew.withUnsafeMutableBufferPointer { yNew_p -> Int32 in
                    err5.withUnsafeMutableBufferPointer { err5_p -> Int32 in
                        err3.withUnsafeMutableBufferPointer { err3_p -> Int32 in
                            return rm_ode_dop853_step_f32(thunk_rhsF32, ctxPointer, t, h, y_p.baseAddress, y_p.count, k_p.baseAddress, k_p.count, yNew_p.baseAddress, err5_p.baseAddress, err3_p.baseAddress, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_dop853_error_norm_f32`.
    public static func dop853ErrorNorm(err5: [Float], err3: [Float], y0: [Float], y1: [Float], atol: Float, rtol: Float) throws -> Float {
        guard err3.count >= err5.count else { throw OdeError.shortArray("err3") }
        guard y0.count >= err5.count else { throw OdeError.shortArray("y0") }
        guard y1.count >= err5.count else { throw OdeError.shortArray("y1") }
        var out_c: Float = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = err5.withUnsafeBufferPointer { err5_p -> Int32 in
            err3.withUnsafeBufferPointer { err3_p -> Int32 in
                y0.withUnsafeBufferPointer { y0_p -> Int32 in
                    y1.withUnsafeBufferPointer { y1_p -> Int32 in
                        return rm_ode_dop853_error_norm_f32(err5_p.baseAddress, err3_p.baseAddress, y0_p.baseAddress, y1_p.baseAddress, err5_p.count, atol, rtol, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dop853_dense_prepare_f32`.
    public static func dop853DensePrepare(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t: Float, h: Float, y: [Float], yNew: [Float], k: inout [Float], rc: inout [Float]) throws {
        guard yNew.count >= y.count else { throw OdeError.shortArray("y_new") }
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            yNew.withUnsafeBufferPointer { yNew_p -> Int32 in
                k.withUnsafeMutableBufferPointer { k_p -> Int32 in
                    rc.withUnsafeMutableBufferPointer { rc_p -> Int32 in
                        return rm_ode_dop853_dense_prepare_f32(thunk_rhsF32, ctxPointer, t, h, y_p.baseAddress, y_p.count, yNew_p.baseAddress, k_p.baseAddress, k_p.count, rc_p.baseAddress, rc_p.count, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_dop853_dense_eval_f32`.
    public static func dop853DenseEval(t0: Float, h: Float, y0: [Float], rc: [Float], t: Float, out: inout [Float]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = y0.withUnsafeBufferPointer { y0_p -> Int32 in
            rc.withUnsafeBufferPointer { rc_p -> Int32 in
                out.withUnsafeMutableBufferPointer { out_p -> Int32 in
                    return rm_ode_dop853_dense_eval_f32(t0, h, y0_p.baseAddress, y0_p.count, rc_p.baseAddress, rc_p.count, t, out_p.baseAddress, out_p.count, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_dop853_solve_f32`.
    public static func dop853Solve(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_dop853_solve_f32(thunk_rhsF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dop853_solve_dense_f32`.
    public static func dop853SolveDense(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, y: inout [Float], tOut: [Float], yOut: inout [Float], options: OdeOptionsFloat, work: inout [Float]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            tOut.withUnsafeBufferPointer { tOut_p -> Int32 in
                yOut.withUnsafeMutableBufferPointer { yOut_p -> Int32 in
                    work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                        return rm_ode_dop853_solve_dense_f32(thunk_rhsF32, ctxPointer, t0, y_p.baseAddress, y_p.count, tOut_p.baseAddress, tOut_p.count, yOut_p.baseAddress, yOut_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dop853_solve_event_f32`.
    public static func dop853SolveEvent(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, g: @escaping (Float, UnsafeBufferPointer<Float>) -> Float, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float]) throws -> OdeEventFloat {
        var options_c = options.c
        var out_c = rm_ode_event_f32()
        let box = CallbackBox()
        box.rhsF32 = f
        box.event_fnF32 = g
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                return rm_ode_dop853_solve_event_f32(thunk_rhsF32, thunk_event_fnF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return OdeEventFloat(out_c)
    }

    /// Calls the C function `rm_ode_radau5_work_len`.
    public static func radau5WorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_radau5_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_radau5_fd_work_len`.
    public static func radau5FdWorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_radau5_fd_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_radau5_interp`.
    public static func radau5Interp(theta: Double, y0: [Double], z: [Double], out: inout [Double]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = y0.withUnsafeBufferPointer { y0_p -> Int32 in
            z.withUnsafeBufferPointer { z_p -> Int32 in
                out.withUnsafeMutableBufferPointer { out_p -> Int32 in
                    return rm_ode_radau5_interp(theta, y0_p.baseAddress, y0_p.count, z_p.baseAddress, z_p.count, out_p.baseAddress, out_p.count, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_radau5`.
    public static func radau5(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        box.jacobian = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_radau5(thunk_rhs, thunk_jacobian, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_radau5_mass`.
    public static func radau5Mass(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, mass: [Double], t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        box.jacobian = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = mass.withUnsafeBufferPointer { mass_p -> Int32 in
            y.withUnsafeMutableBufferPointer { y_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_radau5_mass(thunk_rhs, thunk_jacobian, mass_p.baseAddress, mass_p.count, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_radau5_fd`.
    public static func radau5Fd(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_radau5_fd(thunk_rhs, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_radau5_mass_fd`.
    public static func radau5MassFd(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, mass: [Double], t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = mass.withUnsafeBufferPointer { mass_p -> Int32 in
            y.withUnsafeMutableBufferPointer { y_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_radau5_mass_fd(thunk_rhs, mass_p.baseAddress, mass_p.count, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_bdf_work_len`.
    public static func bdfWorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_bdf_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_bdf_fd_work_len`.
    public static func bdfFdWorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_bdf_fd_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_bdf_band_work_len`.
    public static func bdfBandWorkLen(n: Int, kl: Int, ku: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_bdf_band_work_len(n, kl, ku, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_bdf_interp`.
    public static func bdfInterp(s: Double, order: Int, d: [Double], out: inout [Double]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = d.withUnsafeBufferPointer { d_p -> Int32 in
            out.withUnsafeMutableBufferPointer { out_p -> Int32 in
                return rm_ode_bdf_interp(s, order, d_p.baseAddress, d_p.count, out_p.baseAddress, out_p.count, &detail)
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_bdf`.
    public static func bdf(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        box.jacobian = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_bdf(thunk_rhs, thunk_jacobian, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_bdf_fd`.
    public static func bdfFd(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_bdf_fd(thunk_rhs, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_bdf_band`.
    public static func bdfBand(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, kl: Int, ku: Int, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        box.jacobian = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_bdf_band(thunk_rhs, thunk_jacobian, ctxPointer, kl, ku, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_bdf_fixed`.
    public static func bdfFixed(order: Int, steps: UInt32, f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, h: Double, hist: [Double], y: inout [Double], work: inout [Double], pivots: inout [Int]) throws {
        let box = CallbackBox()
        box.rhs = f
        box.jacobian = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = hist.withUnsafeBufferPointer { hist_p -> Int32 in
            y.withUnsafeMutableBufferPointer { y_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_bdf_fixed(order, steps, thunk_rhs, thunk_jacobian, ctxPointer, t0, h, hist_p.baseAddress, hist_p.count, y_p.baseAddress, y_p.count, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_radau5_work_len_f32`.
    public static func radau5WorkLenFloat(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_radau5_work_len_f32(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_radau5_fd_work_len_f32`.
    public static func radau5FdWorkLenFloat(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_radau5_fd_work_len_f32(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_radau5_interp_f32`.
    public static func radau5Interp(theta: Float, y0: [Float], z: [Float], out: inout [Float]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = y0.withUnsafeBufferPointer { y0_p -> Int32 in
            z.withUnsafeBufferPointer { z_p -> Int32 in
                out.withUnsafeMutableBufferPointer { out_p -> Int32 in
                    return rm_ode_radau5_interp_f32(theta, y0_p.baseAddress, y0_p.count, z_p.baseAddress, z_p.count, out_p.baseAddress, out_p.count, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_radau5_f32`.
    public static func radau5(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        box.jacobianF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_radau5_f32(thunk_rhsF32, thunk_jacobianF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_radau5_mass_f32`.
    public static func radau5Mass(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, mass: [Float], t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        box.jacobianF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = mass.withUnsafeBufferPointer { mass_p -> Int32 in
            y.withUnsafeMutableBufferPointer { y_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_radau5_mass_f32(thunk_rhsF32, thunk_jacobianF32, mass_p.baseAddress, mass_p.count, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_radau5_fd_f32`.
    public static func radau5Fd(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_radau5_fd_f32(thunk_rhsF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_radau5_mass_fd_f32`.
    public static func radau5MassFd(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, mass: [Float], t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = mass.withUnsafeBufferPointer { mass_p -> Int32 in
            y.withUnsafeMutableBufferPointer { y_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_radau5_mass_fd_f32(thunk_rhsF32, mass_p.baseAddress, mass_p.count, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_bdf_work_len_f32`.
    public static func bdfWorkLenFloat(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_bdf_work_len_f32(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_bdf_fd_work_len_f32`.
    public static func bdfFdWorkLenFloat(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_bdf_fd_work_len_f32(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_bdf_band_work_len_f32`.
    public static func bdfBandWorkLenFloat(n: Int, kl: Int, ku: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_bdf_band_work_len_f32(n, kl, ku, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_bdf_interp_f32`.
    public static func bdfInterp(s: Float, order: Int, d: [Float], out: inout [Float]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = d.withUnsafeBufferPointer { d_p -> Int32 in
            out.withUnsafeMutableBufferPointer { out_p -> Int32 in
                return rm_ode_bdf_interp_f32(s, order, d_p.baseAddress, d_p.count, out_p.baseAddress, out_p.count, &detail)
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_bdf_f32`.
    public static func bdf(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        box.jacobianF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_bdf_f32(thunk_rhsF32, thunk_jacobianF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_bdf_fd_f32`.
    public static func bdfFd(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_bdf_fd_f32(thunk_rhsF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_bdf_band_f32`.
    public static func bdfBand(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, kl: Int, ku: Int, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        box.jacobianF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_bdf_band_f32(thunk_rhsF32, thunk_jacobianF32, ctxPointer, kl, ku, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_bdf_fixed_f32`.
    public static func bdfFixed(order: Int, steps: UInt32, f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, h: Float, hist: [Float], y: inout [Float], work: inout [Float], pivots: inout [Int]) throws {
        let box = CallbackBox()
        box.rhsF32 = f
        box.jacobianF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = hist.withUnsafeBufferPointer { hist_p -> Int32 in
            y.withUnsafeMutableBufferPointer { y_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_bdf_fixed_f32(order, steps, thunk_rhsF32, thunk_jacobianF32, ctxPointer, t0, h, hist_p.baseAddress, hist_p.count, y_p.baseAddress, y_p.count, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_dae_work_len`.
    public static func daeWorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dae_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dae_fd_work_len`.
    public static func daeFdWorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dae_fd_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dae_band_work_len`.
    public static func daeBandWorkLen(n: Int, kl: Int, ku: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dae_band_work_len(n, kl, ku, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dae_consistent_start_work_len`.
    public static func daeConsistentStartWorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dae_consistent_start_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dae_consistent_start_fd_work_len`.
    public static func daeConsistentStartFdWorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dae_consistent_start_fd_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dae`.
    public static func dae(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, Double, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], yp: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residual = f
        box.dae_jacobian = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_dae(thunk_residual, thunk_dae_jacobian, ctxPointer, t0, t1, y_p.baseAddress, yp_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_differential`.
    public static func daeDifferential(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, Double, UnsafeMutableBufferPointer<Double>) -> Void, differential: [UInt8], t0: Double, t1: Double, y: inout [Double], yp: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residual = f
        box.dae_jacobian = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = differential.withUnsafeBufferPointer { differential_p -> Int32 in
            y.withUnsafeMutableBufferPointer { y_p -> Int32 in
                yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                    work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                        pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                            return rm_ode_dae_differential(thunk_residual, thunk_dae_jacobian, ctxPointer, differential_p.baseAddress, differential_p.count, t0, t1, y_p.baseAddress, yp_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_fd`.
    public static func daeFd(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], yp: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residual = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_dae_fd(thunk_residual, ctxPointer, t0, t1, y_p.baseAddress, yp_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_band`.
    public static func daeBand(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, Double, UnsafeMutableBufferPointer<Double>) -> Void, kl: Int, ku: Int, t0: Double, t1: Double, y: inout [Double], yp: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residual = f
        box.dae_jacobian = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_dae_band(thunk_residual, thunk_dae_jacobian, ctxPointer, kl, ku, t0, t1, y_p.baseAddress, yp_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_consistent_start`.
    public static func daeConsistentStart(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jac: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, Double, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, y: inout [Double], yp: inout [Double], differential: [UInt8], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residual = f
        box.dae_jacobian = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                differential.withUnsafeBufferPointer { differential_p -> Int32 in
                    work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                        pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                            return rm_ode_dae_consistent_start(thunk_residual, thunk_dae_jacobian, ctxPointer, t0, y_p.baseAddress, yp_p.baseAddress, y_p.count, differential_p.baseAddress, differential_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_consistent_start_fd`.
    public static func daeConsistentStartFd(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, y: inout [Double], yp: inout [Double], differential: [UInt8], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residual = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                differential.withUnsafeBufferPointer { differential_p -> Int32 in
                    work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                        pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                            return rm_ode_dae_consistent_start_fd(thunk_residual, ctxPointer, t0, y_p.baseAddress, yp_p.baseAddress, y_p.count, differential_p.baseAddress, differential_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_work_len_f32`.
    public static func daeWorkLenFloat(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dae_work_len_f32(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dae_fd_work_len_f32`.
    public static func daeFdWorkLenFloat(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dae_fd_work_len_f32(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dae_band_work_len_f32`.
    public static func daeBandWorkLenFloat(n: Int, kl: Int, ku: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dae_band_work_len_f32(n, kl, ku, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dae_consistent_start_work_len_f32`.
    public static func daeConsistentStartWorkLenFloat(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dae_consistent_start_work_len_f32(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dae_consistent_start_fd_work_len_f32`.
    public static func daeConsistentStartFdWorkLenFloat(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_dae_consistent_start_fd_work_len_f32(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_dae_f32`.
    public static func dae(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, Float, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], yp: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residualF32 = f
        box.dae_jacobianF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_dae_f32(thunk_residualF32, thunk_dae_jacobianF32, ctxPointer, t0, t1, y_p.baseAddress, yp_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_differential_f32`.
    public static func daeDifferential(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, Float, UnsafeMutableBufferPointer<Float>) -> Void, differential: [UInt8], t0: Float, t1: Float, y: inout [Float], yp: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residualF32 = f
        box.dae_jacobianF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = differential.withUnsafeBufferPointer { differential_p -> Int32 in
            y.withUnsafeMutableBufferPointer { y_p -> Int32 in
                yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                    work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                        pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                            return rm_ode_dae_differential_f32(thunk_residualF32, thunk_dae_jacobianF32, ctxPointer, differential_p.baseAddress, differential_p.count, t0, t1, y_p.baseAddress, yp_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_fd_f32`.
    public static func daeFd(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], yp: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residualF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_dae_fd_f32(thunk_residualF32, ctxPointer, t0, t1, y_p.baseAddress, yp_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_band_f32`.
    public static func daeBand(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, Float, UnsafeMutableBufferPointer<Float>) -> Void, kl: Int, ku: Int, t0: Float, t1: Float, y: inout [Float], yp: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residualF32 = f
        box.dae_jacobianF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                        return rm_ode_dae_band_f32(thunk_residualF32, thunk_dae_jacobianF32, ctxPointer, kl, ku, t0, t1, y_p.baseAddress, yp_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_consistent_start_f32`.
    public static func daeConsistentStart(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jac: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, Float, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, y: inout [Float], yp: inout [Float], differential: [UInt8], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residualF32 = f
        box.dae_jacobianF32 = jac
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                differential.withUnsafeBufferPointer { differential_p -> Int32 in
                    work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                        pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                            return rm_ode_dae_consistent_start_f32(thunk_residualF32, thunk_dae_jacobianF32, ctxPointer, t0, y_p.baseAddress, yp_p.baseAddress, y_p.count, differential_p.baseAddress, differential_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_dae_consistent_start_fd_f32`.
    public static func daeConsistentStartFd(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, y: inout [Float], yp: inout [Float], differential: [UInt8], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        guard yp.count >= y.count else { throw OdeError.shortArray("yp") }
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.residualF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            yp.withUnsafeMutableBufferPointer { yp_p -> Int32 in
                differential.withUnsafeBufferPointer { differential_p -> Int32 in
                    work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                        pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                            return rm_ode_dae_consistent_start_fd_f32(thunk_residualF32, ctxPointer, t0, y_p.baseAddress, yp_p.baseAddress, y_p.count, differential_p.baseAddress, differential_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_richardson_work_len`.
    public static func richardsonWorkLen(stages: Int, n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_richardson_work_len(stages, n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_error_kind`.
    public static func errorKind(code: Int32) -> Int32 {
        let rc = rm_ode_error_kind(code)
        return rc
    }

    /// Calls the C function `rm_ode_error_kind_name`.
    public static func errorKindName(code: Int32) -> String {
        let text = rm_ode_error_kind_name(code)
        return String(cString: text!)
    }

    /// Calls the C function `rm_ode_version`.
    public static func version() -> String {
        let text = rm_ode_version()
        return String(cString: text!)
    }

    /// Calls the C function `rm_ode_band_len`.
    public static func bandLen(n: Int, kl: Int, ku: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_band_len(n, kl, ku, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_rosenbrock23_fd_work_len`.
    public static func rosenbrock23FdWorkLen(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_rosenbrock23_fd_work_len(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_band_lu_factor`.
    public static func bandLuFactor(ab: inout [Double], n: Int, kl: Int, ku: Int, pivots: inout [Int]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = ab.withUnsafeMutableBufferPointer { ab_p -> Int32 in
            pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                return rm_ode_band_lu_factor(ab_p.baseAddress, ab_p.count, n, kl, ku, pivots_p.baseAddress, pivots_p.count, &detail)
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_band_lu_solve`.
    public static func bandLuSolve(ab: [Double], n: Int, kl: Int, ku: Int, pivots: [Int], b: inout [Double]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = ab.withUnsafeBufferPointer { ab_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                b.withUnsafeMutableBufferPointer { b_p -> Int32 in
                    return rm_ode_band_lu_solve(ab_p.baseAddress, ab_p.count, n, kl, ku, pivots_p.baseAddress, pivots_p.count, b_p.baseAddress, b_p.count, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_lu_det`.
    public static func luDet(a: [Double], n: Int, pivots: [Int]) throws -> Double {
        var out_c: Double = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeBufferPointer { a_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                return rm_ode_lu_det(a_p.baseAddress, a_p.count, n, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_lu_solve_transpose`.
    public static func luSolveTranspose(a: [Double], n: Int, pivots: [Int], b: inout [Double]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeBufferPointer { a_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                b.withUnsafeMutableBufferPointer { b_p -> Int32 in
                    return rm_ode_lu_solve_transpose(a_p.baseAddress, a_p.count, n, pivots_p.baseAddress, pivots_p.count, b_p.baseAddress, b_p.count, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_band_lu_det`.
    public static func bandLuDet(ab: [Double], n: Int, kl: Int, ku: Int, pivots: [Int]) throws -> Double {
        var out_c: Double = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = ab.withUnsafeBufferPointer { ab_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                return rm_ode_band_lu_det(ab_p.baseAddress, ab_p.count, n, kl, ku, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_matrix_norm1`.
    public static func matrixNorm1(a: [Double], n: Int) throws -> Double {
        var out_c: Double = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeBufferPointer { a_p -> Int32 in
            return rm_ode_matrix_norm1(a_p.baseAddress, a_p.count, n, &out_c, &detail)
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_lu_rcond1`.
    public static func luRcond1(a: [Double], n: Int, pivots: [Int], anorm: Double, work: inout [Double]) throws -> Double {
        var out_c: Double = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeBufferPointer { a_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    return rm_ode_lu_rcond1(a_p.baseAddress, a_p.count, n, pivots_p.baseAddress, pivots_p.count, anorm, work_p.baseAddress, work_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_fd_jacobian`.
    public static func fdJacobian(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t: Double, y: [Double], f0: [Double], jy: inout [Double], jt: inout [Double], work: inout [Double]) throws {
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            f0.withUnsafeBufferPointer { f0_p -> Int32 in
                jy.withUnsafeMutableBufferPointer { jy_p -> Int32 in
                    jt.withUnsafeMutableBufferPointer { jt_p -> Int32 in
                        work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                            return rm_ode_fd_jacobian(thunk_rhs, ctxPointer, t, y_p.baseAddress, y_p.count, f0_p.baseAddress, f0_p.count, jy_p.baseAddress, jy_p.count, jt_p.baseAddress, jt_p.count, work_p.baseAddress, work_p.count, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_rosenbrock23_fd`.
    public static func rosenbrock23Fd(f: @escaping (Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, t0: Double, t1: Double, y: inout [Double], options: OdeOptions, work: inout [Double], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhs = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_rosenbrock23_fd(thunk_rhs, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_band_len_f32`.
    public static func bandLenFloat(n: Int, kl: Int, ku: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_band_len_f32(n, kl, ku, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_rosenbrock23_fd_work_len_f32`.
    public static func rosenbrock23FdWorkLenFloat(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_rosenbrock23_fd_work_len_f32(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_band_lu_factor_f32`.
    public static func bandLuFactor(ab: inout [Float], n: Int, kl: Int, ku: Int, pivots: inout [Int]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = ab.withUnsafeMutableBufferPointer { ab_p -> Int32 in
            pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                return rm_ode_band_lu_factor_f32(ab_p.baseAddress, ab_p.count, n, kl, ku, pivots_p.baseAddress, pivots_p.count, &detail)
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_band_lu_solve_f32`.
    public static func bandLuSolve(ab: [Float], n: Int, kl: Int, ku: Int, pivots: [Int], b: inout [Float]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = ab.withUnsafeBufferPointer { ab_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                b.withUnsafeMutableBufferPointer { b_p -> Int32 in
                    return rm_ode_band_lu_solve_f32(ab_p.baseAddress, ab_p.count, n, kl, ku, pivots_p.baseAddress, pivots_p.count, b_p.baseAddress, b_p.count, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_lu_det_f32`.
    public static func luDet(a: [Float], n: Int, pivots: [Int]) throws -> Float {
        var out_c: Float = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeBufferPointer { a_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                return rm_ode_lu_det_f32(a_p.baseAddress, a_p.count, n, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_lu_solve_transpose_f32`.
    public static func luSolveTranspose(a: [Float], n: Int, pivots: [Int], b: inout [Float]) throws {
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeBufferPointer { a_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                b.withUnsafeMutableBufferPointer { b_p -> Int32 in
                    return rm_ode_lu_solve_transpose_f32(a_p.baseAddress, a_p.count, n, pivots_p.baseAddress, pivots_p.count, b_p.baseAddress, b_p.count, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_band_lu_det_f32`.
    public static func bandLuDet(ab: [Float], n: Int, kl: Int, ku: Int, pivots: [Int]) throws -> Float {
        var out_c: Float = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = ab.withUnsafeBufferPointer { ab_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                return rm_ode_band_lu_det_f32(ab_p.baseAddress, ab_p.count, n, kl, ku, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_matrix_norm1_f32`.
    public static func matrixNorm1(a: [Float], n: Int) throws -> Float {
        var out_c: Float = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeBufferPointer { a_p -> Int32 in
            return rm_ode_matrix_norm1_f32(a_p.baseAddress, a_p.count, n, &out_c, &detail)
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_lu_rcond1_f32`.
    public static func luRcond1(a: [Float], n: Int, pivots: [Int], anorm: Float, work: inout [Float]) throws -> Float {
        var out_c: Float = 0
        var detail = rm_ode_error_detail()
        let rc: Int32 = a.withUnsafeBufferPointer { a_p -> Int32 in
            pivots.withUnsafeBufferPointer { pivots_p -> Int32 in
                work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                    return rm_ode_lu_rcond1_f32(a_p.baseAddress, a_p.count, n, pivots_p.baseAddress, pivots_p.count, anorm, work_p.baseAddress, work_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return out_c
    }

    /// Calls the C function `rm_ode_fd_jacobian_f32`.
    public static func fdJacobian(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t: Float, y: [Float], f0: [Float], jy: inout [Float], jt: inout [Float], work: inout [Float]) throws {
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeBufferPointer { y_p -> Int32 in
            f0.withUnsafeBufferPointer { f0_p -> Int32 in
                jy.withUnsafeMutableBufferPointer { jy_p -> Int32 in
                    jt.withUnsafeMutableBufferPointer { jt_p -> Int32 in
                        work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                            return rm_ode_fd_jacobian_f32(thunk_rhsF32, ctxPointer, t, y_p.baseAddress, y_p.count, f0_p.baseAddress, f0_p.count, jy_p.baseAddress, jy_p.count, jt_p.baseAddress, jt_p.count, work_p.baseAddress, work_p.count, &detail)
                        }
                    }
                }
            }
        }
        try odeCheck(rc, &detail)
    }

    /// Calls the C function `rm_ode_rosenbrock23_fd_f32`.
    public static func rosenbrock23Fd(f: @escaping (Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, t0: Float, t1: Float, y: inout [Float], options: OdeOptionsFloat, work: inout [Float], pivots: inout [Int]) throws -> OdeStats {
        var options_c = options.c
        var out_c = rm_ode_stats()
        let box = CallbackBox()
        box.rhsF32 = f
        let ctxPointer = Unmanaged.passUnretained(box).toOpaque()
        var detail = rm_ode_error_detail()
        let rc: Int32 = y.withUnsafeMutableBufferPointer { y_p -> Int32 in
            work.withUnsafeMutableBufferPointer { work_p -> Int32 in
                pivots.withUnsafeMutableBufferPointer { pivots_p -> Int32 in
                    return rm_ode_rosenbrock23_fd_f32(thunk_rhsF32, ctxPointer, t0, t1, y_p.baseAddress, y_p.count, &options_c, work_p.baseAddress, work_p.count, pivots_p.baseAddress, pivots_p.count, &out_c, &detail)
                }
            }
        }
        try odeCheck(rc, &detail)
        return OdeStats(out_c)
    }

    /// Calls the C function `rm_ode_rosenbrock23_work_len_f32`.
    public static func rosenbrock23WorkLenFloat(n: Int) throws -> Int {
        var out_c: Int = 0
        var detail = rm_ode_error_detail()
        let rc = rm_ode_rosenbrock23_work_len_f32(n, &out_c, &detail)
        try odeCheck(rc, &detail)
        return out_c
    }

}
