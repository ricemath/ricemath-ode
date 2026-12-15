//! Optional batch arithmetic. The scalar operations define each lane.
#[cfg(target_arch = "x86_64")]
mod x86_64;
use crate::Float;
#[cfg(feature = "std")]
std::thread_local! { pub(crate) static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        !FORCE_SCALAR.get() && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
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
                #[cfg(target_arch = "x86_64")]
                if available() {
                    return Self(x86_64::apply(self.0, rhs.0, $op));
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

/// Force scalar batch calls on the current thread. Used to test dispatch.
/// # Usage
/// Pass true before testing scalar calls; pass false to restore dispatch.
/// # Errors
/// Cannot fail.
/// # Examples
/// ```
/// # #[cfg(feature = "std")]
/// ricemath_ode::batch::force_scalar_for_tests(false);
/// ```
/// # See also
/// [`crate::batch_kernel`].
#[cfg(feature = "std")]
#[doc(hidden)]
pub fn force_scalar_for_tests(force: bool) {
    FORCE_SCALAR.set(force);
}
