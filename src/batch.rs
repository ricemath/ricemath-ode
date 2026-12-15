//! Independent scalar calls in batches of at most 64 lanes. No work memory is allocated.

mod kernel;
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
    for &(name, found) in arguments {
        if found != expected {
            return Err(BatchError {
                name,
                expected,
                found,
            });
        }
    }
    Ok(())
}

/// The batch implementation in use.
/// # Usage
/// Each lane calls the scalar function.
/// # Examples
/// ```
/// assert_eq!(ricemath_ode::batch_kernel(), "scalar");
/// ```
/// # Errors
/// This function cannot fail.
/// # See also
/// [`error_norm_batch`], [`hermite_batch`].
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Evaluate independent error norms with the same bits as [`crate::error_norm`].
///
/// # Usage
/// Outer lengths equal `err.len()`. Scalar rules apply: empty error vectors give zero,
/// short states truncate, invalid scales can give NaN or infinity. No allocation.
/// # Errors
/// Returns [`BatchError`] for the first length mismatch before any write; no lane errors.
/// # Examples
/// ```
/// use ricemath_ode::error_norm_batch;
/// let mut out = [0.0_f64];
/// error_norm_batch(&[&[2.0]], &[&[1.0]], &[&[1.0]], &[1.0], &[0.0], &mut out)?;
/// assert_eq!(out, [2.0]);
/// # Ok::<(), ricemath_ode::BatchError>(())
/// ```
/// # See also
/// [`crate::error_norm`], [`hermite_batch`], [`batch_kernel`].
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
    let lanes = err.iter().zip(y0).zip(y1).zip(atol).zip(rtol).zip(out);
    kernel::run(lanes, |(((((e, a), b), at), rt), o)| {
        *o = crate::error_norm(e, a, b, *at, *rt);
    });
    Ok(())
}

/// Evaluate independent Hermite forms with the same bits as [`crate::hermite()`].
///
/// # Usage
/// Outer lengths equal `steps.len()`. Scalar truncation leaves unwritten components
/// unchanged; equal step times can give NaN or infinity. No allocation.
/// # Errors
/// Returns [`BatchError`] for `t`, then `out`, before any write; no lane errors.
/// # Examples
/// ```
/// use ricemath_ode::{Accepted, hermite_batch};
/// let s = Accepted { t0: 0.0, t1: 1.0, y0: &[0.0], y1: &[1.0], f0: &[0.0], f1: &[3.0] };
/// let mut value = [0.0_f64];
/// hermite_batch(&[s], &[0.5], &mut [&mut value])?;
/// assert_eq!(value, [0.125]);
/// # Ok::<(), ricemath_ode::BatchError>(())
/// ```
/// # See also
/// [`crate::hermite()`], [`error_norm_batch`], [`batch_kernel`].
pub fn hermite_batch<T: Float>(
    steps: &[Accepted<'_, T>],
    t: &[T],
    out: &mut [&mut [T]],
) -> Result<(), BatchError> {
    lengths(steps.len(), &[("t", t.len()), ("out", out.len())])?;
    kernel::run(steps.iter().zip(t).zip(out), |((s, time), o)| {
        crate::hermite(s, *time, o);
    });
    Ok(())
}
