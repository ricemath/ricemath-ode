# Sample an ODE solution at output times

Sample an ODE solution at chosen times with `solve_dense`, using cubic Hermite dense output in caller-defined time and state units.
Adaptive integration chooses its own steps; output times do not force step boundaries.

## Print states at requested times

This dimensionless decay example prints the initial, intermediate, and final states.
The assertions check endpoint behavior, not the error of the intermediate sample.

```rust
use ricemath_ode::{DOPRI5, Options, solve_dense, work_len};
let mut y = [1.0_f64]; // Dimensionless state and time.
let times = [0.0, 0.5, 1.0];
let mut samples = [0.0; 3];
let mut work = [0.0; work_len(7, 1)];
solve_dense(
    &DOPRI5,
    |_, y, dy| dy[0] = -y[0],
    0.0,
    &mut y,
    &times,
    &mut samples,
    &Options::default(),
    &mut work,
)
.unwrap();
for (t, value) in times.iter().zip(samples) {
    println!("y({t}) = {value}");
}
assert_eq!(samples[0].to_bits(), 1.0_f64.to_bits());
assert_eq!(samples[2].to_bits(), y[0].to_bits());
```
## Supply inputs and output storage

Let `n` be the state length and `S` the tableau stage count.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `tableau` | Dimensionless | Embedded pair for nonzero integration | `InvalidInput` without estimate |
| `t0` | Caller time unit | Finite | `InvalidInput` |
| `y` | Caller state units | Nonempty, all finite | `InvalidInput` |
| `t_out` | Same time unit as `t0` | Nonempty, finite, monotone from `t0`; repeats allowed | `InvalidInput` |
| `y_out` | State units, grouped by time | At least `n * t_out.len()` elements | `InvalidInput` |
| `f(t,y,dy)` | State/time | Write every derivative; finite at start | `NonFiniteValue` at start |
| `options` | `rtol` dimensionless; `atol` state; steps in time | `rtol`, `atol` finite, nonnegative, positive sum; `first_step` finite, nonnegative; `max_step` positive (infinity allowed); `max_steps` at least 1 | `InvalidInput` on integration |
| `work` | Scratch elements | At least `work_len(S,n)` on integration | `InvalidInput` |

For each output time, store all `n` components before the next time's components.
On success `y` holds the state at the last output time.

## Handle sampling errors

Correct the argument named by `InvalidInput`, especially unordered `t_out` or short `y_out`.
Integration errors are the same as [adaptive Runge-Kutta](initial-value-problems-with-runge-kutta.md#handle-integration-errors): inspect nonfinite derivatives, step limits, and time resolution.
Propagate the `Result` or match the non-exhaustive `Error` with a fallback. Do not treat partial output after an error as a completed sample set.

## Assess accuracy and avoid pitfalls

Cubic Hermite output has order 3 and local error `O(h^4)`, including with `DOPRI5`; it is not the Dormand-Prince continuous extension ([plan](../../PLAN.md), [spec](../../spec/dense.yaml)).
The [validation report](../validation-report.json) has 306 `solve_dense/dopri5` rows per type, with normalized `worst` 1055 for f64 and 214.3 for f32.
Route O uses `atol + rtol * abs(reference)` units and fixture-specific mirror-derived bounds; these values are not global error guarantees. Route X uses scipy values at output times.
More output times alone do not reduce interpolation error. Scalar `atol` has state units; `rtol` is dimensionless, with the same valid ranges as `solve`.
Use time units consistently. `f32` limits representable times and states; repeated times are allowed but cannot add precision.
Times may descend for backward integration. Leading times equal to `t0` copy the initial state exactly; if all equal `t0`, no steps are taken and options/work/tableau are not checked.

## Related

See [adaptive integration](initial-value-problems-with-runge-kutta.md), [fixed steps](fixed-step-runge-kutta.md), and [events](locate-ode-events.md).
Use `solve_with` and `hermite` to interpolate observed steps directly ([API index](../../README.md#find-a-function)).
