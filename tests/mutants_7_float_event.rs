//! Tests that hold the code facts behind the equivalent mutants of
//! `docs/mutants/7-float-event.md`.
//!
//! No test can kill these mutants. The facts of the nine sites that `docs/mutants/6-float-event.md`
//! already lists are held by `tests/mutants_5_float_control.rs` and
//! `tests/mutants_6_float_event.rs`. This file holds the fact of the new site in
//! `src/rosenbrock23.rs`: the direction test `t1 > t0` in the adaptive loop is reached only when
//! `t1 != t0`. Expected values are exact integers or exact sums of `1.0`.

use ricemath_ode::rosenbrock23::{rosenbrock23, rosenbrock23_work_len};
use ricemath_ode::{Options, Stats};

// Integrate y' = 1 from y(0) = 0 over (t0, t1) and count the calls of `f` and the Jacobian.
fn constant_rate(t0: f64, t1: f64) -> (Stats, f64, u32, u32) {
    let mut f_calls = 0_u32;
    let mut j_calls = 0_u32;
    let mut y = [0.0];
    let stats = rosenbrock23(
        |_: f64, _: &[f64], d: &mut [f64]| {
            f_calls += 1;
            d[0] = 1.0;
        },
        |_: f64, _: &[f64], jy: &mut [f64], jt: &mut [f64]| {
            j_calls += 1;
            jy[0] = 0.0;
            jt[0] = 0.0;
        },
        t0,
        t1,
        &mut y,
        &Options::default(),
        &mut [0.0; rosenbrock23_work_len(1)],
        &mut [0; 1],
    )
    .expect("constant rate");
    (stats, y[0], f_calls, j_calls)
}

#[test]
fn rosenbrock23_returns_at_equal_ends_before_the_direction() {
    // `src/rosenbrock23.rs:371`: at `t1 == t0` `drive` returns `Stats::default()` before it
    // calls `f`, so the loop with `t1 > t0` never sees equal ends.
    for t in [0.0, 1.0, -2.5] {
        let (stats, y, f_calls, j_calls) = constant_rate(t, t);
        assert_eq!(stats, Stats::default());
        assert_eq!(y.to_bits(), 0.0_f64.to_bits());
        assert_eq!((f_calls, j_calls), (0, 0));
    }
}

#[test]
fn rosenbrock23_moves_in_both_directions() {
    // Both arms of the direction test are reached when the ends differ: y(t1) = t1 - t0.
    let (forward, y_forward, _, _) = constant_rate(0.0, 1.0);
    assert_eq!(y_forward.to_bits(), 1.0_f64.to_bits());
    assert!(forward.accepted > 0);
    let (backward, y_backward, _, _) = constant_rate(1.0, 0.0);
    assert_eq!(y_backward.to_bits(), (-1.0_f64).to_bits());
    assert!(backward.accepted > 0);
}
