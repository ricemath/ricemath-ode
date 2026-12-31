//! Rosenbrock 2(3) steps and adaptive integration with a caller-supplied Jacobian.
//! Design point D11; formulas and validation routes are in `spec/rosenbrock23.yaml`.

use crate::control::{error_norm, initial_step};
use crate::error::{Error, check_finite, check_len, check_state};
use crate::float::Float;
use crate::linalg::{lu_factor, lu_solve};
use crate::options::Options;
use crate::outcome::Stats;

/// Tells you how many values the `work` slice of `rosenbrock23` and `rosenbrock23_step` must hold.
///
/// Work length `n * n + 9 * n`, saturating on overflow; no input restrictions or errors.
///
/// # Usage
/// Allocate this many values for the Rosenbrock solver with state dimension `n`.
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::rosenbrock23::rosenbrock23_work_len;
/// assert_eq!(rosenbrock23_work_len(2), 22);
/// ```
///
/// # How it fits
///
/// Call it before [`rosenbrock23`](crate::rosenbrock23()) or
/// [`rosenbrock23_step`](crate::rosenbrock23_step()).
/// [`rosenbrock23_fd_work_len`](crate::rosenbrock23_fd_work_len()) gives the size for the version
/// without a Jacobian.
///
/// # See also
/// [`rosenbrock23`], [`rosenbrock23_step`].
///
/// # References
///
/// - Method: `docs/methods/rosenbrock23.md#rosenbrock23_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn rosenbrock23_work_len(n: usize) -> usize {
    n.saturating_mul(n).saturating_add(n.saturating_mul(9))
}

/// Estimates the Jacobian of your function by small changes of each value. Use it when you cannot
/// write the Jacobian by hand.
///
/// Forward-difference Jacobian: `jy` (`df/dy`, row-major `n * n`) and `jt` (`df/dt`) at `(t, y)`, with `n + 1`
/// calls of `f`.
///
/// Column `j` uses `h_j = sqrt(eps) max(|y_j|, 1)`, then `h_j = (y_j + h_j) - y_j`, and
/// `jy[i][j] = (f_i(t, y + h_j e_j) - f0_i) / h_j`. The time column uses
/// `h = sqrt(eps) max(|t|, 1)` the same way: `dfdt_i = (f_i(t + h, y) - f0_i) / h`.
/// `f0 = f(t, y)`; `work` holds `2 n` values.
///
/// # Usage
/// Evaluate `f0` at `(t, y)` first, then provide `n * n` entries for `jy`,
/// `n` entries for `jt` and `2 * n` scratch entries. The outputs approximate
/// the state Jacobian and the time derivative for a Rosenbrock step.
///
/// # Errors
/// Nonfinite `t`, empty or nonfinite `y`, or short `f0`, `jy`, `jt`, `work` return invalid
/// input errors in that order.
///
/// # Examples
/// ```
/// use ricemath_ode::rosenbrock23::fd_jacobian;
/// let mut f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = 3.0 * y[0];
/// let (mut jy, mut jt) = ([0.0], [0.0]);
/// fd_jacobian(&mut f, 0.0, &[2.0], &[6.0], &mut jy, &mut jt, &mut [0.0; 2]).unwrap();
/// assert!((jy[0] - 3.0).abs() < 1e-6 && jt[0].abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// [`rosenbrock23_fd`](crate::rosenbrock23_fd()) calls it in each attempt. You may use it to make
/// the `jac` input of [`rosenbrock23_step`](crate::rosenbrock23_step()) or
/// [`rosenbrock23`](crate::rosenbrock23()). The method is a forward [finite
/// difference](https://en.wikipedia.org/wiki/Finite_difference).
///
/// # See also
/// [`rosenbrock23_step`], [`rosenbrock23`].
///
/// # References
///
/// - Method: `docs/methods/rosenbrock23.md#fd_jacobian`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn fd_jacobian<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    t: T,
    y: &[T],
    f0: &[T],
    jy: &mut [T],
    jt: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>> {
    check_finite("t", t)?;
    check_state(y)?;
    let n = y.len();
    check_len("f0", f0, n)?;
    check_len("jy", jy, n.saturating_mul(n))?;
    check_len("jt", jt, n)?;
    check_len("work", work, n.saturating_mul(2))?;
    let root = T::EPSILON.sqrt();
    let (ys, rest) = work.split_at_mut(n);
    let (fp, _) = rest.split_at_mut(n);
    for (j, yj) in y.iter().enumerate() {
        let h = root * yj.abs().max(T::ONE);
        let h = (*yj + h) - *yj;
        ys.copy_from_slice(y);
        if let Some(v) = ys.get_mut(j) {
            *v = *yj + h;
        }
        f(t, ys, fp);
        for (row, (a, b)) in jy.chunks_exact_mut(n).zip(fp.iter().zip(f0)) {
            if let Some(v) = row.get_mut(j) {
                *v = (*a - *b) / h;
            }
        }
    }
    let h = root * t.abs().max(T::ONE);
    let h = (t + h) - t;
    f(t + h, y, fp);
    for (v, (a, b)) in jt.iter_mut().zip(fp.iter().zip(f0)) {
        *v = (*a - *b) / h;
    }
    Ok(())
}

