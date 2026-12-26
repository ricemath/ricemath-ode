//! Event location: the first sign change of `g(t, y)` along the solution, found on the cubic Hermite form.
//!
//! The specification is in `spec/event.yaml` and the tests are in `tests/event.rs`.
//!
//! Signature (keep it exactly; the spec file holds the formula, the input rules, the citations
//! and the routes):
//!
//! ```text
//! pub fn solve_event<T: Float, F: FnMut(T, &[T], &mut [T]), G: FnMut(T, &[T]) -> T, const S: usize>(tableau: &Tableau<S>, f: F, mut g: G, t0: T, t1: T, y: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Event<T>, Error<T>>
//! ```
//!
//! Inputs in the order of the arguments: `t0`, `t1` finite (`"t0"`, `"t1"`), `y`
//! (`check_state`), the options (`Options::validate`), `work` at least
//! `crate::solve::work_len(S, n) + n` values (`"work"`; the last `n` values are the buffer of
//! the event state).
//!
//! Method: `g_prev = g(t0, y)`. Run `crate::solve::solve_with(tableau, f, t0, t1, y, options,
//! work_head, observe)`. For an accepted step `s`: `ga = g_prev`, `gb = g(s.t1, s.y1)`,
//! `g_prev = gb`. If `ga * gb > 0` or `ga == 0`: return false (no event in this step; an event
//! exactly at the start is not reported). If `gb == 0`: the event is at `s.t1` with the state
//! `s.y1`. Else bisect on the Hermite form: `lo = s.t0`, `hi = s.t1`, `glo = ga`; at most 200
//! times: `mid = lo + (hi - lo) / 2`; stop when `mid == lo` or `mid == hi`;
//! `gm = g(mid, hermite(s, mid))`; if `(gm < 0) == (glo < 0)` then `lo = mid, glo = gm` else
//! `hi = mid`. The event is at `lo` with the state `hermite(s, lo)` (in the buffer); return
//! true. After the run: with an event, copy the buffer into `y` and return
//! `Event::new(true, t_event, stats)`; else `y` holds `y(t1)` and the result is
//! `Event::new(false, t1, stats)`.
//!
//! Fixture rows: `solve_event` with methods `bs23` and `dopri5`, variants `found` (1 or 0),
//! `t` (the event time, or `t1`) and `y` (the state, `index` = component). The event function
//! of each problem is `common::problems::Problem::event`.

use crate::error::{Error, check_finite, check_len, check_state};
use crate::float::Float;
use crate::hermite::hermite;
use crate::options::Options;
use crate::outcome::{Accepted, Event};
use crate::solve::{solve_with, work_len};
use crate::tableau::Tableau;

/// Solver options and the permitted event crossing direction.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub struct EventOptions<'a, T> {
    /// Integration tolerances and step limits.
    pub solve: &'a Options<T>,
    /// Crossing direction in integration order: -1 falling, 0 any, 1 rising.
    pub direction: i8,
}

impl<'a, T> EventOptions<'a, T> {
    /// Uses the solver options and accepts crossings in either direction.
    ///
    /// # Usage
    ///
    /// Use it to build the options of [`solve_event_dir`] from ordinary [`Options`]. The
    /// direction is `0`: a crossing in either direction ends the run. Chain
    /// [`EventOptions::with_direction`] to accept only one direction.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ode::Options;
    /// use ricemath_ode::event::EventOptions;
    /// let options = Options::<f64>::default();
    /// let event_options = EventOptions::new(&options);
    /// assert_eq!(event_options.direction, 0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`EventOptions::with_direction`]: select one crossing direction
    /// - [`solve_event_dir`]: the solver that reads these options
    ///
    /// # References
    ///
    /// - Method: `docs/methods/event.md#eventoptionsnew`.
    /// - Defined or derived in the method section; no outside source.
    #[must_use]
    pub const fn new(solve: &'a Options<T>) -> Self {
        Self {
            solve,
            direction: 0,
        }
    }

