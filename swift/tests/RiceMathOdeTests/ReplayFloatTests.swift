// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_ode.h.

import Foundation
import RiceMathOde
import XCTest

private typealias R = Float
private typealias Rhs = (R, UnsafeBufferPointer<R>, UnsafeMutableBufferPointer<R>) -> Void
private typealias Jac = (
    R, UnsafeBufferPointer<R>, UnsafeMutableBufferPointer<R>, UnsafeMutableBufferPointer<R>
) -> Void

private func rhs(_ p: Int) -> Rhs {
    return { t, y, d in
        switch p {
        case 0: d[0] = -y[0]
        case 1:
            d[0] = y[1]
            d[1] = -y[0]
        case 2: d[0] = y[0] * (1 - y[0])
        case 3: d[0] = -(2 * t) * y[0]
        case 4:
            let r2 = y[0] * y[0] + y[1] * y[1]
            let r3 = r2 * r2.squareRoot()
            d[0] = y[2]
            d[1] = y[3]
            d[2] = -y[0] / r3
            d[3] = -y[1] / r3
        case 5:
            d[0] = -501 * y[0] + 500 * y[1]
            d[1] = 500 * y[0] - 501 * y[1]
        case 6:
            let trig = ReplayData.trig(Double(t))
            d[0] = -10000 * (y[0] - R(trig.0)) + R(trig.1)
        default: preconditionFailure("unknown problem \(p)")
        }
    }
}

private func jac(_ p: Int) -> Jac {
    return { t, y, j, dt in
        switch p {
        case 0: j[0] = -1
        case 1:
            j[1] = 1
            j[2] = -1
        case 2: j[0] = 1 - 2 * y[0]
        case 3:
            j[0] = -2 * t
            dt[0] = -2 * y[0]
        case 5:
            j[0] = -501
            j[1] = 500
            j[2] = 500
            j[3] = -501
        case 6:
            let trig = ReplayData.trig(Double(t))
            j[0] = -10000
            dt[0] = 10000 * R(trig.1) - R(trig.0)
        default: preconditionFailure("unknown problem \(p)")
        }
    }
}

private func event(_ p: Int) -> (R, UnsafeBufferPointer<R>) -> R {
    return { _, y in p == 0 ? y[0] - 0.5 : y[p == 4 ? 1 : 0] }
}

private func add(_ out: inout [Double], _ values: [R]) {
    out.append(contentsOf: values.map { Double($0) })
}

private func add(_ out: inout [Double], _ stats: OdeStats) {
    out.append(contentsOf: [stats.steps, stats.accepted, stats.rejected, stats.evaluations,
                            stats.jacobians].map { Double($0) })
}

/// One row of the replay stream, read and run.
private final class Call {
    let name: String
    let data: [Double]
    var pos = 0

    init(row: [String]) {
        name = ReplayData.names[Int(row[2])!]
        data = ReplayData.decode(row[4])
    }

    func take() -> Double {
        let value = data[pos]
        pos += 1
        return value
    }

    func count() -> Int { Int(take()) }

    func vector(_ n: Int) -> [R] {
        var out = [R]()
        for _ in 0..<n { out.append(R(take())) }
        return out
    }

    func zero(_ n: Int) -> [R] { [R](repeating: 0, count: n) }

    func indices(_ n: Int) -> [Int] {
        var out = [Int]()
        for _ in 0..<n { out.append(count()) }
        return out
    }

    func options() -> OdeOptionsFloat {
        let r = take(), a = take(), f = take(), m = take()
        let steps = count()
        return OdeOptionsFloat(rtol: R(r), atol: R(a), firstStep: R(f), maxStep: R(m),
                      maxSteps: UInt32(truncatingIfNeeded: steps))
    }

    func method() throws -> OdeMethod {
        let raw = count()
        guard let method = OdeMethod(rawValue: Int32(truncatingIfNeeded: raw)) else {
            throw ReplayData.NotRepresentable()
        }
        return method
    }

