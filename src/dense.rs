//! Dense output: the solution at the caller's output times, from the cubic Hermite form of each accepted step.
//!
//! Row `HERMITE-DENSE-OUTPUT`; replay and property tests are in `tests/dense.rs`,
//! and the method specification is in `spec/dense.yaml`.
//!
//! Public signature (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn solve_dense<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(tableau: &Tableau<S>, f: F, t0: T, y: &mut [T], t_out: &[T], y_out: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Stats, Error<T>>
//! ```
//!
//! Inputs in the order of the arguments: `t0` finite (`"t0"`); `y` (`check_state`, `"y"`);
//! `t_out` not empty, each value finite, and `t_out[0] - t0`, `t_out[j + 1] - t_out[j]` all of
//! one sign or 0 (the direction is the sign of `t_out[last] - t0`), else `InvalidInput`
//! `"t_out"`; `y_out.len() >= n * t_out.len()` (`"y_out"`); then `solve_with` checks the
//! options and `work` (length `crate::solve::work_len(S, n)`).
//!
//! Method: the leading entries of `t_out` equal to `t0` get `y`; if all entries equal `t0`,
//! return `Stats::default()`. Else call `crate::solve::solve_with(tableau, f, t0, t_last, y,
//! options, work, observe)` with `t_last = t_out[last]`. For each accepted step `s`, `observe`
//! fills every pending output `j` (in order) with `(t_out[j] - s.t1) * (s.t1 - s.t0) <= 0`:
//! `crate::hermite::hermite(s, t_out[j], y_out[j * n .. (j + 1) * n])`, and returns false.
//! On return `y` holds `y(t_last)`. The result is the `Stats` of `solve_with`.
//!
//! The Hermite form has a local error `O(h^4)`, one order below a 5(4) pair (design point D6):
//! the fixture bounds were measured with a float mirror of exactly this method. Fixture rows:
//! `solve_dense` with methods `bs23` and `dopri5` (`extra` = the output time; the times of a
//! group are all its rows).

use crate::error::{Error, check_finite, check_len, check_state, invalid};
use crate::float::Float;
use crate::hermite::hermite;
use crate::options::Options;
use crate::outcome::{Accepted, Stats};
use crate::solve::solve_with;
use crate::tableau::Tableau;

/// Gives you the state at times that you choose, for example every second, and not only at the end.
///
/// Samples an adaptive solve using the cubic Hermite form of each accepted step.
///
/// `y` starts at `t0` and ends at the last output time. `t_out` must be nonempty,
/// finite and monotone in one direction from `t0`; repeated times are permitted.
/// `y_out` holds at least `y.len() * t_out.len()` values, grouped by output time.
/// Leading times equal to `t0` receive the initial state exactly. If all times
/// equal `t0`, no steps are taken. Otherwise [`solve_with`] supplies accepted
/// steps and [`hermite`] fills each pending output within that step. This cubic
/// form has local error `O(h^4)`, including when used with a fifth-order pair.
///
/// # Usage
///
/// Use it when you need `y` at many chosen times `t_out` and not only at `t1`; the steps
/// still follow the error control, not the output times. Use [`solve`](crate::solve()) when only the final state
/// matters, and [`solve_fixed`](crate::solve_fixed) for a fixed step. `t_out` must be finite and monotone from `t0`;
/// `y_out` is grouped by output time (`y.len() * t_out.len()` values). Between steps the value is
/// a cubic [`hermite`] form (local error `O(h^4)`), so it is less accurate than the step ends.
/// A common mistake is a `t_out` that goes back past `t0` or a short `y_out`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `t0`, empty or nonfinite `y`, invalid
/// `t_out`, or short `y_out`, checked in that order. For a nonzero interval,
/// tableau, options and work checks and integration errors are as in [`solve_with`].
/// `work` needs [`crate::solve::work_len`]`(S, y.len())` entries.
///
/// # Examples
///
/// ```
/// use ricemath_ode::{BS23, Options, work_len};
/// use ricemath_ode::dense::solve_dense;
/// let mut y = [1.0_f64];
/// let mut out = [0.0; 3];
/// let mut work = [0.0; work_len(4, 1)];
/// solve_dense(&BS23, |_, y, dy| dy[0] = -y[0], 0.0, &mut y,
///     &[0.0, 0.5, 1.0], &mut out, &Options::default(), &mut work).unwrap();
/// assert_eq!(out[0].to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[2].to_bits(), y[0].to_bits());
/// ```
///
/// # How it fits
///
/// It is built on [`solve_with`](crate::solve_with()) and [`hermite`](crate::hermite()). Use
/// [`solve`](crate::solve()) when you need only the last state. Use
/// [`solve_event`](crate::solve_event()) to stop at an event and
/// [`solve_integral`](crate::solve_integral()) for the area under the curve. It fills the output
/// times with [Hermite interpolation](https://en.wikipedia.org/wiki/Hermite_interpolation).
///
/// # See also
///
/// - [`solve`](crate::solve()): only the final state
/// - [`solve_event`](crate::solve_event): stops at a zero of a function
/// - [`hermite`]: the interpolant used between steps
/// - [`solve_fixed`](crate::solve_fixed): fixed steps, no output times
pub fn solve_dense<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    f: F,
    t0: T,
    y: &mut [T],
    t_out: &[T],
    y_out: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Stats, Error<T>> {
    check_finite("t0", t0)?;
    check_state(y)?;
    let t_last = check_times(t0, t_out)?;
    let n = y.len();
    check_len("y_out", y_out, n.saturating_mul(t_out.len()))?;
    let mut pending = t_out.iter().zip(y_out.chunks_exact_mut(n)).peekable();
    while pending.peek().is_some_and(|(t, _)| **t == t0) {
        if let Some((_, out)) = pending.next() {
            out.copy_from_slice(y);
        }
    }
    if t_last == t0 {
        return Ok(Stats::default());
    }
    solve_with(
        tableau,
        f,
        t0,
        t_last,
        y,
        options,
        work,
        |s: &Accepted<'_, T>| {
            while pending
                .peek()
                .is_some_and(|(t, _)| (**t - s.t1) * (s.t1 - s.t0) <= T::ZERO)
            {
                if let Some((&t, out)) = pending.next() {
                    hermite(s, t, out);
                }
            }
            false
        },
    )
}