    /// Selects a crossing direction, validated when solving.
    ///
    /// # Usage
    ///
    /// Use `1` for a rising crossing, `-1` for a falling crossing and `0` for either. The
    /// direction follows the order of integration, so it also applies to backward runs. The
    /// value is not checked here: [`solve_event_dir`] returns an error for any other value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ode::Options;
    /// use ricemath_ode::event::EventOptions;
    /// let options = Options::<f64>::default();
    /// let event_options = EventOptions::new(&options).with_direction(-1);
    /// assert_eq!(event_options.direction, -1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`EventOptions::new`]: the options with direction `0`
    /// - [`solve_event_dir`]: the solver that checks and uses the direction
    ///
    /// # References
    ///
    /// - Method: `docs/methods/event.md#eventoptionswith_direction`.
    /// - Defined or derived in the method section; no outside source.
    #[must_use]
    pub const fn with_direction(mut self, direction: i8) -> Self {
        self.direction = direction;
        self
    }
}

/// The most bisection steps on one accepted step.
///
/// The search also stops when the two times are adjacent floating-point values.
const BISECTION_LIMIT: usize = 200;

/// The event time in this accepted step, or `None` when the step has no event.
///
/// `g_start` is `g` at the left end of the step and `g_end` is `g` at the right end.
/// A zero at the left end is not an event. The state at a found event is written into
/// `state` (the Hermite value at the left end of the final bracket, or `y1` when `g_end` is 0).
fn event_in_step<T, G>(
    step: &Accepted<'_, T>,
    g: &mut G,
    g_start: T,
    g_end: T,
    state: &mut [T],
) -> Option<T>
where
    T: Float,
    G: FnMut(T, &[T]) -> T,
{
    if g_start * g_end > T::ZERO || g_start == T::ZERO {
        return None;
    }
    if g_end == T::ZERO {
        state.copy_from_slice(step.y1);
        return Some(step.t1);
    }
    let mut left = step.t0;
    let mut right = step.t1;
    let mut left_value = g_start;
    for _ in 0..BISECTION_LIMIT {
        let mid = left + (right - left) / T::TWO;
        if mid == left || mid == right {
            break;
        }
        hermite(step, mid, state);
        let mid_value = g(mid, state);
        if (mid_value < T::ZERO) == (left_value < T::ZERO) {
            left = mid;
            left_value = mid_value;
        } else {
            right = mid;
        }
    }
    hermite(step, left, state);
    Some(left)
}

