//! The adaptive driver of the explicit Runge-Kutta pairs. Design point D8 of `PLAN.md`.

use crate::control::{error_norm, initial_step};
use crate::error::{Error, check_finite, check_len, check_state, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Accepted, Stats};
use crate::step::step;
use crate::tableau::Tableau;

/// The safety factor of the step size rule.
const SAFETY: f64 = 0.9;
/// The smallest factor of a new step size.
const FAC_MIN: f64 = 0.2;
/// The largest factor of a new step size.
const FAC_MAX: f64 = 10.0;

/// Tells you how many values the `work` slice of `solve` and `solve_fixed` must hold.
///
/// The length of the work slice of [`solve`] and [`solve_with`]: `(stages + 2) * n`.
///
/// # Usage
/// Allocate this many values for a tableau's stage count and state dimension `n`.
/// Arithmetic saturates on overflow.
///
/// # Examples
/// ```
/// use ricemath_ode::{BS23, work_len};
/// assert_eq!(work_len(BS23.stages(), 2), 12);
/// ```
///
/// # How it fits
///
/// Call it before [`solve`](crate::solve()), [`solve_with`](crate::solve_with()) and
/// [`solve_fixed`](crate::solve_fixed()). Other functions have their own size rules:
/// [`richardson_work_len`](crate::richardson_work_len()),
/// [`rosenbrock23_work_len`](crate::rosenbrock23_work_len()) and
/// [`rosenbrock23_fd_work_len`](crate::rosenbrock23_fd_work_len()).
///
/// # See also
/// [`solve`], [`solve_with`], [`Tableau::stages`].
///
/// # References
///
/// - Method: `docs/methods/solve.md#work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn work_len(stages: usize, n: usize) -> usize {
    (stages.saturating_add(2)).saturating_mul(n)
}

/// The factor of the next step size after an accepted step with error norm `en`.
fn grow<T: Float>(en: T, expo: T, rejected_last: bool) -> T {
    let fac_max = T::from_f64(FAC_MAX);
    let fac = if en == T::ZERO {
        fac_max
    } else {
        fac_max.min(T::from_f64(FAC_MIN).max(T::from_f64(SAFETY) * en.powf(expo)))
    };
    if rejected_last { fac.min(T::ONE) } else { fac }
}

/// The factor of the step size after a rejected step with error norm `en` (NaN or infinite:
/// the smallest factor).
fn shrink<T: Float>(en: T, expo: T) -> T {
    let fac_min = T::from_f64(FAC_MIN);
    if en.is_finite() {
        fac_min.max(T::from_f64(SAFETY) * en.powf(expo))
    } else {
        fac_min
    }
}

fn start_step<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    f: &mut F,
    t0: T,
    t1: T,
    y: &[T],
    options: &Options<T>,
    k: &mut [T],
    tail: &mut [T],
) -> Result<(T, Stats), Error<T>> {
    let n = y.len();
    let mut stats = Stats::default();
    {
        let (k0, _) = k.split_at_mut(n);
        f(t0, y, k0);
        stats.evaluations = 1;
        if !k0.iter().all(|v| v.is_finite()) {
            return Err(Error::NonFiniteValue { t: t0 });
        }
    }
    let mut h = if options.first_step > T::ZERO {
        options.first_step
    } else {
        let (k0, _) = k.split_at(n);
        let q = tableau.step_order();
        stats.evaluations += 1;
        initial_step(f, t0, t1, y, k0, q, options, tail)?
    };
    h = h.min(options.max_step);
    Ok((h, stats))
}

