# Integrate with fixed-step Runge-Kutta and classical RK4

Integrate an ODE initial value problem with fixed-step classical Runge-Kutta (RK4, Kutta's fourth-order method) using `solve_fixed`, in caller-defined time and state units.
Any explicit tableau is accepted; `RK4` supplies the classical four-stage coefficients.

## Compute decay with a chosen step count

This dimensionless example solves `y' = -y` from time 0 to 1 with 20 steps and prints the final state.
The numerical assertion is the example check from the function's rustdoc, not a general accuracy promise.

```rust
use ricemath_ode::{RK4, solve_fixed, work_len};
let mut y = [1.0_f64]; // Dimensionless state and time.
let mut work = [0.0; work_len(4, 1)];
let stats = solve_fixed(
    &RK4,
    |_, y, dy| dy[0] = -y[0],
    0.0,
    1.0,
    20,
    &mut y,
    &mut work,
)
.unwrap();
println!("y(1) = {}, fixed steps = {}", y[0], stats.steps);
assert_eq!(stats.steps, 20);
assert!((y[0] - (-1.0_f64).exp()).abs() < 1e-7);
```
## Supply inputs in consistent units

Let `n` be the state length and `S` the tableau stage count.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `tableau` | Dimensionless | Explicit tableau; embedded estimate optional | Use a supplied tableau |
| `t0`, `t1` | Caller time unit | Finite; either direction or equal | `InvalidInput` |
| `steps` | Count | `u32`, at least 1 | `InvalidInput` |
| `y` | Caller state units | Nonempty, all finite | `InvalidInput` |
| `f(t,y,dy)` | State/time | Write every derivative | No adaptive rejection protects the result |
| `work` | Scratch elements | At least `work_len(S,n) = (S+2)n` | `InvalidInput` |

The signed step is `(t1 - t0) / steps`; negative steps integrate backward.
On success `y` holds the final state; `Stats.steps = Stats.accepted = steps`, with no rejected steps.

## Handle errors and check convergence

Propagate errors or match `Error::InvalidInput { name, reason }` with a fallback arm.
Correct the named input. Nonfinite computed times or step sizes also propagate errors from `step`.
There is no adaptive error control or rejection of an unstable result; check that outputs are finite.
Halve the step size and compare solutions, as recommended in the function's rustdoc.

## Assess accuracy and avoid pitfalls

The [validation report](../validation-report.json) lists 30 rows per type for `solve_fixed/rk4`, including 3 expected-error rows each.
Its normalized `worst` is 0.3853 for f64 and 0.25 for f32.
Route O compares with high-precision evaluation of the same steps, using epsilon-scaled accumulated magnitudes; it does not measure the discretization error against the exact ODE solution ([spec](../../spec/fixed.yaml)).
Route P checks fourth-order global convergence on decay. There is no route X comparison for fixed steps.
Too few steps on a stiff problem can give a wrong result without an error. `RK4` has no embedded estimate and is rejected by adaptive `solve`.
Keep derivative units consistent. `f32` rounding limits the benefit of ever smaller steps.
Equal endpoints still perform all requested steps, unlike adaptive `solve`.

## Related

See [adaptive Runge-Kutta](initial-value-problems-with-runge-kutta.md), [output times](sample-ode-solutions-with-dense-output.md), and [events](locate-ode-events.md).
Use `step` for a single step ([API index](../../README.md#find-a-function)).
