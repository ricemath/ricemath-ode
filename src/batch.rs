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
        write!(
            f,
            "{}: expected {} lanes, found {}",
            self.name, self.expected, self.found
        )
    }
}
impl core::error::Error for BatchError {}

fn length(name: &'static str, expected: usize, found: usize) -> Result<(), BatchError> {
    if found == expected {
        Ok(())
    } else {
        Err(BatchError {
            name,
            expected,
            found,
        })
    }
}

/// The batch implementation in use.
///
/// # Usage
/// Returns `"scalar"`. Each lane calls the corresponding scalar function.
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
/// Each outer slice has `err.len()` lanes, including `out`. Inner slices and tolerances
/// retain the scalar contract: an empty error vector gives zero, short state vectors
/// truncate the sum, and invalid scales can give NaN or infinity. A lane never stops
/// another lane. Work proceeds in groups of at most 64, using only stack memory.
/// # Errors
/// Returns [`BatchError`] for the first mismatched length, in argument order,
/// before writing any output. The scalar function has no typed errors.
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
    let n = err.len();
    for (name, found) in [
        ("y0", y0.len()),
        ("y1", y1.len()),
        ("atol", atol.len()),
        ("rtol", rtol.len()),
        ("out", out.len()),
    ] {
        length(name, n, found)?;
    }
    let lanes = err.iter().zip(y0).zip(y1).zip(atol).zip(rtol).zip(out);
    kernel::run(lanes, |(((((e, a), b), at), rt), o)| {
        *o = crate::error_norm(e, a, b, *at, *rt);
    });
    Ok(())
}

/// Evaluate independent Hermite forms with the same bits as [`crate::hermite()`].
///
/// # Usage
/// `t` and `out` have `steps.len()` lanes. Each lane is one complete scalar call.
/// Inner slice lengths retain the scalar truncation rule; unwritten components stay
/// unchanged. Equal step times can give NaN or infinity. Work proceeds in groups of
/// at most 64 lanes on the stack, without allocation.
/// # Errors
/// Returns [`BatchError`] for `t`, then `out`, before any output is written.
/// The scalar function has no typed errors, including for equal step times.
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
    length("t", steps.len(), t.len())?;
    length("out", steps.len(), out.len())?;
    kernel::run(steps.iter().zip(t).zip(out), |((s, time), o)| {
        crate::hermite(s, *time, o);
    });
    Ok(())
}
