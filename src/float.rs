//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//!
//! Design point D1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a method gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the methods accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `v`.
    fn from_u32(v: u32) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `self` raised to the power `e` (libm).
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

// Round a binary significand to nearest, with ties to an even low bit.
// The conversion below uses shifts from 29 through 53.
fn round_significand(value: u64, shift: u64) -> u64 {
    let high = value >> shift;
    let remainder = value & ((1_u64 << shift) - 1);
    let halfway = 1_u64 << (shift - 1);
    high + u64::from(remainder > halfway || (remainder == halfway && high & 1 != 0))
}

fn f64_to_f32(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = if v.is_sign_negative() { 1_u32 << 31 } else { 0 };
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & ((1_u64 << 52) - 1);
    let magnitude = if exponent == 0x7ff {
        // Preserve the high payload bits and quiet NaNs, as with a narrowing cast.
        0x7f80_0000
            | if fraction == 0 {
                0
            } else {
                (fraction >> 29) | 0x0040_0000
            }
    } else if exponent > 1150 {
        0x7f80_0000
    } else if exponent < 873 {
        0
    } else {
        let significand = fraction | (1_u64 << 52);
        if exponent <= 897 {
            // Subnormals have fixed spacing 2^-149, including the tie at 2^-150.
            round_significand(significand, 926 - exponent)
        } else {
            // A carry from rounding advances the exponent, including to infinity.
            ((exponent - 897) << 23) + round_significand(significand, 29)
        }
    };
    // Every branch above produces at most 0x7fff_ffff.
    f32::from_bits(sign ^ u32::try_from(magnitude).unwrap_or(0))
}

fn f64_to_f64(v: f64) -> f64 {
    v
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $sqrt:path, $pow:path, $exp:path, $sin:path, $cos:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const NAN: Self = <$t>::NAN;
            const INFINITY: Self = <$t>::INFINITY;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                $from(f64::from(v))
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $pow(self, e)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    f64_to_f32,
    f64::from,
    libm::sqrtf,
    libm::powf,
    libm::expf,
    libm::sinf,
    libm::cosf
);
impl_float!(
    f64,
    u64,
    f64_to_f64,
    f64_to_f64,
    libm::sqrt,
    libm::pow,
    libm::exp,
    libm::sin,
    libm::cos
);

/// The length `n` as a value of `T` (`n` above `u32::MAX` gives `u32::MAX`).
pub(crate) fn from_len<T: Float>(n: usize) -> T {
    T::from_u32(u32::try_from(n).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::{Float, from_len};

    #[test]
    fn narrowing_rounds_boundaries_to_even() {
        // Sweep every finite exponent and representative even/odd significands.
        for exponent in 0_u32..255 {
            for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe, 0x007f_ffff] {
                let low = f32::from_bits((exponent << 23) | fraction);
                let high = f32::from_bits(low.to_bits() + 1);
                if high.is_infinite() {
                    continue;
                }
                let midpoint = f64::from(low).midpoint(f64::from(high));
                let tie = if low.to_bits() & 1 == 0 { low } else { high };
                for (value, expected) in [
                    (f64::from(low), low),
                    (f64::from(high), high),
                    (f64::from_bits(midpoint.to_bits() - 1), low),
                    (midpoint, tie),
                    (f64::from_bits(midpoint.to_bits() + 1), high),
                ] {
                    assert_eq!(
                        <f32 as Float>::from_f64(value).to_bits(),
                        expected.to_bits()
                    );
                    assert_eq!(
                        <f32 as Float>::from_f64(-value).to_bits(),
                        (-expected).to_bits()
                    );
                }
            }
        }
    }

    #[test]
    fn narrowing_handles_overflow_and_special_values() {
        let overflow = f64::from(f32::MAX) + f64::from_bits(1126_u64 << 52);
        assert_eq!(
            <f32 as Float>::from_f64(overflow).to_bits(),
            f32::INFINITY.to_bits()
        );
        assert_eq!(
            <f32 as Float>::from_f64(f64::from_bits(overflow.to_bits() - 1)).to_bits(),
            f32::MAX.to_bits()
        );
        for value in [0.0, -0.0, f64::INFINITY, f64::NEG_INFINITY] {
            let expected = if value.is_infinite() {
                f32::INFINITY
            } else {
                0.0
            };
            let expected = if value.is_sign_negative() {
                -expected
            } else {
                expected
            };
            assert_eq!(
                <f32 as Float>::from_f64(value).to_bits(),
                expected.to_bits()
            );
        }
        for bits in [1, (1_u64 << 52) - 1, 0x7fef_ffff_ffff_ffff] {
            let expected = if bits < 1_u64 << 52 {
                0.0_f32
            } else {
                f32::INFINITY
            };
            assert_eq!(
                <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits(),
                expected.to_bits()
            );
        }
        for payload in [1, 1_u64 << 29, (1_u64 << 52) - 1] {
            for sign in [0, 1_u64 << 63] {
                let value = f64::from_bits(sign | 0x7ff0_0000_0000_0000 | payload);
                let result = <f32 as Float>::from_f64(value);
                assert!(result.is_nan());
                assert_eq!(result.is_sign_negative(), value.is_sign_negative());
            }
        }
    }

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64).to_bits(), 2.0_f64.to_bits());
        assert_eq!(Float::sqrt(9.0_f32).to_bits(), 3.0_f32.to_bits());
        assert_eq!(Float::powf(2.0_f64, 10.0).to_bits(), 1024.0_f64.to_bits());
        assert_eq!(Float::exp(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::sin(0.0_f64).to_bits(), 0.0_f64.to_bits());
        assert_eq!(Float::cos(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32).to_bits(), 2.5_f32.to_bits());
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(
            <f32 as Float>::from_u32(16_777_217).to_bits(),
            16_777_216.0_f32.to_bits()
        );
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert_eq!(from_len::<f64>(7).to_bits(), 7.0_f64.to_bits());
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f64 as Float>::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(Float::min(1.0_f64, 2.0).to_bits(), 1.0_f64.to_bits());
        assert_eq!(Float::max(1.0_f32, 2.0).to_bits(), 2.0_f32.to_bits());
        assert_eq!(<f64 as Float>::ZERO.to_bits(), 0);
        assert_eq!(<f32 as Float>::ONE.to_bits(), 1.0_f32.to_bits());
    }
}
