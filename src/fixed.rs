//! Fixed-step explicit Runge-Kutta tableaus and a solve with any tableau.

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
///
/// Use with [`step`] or [`solve_fixed`], supplying their required work slices.
/// It has no error estimate; the adaptive driver rejects it as `"tableau"`.
///
/// ```text
/// c = 0.0
/// A = 0.0
/// b = 1.0
/// e = 0 (all 1 stages)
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
///
/// Use with [`step`] or [`solve_fixed`], supplying their required work slices.
/// It has no error estimate; the adaptive driver rejects it as `"tableau"`.
///
/// ```text
/// c = 0.0, 1.0 / 2.0
/// A = 0.0, 0.0; 1.0 / 2.0, 0.0
/// b = 0.0, 1.0
/// e = 0 (all 2 stages)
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
///
/// Use with [`step`] or [`solve_fixed`], supplying their required work slices.
/// It has no error estimate; the adaptive driver rejects it as `"tableau"`.
///
/// ```text
/// c = 0.0, 1.0
/// A = 0.0, 0.0; 1.0, 0.0
/// b = 1.0 / 2.0, 1.0 / 2.0
/// e = 0 (all 2 stages)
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
///
/// Use with [`step`] or [`solve_fixed`], supplying their required work slices.
/// It has no error estimate; the adaptive driver rejects it as `"tableau"`.
///
/// ```text
/// c = 0.0, 2.0 / 3.0
/// A = 0.0, 0.0; 2.0 / 3.0, 0.0
/// b = 1.0 / 4.0, 3.0 / 4.0
/// e = 0 (all 2 stages)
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
///
/// Use with [`step`] or [`solve_fixed`], supplying their required work slices.
/// It has no error estimate; the adaptive driver rejects it as `"tableau"`.
///
/// ```text
/// c = 0.0, 1.0, 1.0 / 2.0
/// A = 0.0, 0.0, 0.0; 1.0, 0.0, 0.0; 1.0 / 4.0, 1.0 / 4.0, 0.0
/// b = 1.0 / 6.0, 1.0 / 6.0, 2.0 / 3.0
/// e = 0 (all 3 stages)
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
///
/// Use with [`step`] or [`solve_fixed`], supplying their required work slices.
/// It has no error estimate; the adaptive driver rejects it as `"tableau"`.
///
/// ```text
/// c = 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0
/// A = 0.0, 0.0, 0.0, 0.0; 1.0 / 3.0, 0.0, 0.0, 0.0; -1.0 / 3.0, 1.0, 0.0, 0.0; 1.0, -1.0, 1.0, 0.0
/// b = 1.0 / 8.0, 3.0 / 8.0, 3.0 / 8.0, 1.0 / 8.0
/// e = 0 (all 4 stages)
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
/// # See also
///
/// - [`solve`](crate::solve()): adaptive step size with an error estimate
/// - [`step`]: one fixed step
/// - [`RK4`]: the usual tableau for this function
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
