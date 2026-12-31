//! The explicit Runge-Kutta method DOP853: order 8, with an error estimate that combines an
//! order 5 and an order 3 embedded method, and a dense output of order 7.
//!
//! The coefficients are in `dop853_coeffs.rs` (generated from the source
//! file named in `PROVENANCE.md`). The code is written from the definition of an embedded
//! Runge-Kutta method: this method has 12 stages for the step, one more stage `f(t + h, y_new)`
//! that the next step uses as its first stage (first same as last), and 3 more stages that only
//! the dense output needs.
//!
//! ```text
//! pub const fn dop853_work_len(n: usize) -> usize
//! pub fn dop853_step(f, t, h, y, k, y_new, err5, err3) -> Result<(), Error<T>>
//! pub fn dop853_error_norm(err5, err3, y0, y1, atol, rtol) -> T
//! pub fn dop853_dense_prepare(f, t, h, y, y_new, k, rc) -> Result<(), Error<T>>
//! pub fn dop853_dense_eval(t0, h, y0, rc, t, out)
//! pub fn dop853_solve(f, t0, t1, y, options, work) -> Result<Stats, Error<T>>
//! pub fn dop853_solve_dense(f, t0, y, t_out, y_out, options, work) -> Result<Stats, Error<T>>
//! pub fn dop853_solve_event(f, g, t0, t1, y, options, work) -> Result<Event<T>, Error<T>>
//! ```
//!
//! The existing driver [`solve`](crate::solve()) cannot take the combined error estimate (it
//! takes one error vector), so these functions are a new driver path; the old driver is
//! unchanged.

use crate::dop853_coeffs::{A, C, D, E3, E5};
pub use crate::dop853_solve::{dop853_solve, dop853_solve_dense, dop853_solve_event};
use crate::error::{Error, check_finite, check_len, invalid};
use crate::float::Float;

/// The stages that a step keeps (12 stages and the first-same-as-last stage).
pub(crate) const KEPT: usize = 13;
/// The stages of the dense output (3 more).
const ALL: usize = 16;
/// The number of dense vectors (`ydiff`, `bspl` and 5 more of the weights).
const RC: usize = 7;

/// The number of values of work memory that the DOP853 functions need for a state of `n`
/// values: 16 stages, `y_new`, the two error vectors and 7 dense vectors (`26 * n`).
///
/// # Usage
///
/// Use it to size the `work` array of every `dop853_*` driver.
///
/// # Examples
///
/// ```
/// use ricemath_ode::dop853::dop853_work_len;
/// assert_eq!(dop853_work_len(2), 52);
/// ```
///
/// # See also
///
/// [`dop853_solve`], [`crate::work_len`].
///
/// # References
///
/// - Method: `docs/methods/dop853.md#dop853_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn dop853_work_len(n: usize) -> usize {
    (ALL + 3 + RC).saturating_mul(n)
}

/// `out_m = sum_j w_j k_j[m]` over the stages that `k` holds, from stage 0.
fn combine<T: Float>(w: &[f64], k: &[T], n: usize, out: &mut [T]) {
    out.fill(T::ZERO);
    for (wj, kj) in w.iter().zip(k.chunks_exact(n)) {
        let c = T::from_f64(*wj);
        for (acc, v) in out.iter_mut().zip(kj) {
            *acc = *acc + c * *v;
        }
    }
}

/// `target = y + h * target` (the stage state from the sum in `target`).
fn advance<T: Float>(y: &[T], h: T, target: &mut [T]) {
    for (s, ym) in target.iter_mut().zip(y) {
        *s = *ym + h * *s;
    }
}

