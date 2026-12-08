Previously uncaught: 10; killed by this row: 0; equivalent: 10.

No test can kill these 10 mutants: each changed comparison or operator gives the same result as the
real code for every input. `tests/mutants_5_float_control.rs`, `tests/mutants_6_float_event.rs` and
`tests/mutants_7_float_event.rs` check the code fact named in each reason, so a later change that breaks
the fact makes a test fail. No mutant showed a fault in the real code.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `src/control.rs:146`, `initial_step`, direction of `hs` | `t1 > t0` to `t1 >= t0` | Equal `t0` and `t1` return `InvalidInput` at the `t1 == t0` check before this comparison, so the changed case is unreachable. |
| `src/event.rs:322`, `solve_event_dir`, rising crossing | `at_start < T::ZERO` to `at_start <= T::ZERO` | The added case is a zero at the step start, which `event_in_step` rejects with `g_start == T::ZERO` before it calls `g` or writes the state, so `found_at` is `None` in both forms. |
| `src/event.rs:323`, `solve_event_dir`, falling crossing | `at_start > T::ZERO` to `at_start >= T::ZERO` | The added case is a zero at the step start, which `event_in_step` rejects with `g_start == T::ZERO` before it calls `g` or writes the state, so `found_at` is `None` in both forms. |
| `src/float.rs:105`, `f64_to_f32`, NaN and infinity magnitude | `0x7f80_0000 \| payload` to `^` | The payload is `0` or `(fraction >> 29) \| 0x0040_0000`, which is below `2^23` and has no bit in common with `0x7f80_0000`, so or and exclusive or are equal. |
| `src/float.rs:115`, `f64_to_f32`, implicit bit | `fraction \| (1 << 52)` to `^` | `fraction` is masked with `(1 << 52) - 1`, so bit 52 is never set and or and exclusive or are equal. |
| `src/float.rs:116`, `f64_to_f32`, subnormal branch | `exponent < 897` to `exponent <= 897` | At exponent 897 the subnormal branch computes `round_significand(significand, 926 - 897)`, which is the normal branch `((897 - 897) << 23) + round_significand(significand, 29)`. |
| `src/float.rs:125`, `f64_to_f32`, sign | `sign \| magnitude` to `^` | Every branch gives a magnitude of at most `0x7fff_ffff` and `sign` is `0` or bit 31, so the operands share no bit. |
| `src/rosenbrock23.rs:371`, `drive`, direction of the next step | `t1 > t0` to `t1 >= t0` | `drive` returns `Stats::default()` at the `t1 == t0` check before the loop, and `t0` and `t1` do not change in the loop, so the changed case is unreachable. |
| `src/solve.rs:233`, `solve_with`, `forward` | `t1 > t0` to `t1 >= t0` | `solve_with` returns `Stats::default()` at `t1 == t0` before this line, so the changed case is unreachable. |
| `src/tableau.rs:106`, `Tableau::step_order` | `error_order < order` to `<=` | When `error_order == order` both branches return the same value. |

The run also reports TIMEOUT for `src/solve.rs:243` (`-` to `+` and `/`) and `src/solve.rs:285` (`*` to
`+` and `/`). These mutants make the step size loop run without end, so the test run does not finish
and the mutant is detected; they are not in the count above.