/// A step using the given starting derivative, preserving its endpoint derivative in work.
fn advance<
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(&mut F, T, &[T], &[T], &mut [T], &mut [T]) -> Result<(), Error<T>>,
>(
    f: &mut F,
    jac: &mut J,
    time: (T, T),
    y: &[T],
    f0: Option<&[T]>,
    out: &mut [T],
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<(), Error<T>> {
    let (t, h) = time;
    let n = y.len();
    let (w, rest) = work.split_at_mut(n * n);
    let (jt, rest) = rest.split_at_mut(n);
    let (k1, rest) = rest.split_at_mut(n);
    let (k2, rest) = rest.split_at_mut(n);
    let (f1, rest) = rest.split_at_mut(n);
    let (f2, rest) = rest.split_at_mut(n);
    let (start, _) = rest.split_at_mut(n);
    let (yn, rest) = out.split_at_mut(n);
    let (err, _) = rest.split_at_mut(n);
    let hd = h * (T::ONE / (T::TWO + T::TWO.sqrt()));
    let e32 = T::from_f64(6.0) + T::TWO.sqrt();
    let f0 = if let Some(given) = f0 {
        given
    } else {
        f(t, y, start);
        start
    };
    jac(f, t, y, f0, w, jt)?;
    for (i, row) in w.chunks_exact_mut(n).enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = (if i == j { T::ONE } else { T::ZERO }) - hd * *v;
        }
    }
    lu_factor(w, n, pivots)?;
    for ((v, a), b) in k1.iter_mut().zip(f0).zip(jt.iter()) {
        *v = *a + hd * *b;
    }
    lu_solve(w, n, pivots, k1)?;
    let hh = h * T::from_f64(0.5);
    for ((v, a), b) in yn.iter_mut().zip(y).zip(k1.iter()) {
        *v = *a + hh * *b;
    }
    f(t + hh, yn, f1);
    for ((v, a), b) in k2.iter_mut().zip(f1.iter()).zip(k1.iter()) {
        *v = *a - *b;
    }
    lu_solve(w, n, pivots, k2)?;
    for (v, a) in k2.iter_mut().zip(k1.iter()) {
        *v = *v + *a;
    }
    for ((v, a), b) in yn.iter_mut().zip(y).zip(k2.iter()) {
        *v = *a + h * *b;
    }
    f(t + h, yn, f2);
    for ((((((v, a), b), c), d), e), g) in err
        .iter_mut()
        .zip(f2.iter())
        .zip(k2.iter())
        .zip(f1.iter())
        .zip(k1.iter())
        .zip(f0)
        .zip(jt.iter())
    {
        *v = *a - e32 * (*b - *c) - T::TWO * (*d - *e) + hd * *g;
    }
    lu_solve(w, n, pivots, err)?;
    for ((v, a), b) in err.iter_mut().zip(k1).zip(k2) {
        *v = (h / T::from_f64(6.0)) * ((*a - T::TWO * *b) + *v);
    }
    Ok(())
}