/// Follows the system until a value `g` that you choose changes sign, for example until a ball hits
/// the floor. It tells you the time of that event and the state then.
///
/// Integrates `y' = f(t, y)` from `t0` to `t1` and stops at the first sign change of `g`.
///
/// `y` holds `y(t0)` on entry. On return it holds the state at the event, or `y(t1)` when
/// `g` does not change sign on `(t0, t1]`. `f(t, y, dy)` writes `f(t, y)` into `dy`.
/// `g(t, y)` is the event function. `work` holds at least [`work_len`]`(S, n) + n` values,
/// where `n` is `y.len()`: [`solve_with`] uses the head, and the last `n` values hold the
/// event state.
///
/// A zero of `g` at `t0` is not an event. On each accepted step, `ga` is `g` at the start of
/// the step and `gb` is `g` at its end (`ga` of the first step is `g(t0, y0)`; after that,
/// `ga` is the previous `gb`). The step has no event when `ga * gb > 0` or `ga == 0`. When
/// `gb == 0` the event is the end of the step and the state is `y` there. Otherwise the time
/// is the left end of a bisection of `g(t, hermite(t))` on that step: at most 200 steps of
/// `mid = lo + (hi - lo) / 2`, stopping when `mid` equals `lo` or `hi`. The test
/// `(gm < 0) == (glo < 0)` moves `lo` to `mid`; the other result moves `hi`. The state is
/// the cubic [`hermite`] value at that time.
///
/// # Usage
///
/// Use it to integrate until `g(t, y)` changes sign, for example a threshold or a bounce.
/// Use [`solve`](crate::solve()) when there is no stop condition and [`solve_dense`](crate::solve_dense) for output at set times.
/// `t0` and `t1` are times; `y` holds the state and ends at the event, or at `t1` when
/// `Event::found` is false. The event time is found on the cubic [`hermite`] form of the step, so
/// its accuracy is that of the cubic. A zero of `g` at `t0` is not an event. A common mistake is a
/// `g` that touches zero without a sign change; it is not found. `work` needs one more `n` values
/// than [`solve`](crate::solve()).
///
/// # Errors
///
/// [`Error::InvalidInput`] in this order: `t0` or `t1` not finite (`"t0"`, `"t1"`); `y`
/// empty or not finite (`"y"`); an option ([`Options::validate`]); `work` shorter than
/// [`work_len`]`(S, n) + n` (`"work"`). The call then returns the errors of [`solve_with`]:
/// a tableau with no error estimate (`"tableau"`), [`Error::NonFiniteValue`],
/// [`Error::TooManySteps`] and [`Error::StepSizeTooSmall`].
///
/// # Examples
///
/// ```
/// use ricemath_ode::event::solve_event;
/// use ricemath_ode::{BS23, Options, work_len};
/// let mut options = Options::default();
/// options.rtol = 1e-8;
/// options.atol = 1e-10;
/// let mut y = [1.0_f64];
/// let mut work = [0.0; work_len(4, 1) + 1];
/// let event = solve_event(
///     &BS23,
///     |_t: f64, state: &[f64], dy: &mut [f64]| dy[0] = -state[0],
///     |_t: f64, state: &[f64]| state[0] - 0.5,
///     0.0,
///     2.0,
///     &mut y,
///     &options,
///     &mut work,
/// )
/// .unwrap();
/// assert!(event.found);
/// assert!((event.t - libm::log(2.0)).abs() < 1e-6);
/// assert!((y[0] - 0.5).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// Use [`solve_event_dir`](crate::solve_event_dir()) to catch only a rising or only a falling
/// crossing. Use [`solve`](crate::solve()) when there is no stop condition and
/// [`solve_dense`](crate::solve_dense()) for output at set times. The work space needs `n` more
/// values than for [`solve`](crate::solve()). The method is
/// [bisection](https://en.wikipedia.org/wiki/Bisection_method) on the [cubic Hermite
/// curve](https://en.wikipedia.org/wiki/Cubic_Hermite_spline).
///
/// # See also
///
/// - [`solve`](crate::solve()): no stop condition
/// - [`solve_dense`](crate::solve_dense): output at chosen times
/// - [`hermite`]: the interpolant used to find the zero
/// - [`solve_with`]: the observer form
///
/// # References
///
/// - Method: `docs/methods/event.md#solve_event`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `hairer_ode1`.
pub fn solve_event<T, F, G, const S: usize>(
    tableau: &Tableau<S>,
    f: F,
    g: G,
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
    solve_event_dir(tableau, f, g, t0, t1, y, &EventOptions::new(options), work)
}

