//! Fixed-step explicit Runge-Kutta tableaus and a solve with any tableau.
//! The tableaus below have zero error weights: use [`step`] or [`solve_fixed`].
//! The adaptive driver rejects them because they have no error estimate.

use crate::error::{Error, check_finite, check_len, check_state, invalid};
use crate::float::Float;
use crate::outcome::Stats;
use crate::solve::work_len;
use crate::step::step;
use crate::tableau::Tableau;

/// The classical four-stage Runge-Kutta tableau, with solution of order 4.
///
/// ```text
/// c = 0, 1/2, 1/2, 1
/// A = 1/2; 0, 1/2; 0, 0, 1
/// b = 1/6, 1/3, 1/3, 1/6
/// e = 0, 0, 0, 0
/// ```
///
/// Use with [`step`] or [`solve_fixed`], supplying their required work slices.
///
/// # Errors
///
/// This constant has no error estimate (`error_order = 0`); the adaptive driver rejects
/// it with [`Error::InvalidInput`] named `"tableau"`.
///
/// # Example
///
/// ```
/// use ricemath_ode::fixed::RK4;
/// assert_eq!(RK4.stages(), 4);
/// assert_eq!(RK4.order, 4);
/// assert_eq!(RK4.error_order, 0);
/// ```
pub const RK4: Tableau<4> = Tableau {
    name: "rk4",
    a: [
        [0.0, 0.0, 0.0, 0.0],
        [1.0 / 2.0, 0.0, 0.0, 0.0],
        [0.0, 1.0 / 2.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ],
    b: [1.0 / 6.0, 1.0 / 3.0, 1.0 / 3.0, 1.0 / 6.0],
    e: [0.0; 4],
    c: [0.0, 1.0 / 2.0, 1.0 / 2.0, 1.0],
    order: 4,
    error_order: 0,
    fsal: false,
};

/// The 1-stage Euler tableau, with solution of order 1.
/// ```text
/// c = 0.0; b = 1.0
/// A = 0.0
/// ```
pub const EULER: Tableau<1> = Tableau {
    name: "euler",
    a: [[0.0]],
    b: [1.0],
    e: [0.0; 1],
    c: [0.0],
    order: 1,
    error_order: 0,
    fsal: false,
};

/// The 2-stage explicit midpoint tableau, with solution of order 2.
/// ```text
/// c = 0.0, 1.0 / 2.0; b = 0.0, 1.0
/// A = 0.0, 0.0; 1.0 / 2.0, 0.0
/// ```
pub const MIDPOINT: Tableau<2> = Tableau {
    name: "midpoint",
    a: [[0.0, 0.0], [1.0 / 2.0, 0.0]],
    b: [0.0, 1.0],
    e: [0.0; 2],
    c: [0.0, 1.0 / 2.0],
    order: 2,
    error_order: 0,
    fsal: false,
};

/// The 2-stage Heun tableau, with solution of order 2.
/// ```text
/// c = 0.0, 1.0; b = 1.0 / 2.0, 1.0 / 2.0
/// A = 0.0, 0.0; 1.0, 0.0
/// ```
pub const HEUN: Tableau<2> = Tableau {
    name: "heun",
    a: [[0.0, 0.0], [1.0, 0.0]],
    b: [1.0 / 2.0, 1.0 / 2.0],
    e: [0.0; 2],
    c: [0.0, 1.0],
    order: 2,
    error_order: 0,
    fsal: false,
};

/// The 2-stage Ralston tableau, with solution of order 2.
/// ```text
/// c = 0.0, 2.0 / 3.0; b = 1.0 / 4.0, 3.0 / 4.0
/// A = 0.0, 0.0; 2.0 / 3.0, 0.0
/// ```
pub const RALSTON: Tableau<2> = Tableau {
    name: "ralston",
    a: [[0.0, 0.0], [2.0 / 3.0, 0.0]],
    b: [1.0 / 4.0, 3.0 / 4.0],
    e: [0.0; 2],
    c: [0.0, 2.0 / 3.0],
    order: 2,
    error_order: 0,
    fsal: false,
};

/// The 3-stage strong stability preserving Runge-Kutta tableau, with solution of order 3.
/// ```text
/// c = 0.0, 1.0, 1.0 / 2.0; b = 1.0 / 6.0, 1.0 / 6.0, 2.0 / 3.0
/// A = 0.0, 0.0, 0.0; 1.0, 0.0, 0.0; 1.0 / 4.0, 1.0 / 4.0, 0.0
/// ```
pub const SSPRK3: Tableau<3> = Tableau {
    name: "ssprk3",
    a: [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0 / 4.0, 1.0 / 4.0, 0.0],
    ],
    b: [1.0 / 6.0, 1.0 / 6.0, 2.0 / 3.0],
    e: [0.0; 3],
    c: [0.0, 1.0, 1.0 / 2.0],
    order: 3,
    error_order: 0,
    fsal: false,
};

