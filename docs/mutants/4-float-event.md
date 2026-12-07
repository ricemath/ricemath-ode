Previously uncaught: 11; killed by this row: 1; equivalent: 10.

The killed mutant is `src/float.rs:108`, `f64_to_f32`, `(fraction >> 29) | 0x0040_0000` to `^`:
`tests/mutants_4_float_event.rs` test `quiet_nan_stays_the_quiet_nan` sees infinity in place of NaN.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `src/control.rs:146`, `initial_step`, direction of `hs` | `t1 > t0` to `t1 >= t0` | Equal `t0` and `t1` return `InvalidInput` at the `t1 == t0` check before this comparison, so the changed case is unreachable. |
| `src/event.rs:322`, `solve_event_dir`, rising crossing | `at_start < T::ZERO` to `at_start <= T::ZERO` | The added case is a zero at the step start, which `event_in_step` rejects with `g_start == T::ZERO` before it calls `g` or writes the state, so `found_at` is `None` in both forms. |
| `src/event.rs:323`, `solve_event_dir`, falling crossing | `at_start > T::ZERO` to `at_start >= T::ZERO` | The added case is a zero at the step start, which `event_in_step` rejects with `g_start == T::ZERO` before it calls `g` or writes the state, so `found_at` is `None` in both forms. |
| `src/float.rs:105`, `f64_to_f32`, NaN and infinity magnitude | `0x7f80_0000 \| payload` to `^` | The payload is `0` or `(fraction >> 29) \| 0x0040_0000`, which is below `2^23` and has no bit in common with `0x7f80_0000`, so or and exclusive or are equal. |
| `src/float.rs:115`, `f64_to_f32`, implicit bit | `fraction \| (1 << 52)` to `^` | `fraction` is masked with `(1 << 52) - 1`, so bit 52 is never set and or and exclusive or are equal. |
| `src/float.rs:116`, `f64_to_f32`, subnormal branch | `exponent < 897` to `exponent <= 897` | At exponent 897 the subnormal branch computes `round_significand(significand, 926 - 897)`, which is the normal branch `((897 - 897) << 23) + round_significand(significand, 29)`. |
| `src/float.rs:125`, `f64_to_f32`, sign | `sign \| magnitude` to `^` | Every branch gives a magnitude of at most `0x7fff_ffff` and `sign` is `0` or bit 31, so the operands share no bit. |
| `src/rosenbrock23.rs:371`, `drive`, step direction | `t1 > t0` to `t1 >= t0` | `drive` returns at `t1 == t0` before the loop, so the changed case is unreachable. |
| `src/solve.rs:233`, `solve_with`, `forward` | `t1 > t0` to `t1 >= t0` | `solve_with` returns `Stats::default()` at `t1 == t0` before this line, so the changed case is unreachable. |
| `src/tableau.rs:106`, `Tableau::step_order` | `error_order < order` to `<=` | When `error_order == order` both branches return the same value. |