    func run() throws -> [Double] {
        var out = [Double]()
        if ["workLen", "richardsonWorkLen", "bandLen", "rosenbrock23WorkLen",
            "rosenbrock23FdWorkLen"].contains(name) {
            var stages = 0
            if name == "workLen" || name == "richardsonWorkLen" { stages = count() }
            let n = count()
            var value = 0
            switch name {
            case "workLen": value = try Ode.workLen(stages: stages, n: n)
            case "richardsonWorkLen": value = try Ode.richardsonWorkLen(stages: stages, n: n)
            case "bandLen":
                let kl = count(), ku = count()
                value = try Ode.bandLenFloat(n: n, kl: kl, ku: ku)
            case "rosenbrock23WorkLen": value = try Ode.rosenbrock23WorkLenFloat(n: n)
            default: value = try Ode.rosenbrock23FdWorkLenFloat(n: n)
            }
            out.append(Double(value))
            return out
        }
        if name.hasPrefix("lu") || name.hasPrefix("bandLu") || name == "matrixNorm1" {
            return try runLinear()
        }
        if name == "errorNorm" {
            let atol = take(), rtol = take()
            let n = count()
            let err = vector(n), y0 = vector(n), y1 = vector(n)
            let value = try Ode.errorNorm(err: err, y0: y0, y1: y1, atol: R(atol), rtol: R(rtol))
            out.append(Double(value))
            return out
        }
        if name == "hermite" {
            let t = take(), t0 = take(), t1 = take()
            let n = count()
            let y0 = vector(n), y1 = vector(n), f0 = vector(n), f1 = vector(n)
            var values = zero(n)
            let step = OdeAcceptedFloat(t0: R(t0), t1: R(t1), y0: y0, y1: y1, f0: f0, f1: f1)
            try Ode.hermite(step: step, t: R(t), out: &values)
            add(&out, values)
            return out
        }
        if name == "step" {
            let method = try method()
            let f = rhs(count())
            let t = take(), h = take()
            let n = count()
            let y = vector(n)
            var k = vector(data.count - pos)
            var yNew = zero(n), err = zero(n)
            try Ode.step(method: method, f: f, t: R(t), h: R(h), y: y, k: &k, yNew: &yNew,
                         err: &err)
            add(&out, yNew)
            add(&out, err)
            return out
        }
        return try runSolver()
    }

    func runLinear() throws -> [Double] {
        var out = [Double]()
        let n = count()
        let band = name.hasPrefix("band")
        let kl = band ? count() : 0, ku = band ? count() : 0
        let anorm = name == "luRcond1" ? take() : 0
        var a = vector(band ? n * (2 * kl + ku + 1) : n * n)
        let factor = name.contains("Factor"), solve = name.contains("Solve")
        var pivots = name == "matrixNorm1" ? [] : (factor ? [Int](repeating: 0, count: n) : indices(n))
        var b = solve ? vector(n) : []
        var work = zero(2 * n)
        var result: R = 0
        switch name {
        case "luFactor": try Ode.luFactor(a: &a, n: n, pivots: &pivots)
        case "luSolve": try Ode.luSolve(a: a, n: n, pivots: pivots, b: &b)
        case "luDet": result = try Ode.luDet(a: a, n: n, pivots: pivots)
        case "luSolveTranspose": try Ode.luSolveTranspose(a: a, n: n, pivots: pivots, b: &b)
        case "bandLuFactor": try Ode.bandLuFactor(ab: &a, n: n, kl: kl, ku: ku, pivots: &pivots)
        case "bandLuSolve": try Ode.bandLuSolve(ab: a, n: n, kl: kl, ku: ku, pivots: pivots, b: &b)
        case "bandLuDet": result = try Ode.bandLuDet(ab: a, n: n, kl: kl, ku: ku, pivots: pivots)
        case "matrixNorm1": result = try Ode.matrixNorm1(a: a, n: n)
        case "luRcond1":
            result = try Ode.luRcond1(a: a, n: n, pivots: pivots, anorm: R(anorm), work: &work)
        default: preconditionFailure("unknown function \(name)")
        }
        if factor {
            add(&out, a)
            out.append(contentsOf: pivots.map { Double($0) })
        } else if solve {
            add(&out, b)
        } else {
            out.append(Double(result))
        }
        return out
    }

