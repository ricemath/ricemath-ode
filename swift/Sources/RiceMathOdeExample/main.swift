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
