//! NEON arithmetic with two f64 lanes or four f32 lanes per instruction.
use crate::Float;
use core::arch::aarch64::{
    vaddq_f32 as add32, vaddq_f64 as add64, vdivq_f32 as div32, vdivq_f64 as div64,
    vld1q_f32 as load32, vld1q_f64 as load64, vmulq_f32 as mul32, vmulq_f64 as mul64,
    vst1q_f32 as store32, vst1q_f64 as store64, vsubq_f32 as sub32, vsubq_f64 as sub64,
};

macro_rules! arithmetic {
    ($name:ident, $t:ty, $width:literal, $load:ident, $store:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "neon")]
        unsafe fn $name<T: Float>(a: &[T; 8], b: &[T; 8], op: u8) -> [T; 8] {
            let mut out = [T::ZERO; 8];
            for ((left, right), output) in a
                .chunks_exact($width)
                .zip(b.chunks_exact($width))
                .zip(out.chunks_exact_mut($width))
            {
                // SAFETY: T is the selected sealed float type and the chunk fits a vector.
                let left = unsafe { $load(left.as_ptr().cast::<$t>()) };
                // SAFETY: T is the selected sealed float type and the chunk fits a vector.
                let right = unsafe { $load(right.as_ptr().cast::<$t>()) };
                let value = match op {
                    0 => $add(left, right),
                    1 => $sub(left, right),
                    2 => $mul(left, right),
                    _ => $div(left, right),
                };
                // SAFETY: output contains one writable vector of the selected float type.
                unsafe { $store(output.as_mut_ptr().cast::<$t>(), value) };
            }
            out
        }
    };
}
arithmetic!(wide, f64, 2, load64, store64, add64, sub64, mul64, div64);
arithmetic!(narrow, f32, 4, load32, store32, add32, sub32, mul32, div32);

pub(super) fn apply<T: Float>(a: [T; 8], b: [T; 8], op: u8) -> [T; 8] {
    // Float is sealed to f32 and f64; their significand widths identify the type.
    if T::MANTISSA_DIGITS == 24 {
        // SAFETY: NEON is baseline on ARM64 and T is f32.
        unsafe { narrow(&a, &b, op) }
    } else {
        // SAFETY: NEON is baseline on ARM64 and T is f64.
        unsafe { wide(&a, &b, op) }
    }
}
