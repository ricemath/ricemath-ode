Previously uncaught: 6; killed by this row: 5; equivalent: 1.

| Location | Mutation | Classification and reason |
|---|---|---|
| `src/dense.rs:129`, `solve_dense` | `*` to `/` | Killed: division underflows a positive pending-time distance to zero and samples the previous polynomial, producing NaN instead of a finite sample in `dense_does_not_sample_a_future_step_when_ratio_underflows`. |
| `src/dense.rs:129`, `solve_dense` | `s.t1 - s.t0` to `s.t1 + s.t0` | Killed: a forward interval with negative endpoints reverses the pending-time comparison and leaves output entries unwritten in `dense_negative_times`. |
| `src/fixed.rs:334`, `solve_fixed_richardson` | accepted-count `+` to `*` | Killed: the one-step coarse run and two-step fine run accept three steps in total, whereas multiplication reports two, in `richardson_counts_both_runs`. |
| `src/options.rs:85`, `Options::validate` | `+` to `*` | Killed: either tolerance may be zero when the other is positive, as checked by `tolerance_boundaries`. |
| `src/options.rs:85`, `Options::validate` | `+` to `-` | Killed: equal positive tolerances are valid, as checked by `tolerance_boundaries`. |
| `src/tableau.rs:106`, `Tableau::step_order` | `<` to `<=` | Equivalent: the only changed branch occurs when `error_order == order`, and both branches return that same `u32` value. |

All named tests are in `tests/mutants_2_dense_options.rs`; the tolerance,
negative-time and Richardson checks run for both `f32` and `f64`.
Tolerance checks include both signs of zero: either may accompany a positive
tolerance, while every combination of two signed zeros is rejected as `atol`.
The integration file also replays the existing RK4 fixed-step reference rows.
`step_order_at_equal_and_neighboring_orders` checks equal orders at zero, one
and `u32::MAX`, as well as both unequal branches; the equivalence argument
holds for every integer equality, independently of these examples.
No production code or fixture is changed.

Validation with cargo-mutants 27.1.0 over all four requested source files:
195 mutants tested, 191 caught, three unviable, one missed (the equivalent
tableau comparison), zero timeouts. This includes the five listed mutations
classified as killed above. The unmutated regression target passes all six
tests in 0.02 seconds.
Repeating the command with `--iterate` excluded the 194 caught or unviable
cases and again reported only the equivalent tableau comparison as missed.

The project gate passes all checks preceding execution of the XLL Wine harness,
including the Rust default and no_std suites and all 89 Python tests.
It cannot finish in this sandbox: Wine reports
`wineserver: mkdir /run/user/1000/wine: Read-only file system`, even with a
writable `XDG_RUNTIME_DIR`. A writable `XDG_CACHE_HOME` under `target/` was
also needed for staticcheck. The gate did not print `GATE GREEN`; the remaining
check is the XLL UDF harness under Wine on a host with a writable runtime path.
