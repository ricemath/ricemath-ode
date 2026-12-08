//! Tests that hold the code facts behind the equivalent mutants of
//! `docs/mutants/6-float-event.md`.
//!
//! No test can kill these mutants. Each test here checks the fact that makes one of them
//! equivalent, so a later change that breaks the fact makes a test fail. Expected values are
//! IEEE 754 bit patterns from the constants of the standard library, or exact integers.

use ricemath_ode::event::{EventOptions, solve_event_dir};
use ricemath_ode::{BS23, Float, Options, work_len};

fn narrow(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

// Integrate y' = 1 from y(0) = 0 to t = 1 with g = sign * y, which is zero at the start of the
// first step and moves away from zero in `direction`. Returns (found, y(1), g calls, accepted).
fn zero_at_start(sign: f64, direction: i8) -> (bool, f64, u32, u32) {
    let options = Options::default();
    let mut event_options = EventOptions::new(&options);
    event_options.direction = direction;
    let mut y = [0.0_f64];
    let mut work = vec![0.0; work_len(4, 1) + 1];
    let mut g_calls = 0_u32;
    let event = solve_event_dir(
        &BS23,
        |_: f64, _: &[f64], d: &mut [f64]| d[0] = 1.0,
        |_: f64, s: &[f64]| {
            g_calls += 1;
            sign * s[0]
        },
        0.0,
        1.0,
        &mut y,
        &event_options,
        &mut work,
    )
    .unwrap();
    (event.found, y[0], g_calls, event.stats.accepted)
}

#[test]
fn rising_event_ignores_a_zero_at_the_step_start() {
    // `src/event.rs:322`: a zero `at_start` gives no event and no extra call of `g`, as
    // `event_in_step` returns `None` at `g_start == 0` before it calls `g`.
    let (found, y, g_calls, accepted) = zero_at_start(1.0, 1);
    assert!(!found);
    assert_eq!(y.to_bits(), 1.0_f64.to_bits());
    assert_eq!(g_calls, accepted + 1);
}

#[test]
fn falling_event_ignores_a_zero_at_the_step_start() {
    // `src/event.rs:323`: same fact for the falling direction.
    let (found, y, g_calls, accepted) = zero_at_start(-1.0, -1);
    assert!(!found);
    assert_eq!(y.to_bits(), 1.0_f64.to_bits());
    assert_eq!(g_calls, accepted + 1);
}

#[test]
fn narrowing_sets_the_sign_bit_over_the_largest_magnitudes() {
    // `src/float.rs:105` and `:125`: the payload has no bit of 0x7f80_0000, and the
    // magnitude has no bit of the sign, so every bit of the result is set exactly once.
    assert_eq!(narrow(f64::from_bits(0x7fff_ffff_ffff_ffff)), 0x7fff_ffff);
    assert_eq!(narrow(f64::from_bits(0xffff_ffff_ffff_ffff)), 0xffff_ffff);
    assert_eq!(narrow(f64::NEG_INFINITY), f32::NEG_INFINITY.to_bits());
    assert_eq!(narrow(-f64::MAX), f32::NEG_INFINITY.to_bits());
    assert_eq!(narrow(-f64::from(f32::MAX)), (-f32::MAX).to_bits());
}

#[test]
fn narrowing_is_exact_at_the_exponent_limits() {
    // `src/float.rs:115` and `:116`: values at the first normal exponent (897), the last
    // subnormal exponent (896) and the last finite exponent (1150), with exact results.
    let min_normal = f32::MIN_POSITIVE.to_bits();
    for (bits, expected) in [
        (0x3810_0000_0000_0000_u64, min_normal), // 2^-126
        (0x381f_ffff_ffff_ffff, (2.0 * f32::MIN_POSITIVE).to_bits()), // carry to 2^-125
        (0x380f_ffff_ffff_ffff, min_normal),     // carry to 2^-126
        (0x380f_ffff_c000_0000, min_normal - 1), // 2^-126 - 2^-149, largest subnormal
        (0x47ef_ffff_e000_0000, f32::MAX.to_bits()), // (2 - 2^-23) * 2^127
        (0x47ef_ffff_f000_0000, f32::INFINITY.to_bits()), // tie above f32::MAX, to even
    ] {
        assert_eq!(narrow(f64::from_bits(bits)), expected, "{bits:#018x}");
        assert_eq!(
            narrow(-f64::from_bits(bits)),
            expected | 0x8000_0000,
            "-{bits:#018x}"
        );
    }
}
