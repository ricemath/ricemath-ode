//! AVX2 arithmetic with separate multiply and add instructions.
use crate::Float;
use core::arch::x86_64::{
    _mm256_add_pd as add64, _mm256_add_ps as add32, _mm256_div_pd as div64, _mm256_div_ps as div32,
    _mm256_loadu_pd as load64, _mm256_loadu_ps as load32, _mm256_mul_pd as mul64,
    _mm256_mul_ps as mul32, _mm256_storeu_pd as store64, _mm256_storeu_ps as store32,
    _mm256_sub_pd as sub64, _mm256_sub_ps as sub32,
};

macro_rules! arithmetic {
    ($name:ident, $t:ty, $load:ident, $store:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name<T: Float>(a: &[T; 8], b: &[T; 8], op: u8) -> [T; 8] {
            // SAFETY: the caller selected the matching sealed float type; eight elements fit.
            let left = unsafe { $load(a.as_ptr().cast::<$t>()) };
            // SAFETY: the caller selected the matching sealed float type; eight elements fit.
            let right = unsafe { $load(b.as_ptr().cast::<$t>()) };
            let value = match op {
                0 => $add(left, right),
                1 => $sub(left, right),
                2 => $mul(left, right),
                _ => $div(left, right),
            };
            let mut out = [T::ZERO; 8];
            // SAFETY: out has eight writable elements of the selected float type.
            unsafe {
                $store(out.as_mut_ptr().cast::<$t>(), value);
            }
            out
        }
    };
}
arithmetic!(wide, f64, load64, store64, add64, sub64, mul64, div64);
arithmetic!(narrow, f32, load32, store32, add32, sub32, mul32, div32);

pub(super) fn apply<T: Float>(a: [T; 8], b: [T; 8], op: u8) -> [T; 8] {
    // Float is sealed to f32 and f64; their significand widths identify the type.
    if T::MANTISSA_DIGITS == 24 {
        // SAFETY: the caller checked AVX2 and T is f32.
        unsafe { narrow(&a, &b, op) }
    } else {
        // SAFETY: the caller checked AVX2 and T is f64.
        unsafe { wide(&a, &b, op) }
    }
}