/// The 4-stage Runge-Kutta 3/8 rule tableau, with solution of order 4.
/// ```text
/// c = 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0; b = 1.0 / 8.0, 3.0 / 8.0, 3.0 / 8.0, 1.0 / 8.0
/// A = 0.0, 0.0, 0.0, 0.0; 1.0 / 3.0, 0.0, 0.0, 0.0; -1.0 / 3.0, 1.0, 0.0, 0.0; 1.0, -1.0, 1.0, 0.0
/// ```
pub const RK38: Tableau<4> = Tableau {
    name: "rk38",
    a: [
        [0.0, 0.0, 0.0, 0.0],
        [1.0 / 3.0, 0.0, 0.0, 0.0],
        [-1.0 / 3.0, 1.0, 0.0, 0.0],
        [1.0, -1.0, 1.0, 0.0],
    ],
    b: [1.0 / 8.0, 3.0 / 8.0, 3.0 / 8.0, 1.0 / 8.0],
    e: [0.0; 4],
    c: [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0],
    order: 4,
    error_order: 0,
    fsal: false,
};

/// Follows the system with a number of equal steps that you choose. Use it when you need the same
/// work and the same answer on every run.
///
/// Integrates `y' = f(t, y)` from `t0` to `t1` with exactly `steps` fixed steps.
///
/// `y` holds the initial state on entry and the final state on return. Each step uses
/// `h = (t1 - t0) / steps`, `t = t0 + i * h` and
/// `y_new = y + h * sum_j b_j k_j`, with the stage sum in tableau order. Negative `h`
/// integrates backwards; equal endpoints still perform all requested steps.
/// `f(t, y, dy)` writes the derivative into `dy`. `work` must hold at least
/// [`work_len`]`(S, y.len())` values. Every step evaluates all `S` stages, including
/// the first stage, even for a first same as last tableau. Error weights are unused.
/// The returned counters have `steps = accepted`, `rejected = jacobians = 0` and
/// `evaluations = steps * S`.
///
/// # Usage
///
/// Use it when the step count must be exact and the result must be the same on every run,
/// for example with [`RK4`]. Use [`solve`](crate::solve()) when you want the step size set by a tolerance. `t0` and
/// `t1` are times; `steps` is at least 1; `h = (t1 - t0) / steps` has the unit of time. There is
/// no error control: halve `h` and compare to check the result. A common mistake is a step
/// count too small for a stiff problem; the result is then wrong without any error.
///
/// # Errors
///
/// [`Error::InvalidInput`] in argument order: `t0` or `t1` not finite; `steps` zero;
/// `y` empty or not finite; `work` shorter than `(S + 2) * y.len()`.
/// Errors from [`step`] are propagated, including a nonfinite computed `t` or `h`.
///
/// # Examples
///
/// ```
/// use ricemath_ode::fixed::{RK4, solve_fixed};
/// use ricemath_ode::work_len;
/// let mut y = [1.0_f64];
/// let mut work = [0.0; work_len(4, 1)];
/// let stats = solve_fixed(&RK4, |_t, y, dy| dy[0] = -y[0],
///     0.0, 1.0, 20, &mut y, &mut work).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-7);
/// assert_eq!(stats.steps, 20);
/// ```
///
/// # How it fits
///
/// [`solve`](crate::solve()) chooses the step size from a tolerance instead.
/// [`step`](crate::step()) makes one such step.
/// [`solve_fixed_richardson`](crate::solve_fixed_richardson()) adds an error estimate to this
/// function. Size `work` with [`work_len`](crate::work_len()). The method is an explicit
/// [Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) with a fixed
/// step.
///
/// # See also
///
/// - [`solve`](crate::solve()): adaptive step size with an error estimate
/// - [`step`]: one fixed step
/// - [`RK4`]: the usual tableau for this function
///
/// # References
///
/// - Method: `docs/methods/fixed.md#solve_fixed`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Kutta, W. (1901). Beitrag zur naeherungsweisen Integration totaler Differentialgleichungen. Zeitschrift fuer Mathematik und Physik. Locator: missing. Role: see-also. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `hairer_ode1`, kutta1901.
pub fn solve_fixed<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    mut f: F,
    t0: T,
    t1: T,
    steps: u32,
    y: &mut [T],
    work: &mut [T],
) -> Result<Stats, Error<T>> {
    check_finite("t0", t0)?;
    check_finite("t1", t1)?;
    if steps == 0 {
        return Err(invalid("steps", "must be at least one"));
    }
    check_state(y)?;
    let n = y.len();
    check_len("work", work, work_len(S, n))?;
    let (k, rest) = work.split_at_mut(S * n);
    let (y_new, rest) = rest.split_at_mut(n);
    let (err, _) = rest.split_at_mut(n);
    let h = (t1 - t0) / T::from_u32(steps);
    for i in 0..steps {
        let t = t0 + T::from_u32(i) * h;
        let (k0, _) = k.split_at_mut(n);
        f(t, y, k0);
        step(tableau, &mut f, t, h, y, k, y_new, err)?;
        y.copy_from_slice(y_new);
    }
    Ok(Stats {
        steps,
        accepted: steps,
        rejected: 0,
        evaluations: steps * u32::try_from(S).unwrap_or(u32::MAX),
        jacobians: 0,
    })
}

