// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_ode.h.

import CRiceMathOde

/// Holds the closures of one call. The C library gets it as the `ctx` pointer.
final class CallbackBox {
    var rhs: (((Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void))?
    var rhsF32: (((Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void))?
    var jac: (((Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void))?
    var jacF32: (((Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void))?
    var jacobian: (((Double, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void))?
    var jacobianF32: (((Float, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void))?
    var radau_observer: (((Double, Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>) -> Void))?
    var radau_observerF32: (((Float, Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>) -> Void))?
    var bdf_observer: (((Double, Double, Int, UnsafeBufferPointer<Double>) -> Void))?
    var bdf_observerF32: (((Float, Float, Int, UnsafeBufferPointer<Float>) -> Void))?
    var residual: (((Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void))?
    var residualF32: (((Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void))?
    var dae_jacobian: (((Double, UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, Double, UnsafeMutableBufferPointer<Double>) -> Void))?
    var dae_jacobianF32: (((Float, UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, Float, UnsafeMutableBufferPointer<Float>) -> Void))?
    var event_fn: (((Double, UnsafeBufferPointer<Double>) -> Double))?
    var event_fnF32: (((Float, UnsafeBufferPointer<Float>) -> Float))?
    var observer: (((OdeAccepted) -> Bool))?
    var observerF32: (((OdeAcceptedFloat) -> Bool))?
}

func thunk_rhs(_ t: Double, _ y: UnsafePointer<Double>?, _ dy: UnsafeMutablePointer<Double>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    let dyBuffer = UnsafeMutableBufferPointer(start: dy, count: n)
    dyBuffer.update(repeating: 0)
    box.rhs!(t, UnsafeBufferPointer(start: y, count: n), dyBuffer)
}

func thunk_rhsF32(_ t: Float, _ y: UnsafePointer<Float>?, _ dy: UnsafeMutablePointer<Float>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    let dyBuffer = UnsafeMutableBufferPointer(start: dy, count: n)
    dyBuffer.update(repeating: 0)
    box.rhsF32!(t, UnsafeBufferPointer(start: y, count: n), dyBuffer)
}

func thunk_jac(_ t: Double, _ y: UnsafePointer<Double>?, _ dfdy: UnsafeMutablePointer<Double>?, _ dfdt: UnsafeMutablePointer<Double>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    let dfdyBuffer = UnsafeMutableBufferPointer(start: dfdy, count: n * n)
    dfdyBuffer.update(repeating: 0)
    let dfdtBuffer = UnsafeMutableBufferPointer(start: dfdt, count: n)
    dfdtBuffer.update(repeating: 0)
    box.jac!(t, UnsafeBufferPointer(start: y, count: n), dfdyBuffer, dfdtBuffer)
}

func thunk_jacF32(_ t: Float, _ y: UnsafePointer<Float>?, _ dfdy: UnsafeMutablePointer<Float>?, _ dfdt: UnsafeMutablePointer<Float>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    let dfdyBuffer = UnsafeMutableBufferPointer(start: dfdy, count: n * n)
    dfdyBuffer.update(repeating: 0)
    let dfdtBuffer = UnsafeMutableBufferPointer(start: dfdt, count: n)
    dfdtBuffer.update(repeating: 0)
    box.jacF32!(t, UnsafeBufferPointer(start: y, count: n), dfdyBuffer, dfdtBuffer)
}

func thunk_jacobian(_ t: Double, _ y: UnsafePointer<Double>?, _ dfdy: UnsafeMutablePointer<Double>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    let dfdyBuffer = UnsafeMutableBufferPointer(start: dfdy, count: n * n)
    dfdyBuffer.update(repeating: 0)
    box.jacobian!(t, UnsafeBufferPointer(start: y, count: n), dfdyBuffer)
}

func thunk_jacobianF32(_ t: Float, _ y: UnsafePointer<Float>?, _ dfdy: UnsafeMutablePointer<Float>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    let dfdyBuffer = UnsafeMutableBufferPointer(start: dfdy, count: n * n)
    dfdyBuffer.update(repeating: 0)
    box.jacobianF32!(t, UnsafeBufferPointer(start: y, count: n), dfdyBuffer)
}

func thunk_radau_observer(_ t0: Double, _ t1: Double, _ y0: UnsafePointer<Double>?, _ z: UnsafePointer<Double>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    box.radau_observer!(t0, t1, UnsafeBufferPointer(start: y0, count: n), UnsafeBufferPointer(start: z, count: 3 * n))
}

func thunk_radau_observerF32(_ t0: Float, _ t1: Float, _ y0: UnsafePointer<Float>?, _ z: UnsafePointer<Float>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    box.radau_observerF32!(t0, t1, UnsafeBufferPointer(start: y0, count: n), UnsafeBufferPointer(start: z, count: 3 * n))
}

func thunk_bdf_observer(_ t0: Double, _ t1: Double, _ order: Int, _ d: UnsafePointer<Double>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    box.bdf_observer!(t0, t1, order, UnsafeBufferPointer(start: d, count: n))
}

func thunk_bdf_observerF32(_ t0: Float, _ t1: Float, _ order: Int, _ d: UnsafePointer<Float>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    box.bdf_observerF32!(t0, t1, order, UnsafeBufferPointer(start: d, count: n))
}

func thunk_residual(_ t: Double, _ y: UnsafePointer<Double>?, _ yp: UnsafePointer<Double>?, _ out: UnsafeMutablePointer<Double>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    let outBuffer = UnsafeMutableBufferPointer(start: out, count: n)
    outBuffer.update(repeating: 0)
    box.residual!(t, UnsafeBufferPointer(start: y, count: n), UnsafeBufferPointer(start: yp, count: n), outBuffer)
}

func thunk_residualF32(_ t: Float, _ y: UnsafePointer<Float>?, _ yp: UnsafePointer<Float>?, _ out: UnsafeMutablePointer<Float>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    let outBuffer = UnsafeMutableBufferPointer(start: out, count: n)
    outBuffer.update(repeating: 0)
    box.residualF32!(t, UnsafeBufferPointer(start: y, count: n), UnsafeBufferPointer(start: yp, count: n), outBuffer)
}

func thunk_dae_jacobian(_ t: Double, _ y: UnsafePointer<Double>?, _ yp: UnsafePointer<Double>?, _ c: Double, _ out: UnsafeMutablePointer<Double>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    let outBuffer = UnsafeMutableBufferPointer(start: out, count: n * n)
    outBuffer.update(repeating: 0)
    box.dae_jacobian!(t, UnsafeBufferPointer(start: y, count: n), UnsafeBufferPointer(start: yp, count: n), c, outBuffer)
}

func thunk_dae_jacobianF32(_ t: Float, _ y: UnsafePointer<Float>?, _ yp: UnsafePointer<Float>?, _ c: Float, _ out: UnsafeMutablePointer<Float>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    let outBuffer = UnsafeMutableBufferPointer(start: out, count: n * n)
    outBuffer.update(repeating: 0)
    box.dae_jacobianF32!(t, UnsafeBufferPointer(start: y, count: n), UnsafeBufferPointer(start: yp, count: n), c, outBuffer)
}

func thunk_event_fn(_ t: Double, _ y: UnsafePointer<Double>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) -> Double {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    return box.event_fn!(t, UnsafeBufferPointer(start: y, count: n))
}

func thunk_event_fnF32(_ t: Float, _ y: UnsafePointer<Float>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) -> Float {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    return box.event_fnF32!(t, UnsafeBufferPointer(start: y, count: n))
}

func thunk_observer(_ step: UnsafePointer<rm_ode_accepted>?, _ ctx: UnsafeMutableRawPointer?) -> Int32 {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    return box.observer!(OdeAccepted(step!.pointee)) ? 1 : 0
}

func thunk_observerF32(_ step: UnsafePointer<rm_ode_accepted_f32>?, _ ctx: UnsafeMutableRawPointer?) -> Int32 {
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx!).takeUnretainedValue()
    return box.observerF32!(OdeAcceptedFloat(step!.pointee)) ? 1 : 0
}
