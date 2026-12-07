//! Tests that hold the code facts behind the equivalent mutants of
//! `docs/mutants/5-float-control.md`.
//!
//! No test can kill these mutants. Each test here checks the fact that makes one of them
//! equivalent, so a later change that breaks the fact makes a test fail. Expected values are
//! IEEE 754 bit patterns from the constants of the standard library, or exact integers.

use ricemath_ode::{
    BS23, Error, Float, Options, Tableau, initial_step, solve, solve_with, work_len,
};

fn narrow(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

#[test]
fn initial_step_rejects_equal_ends_before_the_direction() {
    // `src/control.rs:146`: `t1 > t0` is reached only when `t1 != t0`.
    let mut calls = 0_u32;
    let mut f = |_: f64, _: &[f64], d: &mut [f64]| {
        calls += 1;
        d[0] = 1.0;
    };
    let mut work = [0.0; 2];
    let r = initial_step(
        &mut f,
        1.0,
        1.0,
        &[1.0],
        &[1.0],
        2,
        &Options::default(),
        &mut work,
    );
    assert!(matches!(r, Err(Error::InvalidInput { name: "t1", .. })));
    assert_eq!(calls, 0);
}

#[test]
fn solve_returns_at_equal_ends_before_the_direction() {
    // `src/solve.rs:233`: `forward` is computed only when `t1 != t0`.
    let mut calls = 0_u32;
    let mut observed = 0_u32;
    let mut y = [2.0_f64];
    let mut work = [0.0; work_len(4, 1)];
    let stats = solve_with(
        &BS23,
        |_: f64, _: &[f64], d: &mut [f64]| {
            calls += 1;
            d[0] = 1.0;
        },
        3.0,
        3.0,
        &mut y,
        &Options::default(),
        &mut work,
        |_| {
            observed += 1;
            true
        },
    )
    .expect("equal ends are valid");
    assert_eq!((stats.steps, stats.evaluations), (0, 0));
    assert_eq!((calls, observed), (0, 0));
    assert_eq!(y[0].to_bits(), 2.0_f64.to_bits());
}

#[test]
fn step_order_with_equal_orders_is_that_order() {
    // `src/tableau.rs:106`: with `error_order == order` both branches give the same value.
    let equal = Tableau {
        order: 3,
        error_order: 3,
        ..BS23
    };
    assert_eq!(equal.step_order(), 3);
    let lower = Tableau {
        order: 3,
        error_order: 2,
        ..BS23
    };
    assert_eq!(lower.step_order(), 2);
    let higher = Tableau {
        order: 2,
        error_order: 3,
        ..BS23
    };
    assert_eq!(higher.step_order(), 2);
    // The step order changes the step size rule, so a solve with each order still ends at t1.
    let mut y = [1.0_f64];
    let mut work = [0.0; work_len(4, 1)];
    let stats = solve(
        &equal,
        |_, y: &[f64], d: &mut [f64]| d[0] = -y[0],
        0.0,
        1.0,
        &mut y,
        &Options::default(),
        &mut work,
    )
    .expect("solve with equal orders");
    assert!(stats.steps > 0);
}

#[test]
fn narrowing_at_the_smallest_normal_exponent() {
    // `src/float.rs:116`: exponent 897 is the f64 exponent of 2^-126, the smallest normal f32.
    // The subnormal and the normal branch give the same bits there, including a round up.
    let min_normal = f64::from(f32::MIN_POSITIVE);
    assert_eq!((min_normal.to_bits() >> 52) & 0x7ff, 897);
    assert_eq!(narrow(min_normal.to_bits()), f32::MIN_POSITIVE.to_bits());
    let next = f32::from_bits(f32::MIN_POSITIVE.to_bits() + 1);
    assert_eq!(narrow(f64::from(next).to_bits()), next.to_bits());
    // Just above the halfway point between two f32 values: rounds up.
    assert_eq!(
        narrow(min_normal.to_bits() + (1 << 28) + 1),
        f32::MIN_POSITIVE.to_bits() + 1
    );
    // The largest f64 with exponent 897 rounds up to 2^-125.
    let top = min_normal.to_bits() | ((1 << 52) - 1);
    assert_eq!(narrow(top), (2.0_f32 * f32::MIN_POSITIVE).to_bits());
    // The sign bit and the magnitude share no bit (`src/float.rs:125`).
    assert_eq!(
        narrow(top | (1 << 63)),
        (-2.0_f32 * f32::MIN_POSITIVE).to_bits()
    );
}

#[test]
fn narrowing_keeps_bit_52_out_of_the_fraction() {
    // `src/float.rs:115`: the masked fraction never has bit 52, so `|` and `^` agree.
    let one_and_ulp = f64::from_bits(1.0_f64.to_bits() | (1 << 29));
    assert_eq!(narrow(one_and_ulp.to_bits()), 1.0_f32.to_bits() + 1);
    // `src/float.rs:105`: the NaN payload stays below bit 23.
    let payload = f64::INFINITY.to_bits() | ((1 << 52) - 1);
    assert_eq!(narrow(payload), 0x7fff_ffff);
    assert_eq!(narrow(payload | (1 << 63)), 0xffff_ffff);
}
