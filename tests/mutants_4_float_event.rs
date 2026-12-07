//! Tests that kill the uncaught mutants of the f64 to f32 narrowing in `src/float.rs`.
//!
//! Every expected value is an IEEE 754 bit pattern built from the `f32` and `f64`
//! constants of the standard library: the quiet bit, the payload bits and the sign bit.
//! The equivalent mutants of this row are listed in `docs/mutants/4-float-event.md`.

use ricemath_ode::Float;

const F64_SIGN: u64 = 1 << 63;
const F32_SIGN: u32 = 1 << 31;

fn narrow(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

#[test]
fn quiet_nan_stays_the_quiet_nan() {
    // The quiet bit is already set in the input: an exclusive or would clear it and
    // give infinity.
    let out = <f32 as Float>::from_f64(f64::NAN);
    assert!(out.is_nan());
    assert_eq!(out.to_bits(), f32::NAN.to_bits());
}

#[test]
fn quiet_nan_keeps_its_high_payload_bit() {
    // Fraction bit 29 of an f64 is the low fraction bit of the f32 result.
    assert_eq!(
        narrow(f64::NAN.to_bits() | (1 << 29)),
        f32::NAN.to_bits() | 1
    );
    assert_eq!(
        narrow(F64_SIGN | f64::NAN.to_bits() | (1 << 29)),
        F32_SIGN | f32::NAN.to_bits() | 1
    );
}

#[test]
fn signaling_nan_is_quieted() {
    let signaling = f64::INFINITY.to_bits() | (1 << 29);
    assert!(f64::from_bits(signaling).is_nan());
    assert_eq!(narrow(signaling), f32::NAN.to_bits() | 1);
}

#[test]
fn infinities_and_signed_zeros_keep_their_bits() {
    assert_eq!(narrow(f64::INFINITY.to_bits()), f32::INFINITY.to_bits());
    assert_eq!(
        narrow(f64::NEG_INFINITY.to_bits()),
        f32::NEG_INFINITY.to_bits()
    );
    assert_eq!(narrow(0.0_f64.to_bits()), 0.0_f32.to_bits());
    assert_eq!(narrow((-0.0_f64).to_bits()), (-0.0_f32).to_bits());
}

#[test]
fn boundary_between_subnormal_and_normal_is_exact() {
    // The smallest normal f32 and the largest subnormal f32 are both exact in f64.
    let min_normal = f32::MIN_POSITIVE;
    let max_subnormal = f32::from_bits(min_normal.to_bits() - 1);
    for v in [min_normal, max_subnormal, -min_normal, -max_subnormal] {
        assert_eq!(narrow(f64::from(v).to_bits()), v.to_bits());
    }
}