/// Makes one step of the stiff method. Use it when you write your own loop for a stiff problem.
///
/// Takes one order-2 step with `W = I - h J / (2 + sqrt(2))` and an order-3 error estimate.
///
/// `jac` writes row-major `df/dy` and `df/dt`. `out` holds the new state then the error,
/// each of length `y.len()`. Work needs [`rosenbrock23_work_len`] values and pivots `n`.
///
/// # Usage
///
/// Use it for one step of a stiff problem in a custom loop; use [`rosenbrock23`] for a whole
/// run. `t` and `h` are time and step (same unit; negative `h` steps back). `jac` writes the
/// row-major `df/dy` and `df/dt`. `out` holds `2 * y.len()` values (state, then error);
/// the order is 2 with an order 3 error estimate. A common mistake is a Jacobian with the wrong
/// layout or sign, which gives a poor result and no error.
///
/// # Errors
/// Nonfinite `t` or `h`, empty or nonfinite `y`, or short `out`, `work`, `pivots`
/// return invalid input errors in that order. A zero pivot returns [`Error::SingularMatrix`].
///
/// # Examples
/// ```
/// use ricemath_ode::rosenbrock23::rosenbrock23_step;
/// let mut out = [0.0; 2];
/// rosenbrock23_step(&mut |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0],
///     &mut |_, _, j, jt| { j[0] = -1.0; jt[0] = 0.0; },
///     0.0, 0.01, &[1.0_f64], &mut out, &mut [0.0; 10], &mut [0]).unwrap();
/// assert!((out[0] - libm::exp(-0.01)).abs() < 1e-7);
/// ```
///
/// # How it fits
///
/// [`rosenbrock23`](crate::rosenbrock23()) is the adaptive loop built on it. Size `work` with
/// [`rosenbrock23_work_len`](crate::rosenbrock23_work_len()). [`step`](crate::step()) is the same
/// idea for an ordinary table. The method is a [Rosenbrock
/// method](https://en.wikipedia.org/wiki/Rosenbrock_methods).
///
/// # See also
///
/// - [`rosenbrock23`]: the adaptive driver
/// - [`rosenbrock23_work_len`]: size of `work`
/// - [`step`](crate::step()): one step of an explicit tableau
///
/// # References
///
/// - Method: `docs/methods/rosenbrock23.md#rosenbrock23_step`.
/// - Shampine, L. F.; Reichelt, M. W. (1997). The MATLAB ODE Suite. SIAM Journal on Scientific Computing, 18, 1, 1-22. doi:10.1137/s1064827594276424. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: shampine1997.
pub fn rosenbrock23_step<
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(T, &[T], &mut [T], &mut [T]),
>(
    f: &mut F,
    jac: &mut J,
    t: T,
    h: T,
    y: &[T],
    out: &mut [T],
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<(), Error<T>> {
    check_finite("t", t)?;
    check_finite("h", h)?;
    check_state(y)?;
    let n = y.len();
    check_len("out", out, n.saturating_mul(2))?;
    check_len("work", work, rosenbrock23_work_len(n))?;
    check_len("pivots", pivots, n)?;
    let mut wrap = |_: &mut F, t: T, y: &[T], _: &[T], w: &mut [T], jt: &mut [T]| {
        jac(t, y, w, jt);
        Ok(())
    };
    advance(f, &mut wrap, (t, h), y, None, out, work, pivots)
}

/// Step control with exponent `-1/3`, limiting growth after a rejected step.
fn factor<T: Float>(en: T, accepted: bool, rejected_last: bool) -> T {
    let lo = T::from_f64(0.2);
    if !accepted {
        return if en.is_finite() {
            lo.max(T::from_f64(0.9) * en.powf(-T::ONE / T::from_f64(3.0)))
        } else {
            lo
        };
    }
    let hi = T::from_f64(10.0);
    let fac = if en == T::ZERO {
        hi
    } else {
        hi.min(lo.max(T::from_f64(0.9) * en.powf(-T::ONE / T::from_f64(3.0))))
    };
    if rejected_last { fac.min(T::ONE) } else { fac }
}

/// Follows a stiff system, one with very fast and very slow changes together. You give the
/// Jacobian.
///
/// Integrates with Rosenbrock 2(3), accepting RMS scaled error at most one.
///
/// Uses the step formula of [`rosenbrock23_step`] and the step size rule of
/// [`crate::solve_with`] with `q = 2`. Each attempt factors one Jacobian; accepted
/// endpoint derivatives are reused. `y` becomes the last accepted state. Work needs
/// [`rosenbrock23_work_len`] values and pivots `y.len()`; `jac` supplies `df/dy`, `df/dt`.
///
/// # Usage
///
/// Use it for stiff problems, where the explicit solvers need very small steps, and
/// when you can write the Jacobian. For non-stiff problems [`solve`](crate::solve()) is cheaper per step. `t0`,
/// `t1` are times; `Options` sets `rtol` and `atol`; `work` needs [`rosenbrock23_work_len`]
/// values and `pivots` needs `y.len()`. The order is 2, so a tight `rtol` costs many steps. A
/// common mistake is a wrong `df/dt` for a time-dependent `f`.
///
/// # Errors
/// Checks finite `t0`, `t1`, nonempty finite `y`, options, work and pivots in order.
/// Returns [`Error::NonFiniteValue`] for nonfinite initial derivatives,
/// [`Error::SingularMatrix`] for zero pivots, [`Error::TooManySteps`] at the step limit,
/// or [`Error::StepSizeTooSmall`] below `16 EPSILON |t|`.
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, rosenbrock23::rosenbrock23};
/// let mut y = [1.0_f64];
/// rosenbrock23(|_, y, dy| dy[0] = -y[0],
///     |_, _, j, jt| { j[0] = -1.0; jt[0] = 0.0; },
///     0.0, 1.0, &mut y, &Options::default(), &mut [0.0; 10], &mut [0]).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 0.01);
/// ```
///
/// # How it fits
///
/// Use [`rosenbrock23_fd`](crate::rosenbrock23_fd()) when you cannot write the Jacobian. Use
/// [`solve`](crate::solve()) first for problems that are not stiff, because it is cheaper per step.
/// [`rosenbrock23_step`](crate::rosenbrock23_step()) makes one step.
/// [`lu_factor`](crate::lu_factor()) and [`lu_solve`](crate::lu_solve()) do the linear algebra
/// inside. The method is a [Rosenbrock method](https://en.wikipedia.org/wiki/Rosenbrock_methods).
///
/// # See also
///
/// - [`rosenbrock23_step`]: one step
/// - [`solve`](crate::solve()): explicit adaptive solver
/// - [`rosenbrock23_work_len`]: size of `work`
/// - [`lu_factor`]: the linear algebra it uses
///
/// # References
///
/// - Method: `docs/methods/rosenbrock23.md#rosenbrock23`.
/// - Shampine, L. F.; Reichelt, M. W. (1997). The MATLAB ODE Suite. SIAM Journal on Scientific Computing, 18, 1, 1-22. doi:10.1137/s1064827594276424. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: shampine1997.
pub fn rosenbrock23<
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(T, &[T], &mut [T], &mut [T]),
>(
    f: F,
    mut jac: J,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    let mut wrap = |_: &mut F, t: T, y: &[T], _: &[T], w: &mut [T], jt: &mut [T]| {
        jac(t, y, w, jt);
        Ok(())
    };
    drive(f, &mut wrap, (t0, t1), y, options, (work, pivots), 0)
}

