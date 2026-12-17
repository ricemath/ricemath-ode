//! Pack independent lanes in the scalar operation order.
use crate::{Accepted, Float, simd::V};
fn width<T: Float>() -> usize {
    let width = if T::MANTISSA_DIGITS == 24 { 8 } else { 4 };
    if cfg!(target_arch = "aarch64") {
        width / 2
    } else {
        width
    }
}
fn value<T: Float>(v: &[T], i: usize) -> T {
    v.get(i).copied().unwrap_or(T::ZERO)
}
fn component<T: Float>(v: &[&[T]], i: usize, j: usize) -> T {
    v.get(i).map_or(T::ZERO, |s| value(s, j))
}
pub(super) fn norm<T: Float>(
    err: &[&[T]],
    y0: &[&[T]],
    y1: &[&[T]],
    atol: &[T],
    rtol: &[T],
    out: &mut [T],
) {
    let width = width::<T>();
    for (chunk, output) in out.chunks_mut(width).enumerate() {
        let start = chunk * width;
        if output.len() != width {
            for (i, o) in output.iter_mut().enumerate() {
                let lane = start + i;
                if let (Some(e), Some(a), Some(b)) = (err.get(lane), y0.get(lane), y1.get(lane)) {
                    *o = crate::error_norm(e, a, b, value(atol, lane), value(rtol, lane));
                }
            }
            continue;
        }
        let lengths: [usize; 8] = core::array::from_fn(|i| {
            match (err.get(start + i), y0.get(start + i), y1.get(start + i)) {
                (Some(e), Some(a), Some(b)) if i < width => e.len().min(a.len()).min(b.len()),
                _ => 0,
            }
        });
        let mut sum = V::fill(T::ZERO);
        let at = V::gather(|i| value(atol, start + i));
        let rt = V::gather(|i| value(rtol, start + i));
        for j in 0..lengths.iter().copied().max().unwrap_or(0) {
            let e = V::gather(|i| component(err, start + i, j));
            let scale = V::gather(|i| {
                component(y0, start + i, j)
                    .abs()
                    .max(component(y1, start + i, j).abs())
            });
            let r = e / (at + rt * scale);
            let next = sum + r * r;
            sum = V::gather(|i| {
                if j < lengths.get(i).copied().unwrap_or(0) {
                    value(&next.0, i)
                } else {
                    value(&sum.0, i)
                }
            });
        }
        for (i, o) in output.iter_mut().enumerate() {
            if let (Some(e), Some(a), Some(b)) =
                (err.get(start + i), y0.get(start + i), y1.get(start + i))
            {
                let result = if e.is_empty() {
                    T::ZERO
                } else {
                    (value(&sum.0, i) / crate::float::from_len(e.len())).sqrt()
                };
                *o = if result.is_finite() {
                    result
                } else {
                    crate::error_norm(e, a, b, value(atol, start + i), value(rtol, start + i))
                };
            }
        }
    }
}
pub(super) fn hermite<T: Float>(steps: &[Accepted<'_, T>], times: &[T], out: &mut [&mut [T]]) {
    let width = width::<T>();
    for (chunk, output) in out.chunks_mut(width).enumerate() {
        let start = chunk * width;
        if output.len() != width {
            for (i, o) in output.iter_mut().enumerate() {
                if let Some(s) = steps.get(start + i) {
                    crate::hermite(s, value(times, start + i), o);
                }
            }
            continue;
        }
        let gather =
            |f: fn(&Accepted<'_, T>) -> T| V::gather(|i| steps.get(start + i).map_or(T::ZERO, f));
        let h = gather(|s| s.t1) - gather(|s| s.t0);
        let th = (V::gather(|i| value(times, start + i)) - gather(|s| s.t0)) / h;
        let one = V::fill(T::ONE);
        let two = V::fill(T::TWO);
        let lengths: [usize; 8] =
            core::array::from_fn(|i| match (steps.get(start + i), output.get(i)) {
                (Some(s), Some(o)) => {
                    s.y0.len()
                        .min(s.y1.len())
                        .min(s.f0.len())
                        .min(s.f1.len())
                        .min(o.len())
                }
                _ => 0,
            });
        for j in 0..lengths.iter().copied().max().unwrap_or(0) {
            let component = |f: for<'a> fn(&'a Accepted<'a, T>) -> &'a [T]| {
                V::gather(|i| steps.get(start + i).map_or(T::ZERO, |s| value(f(s), j)))
            };
            let a = component(|s| s.y0);
            let b = component(|s| s.y1);
            let fa = component(|s| s.f0);
            let fb = component(|s| s.f1);
            let inner = (one - two * th) * (b - a) + (th - one) * h * fa + th * h * fb;
            let result = (one - th) * a + th * b + th * (th - one) * inner;
            for (i, o) in output.iter_mut().enumerate() {
                if j < lengths.get(i).copied().unwrap_or(0) {
                    if let Some(v) = o.get_mut(j) {
                        *v = value(&result.0, i);
                    }
                }
            }
        }
        for (i, o) in output.iter_mut().enumerate() {
            if o.iter()
                .take(lengths.get(i).copied().unwrap_or(0))
                .any(|v| !v.is_finite())
            {
                if let Some(s) = steps.get(start + i) {
                    crate::hermite(s, value(times, start + i), o);
                }
            }
        }
    }
}
