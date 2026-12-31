//! The error norm of a step and the start step rule. Design point D4 of `PLAN.md`.
//!
//! Every adaptive solver of the crate accepts a step when [`error_norm`] is at most 1, and
//! takes its first step from [`initial_step`] unless the caller sets
//! [`Options::first_step`](crate::Options::first_step).

use crate::error::{Error, check_all_finite, check_finite, check_len, check_state, invalid};
use crate::float::{Float, from_len};
use crate::options::Options;

/// The root mean square `sqrt(sum_i (v_i / sc_i)^2 / n)`, summed in the order of `i`, with
/// `sc_i = atol + rtol * |s_i|`.
fn rms_scaled<T: Float>(v: &[T], s: &[T], atol: T, rtol: T) -> T {
    let mut total = T::ZERO;
    for (vi, si) in v.iter().zip(s) {
        let r = *vi / (atol + rtol * si.abs());
        total = total + r * r;
    }
    (total / from_len(v.len())).sqrt()
}

/// Turns the error estimate of one step into a single number. A value of 1 or less means that the
/// step meets your tolerance.
///
/// The error norm of a step: `sqrt(sum_i (err_i / sc_i)^2 / n)` with
/// `sc_i = atol + rtol * max(|y0_i|, |y1_i|)`, summed in the order of `i`.
///
/// `n` is `err.len()`; `y0` and `y1` must be at least as long (extra values are not read).
/// An empty `err` gives 0. The sum is not scaled against overflow: a ratio above about
/// `1e154` (f64) gives `+infinity`, and a solver rejects that step.
///
/// # Usage
///
/// Use it to judge a step: accept when the result is at most 1 (design point D4). `err` is
/// the embedded error estimate of one step; `y0` and `y1` are the states before and after it.
/// `atol` has the unit of `y`; `rtol` has no unit. Both must be at least 0 and give a
/// nonzero scale, or the result is infinite or NaN. The adaptive solvers call it for you
/// ([`solve`](crate::solve())); call it yourself only in a custom step loop. A common mistake is to pass
/// `y0` and `y1` in the place of `err`.
///
/// # Examples
///
/// ```
/// use ricemath_ode::error_norm;
/// // One component, err = 1e-6, scale 1e-6 + 1e-3 * 1 = 1.001e-3.
/// let e = error_norm(&[1e-6_f64], &[1.0], &[0.5], 1e-6, 1e-3);
/// assert!((e - 1e-6 / 1.001e-3).abs() < 1e-18);
/// ```
///
/// # How it fits
///
/// [`solve_with`](crate::solve_with()) calls it after each step.
/// [`initial_step`](crate::initial_step()) scales its values in the same way. The tolerances come
/// from `Options`. Use [`error_norm_batch`](crate::error_norm_batch()) for many steps at once. It
/// is the [root mean square](https://en.wikipedia.org/wiki/Root_mean_square) of the scaled error.
///
/// # See also
///
/// - [`initial_step`]: the first step size from the same scale
/// - [`solve`](crate::solve()): the driver that applies this norm
/// - [`Options`]: where `atol` and `rtol` are set
///
/// # References
///
/// - Method: `docs/methods/control.md#error_norm`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: see-also. Read: none, no one has read it for this library yet.
#[must_use]
pub fn error_norm<T: Float>(err: &[T], y0: &[T], y1: &[T], atol: T, rtol: T) -> T {
    if err.is_empty() {
        return T::ZERO;
    }
    let mut total = T::ZERO;
    for ((e, a), b) in err.iter().zip(y0).zip(y1) {
        let sc = atol + rtol * a.abs().max(b.abs());
        let r = *e / sc;
        total = total + r * r;
    }
    (total / from_len(err.len())).sqrt()
}