/// Shared adaptive loop; `jac_calls` is the count of `f` calls inside each Jacobian.
fn drive<
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(&mut F, T, &[T], &[T], &mut [T], &mut [T]) -> Result<(), Error<T>>,
>(
    mut f: F,
    jac: &mut J,
    span: (T, T),
    y: &mut [T],
    options: &Options<T>,
    scratch: (&mut [T], &mut [usize]),
    jac_calls: u32,
) -> Result<Stats, Error<T>> {
    let (t0, t1) = span;
    let (work, pivots) = scratch;
    check_finite("t0", t0)?;
    check_finite("t1", t1)?;
    check_state(y)?;
    options.validate()?;
    let n = y.len();
    check_len("work", work, rosenbrock23_work_len(n))?;
    check_len("pivots", pivots, n)?;
    let mut stats = Stats::default();
    if t1 == t0 {
        return Ok(stats);
    }
    let (f0, rest) = work.split_at_mut(n);
    f(t0, y, f0);
    stats.evaluations = 1;
    if !f0.iter().all(|v| v.is_finite()) {
        return Err(Error::NonFiniteValue { t: t0 });
    }
    let mut h = if options.first_step > T::ZERO {
        options.first_step
    } else {
        stats.evaluations += 1;
        initial_step(&mut f, t0, t1, y, f0, 2, options, rest)?
    }
    .min(options.max_step);
    let (out, work) = rest.split_at_mut(2 * n);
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
        let tn = if last {
            t1
        } else if t1 > t0 {
            t + h
        } else {
            t - h
        };
        let hs = tn - t;
        advance(&mut f, jac, (t, hs), y, Some(f0), out, work, pivots)?;
        stats.steps += 1;
        stats.jacobians += 1;
        stats.evaluations = stats
            .evaluations
            .saturating_add(jac_calls.saturating_add(2));
        let (yn, err) = out.split_at(n);
        let en = error_norm(err, y, yn, options.atol, options.rtol);
        let accepted = en <= T::ONE && yn.iter().all(|v| v.is_finite());
        let fac = factor(en, accepted, rejected_last);
        if accepted {
            stats.accepted += 1;
            y.copy_from_slice(yn);
            let (_, rest) = work.split_at(n * n + 4 * n);
            let (f2, _) = rest.split_at(n);
            f0.copy_from_slice(f2);
            t = tn;
            if last {
                return Ok(stats);
            }
            h = (hs.abs() * fac).min(options.max_step);
        } else {
            stats.rejected += 1;
            h = hs.abs() * fac;
        }
        rejected_last = !accepted;
    }
}