/// Makes one step of size `h` with DOP853 and gives the two error estimates.
///
/// On entry the first `n = y.len()` values of `k` hold `f(t, y)`. The step computes the stages
/// 1 to 11, the new state `y_new = y + h * sum b_j k_j` (order 8), and the stage 12
/// `f(t + h, y_new)`. Then `err5 = h * sum e5_j k_j` and `err3 = h * sum e3_j k_j` (all 13
/// stages). It calls `f` 12 times. `k` holds 13 stages afterwards (stage `j` at
/// `j * n .. (j + 1) * n`); the last stage is the first stage of the next step.
///
/// # Usage
///
/// Use it for one step of a custom loop. `h` has the unit of `t` (negative: a step back).
/// `k` needs `13 * n` values and `k[..n]` must hold `f(t, y)`. Judge the step with
/// [`dop853_error_norm`]. `y_new`, `err5` and `err3` need `n` values each.
///
/// # Errors
///
/// [`Error::InvalidInput`] in the order of the arguments: `t` or `h` not finite (`"t"`, `"h"`);
/// `y` empty (`"y"`); `k` shorter than `13 * n` (`"k"`); `y_new`, `err5` or `err3` shorter than
/// `n` (`"y_new"`, `"err5"`, `"err3"`).
///
/// # Examples
///
/// ```
/// use ricemath_ode::dop853::dop853_step;
/// let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
/// let mut k = [0.0; 13];
/// k[0] = -1.0;
/// let (mut y_new, mut e5, mut e3) = ([0.0], [0.0], [0.0]);
/// dop853_step(&mut f, 0.0, 0.1, &[1.0], &mut k, &mut y_new, &mut e5, &mut e3).unwrap();
/// assert!((y_new[0] - (-0.1_f64).exp()).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`dop853_solve`]: the adaptive loop built on this function
/// - [`dop853_error_norm`]: judge the two error vectors
/// - [`step`](crate::step()): the step of the other methods
///
/// # References
///
/// - Method: `docs/methods/dop853.md#dop853_step`.
/// - `SciPy` contributors. (no year). `scipy/integrate/_ivp/dop853_coefficients.py` (BSD-3-Clause), numbers only. scipy v1.16.0. Locator: route X: arrays A, B, C, D, E3, E5. Role: constants. Read: direct, read by the authors of this library.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `scipy_dop853_coefficients`, `hairer_ode1`.
pub fn dop853_step<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    t: T,
    h: T,
    y: &[T],
    k: &mut [T],
    y_new: &mut [T],
    err5: &mut [T],
    err3: &mut [T],
) -> Result<(), Error<T>> {
    check_finite("t", t)?;
    check_finite("h", h)?;
    let n = y.len();
    if n == 0 {
        return Err(invalid("y", "must hold at least one value"));
    }
    check_len("k", k, KEPT.saturating_mul(n))?;
    check_len("y_new", y_new, n)?;
    check_len("err5", err5, n)?;
    check_len("err3", err3, n)?;
    let (k, _) = k.split_at_mut(KEPT * n);
    let (y_new, _) = y_new.split_at_mut(n);
    let (err5, _) = err5.split_at_mut(n);
    let (err3, _) = err3.split_at_mut(n);
    for (i, (row, ci)) in A.iter().zip(C).enumerate().take(KEPT - 1).skip(1) {
        let (done, rest) = k.split_at_mut(i * n);
        combine(row, done, n, y_new);
        advance(y, h, y_new);
        if let Some(ki) = rest.chunks_exact_mut(n).next() {
            f(t + T::from_f64(ci) * h, y_new, ki);
        }
    }
    let (done, last) = k.split_at_mut((KEPT - 1) * n);
    if let Some(row) = A.get(KEPT - 1) {
        combine(row, done, n, y_new);
    }
    advance(y, h, y_new);
    f(t + h, y_new, last);
    combine(&E5, k, n, err5);
    combine(&E3, k, n, err3);
    for (a, b) in err5.iter_mut().zip(err3.iter_mut()) {
        *a = h * *a;
        *b = h * *b;
    }
    Ok(())
}

