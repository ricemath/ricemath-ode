//! Independent scalar calls in batches of at most 64 lanes. No work memory is allocated.
mod kernel;
#[cfg(feature = "simd")]
mod vector;
use crate::{Accepted, Float};
/// An outer slice has the wrong number of lanes. No output has been written.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BatchError {
    /// The argument with the wrong length.
    pub name: &'static str,
    /// The number of lanes in the first argument.
    pub expected: usize,
    /// The number of lanes in this argument.
    pub found: usize,
}
impl core::fmt::Display for BatchError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            name,
            expected,
            found,
        } = self;
        write!(f, "{name}: expected {expected} lanes, found {found}")
    }
}
impl core::error::Error for BatchError {}
fn lengths(expected: usize, arguments: &[(&'static str, usize)]) -> Result<(), BatchError> {
    if let Some(&(name, found)) = arguments.iter().find(|(_, found)| *found != expected) {
        return Err(BatchError {
            name,
            expected,
            found,
        });
    }
    Ok(())
}
/// Tells you which implementation runs the batch calls.
///
/// The batch implementation in use.
/// # Usage
/// Each lane keeps the scalar operation order.
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_ode::batch_kernel()));
/// ```
/// # Errors
/// Cannot fail.
/// # How it fits
/// It describes the implementation of [`error_norm_batch`](crate::error_norm_batch()) and
/// [`hermite_batch`](crate::hermite_batch()).
/// # See also
/// [`error_norm_batch`], [`hermite_batch`].
///
/// # References
///
/// - Method: `docs/methods/batch.md#batch_kernel`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}
/// Computes the error norm of many steps at once. Each lane gives the same result as a call of
/// `error_norm`.
///
/// Evaluate error norms with the bits of [`crate::error_norm`].
/// # Usage
/// Outer lengths equal `err.len()`. Each lane retains the scalar rules for empty
/// vectors, truncated states, NaN and infinity. Uses at most 64 lanes, no allocation.
/// # Errors
/// Returns [`BatchError`] for the first length mismatch before any write; no lane errors.
/// # Examples
/// ```
/// ricemath_ode::error_norm_batch(&[&[2.0]], &[&[1.0]], &[&[1.0]], &[1.0], &[0.0], &mut [0.0_f64])?;
/// # Ok::<(), ricemath_ode::BatchError>(())
/// ```
/// # How it fits
/// It repeats [`error_norm`](crate::error_norm()) for many steps.
/// [`batch_kernel`](crate::batch_kernel()) tells you which implementation runs.
/// [`hermite_batch`](crate::hermite_batch()) is the same idea for [`hermite`](crate::hermite()).
/// # See also
/// [`crate::error_norm`], [`batch_kernel`].
///
/// # References
///
/// Same method as `error_norm`; see its entry.
pub fn error_norm_batch<T: Float>(
    err: &[&[T]],
    y0: &[&[T]],
    y1: &[&[T]],
    atol: &[T],
    rtol: &[T],
    out: &mut [T],
) -> Result<(), BatchError> {
    lengths(
        err.len(),
        &[
            ("y0", y0.len()),
            ("y1", y1.len()),
            ("atol", atol.len()),
            ("rtol", rtol.len()),
            ("out", out.len()),
        ],
    )?;
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        vector::norm(err, y0, y1, atol, rtol, out);
        return Ok(());
    }
    let lanes = err.iter().zip(y0).zip(y1).zip(atol).zip(rtol).zip(out);
    kernel::run(lanes, |(((((e, a), b), at), rt), o)| {
        *o = crate::error_norm(e, a, b, *at, *rt);
    });
    Ok(())
}
/// Reads the state inside many accepted steps at once. Each lane gives the same result as a call of
/// `hermite`.
///
/// Evaluate Hermite forms with the bits of [`crate::hermite()`].
/// # Usage
/// Outer lengths equal `steps.len()`. Scalar truncation leaves unwritten components
/// unchanged; equal step times can give NaN or infinity. No allocation; at most 64 lanes.
/// # Errors
/// Returns [`BatchError`] for `t`, then `out`, before any write; no lane errors.
/// # Examples
/// ```
/// use ricemath_ode::{Accepted, hermite_batch};
/// let s = Accepted { t0: 0.0, t1: 1.0, y0: &[0.0], y1: &[1.0], f0: &[0.0], f1: &[3.0] };
/// hermite_batch(&[s], &[0.5], &mut [&mut [0.0_f64]])?;
/// # Ok::<(), ricemath_ode::BatchError>(())
/// ```
/// # How it fits
/// It repeats [`hermite`](crate::hermite()) for many steps. [`batch_kernel`](crate::batch_kernel())
/// tells you which implementation runs. [`error_norm_batch`](crate::error_norm_batch()) is the same
/// idea for [`error_norm`](crate::error_norm()).
/// # See also
/// [`crate::hermite()`], [`batch_kernel`].
///
/// # References
///
/// Same method as `hermite`; see its entry.
pub fn hermite_batch<T: Float>(
    steps: &[Accepted<'_, T>],
    t: &[T],
    out: &mut [&mut [T]],
) -> Result<(), BatchError> {
    lengths(steps.len(), &[("t", t.len()), ("out", out.len())])?;
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        vector::hermite(steps, t, out);
        return Ok(());
    }
    kernel::run(steps.iter().zip(t).zip(out), |((s, time), o)| {
        crate::hermite(s, *time, o);
    });
    Ok(())
}

#[cfg(all(feature = "simd", feature = "std"))]
#[doc(hidden)]
/// Force scalar dispatch on this thread for tests; false restores dispatch.
pub const FORCE_SCALAR_FOR_TESTS: fn(bool) = crate::simd::force_scalar_for_tests;
