//! Tests that hold the code facts behind the equivalent mutants of
//! `docs/mutants/8-float-event.md`.
//!
//! No test can kill these mutants. The facts of the ten sites are also held by
//! `tests/mutants_5_float_control.rs`, `tests/mutants_6_float_event.rs` and
//! `tests/mutants_7_float_event.rs`. This file adds the widest case of the two event sites: `g` is
//! zero at the start of every step, in a forward and in a backward run. Expected values are exact
//! sums of `1.0` and exact integers.

use ricemath_ode::event::{EventOptions, solve_event_dir};
use ricemath_ode::{BS23, Options, work_len};

#[test]
fn directed_event_never_counts_a_zero_at_a_step_start() {
    // `src/event.rs:322` and `:323`: with `g == 0` everywhere, the changed comparison passes the
    // direction test on every step, but `event_in_step` returns `None` at `g_start == 0` before it
    // calls `g`. So `g` runs once at the start and once for each accepted step.
    for direction in [1, -1] {
        for (t0, t1) in [(0.0, 1.0), (1.0, 0.0)] {
            let options = Options::default();
            let mut y = [0.0_f64];
            let mut work = [0.0; work_len(4, 1) + 1];
            let mut g_calls = 0_u32;
            let event = solve_event_dir(
                &BS23,
                |_: f64, _: &[f64], d: &mut [f64]| d[0] = 1.0,
                |_: f64, _: &[f64]| {
                    g_calls += 1;
                    0.0
                },
                t0,
                t1,
                &mut y,
                &EventOptions::new(&options).with_direction(direction),
                &mut work,
            )
            .expect("constant rate");
            assert!(!event.found);
            assert_eq!(event.t.to_bits(), t1.to_bits());
            assert_eq!(y[0].to_bits(), (t1 - t0).to_bits());
            assert!(event.stats.accepted > 1);
            assert_eq!(g_calls, event.stats.accepted + 1);
        }
    }
}
