# Control ODE error and choose a starting step

Control ODE local error with a scaled root mean square (RMS) norm and choose an initial step size using `error_norm` and `initial_step`, with dimensionless relative tolerance and state-unit absolute tolerance.
Adaptive solvers call these helpers; use them directly for a custom step loop.

## Compute the scaled error and a first step

This dimensionless example combines the [control rustdoc examples](../../src/control.rs).
The norm assertion checks the formula; the step assertion checks its positive size and interval bound.

```rust
use ricemath_ode::{DOPRI5, Options, error_norm, initial_step};
let options = Options::default();
let norm = error_norm(&[1e-6_f64], &[1.0], &[0.5], options.atol, options.rtol);
assert!((norm - 1e-6 / 1.001e-3).abs() < 1e-18);
let mut f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut work = [0.0; 2];
let h = initial_step(
    &mut f,
    0.0,
    5.0,
    &[1.0],
    &[-1.0], // f(0, y0), not the error estimate.
    DOPRI5.step_order(),
    &options,
    &mut work,
)
.unwrap();
println!("scaled error = {norm}, first step magnitude = {h}");
assert!(h > 0.0 && h <= 5.0);
```
## Supply tolerances, states and a starting derivative

Let `n` be the state length. For `error_norm`, `n` is the length of `err`.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `err`, `y0`, `y1` for `error_norm` | State units | States at least as long as `err`; empty `err` returns zero | Lengths are not validated |
| `atol`, `rtol` | State units, dimensionless | Finite and nonnegative; ensure nonzero component scales | `error_norm` has no `Result`; zero scale can give NaN or infinity |
| `t0`, `t1` for `initial_step` | Caller time unit | Finite and distinct | `InvalidInput` |
| `y0`, `f0` for `initial_step` | State, state/time | Nonempty finite state; `f0 = f(t0,y0)` with at least `n` entries | Invalid state or short derivative gives `InvalidInput`; derivative values are not validated |
| `q` | Order | Use `tableau.step_order()`; Rosenbrock uses 2 | Order is not validated |
| `options` | Tolerances and step limits | Tolerances finite, nonnegative, positive sum; first step finite, nonnegative; max step positive, infinity allowed; attempt limit positive | `initial_step` returns `InvalidInput` |
| `work` for `initial_step` | Scratch elements | At least `2*n` | `InvalidInput` |

The norm is `sqrt(sum((err_i / scale_i)^2) / n)`, where `scale_i = atol + rtol * max(abs(y0_i), abs(y1_i))`.
Adaptive steps are accepted when this norm is at most 1. `err` is the embedded local error, not the difference between successive states.
`initial_step` calls `f` once after using the supplied `f0`. It returns a positive magnitude bounded by `abs(t1-t0)`; apply the integration direction separately.

## Handle invalid inputs and choose step limits

`initial_step` checks times, state, derivative length, options and scratch length in that order.
Correct `InvalidInput` using its `name` and `reason`; match with a fallback arm for other errors.
Validate finite derivative values in a custom loop; this helper does not return `NonFiniteValue` for them.
Defaults are `rtol = 1e-3`, `atol = 1e-6`, automatic `first_step = 0`, unlimited `max_step`, and `max_steps = 100000` ([options rustdoc](../../src/options.rs)).
Set a positive `first_step` to bypass automatic selection in a solver. The direct helper computes the rule even if `first_step` is set; the driver applies `first_step` and `max_step`.

## Assess accuracy and avoid tolerance mistakes

The [validation report](../validation-report.json) lists 23 `error_norm` rows and 74 `initial_step` rows per type, including 2 expected-error initial-step rows per type.
Normalized route O `worst` is 0.9377 and 0.8023 for the f64 and f32 norms; it is 2.204 and 2.550 for initial steps.
These are epsilon-scaled formula comparisons, not solution accuracy bounds ([spec](../../spec/control.yaml)).
Route X compares the norm with numpy; there is no route X for the initial step.
A local norm below 1 does not guarantee a global error below the tolerance. One scalar `atol` applies to every component; rescale mixed-unit states.
With `atol = 0`, a zero component can have zero scale even when `rtol` is positive.
The sum is not protected against overflow; very large ratios can give infinity. Rounding in `f32` limits useful small steps.

## Related

See [adaptive Runge-Kutta](initial-value-problems-with-runge-kutta.md), [stiff Rosenbrock integration](solve-stiff-odes-with-rosenbrock23.md), and the [guide index](index.md).
For event time scales, also see [event location](locate-ode-events.md).
