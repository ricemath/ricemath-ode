Previously uncaught: 6; killed by this row: 2; equivalent: 4.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `src/control.rs`, `initial_step`, direction of `hs` | `t1 > t0` to `t1 >= t0` | Both times are checked finite and equality returns `InvalidInput` before this comparison, so the changed equality branch is unreachable. |
| `src/event.rs`, `solve_event_dir`, rising crossing | `at_start < T::ZERO` to `at_start <= T::ZERO` | The added case is a signed zero at the step start, which `event_in_step` immediately rejects with `g_start == T::ZERO` without calling the event callback or changing the buffer. |
| `src/event.rs`, `solve_event_dir`, falling crossing | `at_start > T::ZERO` to `at_start >= T::ZERO` | The added case is a signed zero at the step start, which `event_in_step` immediately rejects with `g_start == T::ZERO` without calling the event callback or changing the buffer. |
| `src/tableau.rs`, `Tableau::step_order` | `self.error_order < self.order` to `self.error_order <= self.order` | At equality the two branches return the same `u32` order and have no side effects. |

The two distinguishable mutations change `options.first_step > T::ZERO` to
`options.first_step >= T::ZERO` in `solve_with` and Rosenbrock `drive`.
`tests/mutants_3_event_control.rs` exercises automatic selection with both signed
zeros, a positive first step, forward and backward integration, and both float
precisions on the exact constant solution of `y' = 0`, `y(0) = 1`.
It checks successful completion, unchanged state, one accepted step, no rejection,
callback counts, reported evaluations, and Jacobian counts; the explicit solver
also checks the observer's times and states.
The altered code skips automatic selection for zero and returns
`StepSizeTooSmall` before attempting a step.

`directional_events_ignore_either_signed_zero_at_start` checks that both directed
searches ignore both signed zeros without extra event callbacks.

`equal_initial_times_are_rejected_before_direction_selection` checks the
unreachable equality branch in `initial_step`, including both signed zeros and
both precisions, and verifies that no derivative callback runs.
`step_order_handles_equal_and_adjacent_orders` checks equal orders, neighboring
orders, zero, and the largest representable order without duplicating the method.

Observable regression criteria in `tests/mutants_3_event_control.rs`:

- Given either signed zero as `first_step`, when the explicit solver integrates
  the exact constant solution in either direction, then
  `zero_first_step_selects_automatic_explicit_step` proves successful completion,
  one accepted step, the unchanged state and the automatic probe count for f32
  and f64.
- Given the same inputs and a zero Jacobian, when Rosenbrock integrates, then
  `zero_first_step_selects_automatic_rosenbrock_step` proves successful completion,
  one accepted step, the unchanged state, the automatic probe count and one
  Jacobian evaluation for f32 and f64.