/// Checks that `t_out` is nonempty, finite and monotone in one direction from `t0`; returns its last value.
fn check_times<T: Float>(t0: T, t_out: &[T]) -> Result<T, Error<T>> {
    let Some(&t_last) = t_out.last() else {
        return Err(invalid("t_out", "must not be empty"));
    };
    let mut previous = t0;
    for &t in t_out {
        if !t.is_finite() || (t_last >= t0 && t < previous) || (t_last <= t0 && t > previous) {
            return Err(invalid("t_out", "must be finite and monotone from t0"));
        }
        previous = t;
    }
    Ok(t_last)
}

/// The time derivative of the cubic Hermite form of one accepted step at `t`, into `out`.
///
/// With `h = t1 - t0`, `th = (t - t0) / h`, `d = y1 - y0` and `inner` as in [`hermite`]:
/// `out = (d + (2 th - 1) inner + th (th - 1) (h f0 + h f1 - 2 d)) / h`.
fn hermite_deriv<T: Float>(step: &Accepted<'_, T>, t: T, out: &mut [T]) {
    let h = step.t1 - step.t0;
    let th = (t - step.t0) / h;
    let values = step.y0.iter().zip(step.y1).zip(step.f0.iter().zip(step.f1));
    for (o, ((a, b), (fa, fb))) in out.iter_mut().zip(values) {
        let d = *b - *a;
        let inner = (T::ONE - T::TWO * th) * d + (th - T::ONE) * h * *fa + th * h * *fb;
        let inner_slope = h * *fa + h * *fb - T::TWO * d;
        *o = (d + (T::TWO * th - T::ONE) * inner + th * (th - T::ONE) * inner_slope) / h;
    }
}

