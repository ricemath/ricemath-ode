//! Scalar batches of independent error norms and cubic Hermite evaluations.
mod kernel;
use crate::{Accepted, Float};

/// A batch slice has the wrong number of lanes. No output is written on this error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    /// The first mismatched argument, in signature order after the leading input.
    pub name: &'static str,
    /// The lane count of the leading input.
    pub expected: usize,
    /// The lane count of this argument.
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
#[cfg(feature = "std")]
impl std::error::Error for BatchError {}

fn length(name: &'static str, expected: usize, found: usize) -> Result<(), BatchError> {
    if expected == found {
        Ok(())
    } else {
        Err(BatchError {
            name,
            expected,
            found,
        })
    }
}

/// The active batch implementation.
/// # Usage
/// Read this name when reporting batch performance. It currently returns `"scalar"`.
/// # Examples
/// ```
/// assert_eq!(ricemath_ode::batch_kernel(), "scalar");
/// ```
/// # Errors
/// This function cannot fail.
/// # See also
/// [`hermite_batch`], [`error_norm_batch`].
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Evaluate independent Hermite forms in groups of at most 64 lanes.
/// # Usage
/// All outer slices must have `steps.len()` lanes. Inner slices have exactly the
/// truncation behavior of [`crate::hermite`]: only their common prefix is written.
/// Each lane calls that scalar function, including for non-finite or zero-width steps.
/// No allocation occurs. Empty batches succeed. No scalar lane error exists.
/// # Examples
/// ```
/// use ricemath_ode::{Accepted, hermite_batch};
/// let step = Accepted { t0: 0.0, t1: 1.0, y0: &[0.0], y1: &[1.0], f0: &[0.0], f1: &[3.0] };
/// let mut out = [0.0_f64];
/// hermite_batch(&[step], &[0.5], &mut [&mut out]).unwrap();
/// assert_eq!(out, [0.125]);
/// ```
/// # Errors
/// Returns [`BatchError`] for a wrong outer length, before writing any output.
/// # See also
/// [`crate::hermite`], [`batch_kernel`].
pub fn hermite_batch<T: Float>(
    steps: &[Accepted<'_, T>],
    t: &[T],
    out: &mut [&mut [T]],
) -> Result<(), BatchError> {
    length("t", steps.len(), t.len())?;
    length("out", steps.len(), out.len())?;
    for ((s, times), outputs) in steps.chunks(64).zip(t.chunks(64)).zip(out.chunks_mut(64)) {
        kernel::hermite(s, times, outputs);
    }
    Ok(())
}

/// Evaluate independent error norms in groups of at most 64 lanes.
/// # Usage
/// All outer slices must have `err.len()` lanes. Each inner slice is one scalar
/// vector. Inner lengths, tolerances, NaNs and infinities follow [`crate::error_norm`]
/// exactly. The component sum stays in scalar order. No scalar lane error exists.
/// No allocation occurs. Empty batches succeed.
/// # Examples
/// ```
/// use ricemath_ode::error_norm_batch;
/// let mut out = [0.0_f32];
/// error_norm_batch(&[&[2.0]], &[&[1.0]], &[&[1.0]], &[1.0], &[0.0], &mut out).unwrap();
/// assert_eq!(out, [2.0]);
/// ```
/// # Errors
/// Returns [`BatchError`] for the first wrong outer length in argument order,
/// before writing any output.
/// # See also
/// [`crate::error_norm`], [`batch_kernel`].
pub fn error_norm_batch<T: Float>(
    err: &[&[T]],
    y0: &[&[T]],
    y1: &[&[T]],
    atol: &[T],
    rtol: &[T],
    out: &mut [T],
) -> Result<(), BatchError> {
    let n = err.len();
    length("y0", n, y0.len())?;
    length("y1", n, y1.len())?;
    length("atol", n, atol.len())?;
    length("rtol", n, rtol.len())?;
    length("out", n, out.len())?;
    let inputs = err
        .chunks(64)
        .zip(y0.chunks(64))
        .zip(y1.chunks(64))
        .zip(atol.chunks(64))
        .zip(rtol.chunks(64));
    for (((((e, a), b), abs), rel), outputs) in inputs.zip(out.chunks_mut(64)) {
        kernel::error_norm(e, a, b, abs, rel, outputs);
    }
    Ok(())
}