/// Tells you how many values the `work` slice of `rosenbrock23_fd` must hold.
///
/// Work length `rosenbrock23_work_len(n) + 3 n`, saturating on overflow; no errors.
///
/// # Usage
/// Allocate this many values for [`rosenbrock23_fd`] with state dimension `n`.
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::rosenbrock23::rosenbrock23_fd_work_len;
/// assert_eq!(rosenbrock23_fd_work_len(2), 28);
/// ```
///
/// # How it fits
///
/// Call it before [`rosenbrock23_fd`](crate::rosenbrock23_fd()).
/// [`rosenbrock23_work_len`](crate::rosenbrock23_work_len()) gives the size when you supply the
/// Jacobian.
///
/// # See also
/// [`rosenbrock23_fd`], [`rosenbrock23_work_len`].
///
/// # References
///
/// - Method: `docs/methods/rosenbrock23.md#rosenbrock23_fd_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn rosenbrock23_fd_work_len(n: usize) -> usize {
    rosenbrock23_work_len(n).saturating_add(n.saturating_mul(3))
}

/// Follows a stiff system like `rosenbrock23`, but estimates the Jacobian itself. You give only
/// `f`.
///
/// Integrates with Rosenbrock 2(3) and a finite-difference Jacobian, so it needs only `f`.
///
/// Steps, step size rule and errors are those of [`rosenbrock23`]. Each attempt builds the
/// Jacobian with [`fd_jacobian`] at `(t, y)` with `f0 = f(t, y)`; `Stats.evaluations` counts
/// those `n + 1` calls of `f` for each attempt. Work needs [`rosenbrock23_fd_work_len`] values.
///
/// # Usage
///
/// Use it for stiff problems when you cannot write the Jacobian. The Jacobian is a forward
/// difference, so it has about `sqrt(EPSILON)` relative error. `t0`, `t1` are times;
/// `work` needs [`rosenbrock23_fd_work_len`] values and `pivots` needs `y.len()`.
///
/// # Errors
/// Checks finite `t0`, `t1`, nonempty finite `y`, options, work and pivots in order. Then the
/// errors are those of [`rosenbrock23`]: [`Error::NonFiniteValue`], [`Error::SingularMatrix`],
/// [`Error::TooManySteps`] and [`Error::StepSizeTooSmall`].
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, rosenbrock23::rosenbrock23_fd};
/// let mut y = [1.0_f64];
/// rosenbrock23_fd(|_, y, dy| dy[0] = -y[0], 0.0, 1.0, &mut y, &Options::default(),
///     &mut [0.0; 13], &mut [0]).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 0.01);
/// ```
///
/// # How it fits
///
/// It is [`rosenbrock23`](crate::rosenbrock23()) without the Jacobian function. Size `work` with
/// [`rosenbrock23_fd_work_len`](crate::rosenbrock23_fd_work_len()). Write `jac` and use
/// [`rosenbrock23`](crate::rosenbrock23()) when you want a more exact Jacobian and fewer calls of
/// `f`. The method is a [Rosenbrock method](https://en.wikipedia.org/wiki/Rosenbrock_methods) with
/// a [finite difference](https://en.wikipedia.org/wiki/Finite_difference) Jacobian.
///
/// # See also
///
/// - [`rosenbrock23`]: the driver with a caller Jacobian
/// - [`fd_jacobian`]: the Jacobian it uses
/// - [`rosenbrock23_fd_work_len`]: size of `work`
///
/// # References
///
/// - Method: `docs/methods/rosenbrock23.md#rosenbrock23_fd`.
/// - Shampine, L. F.; Reichelt, M. W. (1997). The MATLAB ODE Suite. SIAM Journal on Scientific Computing, 18, 1, 1-22. doi:10.1137/s1064827594276424. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: shampine1997.
pub fn rosenbrock23_fd<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    check_finite("t0", t0)?;
    check_finite("t1", t1)?;
    check_state(y)?;
    options.validate()?;
    let n = y.len();
    check_len("work", work, rosenbrock23_fd_work_len(n))?;
    check_len("pivots", pivots, n)?;
    let (scratch, base) = work.split_at_mut(n.saturating_mul(3));
    let mut jac = |f: &mut F, t: T, y: &[T], f0: &[T], w: &mut [T], jt: &mut [T]| {
        fd_jacobian(f, t, y, f0, w, jt, scratch)
    };
    drive(
        f,
        &mut jac,
        (t0, t1),
        y,
        options,
        (base, pivots),
        u32::try_from(n).map_or(u32::MAX, |v| v.saturating_add(1)),
    )
}

#[rustfmt::skip]
#[path = "generated/rosenbrock23.rs"]
mod forms;
pub use forms::*;
