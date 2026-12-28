import Foundation
import RiceMathOde
import XCTest

final class CoverageTests: XCTestCase {
    private func read(_ relative: String) throws -> String {
        let url = ReplayData.repoRoot().appendingPathComponent(relative)
        return try String(contentsOf: url, encoding: .utf8)
    }

    private func headerNames() throws -> [String] {
        let header = try read("capi/include/ricemath_ode.h")
        let names = header.split(separator: "\n").compactMap { line -> String? in
            guard line.hasPrefix("int32_t rm_ode_") || line.hasPrefix("const char *rm_ode_") else {
                return nil
            }
            let start = line.range(of: "rm_ode_")!.lowerBound
            return String(line[start...].prefix { $0 != "(" })
        }
        XCTAssertFalse(names.isEmpty, "no function name in the C header")
        return names
    }

    /// Each C function has a call in the wrapper or a line with a reason in the list.
    func testEveryCFunctionHasACallOrAReason() throws {
        let wrapper = try read("swift/Sources/RiceMathOde/Functions.swift")
        let listed = try read("swift/not-in-this-package.tsv")
        var reasons = [String: String]()
        for line in listed.split(separator: "\n") {
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "a line of not-in-this-package.tsv needs a reason")
            if parts.count == 2 { reasons[parts[0]] = parts[1] }
        }
        for name in try headerNames() {
            let called = wrapper.contains("\(name)(")
            XCTAssertTrue(called || reasons[name] != nil,
                          "\(name): no Swift call and no line in swift/not-in-this-package.tsv")
            XCTAssertFalse(called && reasons[name] != nil,
                           "\(name) has a call and a line in not-in-this-package.tsv")
        }
    }

    /// A call that has no replay data is named here with the reason. It is not a failure.
    func testNamesCallsWithoutReplayData() throws {
        let wrapper = try read("swift/Sources/RiceMathOde/Functions.swift")
        var without = [String]()
        for name in try headerNames() where wrapper.contains("\(name)(") {
            let swift = name.dropFirst("rm_ode_".count).replacingOccurrences(of: "_f32", with: "")
            let camel = swift.split(separator: "_").enumerated().map {
                $0.offset == 0 ? String($0.element) : $0.element.prefix(1).uppercased() + $0.element.dropFirst()
            }.joined()
            if !ReplayData.names.contains(camel) { without.append(name) }
        }
        let stream = try ReplayData.load()
        XCTAssertGreaterThan(stream.rows.count, 1000)
        print("No replay data (the fixture stream has no rows for these calls): "
              + Set(without).sorted().joined(separator: ", "))
    }
}
