Previously uncaught: 6; killed by this row: 0; equivalent: 6.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `src/control.rs:146`, `initial_step`, direction of `hs` | `t1 > t0` to `t1 >= t0` | Both times are checked finite and equality returns `InvalidInput` before this comparison, so the changed equality branch is unreachable. |
| `src/event.rs:322`, `solve_event_dir`, rising crossing | `at_start < T::ZERO` to `at_start <= T::ZERO` | The added case is a signed zero at the step start, which `event_in_step` immediately rejects with `g_start == T::ZERO` without calling the event function or changing the state buffer. |
| `src/event.rs:323`, `solve_event_dir`, falling crossing | `at_start > T::ZERO` to `at_start >= T::ZERO` | The added case is a signed zero at the step start, which `event_in_step` immediately rejects with `g_start == T::ZERO` without calling the event function or changing the state buffer. |
| `src/rosenbrock23.rs:371`, `drive`, time direction | `t1 > t0` to `t1 >= t0` | Finite equal times return zero statistics before the loop, and unequal finite times give the same direction with either comparison. |
| `src/solve.rs:222`, `solve_with`, time direction | `t1 > t0` to `t1 >= t0` | Finite equal times return zero statistics before direction selection, and unequal finite times give the same direction with either comparison. |
| `src/tableau.rs:106`, `Tableau::step_order` | `self.error_order < self.order` to `self.error_order <= self.order` | At equality the two branches return the same `u32` order and have no side effects. |

The locations were checked against the cited commit and the current source.
The solver mutations listed in the packet change time direction; they do not
change `options.first_step > T::ZERO`. The automatic-first-step regression tests
exercise those separate, distinguishable mutations and do not count as kills of
the six listed mutants.

Observable boundary criteria in `tests/mutants_3_event_control.rs`:

- Given equal initial times, including both signed zeros and both precisions,
  when `initial_step` runs, then
  `equal_initial_times_are_rejected_before_direction_selection` proves an invalid
  `t1` error and no derivative callback.
- Given equal solver times with the same boundary values, when either solver
  runs, then `equal_solver_times_return_before_direction_selection` proves
  successful completion with unchanged state, zero statistics and no derivative,
  Jacobian or observer callbacks.
- Given either signed zero at the start of a directed event search, when either
  direction is selected, then
  `directional_events_ignore_either_signed_zero_at_start` proves no event and no
  extra event callbacks.
- Given equal orders, adjacent orders, zero or the largest representable order,
  when `step_order` runs, then `step_order_handles_equal_and_adjacent_orders`
  proves the specified order without duplicating its formula.

The additional automatic-first-step tests integrate the exact constant solution
of `y' = 0`, `y(0) = 1`, forward and backward in both precisions. They check both
signed zeros and a positive first step, successful completion, unchanged state,
one accepted step, no rejection and callback statistics.

Validation with cargo-mutants 27.1.0 used two workers under the repository CPU
limit. The initial 365-candidate sweep exhausted temporary storage; all 258
candidates reported unviable were rerun with temporary builds in the checkout.
Together the runs give 327 caught, 32 unviable, six missed and no timeouts. Every
missed mutation is in the table above. A separate run restricted to the six
listed comparisons also reproduced all six as missed.

All seven regression tests pass (0.02 seconds for the focused run); formatting
and Rust clippy checks pass. The full gate passes through MATLAB/Octave and Excel
but stops at `excel-xll/src/xll.c:2`: clang-tidy's `misc-include-cleaner` reports
`corecrt.h` unused. That file is outside this test-only row, so the gate does not
reach `GATE GREEN`.
