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

/// Integrates the solution over the run using each accepted step's cubic Hermite form.
///
/// # Usage
///
/// Supply `integral` with at least `y.len()` entries and the usual solver workspace.
/// Its leading entries are reset to zero; extra entries are untouched. `y` ends at
/// `t1`. The observer adds `h*(y0+y1)/2 + h*h*(f0-f1)/12`, without extra RHS calls.
/// Cubic interpolation can be less accurate than the step endpoints of a fifth-order pair.
/// On solver failure, the integral contains contributions from accepted steps so far.
///
/// # Errors
///
/// Checks finite `t0`, finite `t1`, valid `y`, then the length of `integral`.
/// For a nonzero interval, remaining checks and errors follow [`solve_with`].
/// A zero interval returns zero integrals and default statistics without calling `f`.
///
/// # Examples
///
/// ```
/// use ricemath_ode::{BS23, Options, work_len, dense::solve_integral};
/// let mut y = [2.0_f64];
/// let mut integral = [0.0];
/// let mut work = [0.0; work_len(4, 1)];
/// solve_integral(&BS23, |_, _, dy| dy[0] = 0.0, 0.0, 3.0,
///     &mut y, &mut integral, &Options::default(), &mut work).unwrap();
/// assert!((integral[0] - 6.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`solve_dense`] samples the same cubic form; [`solve_with`] supplies its endpoints.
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
            *sum = *sum + T::HALF * h * (*a + *b) + (h * h / T::from_f64(12.0)) * (*fa - *fb);
        }
        false
    })
}