/// Suggests a good size for the first step of a run. The function [`solve`](crate::solve()) already
/// calls it for you.
///
/// The size of the first step (positive; the direction is the sign of `t1 - t0`).
///
/// The rule (the usual start step rule of embedded Runge-Kutta codes), with
/// `rms(v) = sqrt(sum_i (v_i / sc_i)^2 / n)` and `sc_i = atol + rtol * |y0_i|`:
///
/// ```text
/// d0 = rms(y0); d1 = rms(f0)
/// h0 = if d0 < 1e-5 or d1 < 1e-5 { 1e-6 } else { 0.01 * d0 / d1 };  h0 = min(h0, |t1 - t0|)
/// y1 = y0 + s h0 f0 (s = sign(t1 - t0));  f1 = f(t0 + s h0, y1)     (one call of f)
/// d2 = rms(f1 - f0) / h0
/// h1 = if max(d1, d2) <= 1e-15 { max(1e-6, h0 * 1e-3) } else { (0.01 / max(d1, d2))^(1 / (q + 1)) }
/// h = min(100 * h0, h1, |t1 - t0|)
/// ```
///
/// `q` is the order of the step size rule ([`Tableau::step_order`](crate::Tableau::step_order)).
/// `f0` must be `f(t0, y0)`. `work` holds at least `2 * y0.len()` values (scratch).
///
/// # Usage
///
/// Use it to choose the first step of a custom loop; [`solve`](crate::solve()) already calls it when
/// `Options::first_step` is 0. `t0` and `t1` are times (same unit), `y0` the state, `f0` is
/// `f(t0, y0)` (compute it first), `q` the order of the step rule of the tableau. The step is
/// positive in size; the direction is the sign of `t1 - t0`. It calls `f` once. A common mistake
/// is to pass `f0` computed at another time, or `t1 == t0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] in the order of the arguments: `t0` not finite (`"t0"`); `t1` not
/// finite or equal to `t0` (`"t1"`); `y0` empty or not finite (`"y"`); `f0` shorter than `y0`
/// (`"f0"`); an option ([`Options::validate`]); `work` too short (`"work"`).
///
/// # Examples
///
/// ```
/// use ricemath_ode::{Options, initial_step};
/// let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
/// let mut work = [0.0; 2];
/// let h = initial_step(&mut f, 0.0, 5.0, &[1.0], &[-1.0], 4, &Options::default(), &mut work)
///     .unwrap();
/// assert!(h > 0.0 && h <= 5.0);
/// ```
///
/// # How it fits
///
/// [`solve`](crate::solve()) and [`solve_with`](crate::solve_with()) call it when `first_step` is
/// 0. Use it with [`step`](crate::step()) and [`error_norm`](crate::error_norm()) when you write
/// your own loop. The rule starts an [adaptive step
/// size](https://en.wikipedia.org/wiki/Adaptive_step_size) run.
///
/// # See also
///
/// - [`error_norm`]: the norm that scales the same way
/// - [`solve`](crate::solve()): uses this rule when `first_step` is 0
/// - [`Options`]: set `first_step` to skip the rule
///
/// # References
///
/// - Method: `docs/methods/control.md#initial_step`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `hairer_ode1`.
pub fn initial_step<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    t0: T,
    t1: T,
    y0: &[T],
    f0: &[T],
    q: u32,
    options: &Options<T>,
    work: &mut [T],
) -> Result<T, Error<T>> {
    check_finite("t0", t0)?;
    check_finite("t1", t1)?;
    if t1 == t0 {
        return Err(invalid("t1", "must differ from t0"));
    }
    check_state(y0)?;
    let n = y0.len();
    check_len("f0", f0, n)?;
    check_all_finite("f0", f0.split_at(n).0)?;
    options.validate()?;
    check_len("work", work, n.saturating_mul(2))?;
    let (y1, rest) = work.split_at_mut(n);
    let (f1, _) = rest.split_at_mut(n);
    let (atol, rtol) = (options.atol, options.rtol);
    let small = T::from_f64(1e-5);
    let d0 = rms_scaled(y0, y0, atol, rtol);
    let d1 = rms_scaled(f0, y0, atol, rtol);
    let mut h0 = if d0 < small || d1 < small {
        T::from_f64(1e-6)
    } else {
        T::from_f64(0.01) * d0 / d1
    };
    let span = (t1 - t0).abs();
    h0 = h0.min(span);
    let hs = if t1 > t0 { h0 } else { -h0 };
    for ((out, a), b) in y1.iter_mut().zip(y0).zip(f0) {
        *out = *a + hs * *b;
    }
    f(t0 + hs, y1, f1);
    for (d, b) in f1.iter_mut().zip(f0) {
        *d = *d - *b;
    }
    let d2 = rms_scaled(f1, y0, atol, rtol) / h0;
    let big = d1.max(d2);
    let h1 = if big <= T::from_f64(1e-15) {
        T::from_f64(1e-6).max(h0 * T::from_f64(1e-3))
    } else {
        (T::from_f64(0.01) / big).powf(T::ONE / T::from_u32(q.saturating_add(1)))
    };
    Ok((T::from_f64(100.0) * h0).min(h1).min(span))
}

#[rustfmt::skip]
#[path = "generated/control.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{error_norm, initial_step};
    use crate::error::Error;
    use crate::options::Options;

    #[test]
    fn norm_of_nothing_is_zero() {
        assert_eq!(error_norm::<f64>(&[], &[], &[], 1.0, 1.0).to_bits(), 0);
        let e = error_norm(&[3.0_f32, 4.0], &[0.0, 0.0], &[0.0, 0.0], 1.0, 0.0);
        assert!((e - 12.5_f32.sqrt()).abs() <= 4.0 * f32::EPSILON);
    }

    #[test]
    fn start_step_checks_and_limits() {
        let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| {
            for (d, v) in dy.iter_mut().zip(y) {
                *d = -*v;
            }
        };
        let o = Options::default();
        let mut w = [0.0; 2];
        let h = initial_step(&mut f, 0.0, 1e-9, &[1.0], &[-1.0], 2, &o, &mut w);
        assert_eq!(h.map(f64::to_bits), Ok(1e-9_f64.to_bits()));
        let back = initial_step(&mut f, 0.0, -1.0, &[1.0], &[-1.0], 2, &o, &mut w);
        assert!(back.is_ok_and(|h| h > 0.0));
        let e = initial_step(&mut f, 0.0, 0.0, &[1.0], &[-1.0], 2, &o, &mut w);
        assert!(matches!(e, Err(Error::InvalidInput { name: "t1", .. })));
        let e = initial_step(&mut f, 0.0, 1.0, &[1.0], &[], 2, &o, &mut w);
        assert!(matches!(e, Err(Error::InvalidInput { name: "f0", .. })));
        let e = initial_step(&mut f, 0.0, 1.0, &[1.0], &[-1.0], 2, &o, &mut w[..1]);
        assert!(matches!(e, Err(Error::InvalidInput { name: "work", .. })));
        let e = initial_step(&mut f, f64::NAN, 1.0, &[1.0], &[-1.0], 2, &o, &mut w);
        assert!(matches!(e, Err(Error::InvalidInput { name: "t0", .. })));
        let mut zero = |_t: f64, _y: &[f64], dy: &mut [f64]| dy.fill(0.0);
        let h = initial_step(&mut zero, 0.0, 10.0, &[0.0], &[0.0], 4, &o, &mut w);
        assert_eq!(h.map(f64::to_bits), Ok(1e-6_f64.to_bits()));
    }
}