/// Finds the state of your system at time `t1`, when you know the rule of change `f` and the state
/// at `t0`. The solver chooses the step size for you.
///
/// Integrates `y' = f(t, y)` from `t0` to `t1` with an embedded pair and an adaptive step size.
///
/// `y` holds `y(t0)` on entry and `y(t1)` on return. `f(t, y, dy)` writes `f(t, y)` into
/// `dy`. `work` holds at least [`work_len`]`(S, y.len())` values. This is [`solve_with`]
/// with an observer that never stops the run.
///
/// # Usage
///
/// Use it as the default adaptive solver when you need the state at `t1`. Use
/// [`solve_dense`](crate::solve_dense) for output at several times, [`solve_event`](crate::solve_event) to stop at an event, and
/// [`solve_fixed`](crate::solve_fixed) for a fixed step. `t0`, `t1` are times (`t1 < t0` integrates backwards).
/// Error control uses `Options::rtol` (no unit) and `Options::atol` (unit of `y`); the result is
/// within a small multiple of `atol + rtol * |y|`, not exact. Use `f64` for tolerances below
/// about `1e-5`. A common mistake is `atol = 0` with a state that passes through 0.
///
/// # Errors
///
/// As [`solve_with`].
///
/// # Examples
///
/// ```
/// use ricemath_ode::{BS23, Options, solve, work_len};
/// let mut y = [1.0_f64];
/// let mut work = [0.0; work_len(4, 1)];
/// let mut options = Options::default();
/// options.rtol = 1e-8;
/// options.atol = 1e-10;
/// let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
/// let stats = solve(&BS23, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
/// assert!((y[0] - (-1.0_f64).exp()).abs() < 1e-8);
/// assert_eq!(stats.steps, stats.accepted + stats.rejected);
/// ```
///
/// # How it fits
///
/// Call [`work_len`](crate::work_len()) first to size `work`. Use
/// [`solve_with`](crate::solve_with()) to see each step, [`solve_dense`](crate::solve_dense()) for
/// values at chosen times, [`solve_event`](crate::solve_event()) to stop at an event and
/// [`solve_fixed`](crate::solve_fixed()) for a fixed number of steps. For a
/// [stiff](https://en.wikipedia.org/wiki/Stiff_equation) problem use
/// [`rosenbrock23`](crate::rosenbrock23()). The method is an embedded [Runge–Kutta
/// method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) with [adaptive step
/// size](https://en.wikipedia.org/wiki/Adaptive_step_size).
///
/// # See also
///
/// - [`solve_with`]: the same with an observer
/// - [`solve_dense`](crate::solve_dense): output at chosen times
/// - [`solve_event`](crate::solve_event): stop at an event
/// - [`solve_fixed`](crate::solve_fixed): fixed step
/// - [`rosenbrock23`](crate::rosenbrock23()): for stiff problems
///
/// # References
///
/// - Method: `docs/methods/solve.md#solve`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `hairer_ode1`.
pub fn solve<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Stats, Error<T>> {
    solve_with(
        tableau,
        f,
        t0,
        t1,
        y,
        options,
        work,
        |_: &Accepted<'_, T>| false,
    )
}

