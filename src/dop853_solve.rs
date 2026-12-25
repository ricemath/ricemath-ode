//! The adaptive drivers of DOP853: [`dop853_solve`], [`dop853_solve_dense`] and
//! [`dop853_solve_event`]. They are a new driver path because the combined error estimate of
//! DOP853 needs two error vectors; [`solve`](crate::solve()) is unchanged. The functions are
//! also reachable as `ricemath_ode::dop853::*`.

use crate::control::initial_step;
use crate::dop853::{
    KEPT, dop853_dense_eval, dop853_dense_prepare, dop853_error_norm, dop853_step, dop853_work_len,
};
use crate::error::{Error, check_finite, check_len, check_state, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Event, Stats};

/// The number of stages that the dense output uses.
const ALL: usize = 16;
/// The order of the error rule (the error estimate has the order 7 on the step).
const EXPONENT_ORDER: u32 = 7;
const SAFETY: f64 = 0.9;
const FAC_MIN: f64 = 0.2;
const FAC_MAX: f64 = 10.0;
const BISECTION_LIMIT: usize = 200;

fn grow<T: Float>(en: T, expo: T, rejected_last: bool) -> T {
    let fac_max = T::from_f64(FAC_MAX);
    let fac = if en == T::ZERO {
        fac_max
    } else {
        fac_max.min(T::from_f64(FAC_MIN).max(T::from_f64(SAFETY) * en.powf(expo)))
    };
    if rejected_last { fac.min(T::ONE) } else { fac }
}

fn shrink<T: Float>(en: T, expo: T) -> T {
    let fac_min = T::from_f64(FAC_MIN);
    if en.is_finite() {
        fac_min.max(T::from_f64(SAFETY) * en.powf(expo))
    } else {
        fac_min
    }
}

/// An accepted step as the observer of the driver sees it.
struct View<'a, T> {
    t0: T,
    t1: T,
    y0: &'a [T],
    y1: &'a [T],
    k: &'a mut [T],
    rc: &'a mut [T],
}

/// Writes `f(t0, y)` as the first stage; the values must be finite.
fn first_stage<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    t0: T,
    y: &[T],
    k: &mut [T],
    stats: &mut Stats,
) -> Result<(), Error<T>> {
    let n = y.len();
    let (k0, _) = k.split_at_mut(n);
    f(t0, y, k0);
    stats.evaluations = 1;
    if k0.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(Error::NonFiniteValue { t: t0 })
    }
}

/// The last stage of an accepted step is the first stage of the next step.
fn carry_last_stage<T: Float>(k: &mut [T], n: usize) {
    let (k0, rest) = k.split_at_mut(n);
    if let Some(last_stage) = rest.chunks_exact(n).nth(KEPT - 2) {
        k0.copy_from_slice(last_stage);
    }
}

