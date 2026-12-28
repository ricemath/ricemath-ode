// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_ode.h.

import CRiceMathOde

/// The name space of all calls.
public enum Ode {}

/// The kind of an error. The C library gives the kind in the low byte of the status code.
public enum OdeErrorKind: Int32, Sendable {
    case ok = 0
    case invalidInput = 1
    case stepSizeTooSmall = 2
    case tooManySteps = 3
    case nonFiniteValue = 4
    case singularMatrix = 5
    case nullPointer = 6
    case panic = 7
    case unknownError = 8
}

/// The method of an integration.
public enum OdeMethod: Int32, Sendable {
    case bs23 = 0
    case dopri5 = 1
    case rkf45 = 2
    case cashKarp = 3
    case rk4 = 4
    case euler = 5
    case midpoint = 6
    case heun = 7
    case ralston = 8
    case ssprk3 = 9
    case rk38 = 10
}

/// The error of a failed call.
public struct OdeError: Error, Sendable, CustomStringConvertible {
    /// The status code of the C library.
    public let code: Int32
    /// The kind of the error.
    public let kind: OdeErrorKind
    /// The place of the argument at fault, counted from 0, or nil.
    public let argument: Int?
    /// The name of the field at fault, or an empty text.
    public let field: String
    /// The reason in words.
    public let reason: String

    /// Make an error from its parts.
    public init(code: Int32, field: String, reason: String) {
        self.code = code
        self.kind = OdeErrorKind(rawValue: code & 255) ?? .unknownError
        let place = Int(code >> 8)
        self.argument = place > 0 ? place - 1 : nil
        self.field = field
        self.reason = reason
    }

    init(code: Int32, detail: inout rm_ode_error_detail) {
        let field = withUnsafeBytes(of: &detail.field) { raw in
            String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
        }
        let reason = withUnsafeBytes(of: &detail.reason) { raw in
            String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
        }
        self.init(code: code, field: field, reason: reason)
    }

    static func shortArray(_ name: String) -> OdeError {
        OdeError(code: 1 + 256, field: name, reason: "the array is shorter than n")
    }

    public var description: String {
        "\(kind) \(field): \(reason)"
    }
}

func odeCheck(_ rc: Int32, _ detail: inout rm_ode_error_detail) throws {
    if rc != 0 {
        throw OdeError(code: rc, detail: &detail)
    }
}

/// The counts of a solve.
public struct OdeStats: Sendable, Equatable {
    public var steps: UInt32
    public var accepted: UInt32
    public var rejected: UInt32
    public var evaluations: UInt32
    public var jacobians: UInt32

    init(_ c: rm_ode_stats) {
        steps = c.steps
        accepted = c.accepted
        rejected = c.rejected
        evaluations = c.evaluations
        jacobians = c.jacobians
    }
}

/// The options of an adaptive solve.
public struct OdeOptions: Sendable, Equatable {
    public var rtol: Double
    public var atol: Double
    public var firstStep: Double
    public var maxStep: Double
    public var maxSteps: UInt32

    public init(rtol: Double, atol: Double, firstStep: Double, maxStep: Double, maxSteps: UInt32) {
        self.rtol = rtol
        self.atol = atol
        self.firstStep = firstStep
        self.maxStep = maxStep
        self.maxSteps = maxSteps
    }

    init(_ c: rm_ode_options) {
        self.init(rtol: c.rtol, atol: c.atol, firstStep: c.first_step, maxStep: c.max_step,
                  maxSteps: c.max_steps)
    }

    var c: rm_ode_options {
        rm_ode_options(rtol: rtol, atol: atol, first_step: firstStep, max_step: maxStep,
                         max_steps: maxSteps)
    }
}

/// The result of an event search.
public struct OdeEvent: Sendable, Equatable {
    /// The time of the event, valid when `found` is not 0.
    public var t: Double
    /// Not 0 when an event was found.
    public var found: Int32
    public var stats: OdeStats

    init(_ c: rm_ode_event) {
        t = c.t
        found = c.found
        stats = OdeStats(c.stats)
    }
}

/// One accepted step, as the observer and `hermite` see it.
public struct OdeAccepted: Sendable, Equatable {
    public var t0: Double
    public var t1: Double
    public var y0: [Double]
    public var y1: [Double]
    public var f0: [Double]
    public var f1: [Double]

    public init(t0: Double, t1: Double, y0: [Double], y1: [Double], f0: [Double], f1: [Double]) {
        self.t0 = t0
        self.t1 = t1
        self.y0 = y0
        self.y1 = y1
        self.f0 = f0
        self.f1 = f1
    }

    init(_ c: rm_ode_accepted) {
        func copy(_ p: UnsafePointer<Double>?) -> [Double] {
            Array(UnsafeBufferPointer(start: p, count: c.n))
        }
        self.init(t0: c.t0, t1: c.t1, y0: copy(c.y0), y1: copy(c.y1), f0: copy(c.f0),
                  f1: copy(c.f1))
    }
}

/// The options of an adaptive solve.
public struct OdeOptionsFloat: Sendable, Equatable {
    public var rtol: Float
    public var atol: Float
    public var firstStep: Float
    public var maxStep: Float
    public var maxSteps: UInt32

    public init(rtol: Float, atol: Float, firstStep: Float, maxStep: Float, maxSteps: UInt32) {
        self.rtol = rtol
        self.atol = atol
        self.firstStep = firstStep
        self.maxStep = maxStep
        self.maxSteps = maxSteps
    }

    init(_ c: rm_ode_options_f32) {
        self.init(rtol: c.rtol, atol: c.atol, firstStep: c.first_step, maxStep: c.max_step,
                  maxSteps: c.max_steps)
    }

    var c: rm_ode_options_f32 {
        rm_ode_options_f32(rtol: rtol, atol: atol, first_step: firstStep, max_step: maxStep,
                         max_steps: maxSteps)
    }
}

/// The result of an event search.
public struct OdeEventFloat: Sendable, Equatable {
    /// The time of the event, valid when `found` is not 0.
    public var t: Float
    /// Not 0 when an event was found.
    public var found: Int32
    public var stats: OdeStats

    init(_ c: rm_ode_event_f32) {
        t = c.t
        found = c.found
        stats = OdeStats(c.stats)
    }
}

/// One accepted step, as the observer and `hermite` see it.
public struct OdeAcceptedFloat: Sendable, Equatable {
    public var t0: Float
    public var t1: Float
    public var y0: [Float]
    public var y1: [Float]
    public var f0: [Float]
    public var f1: [Float]

    public init(t0: Float, t1: Float, y0: [Float], y1: [Float], f0: [Float], f1: [Float]) {
        self.t0 = t0
        self.t1 = t1
        self.y0 = y0
        self.y1 = y1
        self.f0 = f0
        self.f1 = f1
    }

    init(_ c: rm_ode_accepted_f32) {
        func copy(_ p: UnsafePointer<Float>?) -> [Float] {
            Array(UnsafeBufferPointer(start: p, count: c.n))
        }
        self.init(t0: c.t0, t1: c.t1, y0: copy(c.y0), y1: copy(c.y1), f0: copy(c.f0),
                  f1: copy(c.f1))
    }
}
