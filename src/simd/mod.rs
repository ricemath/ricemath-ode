//! Optional batch arithmetic. The scalar operations define each lane.
#[cfg(target_arch = "x86_64")]
mod x86_64;
#[cfg(target_arch = "x86_64")]
use x86_64 as native;
#[cfg(target_arch = "aarch64")]
mod aarch64;
use crate::Float;
#[cfg(target_arch = "aarch64")]
use aarch64 as native;
#[cfg(feature = "std")]
std::thread_local! { pub(crate) static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        !FORCE_SCALAR.get() && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    {
        !FORCE_SCALAR.get()
    }
    #[cfg(all(not(feature = "std"), target_arch = "aarch64"))]
    {
        true
    }
    #[cfg(not(any(target_arch = "aarch64", all(feature = "std", target_arch = "x86_64"))))]
    {
        false
    }
}

#[derive(Clone, Copy)]
pub(crate) struct V<T: Float>(pub(crate) [T; 8]);
impl<T: Float> V<T> {
    pub(crate) fn fill(value: T) -> Self {
        Self([value; 8])
    }
    pub(crate) fn gather(mut f: impl FnMut(usize) -> T) -> Self {
        Self(core::array::from_fn(&mut f))
    }
}
macro_rules! operation {
    ($trait:ident, $method:ident, $op:literal) => {
        impl<T: Float> core::ops::$trait for V<T> {
            type Output = Self;
            fn $method(self, rhs: Self) -> Self {
                #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
                if available() {
                    return Self(native::apply(self.0, rhs.0, $op));
                }
                Self::gather(|i| {
                    let a = self.0.get(i).copied().unwrap_or(T::ZERO);
                    let b = rhs.0.get(i).copied().unwrap_or(T::ZERO);
                    core::ops::$trait::$method(a, b)
                })
            }
        }
    };
}
operation!(Add, add, 0);
operation!(Sub, sub, 1);
operation!(Mul, mul, 2);
operation!(Div, div, 3);

#[cfg(feature = "std")]
pub(crate) fn force_scalar_for_tests(force: bool) {
    FORCE_SCALAR.set(force);
}