/// Tells you how many values the `work` slice of `solve_fixed_richardson` must hold.
///
/// The work length of [`solve_fixed_richardson`]: `work_len(stages, n) + 2 n`, saturating.
///
/// # Usage
///
/// Size the `work` slice of [`solve_fixed_richardson`] with it.
///
/// # Examples
///
/// ```
/// use ricemath_ode::fixed::richardson_work_len;
/// assert_eq!(richardson_work_len(4, 1), 8);
/// ```
///
/// # How it fits
///
/// Call it before [`solve_fixed_richardson`](crate::solve_fixed_richardson()).
/// [`work_len`](crate::work_len()) gives the size for the other solvers.
///
/// # See also
///
/// - [`solve_fixed_richardson`]: the function that needs this length
///
/// # References
///
/// - Method: `docs/methods/fixed.md#richardson_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn richardson_work_len(stages: usize, n: usize) -> usize {
    work_len(stages, n).saturating_add(n.saturating_mul(2))
}

/// Follows the system with fixed steps like `solve_fixed`, and also tells you how large the error
/// is.
///
/// Integrates with `steps` and with `2 * steps` fixed steps and extrapolates (step doubling).
///
/// With `p = tableau.order`, `d = 2^p - 1`, `y1` the result of `steps` steps and `y2` the
/// result of `2 * steps` steps: `err = (y2 - y1) / d` and `y = y2 + err`. `err` estimates the
/// global error of `y2`; `y` has one order more. `y` holds the initial state on entry. The
/// counters of both runs are added. `work` must hold [`richardson_work_len`]`(S, y.len())`.
///
/// # Usage
///
/// Use it when a fixed step count is required and you also want a global error estimate.
/// The computation runs in the caller's type `T`: with `f32` every step, the difference and the
/// extrapolation use `f32` arithmetic, so `err` cannot fall below the `f32` rounding level.
/// It costs three times the evaluations of [`solve_fixed`] with `steps` steps.
///
/// # Errors
///
/// [`Error::InvalidInput`] as for [`solve_fixed`], then `"steps"` when `2 * steps` does not
/// fit `u32`, `"tableau"` when the order is zero, `"err"` or `"work"` when too short.
///
/// # Examples
///
/// ```
/// use ricemath_ode::fixed::{RK4, richardson_work_len, solve_fixed_richardson};
/// let (mut y, mut err) = ([1.0_f64], [0.0]);
/// let mut work = [0.0; richardson_work_len(4, 1)];
/// solve_fixed_richardson(&RK4, |_t, y, dy| dy[0] = -y[0], 0.0, 1.0, 10, &mut y, &mut err,
///     &mut work).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-8);
/// ```
///
/// # How it fits
///
/// Size `work` with [`richardson_work_len`](crate::richardson_work_len()). Use
/// [`solve_fixed`](crate::solve_fixed()) when you do not need the error estimate.
/// [`solve`](crate::solve()) gives error control by tolerance instead. The method is [Richardson
/// extrapolation](https://en.wikipedia.org/wiki/Richardson_extrapolation) (step doubling).
///
/// # See also
///
/// - [`solve_fixed`]: one run without an error estimate
/// - [`richardson_work_len`]: the work length
///
/// # References
///
/// - Method: `docs/methods/fixed.md#solve_fixed_richardson`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `hairer_ode1`.
pub fn solve_fixed_richardson<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    mut f: F,
    t0: T,
    t1: T,
    steps: u32,
    y: &mut [T],
    err: &mut [T],
    work: &mut [T],
) -> Result<Stats, Error<T>> {
    check_finite("t0", t0)?;
    check_finite("t1", t1)?;
    if steps == 0 {
        return Err(invalid("steps", "must be at least one"));
    }
    check_state(y)?;
    let n = y.len();
    let Some(fine) = steps.checked_mul(2) else {
        return Err(invalid("steps", "twice the steps does not fit u32"));
    };
    if tableau.order < 1 {
        return Err(invalid("tableau", "needs an order of at least one"));
    }
    check_len("err", err, n)?;
    check_len("work", work, richardson_work_len(S, n))?;
    let (w, inner) = work.split_at_mut(2 * n);
    let (w0, w1) = w.split_at_mut(n);
    w0.copy_from_slice(y);
    let first = solve_fixed(tableau, &mut f, t0, t1, steps, y, inner)?;
    w1.copy_from_slice(y);
    y.copy_from_slice(w0);
    let second = solve_fixed(tableau, &mut f, t0, t1, fine, y, inner)?;
    let mut d = T::ONE;
    for _ in 0..tableau.order {
        d = d + d;
    }
    d = d - T::ONE;
    for ((e, yi), w) in err.iter_mut().zip(y.iter_mut()).zip(w1.iter()) {
        *e = (*yi - *w) / d;
        *yi = *yi + *e;
    }
    Ok(Stats {
        steps: first.steps + second.steps,
        accepted: first.accepted + second.accepted,
        rejected: 0,
        evaluations: first.evaluations + second.evaluations,
        jacobians: 0,
    })
}

#[rustfmt::skip]
#[path = "generated/fixed.rs"]
mod forms;
pub use forms::*;