/// Does the same as `solve_event`, but it stops only for a crossing in the direction that you
/// choose.
///
/// Integrates until the first crossing in the requested direction.
///
/// [`EventOptions::direction`] `1` requires `ga < 0 <= gb`, `-1` requires `ga > 0 >= gb`,
/// and `0` uses [`solve_event`] behavior. Direction follows the order of
/// integration, including backward runs. A zero at the start does not count.
/// State, bisection and workspace requirements are those of [`solve_event`].
///
/// # Usage
///
/// Use it when only a rising or only a falling crossing of `g` must stop the run, for
/// example a ball that must pass a height downward. Build the options with
/// [`EventOptions::new`] and [`EventOptions::with_direction`]. With direction `0` it gives
/// the same result as [`solve_event`]. A common mistake is to read the direction as a time
/// order: in a backward run it follows the order of integration, not increasing time.
///
/// # Errors
///
/// An invalid direction returns [`Error::InvalidInput`] with name `"direction"`
/// before any other input check or callback. Other errors follow [`solve_event`].
///
/// # Examples
///
/// ```
/// use ricemath_ode::{BS23, Options, work_len};
/// use ricemath_ode::event::{EventOptions, solve_event_dir};
/// let mut y = [1.0_f64];
/// let mut work = [0.0; work_len(4, 1) + 1];
/// let result = solve_event_dir(&BS23, |_, y, dy| dy[0] = -y[0],
///     |_, y| y[0] - 0.5, 0.0, 2.0, &mut y,
///     &EventOptions::new(&Options::default()).with_direction(-1), &mut work).unwrap();
/// assert!(result.found);
/// ```
///
/// # How it fits
///
/// It is [`solve_event`](crate::solve_event()) with a filter. Build `event_options` with
/// `EventOptions::new` and `EventOptions::with_direction`. [`solve_with`](crate::solve_with())
/// gives the observer form. The method is
/// [bisection](https://en.wikipedia.org/wiki/Bisection_method) on the [cubic Hermite
/// curve](https://en.wikipedia.org/wiki/Cubic_Hermite_spline), for a [sign
/// change](https://en.wikipedia.org/wiki/Zero_crossing) in one direction.
///
/// # See also
///
/// - [`solve_event`]: the same search with either crossing direction
/// - [`EventOptions`]: the options and the direction
/// - [`solve_with`]: the observer form
///
/// # References
///
/// - Method: `docs/methods/event.md#solve_event_dir`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `hairer_ode1`.
pub fn solve_event_dir<T, F, G, const S: usize>(
    tableau: &Tableau<S>,
    f: F,
    mut g: G,
    t0: T,
    t1: T,
    y: &mut [T],
    event_options: &EventOptions<'_, T>,
    work: &mut [T],
) -> Result<Event<T>, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    G: FnMut(T, &[T]) -> T,
{
    let direction = event_options.direction;
    if !(-1..=1).contains(&direction) {
        return Err(Error::InvalidInput {
            name: "direction",
            reason: "must be -1, 0 or 1",
        });
    }
    let options = event_options.solve;
    check_finite("t0", t0)?;
    check_finite("t1", t1)?;
    check_state(y)?;
    options.validate()?;
    let n = y.len();
    check_len("work", work, work_len(S, n).saturating_add(n))?;
    let mut previous = g(t0, y);
    let mut found_at = None;
    let buffer_at = work.len() - n;
    let (head, buffer) = work.split_at_mut(buffer_at);
    let stats = solve_with(tableau, f, t0, t1, y, options, head, |step| {
        let at_end = g(step.t1, step.y1);
        let at_start = previous;
        previous = at_end;
        let crossing = match direction {
            1 => at_start < T::ZERO && at_end >= T::ZERO,
            -1 => at_start > T::ZERO && at_end <= T::ZERO,
            _ => true,
        };
        found_at = if crossing {
            event_in_step(step, &mut g, at_start, at_end, buffer)
        } else {
            None
        };
        found_at.is_some()
    })?;
    if let Some(t_hit) = found_at {
        y.copy_from_slice(buffer);
        Ok(Event::new(true, t_hit, stats))
    } else {
        Ok(Event::new(false, t1, stats))
    }
}

#[cfg(test)]
mod mutation_tests {
    use super::event_in_step;
    use crate::outcome::Accepted;

    #[test]
    fn bisection_zero_stays_on_nonnegative_side() {
        let step = Accepted {
            t0: 0.0_f64,
            t1: 1.0,
            y0: &[0.0],
            y1: &[1.0],
            f0: &[1.0],
            f1: &[1.0],
        };
        let mut state = [0.0];
        // Positive to negative: the exact midpoint becomes the left bracket.
        let found = event_in_step(&step, &mut |t, _| 0.5 - t, 0.5, -0.5, &mut state);
        assert_eq!(found.map(f64::to_bits), Some(0.5_f64.to_bits()));
        // Negative to positive: the exact midpoint remains the right bracket.
        let found = event_in_step(&step, &mut |t, _| t - 0.5, -0.5, 0.5, &mut state);
        assert_eq!(found.map(f64::to_bits), Some((0.5_f64.to_bits()) - 1));
    }

    #[test]
    fn adjacent_times_need_no_event_callback() {
        let step = Accepted {
            t0: 1.0_f64,
            t1: f64::from_bits(1.0_f64.to_bits() + 1),
            y0: &[0.0],
            y1: &[1.0],
            f0: &[1.0],
            f1: &[1.0],
        };
        let mut calls = 0;
        let result = event_in_step(
            &step,
            &mut |_, _| {
                calls += 1;
                -1.0
            },
            -1.0,
            1.0,
            &mut [0.0],
        );
        assert_eq!(result.map(f64::to_bits), Some(1.0_f64.to_bits()));
        assert_eq!(calls, 0);
    }
}