/// The adaptive loop. `observe` sees each accepted step (with the right-hand side, for the
/// dense output) and returns `true` to stop.
fn drive<T, F, O>(
    mut f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    mut observe: O,
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    O: FnMut(&mut F, &mut View<'_, T>, &mut Stats) -> Result<bool, Error<T>>,
{
    check_finite("t0", t0)?;
    check_finite("t1", t1)?;
    check_state(y)?;
    options.validate()?;
    let n = y.len();
    check_len("work", work, dop853_work_len(n))?;
    if t1 == t0 {
        return Ok(Stats::default());
    }
    let (k, tail) = work.split_at_mut(ALL * n);
    let (y_new, tail) = tail.split_at_mut(n);
    let (err5, tail) = tail.split_at_mut(n);
    let (err3, rc) = tail.split_at_mut(n);
    let mut stats = Stats::default();
    first_stage(&mut f, t0, y, k, &mut stats)?;
    let mut h = if options.first_step > T::ZERO {
        options.first_step
    } else {
        let (k0, _) = k.split_at(n);
        let (scratch, _) = rc.split_at_mut(2 * n);
        stats.evaluations += 1;
        initial_step(&mut f, t0, t1, y, k0, EXPONENT_ORDER, options, scratch)?
    };
    h = h.min(options.max_step);
    let expo = -(T::ONE / T::from_u32(EXPONENT_ORDER + 1));
    let forward = t1 > t0;
    let mut t = t0;
    let mut rejected_last = false;
    loop {
        if stats.steps >= options.max_steps {
            return Err(Error::TooManySteps { t });
        }
        if h <= T::from_f64(16.0) * T::EPSILON * t.abs() {
            return Err(Error::StepSizeTooSmall { t, h });
        }
        let last = h >= (t1 - t).abs();
        let t_new = if last {
            t1
        } else if forward {
            t + h
        } else {
            t - h
        };
        let hs = t_new - t;
        dop853_step(&mut f, t, hs, y, k, y_new, err5, err3)?;
        stats.evaluations = stats.evaluations.saturating_add(12);
        stats.steps += 1;
        let en = dop853_error_norm(err5, err3, y, y_new, options.atol, options.rtol);
        if en <= T::ONE && y_new.iter().all(|v| v.is_finite()) {
            stats.accepted += 1;
            let stop = {
                let mut view = View {
                    t0: t,
                    t1: t_new,
                    y0: y,
                    y1: y_new,
                    k,
                    rc,
                };
                observe(&mut f, &mut view, &mut stats)?
            };
            y.copy_from_slice(y_new);
            carry_last_stage(k, n);
            t = t_new;
            if stop || last {
                return Ok(stats);
            }
            h = (hs.abs() * grow(en, expo, rejected_last)).min(options.max_step);
            rejected_last = false;
        } else {
            stats.rejected += 1;
            h = hs.abs() * shrink(en, expo);
            rejected_last = true;
        }
    }
}

/// Integrates `y' = f(t, y)` from `t0` to `t1` with DOP853 and adaptive steps; `y` goes in at
/// `t0` and comes out at `t1`.
///
/// The step rule is the one of [`solve`](crate::solve()) (safety 0.9, factors 0.2 to 10) with
/// the error norm of [`dop853_error_norm`] and the exponent `-1/8`. A step is accepted when the
/// norm is at most 1. With `t1 < t0` it integrates backward. It never makes the dense output.
///
/// # Usage
///
/// Use it for a smooth problem at a strict tolerance (relative `1e-8` to `1e-13`), where order 8
/// takes fewer steps than [`DOPRI5`](crate::DOPRI5). `f(t, y, dy)` writes `f(t, y)` into `dy`.
/// `t0`, `t1` have the unit of time, `y` the unit of the state. `work` needs
/// [`dop853_work_len`]`(y.len())` values. Options: [`Options`]. Equal `t0` and `t1` return
/// zero [`Stats`] and leave `y` as it is.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `t0`, `t1` (not finite), `y` (empty or not finite), an option, or
/// `work` (too short); [`Error::NonFiniteValue`] when `f(t0, y)` is not finite;
/// [`Error::TooManySteps`]; [`Error::StepSizeTooSmall`].
///
/// # Examples
///
/// ```
/// use ricemath_ode::dop853::{dop853_solve, dop853_work_len};
/// use ricemath_ode::Options;
/// let mut y = [1.0_f64];
/// let mut work = [0.0; dop853_work_len(1)];
/// let mut options = Options::default();
/// options.rtol = 1e-12;
/// options.atol = 1e-14;
/// let stats = dop853_solve(|_t, y, dy| dy[0] = -y[0], 0.0, 1.0, &mut y, &options, &mut work)?;
/// assert!(stats.accepted > 0);
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-10);
/// # Ok::<(), ricemath_ode::Error<f64>>(())
/// ```
///
/// # See also
///
/// - [`dop853_solve_dense`]: values at chosen times
/// - [`dop853_solve_event`]: stop at a zero of a function
/// - [`solve`](crate::solve()): the other explicit methods
///
/// # References
///
/// - Method: `docs/methods/dop853_solve.md#dop853_solve`.
/// - `SciPy` contributors. (no year). `scipy/integrate/_ivp/dop853_coefficients.py` (BSD-3-Clause), numbers only. scipy v1.16.0. Locator: route X: arrays A, B, C, D, E3, E5. Role: constants. Read: direct, read by the authors of this library.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `scipy_dop853_coefficients`, `hairer_ode1`.
pub fn dop853_solve<T, F>(
    f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
{
    drive(f, t0, t1, y, options, work, |_, _, _| Ok(false))
}

/// Integrates with DOP853 and writes the state at each time of `t_out`, from the dense output
/// of order 7.
///
/// The final state is left in `y` at the last time of `t_out`. Times that equal `t0` get `y` as
/// it was on entry. For each step that holds an output time the function makes 3 more calls of
/// `f` (the dense stages); a step with no output time makes none.
///
/// # Usage
///
/// `t_out` must be finite and monotone from `t0` (the direction of the run is that of the last
/// time). `y_out` receives `y.len()` values per output time, time by time. `work` needs
/// [`dop853_work_len`]`(y.len())` values.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `t0` (`"t0"`), `y` (`"y"`), `t_out` empty or not monotone
/// (`"t_out"`), `y_out` too short (`"y_out"`), an option, `work` too short (`"work"`); also the
/// errors of [`dop853_solve`].
///
/// # Examples
///
/// ```
/// use ricemath_ode::dop853::{dop853_solve_dense, dop853_work_len};
/// use ricemath_ode::Options;
/// let mut y = [1.0_f64];
/// let t_out = [0.5, 1.0, 1.5];
/// let mut y_out = [0.0; 3];
/// let mut work = [0.0; dop853_work_len(1)];
/// let mut options = Options::default();
/// options.rtol = 1e-10;
/// options.atol = 1e-12;
/// let rhs = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
/// dop853_solve_dense(rhs, 0.0, &mut y, &t_out, &mut y_out, &options, &mut work)?;
/// assert!((y_out[0] - libm::exp(-0.5)).abs() < 1e-8);
/// # Ok::<(), ricemath_ode::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`dop853_solve`], [`solve_dense`](crate::solve_dense()).
///
/// # References
///
/// - Method: `docs/methods/dop853_solve.md#dop853_solve_dense`.
/// - `SciPy` contributors. (no year). `scipy/integrate/_ivp/dop853_coefficients.py` (BSD-3-Clause), numbers only. scipy v1.16.0. Locator: route X: arrays A, B, C, D, E3, E5. Role: constants. Read: direct, read by the authors of this library.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `scipy_dop853_coefficients`, `hairer_ode1`.
pub fn dop853_solve_dense<T, F>(
    f: F,
    t0: T,
    y: &mut [T],
    t_out: &[T],
    y_out: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
{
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
    drive(f, t0, t_last, y, options, work, |f, v, stats| {
        let mut ready = false;
        while pending
            .peek()
            .is_some_and(|(t, _)| (**t - v.t1) * (v.t1 - v.t0) <= T::ZERO)
        {
            if !ready {
                let h = v.t1 - v.t0;
                dop853_dense_prepare(f, v.t0, h, v.y0, v.y1, v.k, v.rc)?;
                stats.evaluations = stats.evaluations.saturating_add(3);
                ready = true;
            }
            if let Some((&t, out)) = pending.next() {
                dop853_dense_eval(v.t0, v.t1 - v.t0, v.y0, v.rc, t, out);
            }
        }
        Ok(false)
    })
}

/// Integrates with DOP853 until the function `g(t, y)` changes sign, and finds the time of the
/// change by bisection on the dense output.
///
/// It checks each accepted step: when `g` at the start and at the end of the step have opposite
/// signs (or `g` is 0 at the end), it makes the dense output (3 calls of `f`) and bisects. A
/// zero of `g` at `t0` is not an event. On an event `y` holds the state at the event time and
/// the result is `Event { found: true, t, .. }`; with no event `y` is the state at `t1` and
/// `found` is false.
///
/// # Usage
///
/// `g` returns a value in any unit; only its sign matters. `work` needs
/// [`dop853_work_len`]`(y.len() + 1)` values (the extra `y.len()` values hold the state at the
/// event). Two zeros of `g` inside one step can be missed: use a smaller `max_step` (in
/// [`Options`]).
///
/// # Errors
///
/// [`Error::InvalidInput`]: as [`dop853_solve`], and `work` shorter than
/// `dop853_work_len(y.len() + 1)`.
///
/// # Examples
///
/// ```
/// use ricemath_ode::dop853::{dop853_solve_event, dop853_work_len};
/// use ricemath_ode::Options;
/// // y' = 1 from 0 crosses 0.5 at t = 0.5.
/// let mut y = [0.0_f64];
/// let mut work = [0.0; dop853_work_len(2)];
/// let ev = dop853_solve_event(
///     |_t, _y, dy| dy[0] = 1.0,
///     |_t, y| y[0] - 0.5,
///     0.0, 2.0, &mut y, &Options::default(), &mut work,
/// )?;
/// assert!(ev.found && (ev.t - 0.5).abs() < 1e-12);
/// # Ok::<(), ricemath_ode::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`dop853_solve`], [`solve_event`](crate::solve_event()).
///
/// # References
///
/// - Method: `docs/methods/dop853_solve.md#dop853_solve_event`.
/// - `SciPy` contributors. (no year). `scipy/integrate/_ivp/dop853_coefficients.py` (BSD-3-Clause), numbers only. scipy v1.16.0. Locator: route X: arrays A, B, C, D, E3, E5. Role: constants. Read: direct, read by the authors of this library.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `scipy_dop853_coefficients`, `hairer_ode1`.
pub fn dop853_solve_event<T, F, G>(
    f: F,
    mut g: G,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Event<T>, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    G: FnMut(T, &[T]) -> T,
{
    check_finite("t0", t0)?;
    check_finite("t1", t1)?;
    check_state(y)?;
    let n = y.len();
    check_len("work", work, dop853_work_len(n.saturating_add(1)))?;
    let mut previous = g(t0, y);
    let mut found_at = None;
    let buffer_at = work.len() - n;
    let (head, buffer) = work.split_at_mut(buffer_at);
    let stats = drive(f, t0, t1, y, options, head, |f, v, stats| {
        let at_end = g(v.t1, v.y1);
        let at_start = previous;
        previous = at_end;
        if at_start * at_end > T::ZERO || at_start == T::ZERO {
            return Ok(false);
        }
        if at_end == T::ZERO {
            buffer.copy_from_slice(v.y1);
            found_at = Some(v.t1);
            return Ok(true);
        }
        let h = v.t1 - v.t0;
        dop853_dense_prepare(f, v.t0, h, v.y0, v.y1, v.k, v.rc)?;
        stats.evaluations = stats.evaluations.saturating_add(3);
        let (mut left, mut right, mut left_value) = (v.t0, v.t1, at_start);
        for _ in 0..BISECTION_LIMIT {
            let mid = left + (right - left) / T::TWO;
            if mid == left || mid == right {
                break;
            }
            dop853_dense_eval(v.t0, h, v.y0, v.rc, mid, buffer);
            let mid_value = g(mid, buffer);
            if (mid_value < T::ZERO) == (left_value < T::ZERO) {
                left = mid;
                left_value = mid_value;
            } else {
                right = mid;
            }
        }
        dop853_dense_eval(v.t0, h, v.y0, v.rc, left, buffer);
        found_at = Some(left);
        Ok(true)
    })?;
    if let Some(t_hit) = found_at {
        y.copy_from_slice(buffer);
        Ok(Event::new(true, t_hit, stats))
    } else {
        Ok(Event::new(false, t1, stats))
    }
}
