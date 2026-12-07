# Integrate an initial value problem with adaptive Runge-Kutta

Solve an ordinary differential equation (ODE) initial value problem with adaptive explicit Runge-Kutta in caller-defined time and state units using `solve`.
Choose Bogacki-Shampine 3(2) (`BS23`), Dormand-Prince 5(4) (`DOPRI5`), Fehlberg 4(5) (`RKF45`), or Cash-Karp 5(4) (`CASH_KARP`).

## Compute exponential decay

This dimensionless example solves `y' = -y`, `y(0) = 1`, and prints the state at time 1.
`y` is overwritten; `work` is scratch space. The assertion checks this example only.

```rust
use ricemath_ode::{DOPRI5, Options, solve, work_len};
let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0]; // Dimensionless state; time is dimensionless too.
let options = Options::default();
let mut work = [0.0; work_len(7, 1)];
let stats = solve(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
println!("y(1) = {}, accepted steps = {}", y[0], stats.accepted);
assert!(stats.accepted > 0);
assert_eq!(stats.steps, stats.accepted + stats.rejected);
assert!((y[0] - (-1.0_f64).exp()).abs() < options.atol + options.rtol);
```
## Supply inputs in consistent units

Let `n` be the state length and `S` the tableau stage count.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `tableau` | Dimensionless coefficients | Embedded pair with error estimate | `InvalidInput` for `RK4` |
| `t0`, `t1` | Caller time unit | Finite; either direction or equal | `InvalidInput` |
| `y` | Caller state units | Nonempty, all finite | `InvalidInput` |
| `f(t,y,dy)` | State/time | Write every derivative; finite at start | `NonFiniteValue` at start |
| `rtol`, `atol` | Dimensionless, state units | Finite, nonnegative; positive sum | `InvalidInput` |
| `first_step`, `max_step` | Time | First finite and nonnegative; max positive, infinity allowed | `InvalidInput` |
| `max_steps` | Attempt count | At least 1 | `InvalidInput` |
| `work` | Scratch elements | At least `work_len(S,n) = (S+2)n` | `InvalidInput` |

Defaults: `rtol = 1e-3`, `atol = 1e-6`, automatic `first_step = 0`, unlimited `max_step`, `max_steps = 100000`.

## Handle integration errors

Propagate the `Result` or match `Error` with a fallback arm (the enum is non-exhaustive).
Use `InvalidInput`'s `name` and `reason` to correct the input. Correct a nonfinite initial derivative.
For `TooManySteps`, inspect the model and limits; increasing the limit permits more attempts.
For `StepSizeTooSmall`, inspect scaling and tolerances: the step reached `16 * EPSILON * abs(t)` or below.
Later nonfinite trials are rejected and reduced. An error can leave `y` at the last accepted state.

## Assess accuracy and avoid pitfalls

Acceptance uses RMS of `err / (atol + rtol * max(abs(y0), abs(y1)))`, at most 1; this is local error control.
In the [validation report](../validation-report.json), `solve/dopri5` has 41 f64 rows and 30 f32 rows, including 7 expected-error rows each; `worst` is 134.7 and 65.69 respectively.
These are normalized route O errors in units `atol + rtol * abs(reference)`, not absolute errors or global guarantees; each fixture has its own mirror-derived bound ([spec](../../spec/solve.yaml), [D12](../../PLAN.md)).
One scalar `atol` applies to every component; rescale mixed-unit states. Derivatives must use state per time, not state alone.
`f32` has larger `EPSILON` than `f64`; very small steps can hit time resolution. Equal endpoints return the unchanged state after validation.

## Related

Use `solve_with` for accepted-step observation and `step` for one explicit step ([API index](../../README.md#find-a-function)).
See [fixed steps](fixed-step-runge-kutta.md), [output times](sample-ode-solutions-with-dense-output.md), and [events](locate-ode-events.md).
