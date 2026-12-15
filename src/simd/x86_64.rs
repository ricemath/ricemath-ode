//! AVX2 arithmetic with separate multiply and add instructions.
use crate::Float;
use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

macro_rules! arithmetic {
    ($name:ident, $t:ty, $n:literal, $load:ident, $store:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name(a: &[$t; $n], b: &[$t; $n], op: u8) -> [$t; $n] {
            // SAFETY: each input array has one full vector of readable elements.
            let left = unsafe { $load(a.as_ptr()) };
            // SAFETY: each input array has one full vector of readable elements.
            let right = unsafe { $load(b.as_ptr()) };
            let value = match op {
                0 => $add(left, right),
                1 => $sub(left, right),
                2 => $mul(left, right),
                _ => $div(left, right),
            };
            let mut out = [0.0; $n];
            // SAFETY: out has one full vector of writable elements.
            unsafe {
                $store(out.as_mut_ptr(), value);
            }
            out
        }
    };
}
arithmetic!(
    wide,
    f64,
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd
);
arithmetic!(
    narrow,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps
);

pub(super) fn apply<T: Float>(a: [T; 8], b: [T; 8], op: u8) -> [T; 8] {
    // Callers check AVX2 before entering this module. Conversion is exact for
    // finite inputs of the selected type. Nonfinite outputs use the scalar path.
    if T::MANTISSA_DIGITS == 24 {
        let a = a.map(|v| <f32 as Float>::from_f64(v.to_f64()));
        let b = b.map(|v| <f32 as Float>::from_f64(v.to_f64()));
        // SAFETY: the caller checked AVX2; the inputs are full arrays.
        unsafe { narrow(&a, &b, op) }.map(|v| T::from_f64(f64::from(v)))
    } else {
        let a = core::array::from_fn(|i| a.get(i).copied().unwrap_or(T::ZERO).to_f64());
        let b = core::array::from_fn(|i| b.get(i).copied().unwrap_or(T::ZERO).to_f64());
        // SAFETY: the caller checked AVX2; the inputs are full arrays.
        let result = unsafe { wide(&a, &b, op) };
        core::array::from_fn(|i| T::from_f64(result.get(i).copied().unwrap_or(0.0)))
    }
}
