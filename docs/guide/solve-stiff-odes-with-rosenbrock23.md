# Solve a stiff ODE with Rosenbrock 2(3)

Solve a stiff ordinary differential equation with `rosenbrock23`, the Shampine-Reichelt Rosenbrock 2(3) method used by MATLAB ode23s, in caller-defined time and state units.
Supply the Jacobian and the partial time derivative of the right-hand side.

## Integrate slow and fast decay together

This dimensionless example has the stiff linear eigenvalues -1 and -1001 named in [PLAN.md](../../PLAN.md).
It prints the final state and checks decay and step accounting, not a numerical accuracy bound.

```rust
use ricemath_ode::{Options, rosenbrock23, rosenbrock23_work_len};
let mut y = [1.0_f64, 1.0]; // Dimensionless state and time.
let mut work = [0.0; rosenbrock23_work_len(2)];
let mut pivots = [0; 2];
let stats = rosenbrock23(
    |_, y, dy| {
        dy[0] = -y[0];
        dy[1] = -1001.0 * y[1];
    },
    |_, _, dfdy, dfdt| {
        dfdy.copy_from_slice(&[-1.0, 0.0, 0.0, -1001.0]);
        dfdt.fill(0.0); // Partial time derivative at fixed state.
    },
    0.0,
    1.0,
    &mut y,
    &Options::default(),
    &mut work,
    &mut pivots,
)
.unwrap();
println!("final state = {y:?}, Jacobian calls = {}", stats.jacobians);
assert!(y.iter().all(|value| value.is_finite() && value.abs() < 1.0));
assert!(stats.accepted > 0);
assert_eq!(stats.steps, stats.accepted + stats.rejected);
```
## Supply the Jacobian and work memory

Let `n` be the state length, `U_t` the time unit and `U_i` the unit of component `i`.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `t0`, `t1` | `U_t` | Finite; forward, backward or equal | `InvalidInput` |
| `y` | Component state units | Nonempty, all finite | `InvalidInput` |
| `f(t,y,dy)` | `U_i/U_t` | Write every derivative; finite at start | `NonFiniteValue` at start |
| `jac(t,y,dfdy,dfdt)` | `dfdy[i,j]`: `U_i/(U_t*U_j)`; `dfdt[i]`: `U_i/U_t²` | Write all `n*n` row-major entries and `n` partial time derivatives | Incorrect derivatives can give incorrect results |
| `options` | `rtol` dimensionless; `atol` state; steps in time | Tolerances finite, nonnegative, positive sum; first step finite, nonnegative; max step positive, infinity allowed; attempt limit positive | `InvalidInput` |
| `work`, `pivots` | Scratch elements, indices | At least `rosenbrock23_work_len(n) = n*n + 9*n` and `n` | `InvalidInput` |

On success `y` holds the final state. Equal endpoints leave it unchanged after validation.
For one step, use `rosenbrock23_step`; its output buffer needs `2*n` values for the new state followed by the error estimate ([rustdoc](../../src/rosenbrock23.rs)).

## Handle integration and matrix errors

Correct the argument named by `InvalidInput`. Match errors with a fallback arm because `Error` is non-exhaustive.
`SingularMatrix { column }` reports a zero pivot in `I - h*d*J`; inspect the Jacobian and step size.
For `NonFiniteValue`, `TooManySteps` or `StepSizeTooSmall`, inspect the initial derivative, attempt limit or time resolution, as in [adaptive integration](initial-value-problems-with-runge-kutta.md#handle-integration-errors).
An error can leave `y` at the last accepted state.

## Assess accuracy and avoid Jacobian mistakes

The solution order is 2; the embedded estimate is order 3 ([spec](../../spec/rosenbrock23.yaml)).
The [validation report](../validation-report.json) lists 31 f64 and 22 f32 adaptive rows, including 4 expected-error rows per type.
Normalized route O `worst` is 1286 for f64 and 62.53 for f32, in units `atol + rtol * abs(reference)`; each fixture has its own bound ([D12](../../PLAN.md)).
These are not absolute errors or guarantees for another problem. Route X has 27 f64 and 18 f32 scipy comparisons.
Acceptance controls the scaled local error, not total solution error. Rescale mixed-unit states when a scalar absolute tolerance is unsuitable.
For autonomous equations `dfdt` is zero. For time-dependent equations it is the partial derivative at fixed `y`, not the total derivative along the solution.
Use row-major storage for `dfdy`; transposing it changes the method. Rounding and time resolution limit `f32` at small tolerances.

## Related

See [error and step control](control-ode-error-and-step-size.md), [LU factorization](solve-linear-systems-with-lu.md), and the [guide index](index.md).
Use [explicit Runge-Kutta](initial-value-problems-with-runge-kutta.md) for nonstiff initial value problems.
