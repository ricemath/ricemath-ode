import Foundation
import XCTest

/// Reads the replay stream that the gate writes. A missing file or variable is a failure.
enum ReplayData {
    struct NotRepresentable: Error {}
    struct Failure: Error, CustomStringConvertible {
        let description: String
    }

    struct Stream {
        let rows: [[String]]
        let total: Int
    }

    /// The names of the replayed calls, in the order of the stream.
    static let names = [
        "errorNorm", "initialStep", "hermite", "step", "workLen", "solve", "solveWith",
        "solveDense", "solveIntegral", "solveEvent", "solveEventDir", "solveFixed",
        "richardsonWorkLen", "solveFixedRichardson", "luFactor", "luSolve", "bandLen",
        "bandLuFactor", "bandLuSolve", "luDet", "luSolveTranspose", "bandLuDet",
        "matrixNorm1", "luRcond1", "rosenbrock23WorkLen", "fdJacobian", "rosenbrock23Step",
        "rosenbrock23", "rosenbrock23FdWorkLen", "rosenbrock23Fd",
    ]

    nonisolated(unsafe) private static var trigTable: [UInt64: (Double, Double)] = [:]
    nonisolated(unsafe) private static var cached: Stream?
    private static let lock = NSLock()

    static func decode(_ text: String) -> [Double] {
        if text == "-" { return [] }
        return text.split(separator: ",").map { Double(bitPattern: UInt64($0, radix: 16)!) }
    }

    static func trig(_ t: Double) -> (Double, Double) {
        guard let value = lock.withLock({ trigTable[t.bitPattern] }) else {
            preconditionFailure("missing native trig value \(t)")
        }
        return value
    }

    static func repoRoot() -> URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
    }

    static func load() throws -> Stream {
        try lock.withLock {
            if let cached { return cached }
            guard let path = ProcessInfo.processInfo.environment["RICEMATH_ODE_RESULTS"] else {
                throw Failure(description: "RICEMATH_ODE_RESULTS is not set")
            }
            let text = try String(contentsOfFile: path, encoding: .utf8)
            var rows = [[String]]()
            var total = -1
            for line in text.split(separator: "\n", omittingEmptySubsequences: true) {
                let fields = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
                if fields[0] == "T" {
                    trigTable[UInt64(fields[1], radix: 16)!] = (
                        Double(bitPattern: UInt64(fields[2], radix: 16)!),
                        Double(bitPattern: UInt64(fields[3], radix: 16)!))
                } else if fields[0] == "R" {
                    rows.append(fields)
                } else if line.hasPrefix("END ") {
                    total = Int(line.dropFirst(4))!
                }
            }
            if rows.isEmpty || total != rows.count {
                throw Failure(description: "the stream has \(rows.count) rows, END says \(total)")
            }
            let stream = Stream(rows: rows, total: total)
            cached = stream
            return stream
        }
    }
}