/// The scaled size of a step error from the two error vectors of [`dop853_step`].
///
/// With `sc_i = atol + rtol * max(|y0_i|, |y1_i|)`, `e5 = sum_i (err5_i / sc_i)^2`,
/// `e3 = sum_i (err3_i / sc_i)^2` and `n` the number of values:
///
/// ```text
/// norm = e5 / sqrt((e5 + 0.01 * e3) * n)        (0 when e5 + 0.01 * e3 is 0)
/// ```
///
/// This is `|h| * E5 / sqrt((E5 + 0.01 * E3) * n)` for the vectors without the factor `h`. A
/// step is accepted when the result is at most 1.
///
/// # Usage
///
/// Use it with the vectors of [`dop853_step`]. `atol` has the unit of `y`; `rtol` has no unit.
/// An empty `err5` gives 0.
///
/// # Examples
///
/// ```
/// use ricemath_ode::dop853::dop853_error_norm;
/// let n = dop853_error_norm(&[1e-9], &[1e-9], &[1.0], &[1.0], 1e-6, 1e-6);
/// assert!(n > 0.0 && n < 1.0);
/// ```
///
/// # See also
///
/// [`dop853_step`], [`error_norm`](crate::error_norm()).
///
/// # References
///
/// - Method: `docs/methods/dop853.md#dop853_error_norm`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: formula. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `hairer_ode1`.
#[must_use]
pub fn dop853_error_norm<T: Float>(
    err5: &[T],
    err3: &[T],
    y0: &[T],
    y1: &[T],
    atol: T,
    rtol: T,
) -> T {
    if err5.is_empty() {
        return T::ZERO;
    }
    let mut e5 = T::ZERO;
    let mut e3 = T::ZERO;
    for (((a, b), p), q) in err5.iter().zip(err3).zip(y0).zip(y1) {
        let sc = atol + rtol * p.abs().max(q.abs());
        let (ra, rb) = (*a / sc, *b / sc);
        e5 = e5 + ra * ra;
        e3 = e3 + rb * rb;
    }
    let denom = e5 + T::from_f64(0.01) * e3;
    if denom <= T::ZERO {
        return T::ZERO;
    }
    let mut count = T::ZERO;
    for _ in err5 {
        count = count + T::ONE;
    }
    e5 / (denom * count).sqrt()
}

/// Computes the dense output of order 7 for the step just made by [`dop853_step`].
///
/// It calls `f` 3 times (stages 13 to 15) and then writes the 7 dense vectors into `rc`
/// (`ydiff = y_new - y`, `bspl = h f0 - ydiff`, `ydiff - h f1 - bspl`, and 4 vectors
/// `h * sum_j d_ij k_j` over the 16 stages). Evaluate with [`dop853_dense_eval`].
///
/// # Usage
///
/// Call it only when you need values inside the step: the three evaluations are the cost of the
/// dense output. `k` holds `16 * n` values, the first 13 stages from [`dop853_step`]. `rc`
/// holds `7 * n` values. `h` has the unit of `t`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `t` or `h` not finite (`"t"`, `"h"`); `y` empty (`"y"`); `y_new`
/// shorter than `n` (`"y_new"`); `k` shorter than `16 * n` (`"k"`); `rc` shorter than `7 * n`
/// (`"rc"`).
///
/// # Examples
///
/// ```
/// use ricemath_ode::dop853::{dop853_dense_eval, dop853_dense_prepare, dop853_step};
/// let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
/// let mut k = [0.0; 16];
/// k[0] = -1.0;
/// let (mut y_new, mut e5, mut e3) = ([0.0], [0.0], [0.0]);
/// dop853_step(&mut f, 0.0, 0.2, &[1.0], &mut k, &mut y_new, &mut e5, &mut e3).unwrap();
/// let mut rc = [0.0; 7];
/// dop853_dense_prepare(&mut f, 0.0, 0.2, &[1.0], &y_new, &mut k, &mut rc).unwrap();
/// let mut out = [0.0];
/// dop853_dense_eval(0.0, 0.2, &[1.0], &rc, 0.1, &mut out);
/// assert!((out[0] - (-0.1_f64).exp()).abs() < 1e-10);
/// ```
///
/// # See also
///
/// [`dop853_dense_eval`], [`dop853_solve_dense`], [`hermite`](crate::hermite()).
///
/// # References
///
/// - Method: `docs/methods/dop853.md#dop853_dense_prepare`.
/// - `SciPy` contributors. (no year). `scipy/integrate/_ivp/dop853_coefficients.py` (BSD-3-Clause), numbers only. scipy v1.16.0. Locator: route X: arrays A, B, C, D, E3, E5. Role: constants. Read: direct, read by the authors of this library.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `scipy_dop853_coefficients`, `hairer_ode1`.
pub fn dop853_dense_prepare<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    t: T,
    h: T,
    y: &[T],
    y_new: &[T],
    k: &mut [T],
    rc: &mut [T],
) -> Result<(), Error<T>> {
    check_finite("t", t)?;
    check_finite("h", h)?;
    let n = y.len();
    if n == 0 {
        return Err(invalid("y", "must hold at least one value"));
    }
    check_len("y_new", y_new, n)?;
    check_len("k", k, ALL.saturating_mul(n))?;
    check_len("rc", rc, RC.saturating_mul(n))?;
    let (k, _) = k.split_at_mut(ALL * n);
    let (rc, _) = rc.split_at_mut(RC * n);
    for (i, (row, ci)) in A.iter().zip(C).enumerate().skip(KEPT) {
        let (done, rest) = k.split_at_mut(i * n);
        let (tmp, _) = rc.split_at_mut(n);
        combine(row, done, n, tmp);
        advance(y, h, tmp);
        if let Some(ki) = rest.chunks_exact_mut(n).next() {
            f(t + T::from_f64(ci) * h, tmp, ki);
        }
    }
    let (head, tail) = rc.split_at_mut(3 * n);
    for (row, out) in D.iter().zip(tail.chunks_exact_mut(n)) {
        combine(row, k, n, out);
        for v in out.iter_mut() {
            *v = h * *v;
        }
    }
    let (k0, krest) = k.split_at(n);
    let f1 = krest.chunks_exact(n).nth(KEPT - 2).unwrap_or(k0);
    let mut parts = head.chunks_exact_mut(n);
    if let (Some(ydiff), Some(bspl), Some(third)) = (parts.next(), parts.next(), parts.next()) {
        for ((((d, b), r), (yn, ym)), (f0v, f1v)) in ydiff
            .iter_mut()
            .zip(bspl.iter_mut())
            .zip(third.iter_mut())
            .zip(y_new.iter().zip(y))
            .zip(k0.iter().zip(f1))
        {
            *d = *yn - *ym;
            *b = h * *f0v - *d;
            *r = *d - h * *f1v - *b;
        }
    }
    Ok(())
}

