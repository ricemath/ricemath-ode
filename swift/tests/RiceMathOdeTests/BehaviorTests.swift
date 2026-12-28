import Foundation
import RiceMathOde
import XCTest

private func decay(_ t: Double, _ y: UnsafeBufferPointer<Double>,
                   _ dy: UnsafeMutableBufferPointer<Double>) {
    dy[0] = -y[0]
}

private func decayValue(_ end: Double) throws -> Double {
    var y = [1.0]
    let stages = try Ode.methodStages(method: .dopri5)
    var work = [Double](repeating: 0, count: try Ode.workLen(stages: stages, n: 1))
    _ = try Ode.solve(method: .dopri5, f: decay, t0: 0, t1: end, y: &y,
                      options: try Ode.defaultOptions(), work: &work)
    return y[0]
}

private final class Results: @unchecked Sendable {
    private let lock = NSLock()
    private var values = [Double](repeating: 0, count: 4)

    func set(_ index: Int, _ value: Double) { lock.withLock { values[index] = value } }
    func get() -> [Double] { lock.withLock { values } }
}

final class BehaviorTests: XCTestCase {
    func testErrorKindAndField() throws {
        var options = try Ode.defaultOptions()
        options.rtol = -1
        XCTAssertThrowsError(try Ode.validateOptions(options: options)) { error in
            guard let error = error as? OdeError else { return XCTFail("not an OdeError") }
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "rtol")
            XCTAssertFalse(error.reason.isEmpty)
        }
    }

    func testEmptyArrayIsANullPointerError() throws {
        var y = [Double]()
        var work = [Double](repeating: 0, count: 8)
        XCTAssertThrowsError(try Ode.solve(method: .rk4, f: decay, t0: 0, t1: 1, y: &y,
                                           options: try Ode.defaultOptions(), work: &work)) {
            XCTAssertEqual(($0 as? OdeError)?.kind, .nullPointer)
        }
    }

    func testShortWorkArrayIsAnError() throws {
        var y = [1.0]
        var work = [Double](repeating: 0, count: 1)
        XCTAssertThrowsError(try Ode.solve(method: .dopri5, f: decay, t0: 0, t1: 1, y: &y,
                                           options: try Ode.defaultOptions(), work: &work)) {
            XCTAssertEqual(($0 as? OdeError)?.kind, .invalidInput)
        }
    }

    func testErrorKindNames() {
        XCTAssertEqual(Ode.errorKind(code: 1 + 256), 1)
        XCTAssertFalse(Ode.errorKindName(code: 1).isEmpty)
        XCTAssertFalse(Ode.version().isEmpty)
    }

    func testDecayValue() throws {
        XCTAssertEqual(try decayValue(1), exp(-1.0), accuracy: 1e-5)
    }

    func testFloatOverloadDecay() throws {
        var y: [Float] = [1]
        var work = [Float](repeating: 0, count: try Ode.workLen(stages: 7, n: 1))
        let stats = try Ode.solve(method: .dopri5, f: { _, y, dy in dy[0] = -y[0] }, t0: 0, t1: 1,
                                  y: &y, options: try Ode.defaultOptionsFloat(), work: &work)
        XCTAssertEqual(y[0], Float(exp(-1.0)), accuracy: 1e-3)
        XCTAssertGreaterThan(stats.accepted, 0)
    }

    func testFourThreads() throws {
        let results = Results()
        let ends = [0.5, 1.0, 1.5, 2.0]
        DispatchQueue.concurrentPerform(iterations: 4) { index in
            var total = 0.0
            for _ in 0..<50 { total = (try? decayValue(ends[index])) ?? .nan }
            results.set(index, total)
        }
        for (index, value) in results.get().enumerated() {
            XCTAssertEqual(value, try decayValue(ends[index]), "thread \(index)")
        }
    }
}