    func runSolver() throws -> [Double] {
        var out = [Double]()
        let initial = name == "initialStep"
        let method = name.hasPrefix("solve") ? try method() : .rk4
        let f = rhs(count())
        if name == "solveWith" { _ = count() }
        let jacP = (name == "rosenbrock23" || name == "rosenbrock23Step") ? count() : 0
        let eventP = name.hasPrefix("solveEvent") ? count() : 0
        var t0 = 0.0, t1 = 0.0, h = 0.0, q = 0, steps = 0, direction = 0
        var opts = OdeOptionsFloat(rtol: 0, atol: 0, firstStep: 0, maxStep: 0, maxSteps: 0)
        if name == "fdJacobian" {
            t0 = take()
        } else if name == "rosenbrock23Step" {
            t0 = take()
            h = take()
        } else {
            t0 = take()
            if name != "solveDense" { t1 = take() }
            if initial { q = count() }
            if name == "solveFixed" || name == "solveFixedRichardson" {
                steps = count()
            } else {
                opts = options()
            }
            if name == "solveEventDir" { direction = count() }
        }
        let n = count()
        let times = name == "solveDense" ? count() : 0
        var y = vector(n)
        var work = zero(name.hasPrefix("rosenbrock") ? n * n + 12 * n : name == "fdJacobian" ? 2 * n : 16 * n)
        var pivots = [Int](repeating: 0, count: n)
        if initial {
            let f0 = vector(n)
            work = zero(2 * n)
            let value = try Ode.initialStep(f: f, t0: R(t0), t1: R(t1), y: y, f0: f0,
                                            q: UInt32(truncatingIfNeeded: q), options: opts,
                                            work: &work)
            out.append(Double(value))
            return out
        }
        var tOut = [R](), yOut = [R](), integral = [R](), err = [R]()
        if name == "solveDense" {
            tOut = vector(times)
            yOut = zero(n * times)
        }
        if name == "solveIntegral" { integral = vector(n) }
        if name == "solveFixedRichardson" { err = zero(n) }
        let steps32 = UInt32(truncatingIfNeeded: steps)
        var stats: OdeStats?
        var found: (Int32, R, OdeStats)?
        switch name {
        case "fdJacobian":
            let f0 = vector(n)
            var jy = zero(n * n), jt = zero(n)
            try Ode.fdJacobian(f: f, t: R(t0), y: y, f0: f0, jy: &jy, jt: &jt, work: &work)
            add(&out, jy)
            add(&out, jt)
            return out
        case "rosenbrock23Step":
            var values = zero(2 * n)
            try Ode.rosenbrock23Step(f: f, jac: jac(jacP), t: R(t0), h: R(h), y: y, out: &values,
                                     work: &work, pivots: &pivots)
            add(&out, values)
            return out
        case "solve":
            stats = try Ode.solve(method: method, f: f, t0: R(t0), t1: R(t1), y: &y, options: opts,
                                  work: &work)
        case "solveWith":
            stats = try Ode.solveWith(method: method, f: f, observe: { _ in false}, t0: R(t0),
                                      t1: R(t1), y: &y, options: opts, work: &work)
        case "solveDense":
            stats = try Ode.solveDense(method: method, f: f, t0: R(t0), y: &y, tOut: tOut,
                                       yOut: &yOut, options: opts, work: &work)
        case "solveIntegral":
            stats = try Ode.solveIntegral(method: method, f: f, t0: R(t0), t1: R(t1), y: &y,
                                          integral: &integral, options: opts, work: &work)
        case "solveEvent":
            let e = try Ode.solveEvent(method: method, f: f, g: event(eventP), t0: R(t0),
                                       t1: R(t1), y: &y, options: opts, work: &work)
            found = (e.found, e.t, e.stats)
        case "solveEventDir":
            let e = try Ode.solveEventDir(method: method, f: f, g: event(eventP), t0: R(t0),
                                          t1: R(t1), y: &y, options: opts,
                                          direction: Int32(truncatingIfNeeded: direction), work: &work)
            found = (e.found, e.t, e.stats)
        case "solveFixed":
            stats = try Ode.solveFixed(method: method, f: f, t0: R(t0), t1: R(t1), steps: steps32,
                                       y: &y, work: &work)
        case "solveFixedRichardson":
            stats = try Ode.solveFixedRichardson(method: method, f: f, t0: R(t0), t1: R(t1),
                                                 steps: steps32, y: &y, err: &err, work: &work)
        case "rosenbrock23":
            stats = try Ode.rosenbrock23(f: f, jac: jac(jacP), t0: R(t0), t1: R(t1), y: &y,
                                         options: opts, work: &work, pivots: &pivots)
        case "rosenbrock23Fd":
            stats = try Ode.rosenbrock23Fd(f: f, t0: R(t0), t1: R(t1), y: &y, options: opts,
                                           work: &work, pivots: &pivots)
        default: preconditionFailure("unknown function \(name)")
        }
        if name == "solveDense" { add(&out, yOut) }
        add(&out, y)
        add(&out, integral)
        add(&out, err)
        if let stats { add(&out, stats) }
        if let found {
            out.append(Double(found.0))
            out.append(Double(found.1))
            add(&out, found.2)
        }
        return out
    }
}

final class ReplayFloatTests: XCTestCase {
    /// Run every row of this precision and compare the IEEE bits of each result.
    func testReplayFloat() throws {
        let stream = try ReplayData.load()
        let tag = "f32"
        var rows = 0, errors = 0
        var covered = Set<String>()
        for row in stream.rows where row[1] == tag {
            let status = Int32(row[6])!
            let call = Call(row: row)
            rows += 1
            covered.insert(call.name)
            do {
                let result = try call.run()
                XCTAssertEqual(status, 0, "expected an error: \(row[3])")
                let expected = ReplayData.decode(row[5])
                XCTAssertEqual(result.count, expected.count, "result length: \(row[3])")
                for (i, pair) in zip(result, expected).enumerated()
                where pair.0.bitPattern != pair.1.bitPattern {
                    XCTFail("\(row[3]) \(call.name) index \(i): got \(pair.0) expected \(pair.1)")
                    break
                }
            } catch let error as OdeError {
                XCTAssertTrue(status != 0 && (error.code & 255) == status
                              && (row[7] == "-" || row[7] == error.field),
                              "\(row[3]) \(call.name): \(error)")
                errors += 1
            } catch is ReplayData.NotRepresentable {
                XCTAssertNotEqual(status, 0, "\(row[3]): a value that the typed API refuses")
                errors += 1
            }
        }
        XCTAssertGreaterThan(rows, 500)
        XCTAssertGreaterThanOrEqual(covered.count, 25)
        XCTAssertGreaterThan(errors, 0)
        print("Swift replay f32: \(rows) rows, \(covered.count) functions, \(errors) expected errors; exact IEEE bits")
    }
}
