//! Scalar lane kernels. Each lane delegates to the scalar definition.
use crate::{Accepted, Float};

pub(super) fn hermite<T: Float>(steps: &[Accepted<'_, T>], t: &[T], out: &mut [&mut [T]]) {
    for ((step, time), output) in steps.iter().zip(t).zip(out) {
        crate::hermite(step, *time, output);
    }
}

pub(super) fn error_norm<T: Float>(
    err: &[&[T]],
    y0: &[&[T]],
    y1: &[&[T]],
    atol: &[T],
    rtol: &[T],
    out: &mut [T],
) {
    let mut lanes = [T::ZERO; 64];
    let inputs = err.iter().zip(y0).zip(y1).zip(atol).zip(rtol);
    for (lane, ((((e, a), b), abs), rel)) in lanes.iter_mut().zip(inputs) {
        *lane = crate::error_norm(e, a, b, *abs, *rel);
    }
    for (output, lane) in out.iter_mut().zip(lanes) {
        *output = lane;
    }
}
