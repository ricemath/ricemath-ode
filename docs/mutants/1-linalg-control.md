Previously uncaught: 40; killed by this row: 35; equivalent: 5.

Locations use the original production source lines, which this row does not change.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `src/control.rs:146:20` (`initial_step`) | `>` to `>=` | Input validation rejects equal endpoint times before this comparison. |
| `src/solve.rs:222:22` (`solve_with`) | `>` to `>=` | Equal endpoint times return before the direction comparison. |
| `src/event.rs:322:27` (`solve_event_dir`) | `<` to `<=` | The added zero-start case calls `event_in_step`, which returns `None` immediately for a zero starting event value without invoking the event callback. |
| `src/event.rs:323:28` (`solve_event_dir`) | `>` to `>=` | The added zero-start case calls `event_in_step`, which returns `None` immediately for a zero starting event value without invoking the event callback. |
| `src/rosenbrock23.rs:371:22` (`drive`) | `>` to `>=` | Equal endpoint times return before the direction comparison. |

Regressions: `tests/mutants_1_linalg_control.rs` and the private test module in `src/event.rs`.
Exact linear systems, polynomials and shared fixtures provide expected values.

The initial unfiltered 506-mutant run was stopped after 27 outcomes because its projected duration exceeded the session budget.
Targeted runs select exactly the 40 listed mutations by location and operator, with two jobs to respect the CPU limit, and execute the integration regression and library tests.
Final targeted result: 40 tested, 35 caught, 5 missed, no timeouts; every missed mutation is in the table above.
All 12 integration regressions finish in 0.01 seconds together; private event tests also pass in no_std mode.
