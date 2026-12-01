# Locate an ODE event at a threshold crossing

Locate an ODE event, such as a threshold crossing, with `solve_event`: it detects a sign change and bisects the cubic Hermite interpolant, returning time and state in caller-defined units.
It stops at the first detected crossing along the integration direction.

## Stop exponential decay at half its initial value

This dimensionless example finds `y = 0.5` for `y' = -y` and prints the event time and state.
The assertions are the BS23 rustdoc example checks, not guarantees for other events.

```rust
use ricemath_ode::{BS23, Options, solve_event, work_len};
let mut y = [1.0_f64]; // Dimensionless state and time.
let mut options = Options::default();
options.rtol = 1e-8;
options.atol = 1e-10;
let mut work = [0.0; work_len(4, 1) + 1];
let event = solve_event(
    &BS23,
    |_, y, dy| dy[0] = -y[0],
    |_, y| y[0] - 0.5,
    0.0,
    2.0,
    &mut y,
    &options,
    &mut work,
)
.unwrap();
println!(
    "found = {}, time = {}, state = {}",
    event.found, event.t, y[0]
);
assert!(event.found);
assert!((event.t - 2.0_f64.ln()).abs() < 1e-6);
assert!((y[0] - 0.5).abs() < 1e-6);
```
## Supply inputs and event storage

Let `n` be the state length and `S` the tableau stage count.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `tableau` | Dimensionless | Embedded pair with error estimate | `InvalidInput` without estimate |
| `t0`, `t1` | Caller time unit | Finite; either direction or equal | `InvalidInput` |
| `y` | Caller state units | Nonempty, all finite | `InvalidInput` |
| `f(t,y,dy)` | State/time | Write every derivative; finite at start | `NonFiniteValue` at start |
| `g(t,y)` | Any consistent scalar unit | Use a finite, continuous event function | Nonfinite event values are not checked |
| `options` | `rtol` dimensionless; `atol` state; steps in time | `rtol`, `atol` finite, nonnegative, positive sum; `first_step` finite, nonnegative; `max_step` positive (infinity allowed); `max_steps` at least 1 | `InvalidInput` |
| `work` | Scratch elements | At least `work_len(S,n) + n` | `InvalidInput` |

The extra `n` scratch elements hold the event state. If `event.found`, `y` holds that state.
Otherwise `event.t = t1` and `y` holds the final state. Always check `found`.

## Handle event and integration errors

Correct inputs named by `InvalidInput`; a work buffer sized only for `solve` is too short.
For `NonFiniteValue`, `TooManySteps`, or `StepSizeTooSmall`, inspect the derivative, attempt limit, or time resolution as in [adaptive integration](initial-value-problems-with-runge-kutta.md#handle-integration-errors).
Propagate the `Result` or match `Error` with a fallback arm. A successful call with `found = false` is not an error.

## Assess accuracy and avoid missed events

The [validation report](../validation-report.json) lists 38 `solve_event/bs23` rows per type: normalized `worst` is 2.174 for f64 and 1.860 for f32; 8 rows per type have scipy comparisons.
Route O compares exact event time and state using fixture-specific bounds in `atol + rtol * abs(reference)` units ([spec](../../spec/event.yaml)). These normalized errors are not absolute errors or guarantees for other problems.
Bisection runs to adjacent floats, with at most 200 iterations; event accuracy is limited by the cubic Hermite state, not just root precision ([rustdoc](../../src/event.rs)).
A zero at the initial time is ignored. A zero at a step end is detected when the step starts away from zero.
A touching root without an endpoint sign change, or multiple crossings inside one step, can be missed. Choose `max_step` with the event's time scale in mind.
Use consistent units in `g`, such as subtracting a threshold with the same state unit. `f32` limits time resolution; tiny tolerances cannot remove that limit.

## Related

See [adaptive Runge-Kutta](initial-value-problems-with-runge-kutta.md), [fixed steps](fixed-step-runge-kutta.md), and [output times](sample-ode-solutions-with-dense-output.md).
`solve_with` observes accepted steps; `hermite` supplies their interpolant ([API index](../../README.md#find-a-function)).
