Previously uncaught: 40; killed by this row: pending final run; equivalent: 5.

Locations use the original production source lines, which this row does not change.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `src/control.rs:146:20` (`initial_step`) | `>` to `>=` | Input validation rejects equal endpoint times before this comparison. |
| `src/solve.rs:222:22` (`solve_with`) | `>` to `>=` | Equal endpoint times return before the direction comparison. |
| `src/event.rs:322:27` (`solve_event_dir`) | `<` to `<=` | The added zero-start case calls `event_in_step`, which returns `None` immediately for a zero starting event value without invoking the event callback. |
| `src/event.rs:323:28` (`solve_event_dir`) | `>` to `>=` | The added zero-start case calls `event_in_step`, which returns `None` immediately for a zero starting event value without invoking the event callback. |
| `src/rosenbrock23.rs:371:22` (`drive`) | `>` to `>=` | Equal endpoint times return before the direction comparison. |

The integration regressions are in `tests/mutants_1_linalg_control.rs`; private
bisection regressions are in the test module of `src/event.rs`. They check probe
thresholds and callback inputs, signed backward steps, evaluation counts, band
padding and pivot boundaries, inverse columns and stopping ties, and floating-point
overflow in the documented unscaled condition estimator. Exact linear systems and
polynomials supply the expected values; the shared fixture replay also runs.

The initial unfiltered 506-mutant run was stopped after 27 outcomes because its
projected duration exceeded the session budget. The targeted runs select exactly
the 40 listed mutations by source location and operator, with two jobs to respect
the repository CPU limit, and execute the integration regression and library tests.