/// Gives the state and its rate of change at the times that you choose, for example every second.
///
/// Like [`solve_dense`], and also fills the slopes in `out` with the derivative of the cubic Hermite form of
/// the step that holds each output time. At a step end the derivative is exactly the stored
/// `f` of that step; inside a step it has local error `O(h^3)`.
///
/// # Usage
///
/// Use it when you need `y` and `y'` at chosen times, for example to draw a phase portrait.
/// `out` holds `2 * y.len() * t_out.len()` values: for each output time, the `y.len()` values and then
/// the `y.len()` slopes.
/// Each leading time equal to `t0` gets `y` and one call of `f` at `(t0, y)`, counted in
/// `evaluations` of the result. A common mistake is a short `out`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `t0`, empty or nonfinite `y`, invalid `t_out` or
/// short `out` (named `y_out` in the error), checked in that order. Then as [`solve_dense`].
///
/// # Examples
///
/// With `y' = 3 t^2`, `y = t^3` and the derivative at `t = 1` is `3`.
///
/// ```
/// use ricemath_ode::{BS23, Options, work_len};
/// use ricemath_ode::dense::solve_dense_deriv;
/// let mut y = [0.0_f64];
/// let mut out = [0.0; 4];
/// let mut work = [0.0; work_len(4, 1)];
/// let rhs = |t: f64, _: &[f64], dy: &mut [f64]| dy[0] = 3.0 * t * t;
/// solve_dense_deriv(&BS23, rhs, 0.0, &mut y, &[0.5, 1.0], &mut out,
///     &Options::default(), &mut work).unwrap();
/// assert!((out[3] - 3.0).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// It makes the same steps as [`solve_dense`]; the value part is the same. It uses the slope of
/// [Hermite interpolation](https://en.wikipedia.org/wiki/Hermite_interpolation).
///
/// # See also
///
/// - [`solve_dense`]: the state only
/// - [`solve_with`]: the accepted steps
pub fn solve_dense_deriv<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    mut f: F,
    t0: T,
    y: &mut [T],
    t_out: &[T],
    out: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Stats, Error<T>> {
    check_finite("t0", t0)?;
    check_state(y)?;
    let t_last = check_times(t0, t_out)?;
    let n = y.len();
    check_len(
        "y_out",
        out,
        n.saturating_mul(2).saturating_mul(t_out.len()),
    )?;
    let mut pending = t_out.iter().zip(out.chunks_exact_mut(2 * n)).peekable();
    let mut start_calls = 0_u32;
    while pending.peek().is_some_and(|(t, _)| **t == t0) {
        if let Some((_, row)) = pending.next() {
            let (value, slope) = row.split_at_mut(n);
            value.copy_from_slice(y);
            f(t0, y, slope);
            start_calls = start_calls.saturating_add(1);
        }
    }
    if t_last == t0 {
        return Ok(Stats {
            evaluations: start_calls,
            ..Stats::default()
        });
    }
    let mut stats = solve_with(
        tableau,
        &mut f,
        t0,
        t_last,
        y,
        options,
        work,
        |s: &Accepted<'_, T>| {
            while pending
                .peek()
                .is_some_and(|(t, _)| (**t - s.t1) * (s.t1 - s.t0) <= T::ZERO)
            {
                if let Some((&t, row)) = pending.next() {
                    let (value, slope) = row.split_at_mut(n);
                    hermite(s, t, value);
                    hermite_deriv(s, t, slope);
                }
            }
            false
        },
    )?;
    stats.evaluations = stats.evaluations.saturating_add(start_calls);
    Ok(stats)
}

/// Gives the state at `t1` and also the area under the curve of each value, from `t0` to `t1`. Use
/// it for a total, such as the total amount that flowed.
///
/// Integrates the accepted-step cubic Hermite solution without extra RHS calls.
/// # Usage
/// Leading `y.len()` entries of `integral` are reset; extra entries are untouched.
/// `y` ends at `t1`. Adds `h*(y0+y1)/2 + h*h*(f0-f1)/12` per accepted step.
/// Cubic interpolation can be less accurate than fifth-order step endpoints.
/// # Errors
/// Checks finite `t0`, finite `t1`, valid `y`, then `integral` length.
/// Nonzero intervals follow [`solve_with`] checks; errors retain accepted contributions.
/// Equal endpoints return zero integrals and default stats without calling `f`.
/// # Examples
/// With `y' = 3 t^2` and `y(0) = 0`, `y = t^3` and the integral of `y` over 0 to 2 is `t^4 / 4 = 4`.
///
/// ```
/// use ricemath_ode::{BS23, Options, solve_integral, work_len};
/// let mut y = [0.0_f64];
/// let mut integral = [0.0];
/// let mut work = [0.0; work_len(4, 1)];
/// let rhs = |t: f64, _: &[f64], dy: &mut [f64]| dy[0] = 3.0 * t * t;
/// solve_integral(&BS23, rhs, 0.0, 2.0, &mut y, &mut integral, &Options::default(), &mut work)
///     .unwrap();
/// assert!((y[0] - 8.0).abs() < 1e-5);
/// assert!((integral[0] - 4.0).abs() < 1e-4);
/// ```
///
/// See also `tests/solve_integral.rs` for cubic, backward and zero-interval cases.
/// # How it fits
/// It makes the same steps as [`solve_dense`](crate::solve_dense()). Use [`solve`](crate::solve())
/// when you need only the state. [`solve_with`](crate::solve_with()) shows the steps that it adds
/// up. The method is [numerical integration](https://en.wikipedia.org/wiki/Numerical_integration)
/// of a cubic on each step.
/// # See also
/// [`solve_dense`] and [`solve_with`].
pub fn solve_integral<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    integral: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Stats, Error<T>> {
    check_finite("t0", t0)?;
    check_finite("t1", t1)?;
    check_state(y)?;
    check_len("integral", integral, y.len())?;
    let (integral, _) = integral.split_at_mut(y.len());
    integral.fill(T::ZERO);
    if t0 == t1 {
        return Ok(Stats::default());
    }
    solve_with(tableau, f, t0, t1, y, options, work, |s| {
        let h = s.t1 - s.t0;
        for ((((sum, a), b), fa), fb) in integral.iter_mut().zip(s.y0).zip(s.y1).zip(s.f0).zip(s.f1)
        {
            *sum = *sum + (T::HALF * h * (*a + *b) + (h * h / T::from_f64(12.0)) * (*fa - *fb));
        }
        false
    })
}