/// Follows the system like `solve` and shows each accepted step to a function of yours. That
/// function can stop the run early.
///
/// Integrates `y' = f(t, y)` from `t0` to `t1` and gives each accepted step to `observe`.
///
/// The method (design point D8 of `PLAN.md`): `f0 = f(t0, y0)`; the first step is
/// `options.first_step` or [`initial_step`] with `q = tableau.step_order()`, then at most
/// `options.max_step`. Each step: stop with [`Error::TooManySteps`] when `options.max_steps`
/// steps are made; stop with [`Error::StepSizeTooSmall`] when `h <= 16 * EPSILON * |t|`; the
/// step ends at `t1` when `h >= |t1 - t|`, else at `t + h` (or `t - h` when `t1 < t0`); one
/// [`step`]; the error norm [`error_norm`]`(err, y, y_new, atol, rtol)`. The step is accepted
/// when the norm is at most 1 and `y_new` is finite. Then `f1 = f(t_new, y_new)` (the last
/// stage for a first same as last tableau), `observe` sees the step, and the next step size is
/// `min(|h| * fac, max_step)` with `fac = min(10, max(0.2, 0.9 * norm^(-1 / (q + 1))))`
/// (10 for a norm of 0; at most 1 just after a rejected step). A rejected step retries with
/// `|h| * max(0.2, 0.9 * norm^(-1 / (q + 1)))` (0.2 for a NaN or infinite norm). The run ends
/// at `t1` or when `observe` returns true; `y` then holds the state at the end of the last
/// accepted step.
///
/// # Errors
///
/// [`Error::InvalidInput`] in the order of the arguments: `tableau` without an error estimate
/// (`"tableau"`); `t0`, `t1` not finite; `y` empty or not finite (`"y"`); an option
/// ([`Options::validate`]); `work` too short (`"work"`). [`Error::NonFiniteValue`] when
/// `f(t0, y0)` is not finite; [`Error::TooManySteps`]; [`Error::StepSizeTooSmall`].
/// # Usage
///
/// Use it when you must see each accepted step: to log, to stop early, or to build dense
/// output ([`hermite`](crate::hermite())). `observe` gets each accepted step as an [`Accepted`] and returns `true`
/// to stop; `y` then holds the state at that step end. Inputs and tolerances are as for
/// [`solve`]. A common mistake is to keep the slices of the [`Accepted`] after `observe` returns.
///
/// # Examples
///
/// ```
/// use ricemath_ode::{BS23, Options, solve_with, work_len};
/// let mut y = [1.0_f64];
/// let mut work = [0.0; work_len(4, 1)];
/// let mut seen = 0_u32;
/// let stats = solve_with(&BS23, |_t, y, dy| dy[0] = -y[0], 0.0, 1.0, &mut y,
///     &Options::default(), &mut work, |_step| { seen += 1; false }).unwrap();
/// assert_eq!(seen, stats.accepted);
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-2);
/// ```
///
/// # How it fits
///
/// [`solve`](crate::solve()) is this function with an observer that never stops the run. Use
/// [`hermite`](crate::hermite()) inside `observe` to read values between the two ends of a step.
/// [`solve_dense`](crate::solve_dense()), [`solve_integral`](crate::solve_integral()) and
/// [`solve_event`](crate::solve_event()) are built on this function. The method is an embedded
/// [Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) with [adaptive
/// step size](https://en.wikipedia.org/wiki/Adaptive_step_size).
///
/// # See also
///
/// - [`solve`]: no observer
/// - [`solve_dense`](crate::solve_dense): dense output on top of this function
/// - [`hermite`](crate::hermite()): interpolate inside an observed step
///
/// # References
///
/// - Method: `docs/methods/solve.md#solve_with`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `hairer_ode1`.
pub fn solve_with<T, F, O, const S: usize>(
    tableau: &Tableau<S>,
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
    O: FnMut(&Accepted<'_, T>) -> bool,
{
    if tableau.error_order == 0 {
        return Err(invalid("tableau", "has no error estimate"));
    }
    check_finite("t0", t0)?;
    check_finite("t1", t1)?;
    check_state(y)?;
    options.validate()?;
    let n = y.len();
    check_len("work", work, work_len(S, n))?;
    if t1 == t0 {
        return Ok(Stats::default());
    }
    let (k, tail) = work.split_at_mut(S * n);
    let (mut h, mut stats) = start_step(tableau, &mut f, t0, t1, y, options, k, tail)?;
    let (y_new, rest) = tail.split_at_mut(n);
    let (scratch, _) = rest.split_at_mut(n);
    let calls = u32::try_from(S).unwrap_or(u32::MAX).saturating_sub(1);
    let expo = -(T::ONE / T::from_u32(tableau.step_order().saturating_add(1)));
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
        step(tableau, &mut f, t, hs, y, k, y_new, scratch)?;
        stats.evaluations = stats.evaluations.saturating_add(calls);
        stats.steps += 1;
        let en = error_norm(scratch, y, y_new, options.atol, options.rtol);
        if en <= T::ONE && y_new.iter().all(|v| v.is_finite()) {
            stats.accepted += 1;
            if tableau.fsal {
                if let Some(last_stage) = k.chunks_exact(n).next_back() {
                    scratch.copy_from_slice(last_stage);
                }
            } else {
                f(t_new, y_new, scratch);
                stats.evaluations = stats.evaluations.saturating_add(1);
            }
            let (k0, _) = k.split_at_mut(n);
            let stop = observe(&Accepted {
                t0: t,
                t1: t_new,
                y0: y,
                y1: y_new,
                f0: k0,
                f1: scratch,
            });
            y.copy_from_slice(y_new);
            k0.copy_from_slice(scratch);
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

#[rustfmt::skip]
#[path = "generated/solve.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{grow, shrink, solve, solve_with, work_len};
    use crate::error::Error;
    use crate::options::Options;
    use crate::outcome::Accepted;
    use crate::tableau::{BS23, Tableau};

    fn decay(_t: f64, y: &[f64], dy: &mut [f64]) {
        for (d, v) in dy.iter_mut().zip(y) {
            *d = -*v;
        }
    }

    #[test]
    fn factors() {
        assert_eq!(grow(0.0_f64, -0.5, false).to_bits(), 10.0_f64.to_bits());
        assert_eq!(grow(0.0_f64, -0.5, true).to_bits(), 1.0_f64.to_bits());
        assert_eq!(grow(1e-12_f64, -0.5, false).to_bits(), 10.0_f64.to_bits());
        assert_eq!(shrink(f64::NAN, -0.5).to_bits(), 0.2_f64.to_bits());
        assert_eq!(shrink(1e6_f64, -0.5).to_bits(), 0.2_f64.to_bits());
        assert!(shrink(2.0_f32, -0.5) < 0.9);
    }

    #[test]
    fn input_errors_and_stops() {
        let o = Options::default();
        let mut w = [0.0; work_len(4, 1)];
        let mut y = [1.0];
        let rk1 = Tableau::new("euler", [[0.0]], [1.0], [0.0], [0.0], 1, 0, false);
        let e = solve(&rk1, decay, 0.0, 1.0, &mut y, &o, &mut [0.0; 3]);
        assert!(matches!(
            e,
            Err(Error::InvalidInput {
                name: "tableau",
                ..
            })
        ));
        let e = solve(&BS23, decay, 0.0, 1.0, &mut y, &o, &mut w[..5]);
        assert!(matches!(e, Err(Error::InvalidInput { name: "work", .. })));
        let nan = |_t: f64, _y: &[f64], dy: &mut [f64]| dy.fill(f64::NAN);
        let e = solve(&BS23, nan, 0.0, 1.0, &mut y, &o, &mut w);
        assert!(matches!(e, Err(Error::NonFiniteValue { .. })));
        let mut tiny = o;
        tiny.first_step = 1e-300;
        tiny.max_step = 1e-300;
        let e = solve(&BS23, decay, 1.0, 2.0, &mut y, &tiny, &mut w);
        assert!(matches!(e, Err(Error::StepSizeTooSmall { .. })));
        let mut count = 0;
        let stats = solve_with(
            &BS23,
            decay,
            0.0,
            10.0,
            &mut y,
            &o,
            &mut w,
            |s: &Accepted<'_, f64>| {
                count += 1;
                s.t1 >= 1.0
            },
        );
        assert!(stats.is_ok_and(|s| s.accepted == count));
    }
}