/// The value of the dense output of order 7 at the time `t` inside a step.
///
/// With `theta = (t - t0) / h`, for each value
/// `y(t) = y0 + theta (r0 + (1 - theta)(r1 + theta (r2 + (1 - theta)(r3 + theta (r4 + (1 - theta)
/// (r5 + theta r6))))))`, where `r0` to `r6` are the 7 vectors that [`dop853_dense_prepare`]
/// wrote. It makes no call of the right-hand side.
///
/// # Usage
///
/// `t0` is the start time of the step, `h` its size (same unit as `t`), `y0` the state at `t0`.
/// `t` should lie between `t0` and `t0 + h`; outside it the polynomial extrapolates and the
/// error grows fast. `out` gets `y0.len()` values.
///
/// # Examples
///
/// See [`dop853_dense_prepare`].
///
/// # See also
///
/// [`dop853_dense_prepare`], [`hermite`](crate::hermite()).
///
/// # References
///
/// - Method: `docs/methods/dop853.md#dop853_dense_eval`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: formula. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `hairer_ode1`.
pub fn dop853_dense_eval<T: Float>(t0: T, h: T, y0: &[T], rc: &[T], t: T, out: &mut [T]) {
    let n = y0.len();
    let theta = (t - t0) / h;
    let s = T::ONE - theta;
    for (m, (o, base)) in out.iter_mut().zip(y0).enumerate() {
        let mut r = [T::ZERO; RC];
        for (slot, v) in r.iter_mut().zip(rc.iter().skip(m).step_by(n)) {
            *slot = *v;
        }
        let mut acc = T::ZERO;
        for (i, v) in r.iter().enumerate().rev() {
            let w = if i % 2 == 0 { s } else { theta };
            acc = *v + w * acc;
        }
        *o = *base + theta * acc;
    }
}

#[rustfmt::skip]
#[path = "generated/dop853.rs"]
mod forms;
pub use forms::*;
