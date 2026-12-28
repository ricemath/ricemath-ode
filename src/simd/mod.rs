//! Run-time choice of the batch kernel. The AVX2 and NEON arithmetic kernels were removed: they were
//! slower than the scalar loop (see `docs/benchmarks.md`), so the batch functions use the scalar kernel.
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

#[cfg(feature = "std")]
pub(crate) fn force_scalar_for_tests(force: bool) {
    FORCE_SCALAR.set(force);
}
