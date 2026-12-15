Previously uncaught: 10; killed by this row: 0; equivalent: 10.

No test can tell these 10 mutants from the real code. Each line below names the code fact that makes the result equal.

| Location | Mutation | Reason |
|---|---|---|
| src/control.rs `initial_step` (`let hs = if t1 > t0`) | `>` to `>=` | `initial_step` returns an error when `t1 == t0` earlier in the function, so the two operators differ only on an input that never reaches the line. |
| src/event.rs `solve_event_dir` (`1 => at_start < ZERO && at_end >= ZERO`) | `<` to `<=` | When `at_start` is 0, `crossing` becomes true, but `event_in_step` returns `None` at once for `g_start == 0`, so `found_at` stays `None` as before. |
| src/event.rs `solve_event_dir` (`-1 => at_start > ZERO && at_end <= ZERO`) | `>` to `>=` | When `at_start` is 0, `crossing` becomes true, but `event_in_step` returns `None` at once for `g_start == 0`, so `found_at` stays `None` as before. |
| src/float.rs `f64_to_f32` (`0x7f80_0000 \| if fraction == 0 {..}`) | `\|` to `^` | The `if` value is at most `0x007f_ffff`, so it shares no bit with `0x7f80_0000`, and `\|` and `^` give the same sum. |
| src/float.rs `f64_to_f32` (`fraction \| (1_u64 << 52)`) | `\|` to `^` | `fraction` is masked to 52 bits, so it never has bit 52 set, and `\|` and `^` give the same value. |
| src/float.rs `f64_to_f32` (`if exponent < 897`) | `<` to `<=` | At exponent 897 the subnormal branch calls `round_significand(significand, 29)` and the normal branch adds `(897 - 897) << 23 = 0` to the same call, so the results are equal. |
| src/float.rs `f64_to_f32` (`sign \| magnitude`) | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff`, so the two share no bit. |
| src/rosenbrock23.rs `drive` (`else if t1 > t0`) | `>` to `>=` | `drive` returns `Ok` when `t1 == t0` before the loop, so the two operators differ only on an input that never reaches the line. |
| src/solve.rs `solve_with` (`let forward = t1 > t0`) | `>` to `>=` | `solve_with` returns `Ok` when `t1 == t0` before this line, so the two operators differ only on an input that never reaches it. |
| src/tableau.rs `Tableau::step_order` (`error_order < order`) | `<` to `<=` | When `error_order == order` both branches return that same value, so the result is equal. |
