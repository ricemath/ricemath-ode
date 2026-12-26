//! Implicit equations `F(t, y, y') = 0` with algebraic constraints (index 1), solved by BDF of
//! variable order 1 to 5.
//!
//! The method of order `k` uses the backward differences `D_j = nabla^j y_n` of `bdf`, with
//! `gamma_k = 1 + 1/2 + ... + 1/k` and the rule `sum_j (1/j) nabla^j y = h y'` (derived for the
//! task text, `spec/dae.yaml`). With the predictor `y_pred = sum_{j=0..k} D_j` and
//! `psi = sum_{j=1..k} gamma_j D_j`, the new point is `y = y_pred + d` and
//! `y' = (psi + gamma_k d) / h`. The correction `d` solves
//! `F(t + h, y_pred + d, (psi + gamma_k d) / h) = 0` by a simplified Newton iteration with the
//! matrix `dF/dy + c dF/dy'`, `c = gamma_k / h`. The local error of order `k` is
//! `d / ((k + 1) gamma_k)`. Index 1 only: use `radau5_mass` for `M y' = f(t, y)`.

use crate::bdf::{MAX_ORDER, ROWS, Shape, binom, from_usize, gamma};
use crate::control::error_norm;
use crate::error::{Error, check_finite, check_len, check_state, invalid};
use crate::float::Float;
use crate::linalg::{band_lu_factor, band_lu_solve, lu_factor, lu_solve};
use crate::options::Options;
use crate::outcome::Stats;

/// Newton stops when the estimated remaining error is below this part of the error tolerance.
const NEWTON_TOL: f64 = 0.01;
/// Newton gives up after this many iterations.
const NEWTON_MAX: u32 = 6;
/// Iterations of the consistent start.
const START_MAX: u32 = 50;

/// Tells you how many values `work` must hold for [`dae`] and [`dae_observe`].
///
/// Work length `n^2 + 24 n`, saturating on overflow; pivots need `n` values.
///
/// # Usage
/// Allocate this many values for [`dae`] with a state of `n` values.
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::dae::dae_work_len;
/// assert_eq!(dae_work_len(2), 52);
/// ```
///
/// # See also
/// [`dae`], [`dae_fd_work_len`], [`dae_band_work_len`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn dae_work_len(n: usize) -> usize {
    n.saturating_mul(n).saturating_add(n.saturating_mul(24))
}

/// Tells you how many values `work` must hold for [`dae_fd`].
///
/// Work length `dae_work_len(n) + 4 n`, saturating on overflow; pivots need `n` values.
///
/// # Usage
/// Allocate this many values for [`dae_fd`].
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::dae::dae_fd_work_len;
/// assert_eq!(dae_fd_work_len(2), 60);
/// ```
///
/// # See also
/// [`dae_fd`], [`dae_work_len`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_fd_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn dae_fd_work_len(n: usize) -> usize {
    dae_work_len(n).saturating_add(n.saturating_mul(4))
}

/// Tells you how many values `work` must hold for [`dae_band`].
///
/// Work length `band_len(n, kl, ku) + 24 n`, saturating on overflow; pivots need `n` values.
///
/// # Usage
/// Allocate this many values for [`dae_band`] with `kl` lower and `ku` upper diagonals.
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::dae::dae_band_work_len;
/// assert_eq!(dae_band_work_len(4, 1, 1), 16 + 96);
/// ```
///
/// # See also
/// [`dae_band`], [`dae_work_len`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_band_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn dae_band_work_len(n: usize, kl: usize, ku: usize) -> usize {
    crate::linalg::band_len(n, kl, ku).saturating_add(n.saturating_mul(24))
}

/// Tells you how many values `work` must hold for [`dae_consistent_start`].
///
/// Work length `2 n^2 + 6 n`, saturating on overflow; pivots need `n` values.
///
/// # Usage
/// Allocate this many values for [`dae_consistent_start`].
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::dae::dae_consistent_start_work_len;
/// assert_eq!(dae_consistent_start_work_len(2), 20);
/// ```
///
/// # See also
/// [`dae_consistent_start`], [`dae_consistent_start_fd_work_len`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_consistent_start_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn dae_consistent_start_work_len(n: usize) -> usize {
    n.saturating_mul(n)
        .saturating_mul(2)
        .saturating_add(n.saturating_mul(6))
}

/// Tells you how many values `work` must hold for [`dae_consistent_start_fd`].
///
/// Work length `dae_consistent_start_work_len(n) + 4 n`, saturating on overflow; pivots need `n`.
///
/// # Usage
/// Allocate this many values for [`dae_consistent_start_fd`].
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::dae::dae_consistent_start_fd_work_len;
/// assert_eq!(dae_consistent_start_fd_work_len(2), 28);
/// ```
///
/// # See also
/// [`dae_consistent_start_fd`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_consistent_start_fd_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn dae_consistent_start_fd_work_len(n: usize) -> usize {
    dae_consistent_start_work_len(n).saturating_add(n.saturating_mul(4))
}

/// Work memory split into the named parts.
struct Ws<'a, T> {
    d: &'a mut [T],
    tmp: &'a mut [T],
    ypd: &'a mut [T],
    psi: &'a mut [T],
    dc: &'a mut [T],
    fv: &'a mut [T],
    dl: &'a mut [T],
    er: &'a mut [T],
    yn: &'a mut [T],
    ypr: &'a mut [T],
    lu: &'a mut [T],
    pr: &'a mut [usize],
}

impl<'a, T> Ws<'a, T> {
    fn new(n: usize, jl: usize, work: &'a mut [T], piv: &'a mut [usize]) -> Self {
        let (d, work) = work.split_at_mut(ROWS * n);
        let (tmp, work) = work.split_at_mut(ROWS * n);
        let (ypd, work) = work.split_at_mut(n);
        let (psi, work) = work.split_at_mut(n);
        let (dc, work) = work.split_at_mut(n);
        let (fv, work) = work.split_at_mut(n);
        let (dl, work) = work.split_at_mut(n);
        let (er, work) = work.split_at_mut(n);
        let (yn, work) = work.split_at_mut(n);
        let (ypr, work) = work.split_at_mut(n);
        let (lu, _) = work.split_at_mut(jl);
        let (pr, _) = piv.split_at_mut(n);
        Self {
            d,
            tmp,
            ypd,
            psi,
            dc,
            fv,
            dl,
            er,
            yn,
            ypr,
            lu,
            pr,
        }
    }
}

/// Fixed inputs of a run.
#[derive(Clone, Copy)]
struct Cx<'a, T> {
    shape: Shape,
    n: usize,
    atol: T,
    rtol: T,
    mask: Option<&'a [bool]>,
}

/// Controller state.
struct Ctl<T> {
    t: T,
    h: T,
    order: usize,
    equal: usize,
    lu_c: Option<T>,
}

/// Re-evaluates the polynomial of the differences for a new step `rho` times the old one.
fn rescale<T: Float>(ws: &mut Ws<'_, T>, n: usize, order: usize, rho: T) {
    let top = order + 1;
    for i in 0..=top {
        for p in 0..n {
            let mut acc = T::ZERO;
            for j in 0..=top {
                let mut r = T::ZERO;
                for m in 0..=i {
                    let sign = if (m + j) % 2 == 0 { T::ONE } else { -T::ONE };
                    r = r + sign
                        * binom(from_usize::<T>(i), m)
                        * binom(rho * from_usize::<T>(m), j);
                }
                acc = acc + r * ws.d.get(j * n + p).copied().unwrap_or(T::ZERO);
            }
            if let Some(v) = ws.tmp.get_mut(i * n + p) {
                *v = acc;
            }
        }
    }
    let len = (top + 1) * n;
    if let (Some(a), Some(b)) = (ws.d.get_mut(..len), ws.tmp.get(..len)) {
        a.copy_from_slice(b);
    }
}

/// The predictor `ypd = sum_j D_j` and `psi = sum_j gamma_j D_j`.
fn predict<T: Float>(ws: &mut Ws<'_, T>, n: usize, order: usize) {
    for p in 0..n {
        let (mut y, mut s) = (T::ZERO, T::ZERO);
        for j in 0..=order {
            let v = ws.d.get(j * n + p).copied().unwrap_or(T::ZERO);
            y = y + v;
            s = s + gamma::<T>(j) * v;
        }
        if let (Some(a), Some(b)) = (ws.ypd.get_mut(p), ws.psi.get_mut(p)) {
            *a = y;
            *b = s;
        }
    }
}

/// The observer that does nothing.
fn silent<T>(_: T, _: T, _: usize, _: &[T]) {}

/// The scaled error norm of order `q` from the difference row `row`.
fn row_error<T: Float>(ws: &mut Ws<'_, T>, cx: &Cx<'_, T>, row: usize, q: usize) -> T {
    let sc = T::ONE / (from_usize::<T>(q + 1) * gamma::<T>(q));
    for (e, v) in ws
        .er
        .iter_mut()
        .zip(ws.d.chunks_exact(cx.n).nth(row).unwrap_or(&[]))
    {
        *e = *v * sc;
    }
    mask_err(ws.er, cx.mask);
    error_norm(ws.er, ws.yn, ws.yn, cx.atol, cx.rtol)
}

/// Sets the entries of the algebraic variables to zero when a mask is given.
fn mask_err<T: Float>(er: &mut [T], mask: Option<&[bool]>) {
    if let Some(m) = mask {
        for (e, keep) in er.iter_mut().zip(m.iter()) {
            if !*keep {
                *e = T::ZERO;
            }
        }
    }
}

/// The step factor `err^(-1/(q+1))` of an error norm of order `q`.
fn rate<T: Float>(e: T, q: usize) -> T {
    if e == T::ZERO {
        T::from_f64(10.0)
    } else {
        e.powf(-T::ONE / from_usize::<T>(q + 1))
    }
}

/// The order among `k - 1`, `k` and `k + 1` with the largest step factor, and that factor.
fn select_order<T: Float>(ws: &mut Ws<'_, T>, cx: &Cx<'_, T>, k: usize, en: T) -> (usize, T) {
    let mut best = (k, rate(en, k));
    if k > 1 {
        let v = rate(row_error(ws, cx, k, k - 1), k - 1);
        if v > best.1 {
            best = (k - 1, v);
        }
    }
    if k < MAX_ORDER {
        let v = rate(row_error(ws, cx, k + 2, k + 1), k + 1);
        if v > best.1 {
            best = (k + 1, v);
        }
    }
    best
}

/// Updates the differences after an accepted step: `nabla^(k+1) = d`, then the sums downward.
fn update_diffs<T: Float>(ws: &mut Ws<'_, T>, n: usize, order: usize) {
    for p in 0..n {
        let dk = ws.dc.get(p).copied().unwrap_or(T::ZERO);
        let old = ws.d.get((order + 1) * n + p).copied().unwrap_or(T::ZERO);
        if let Some(v) = ws.d.get_mut((order + 2) * n + p) {
            *v = dk - old;
        }
        if let Some(v) = ws.d.get_mut((order + 1) * n + p) {
            *v = dk;
        }
        for j in (0..=order).rev() {
            let up = ws.d.get((j + 1) * n + p).copied().unwrap_or(T::ZERO);
            if let Some(v) = ws.d.get_mut(j * n + p) {
                *v = *v + up;
            }
        }
    }
}

/// The state `y_n` held as row 0 of the differences.
fn y_view<T>(d: &[T], n: usize) -> &[T] {
    d.get(..n).unwrap_or(&[])
}

/// Tolerance scale of the residual: `(atol + rtol) max(1, |y|, |y'|)`.
fn residual_scale<T: Float>(atol: T, rtol: T, y: &[T], yp: &[T]) -> T {
    let big = y
        .iter()
        .chain(yp.iter())
        .fold(T::ONE, |m, v| m.max(v.abs()));
    (atol + rtol) * big
}

/// The largest absolute value.
fn max_abs<T: Float>(v: &[T]) -> T {
    v.iter().fold(T::ZERO, |m, x| m.max(x.abs()))
}

/// The settings of a run besides the span and state.
struct Run<'a, T> {
    options: &'a Options<T>,
    shape: Shape,
    jac_calls: u32,
    mask: Option<&'a [bool]>,
}

/// The closures of a run and its fixed inputs.
struct Env<'a, F, J, O, T> {
    res: F,
    jac: &'a mut J,
    obs: &'a mut O,
    cx: Cx<'a, T>,
    jac_calls: u32,
    options: &'a Options<T>,
}

/// Outcome of one attempt.
enum Attempt {
    Done,
    Next,
}

impl<F, J, O, T> Env<'_, F, J, O, T>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
    J: FnMut(&mut F, T, &[T], &[T], T, &mut [T]) -> Result<(), Error<T>>,
    O: FnMut(T, T, usize, &[T]),
{
    /// Factors the matrix at the predicted point for the step `h`.
    fn refactor(
        &mut self,
        ws: &mut Ws<'_, T>,
        tn: T,
        c: T,
        h: T,
        stats: &mut Stats,
    ) -> Result<(), Error<T>> {
        for (a, b) in ws.yn.iter_mut().zip(ws.ypd.iter()) {
            *a = *b;
        }
        for (a, s) in ws.ypr.iter_mut().zip(ws.psi.iter()) {
            *a = *s / h;
        }
        (self.jac)(&mut self.res, tn, ws.yn, ws.ypr, c, ws.lu)?;
        stats.jacobians += 1;
        stats.evaluations = stats.evaluations.saturating_add(self.jac_calls);
        if !ws.lu.iter().all(|v| v.is_finite()) {
            return Err(Error::NonFiniteValue { t: tn });
        }
        match self.cx.shape {
            Shape::Dense => lu_factor(ws.lu, self.cx.n, ws.pr),
            Shape::Band(kl, ku) => band_lu_factor(ws.lu, self.cx.n, kl, ku, ws.pr),
        }
    }

    /// Simplified Newton for the correction `dc`. Gives `true` when it converges.
    fn newton(
        &mut self,
        ws: &mut Ws<'_, T>,
        tn: T,
        step: (T, T),
        order: usize,
        stats: &mut Stats,
    ) -> bool {
        let (h, scale) = step;
        let gk = gamma::<T>(order);
        ws.dc.fill(T::ZERO);
        let mut prev: Option<T> = None;
        let tol = T::from_f64(NEWTON_TOL);
        for it in 1..=NEWTON_MAX {
            for ((((a, b), pd), ps), c) in ws
                .yn
                .iter_mut()
                .zip(ws.ypr.iter_mut())
                .zip(ws.ypd.iter())
                .zip(ws.psi.iter())
                .zip(ws.dc.iter())
            {
                *a = *pd + *c;
                *b = (*ps + gk * *c) / h;
            }
            (self.res)(tn, ws.yn, ws.ypr, ws.fv);
            stats.evaluations = stats.evaluations.saturating_add(1);
            if !ws.fv.iter().all(|v| v.is_finite()) {
                return false;
            }
            for (l, v) in ws.dl.iter_mut().zip(ws.fv.iter()) {
                *l = -*v;
            }
            let solved = match self.cx.shape {
                Shape::Dense => lu_solve(ws.lu, self.cx.n, ws.pr, ws.dl),
                Shape::Band(kl, ku) => band_lu_solve(ws.lu, self.cx.n, kl, ku, ws.pr, ws.dl),
            };
            if solved.is_err() {
                return false;
            }
            for (c, l) in ws.dc.iter_mut().zip(ws.dl.iter_mut()) {
                *l = *l * scale;
                *c = *c + *l;
            }
            let norm = error_norm(ws.dl, ws.ypd, ws.ypd, self.cx.atol, self.cx.rtol);
            if !norm.is_finite() {
                return false;
            }
            let done = match prev {
                None => norm == T::ZERO || norm <= tol * T::from_f64(1e-3),
                Some(p) => {
                    let rate = norm / p;
                    if rate >= T::from_f64(0.95) {
                        return false;
                    }
                    rate / (T::ONE - rate) * norm <= tol
                }
            };
            if done {
                let _ = it;
                return true;
            }
            prev = Some(norm);
        }
        false
    }

    /// Factors when the step moved away from the factored one, then runs Newton.
    fn correct(
        &mut self,
        ws: &mut Ws<'_, T>,
        st: &mut Ctl<T>,
        stats: &mut Stats,
        tn: T,
    ) -> (bool, bool) {
        predict(ws, self.cx.n, st.order);
        let c = gamma::<T>(st.order) / st.h;
        let moved = st
            .lu_c
            .is_none_or(|lc| (c / lc - T::ONE).abs() > T::from_f64(0.25));
        if moved {
            st.lu_c = None;
            if self.refactor(ws, tn, c, st.h, stats).is_err() {
                return (false, true);
            }
            st.lu_c = Some(c);
        }
        let lc = st.lu_c.unwrap_or(c);
        let scale = T::TWO / (T::ONE + c / lc);
        let ok = self.newton(ws, tn, (st.h, scale), st.order, stats);
        (ok, moved)
    }

    /// One attempt of a step from `t` towards `t1`.
    fn attempt(
        &mut self,
        ws: &mut Ws<'_, T>,
        st: &mut Ctl<T>,
        stats: &mut Stats,
        t1: T,
        t0: T,
    ) -> Result<Attempt, Error<T>> {
        let n = self.cx.n;
        if stats.steps >= self.options.max_steps {
            return Err(Error::TooManySteps { t: st.t });
        }
        let scale = st.t.abs().max(T::from_f64(1e-3) * (t1 - t0).abs());
        if st.h.abs() <= T::from_f64(16.0) * T::EPSILON * scale {
            return Err(Error::StepSizeTooSmall { t: st.t, h: st.h });
        }
        let last = st.h.abs() >= (t1 - st.t).abs();
        if last && st.h != t1 - st.t {
            rescale(ws, n, st.order, (t1 - st.t) / st.h);
            st.h = t1 - st.t;
            st.equal = 0;
        }
        stats.steps += 1;
        let tn = if last { t1 } else { st.t + st.h };
        let (ok, fresh) = self.correct(ws, st, stats, tn);
        if !ok {
            stats.rejected += 1;
            if fresh {
                st.h = st.h * T::HALF;
                rescale(ws, n, st.order, T::HALF);
                st.equal = 0;
            }
            st.lu_c = None;
            return Ok(Attempt::Next);
        }
        let k = st.order;
        let inv = T::ONE / (from_usize::<T>(k + 1) * gamma::<T>(k));
        for (e, c) in ws.er.iter_mut().zip(ws.dc.iter()) {
            *e = *c * inv;
        }
        mask_err(ws.er, self.cx.mask);
        for (a, (b, c)) in ws.yn.iter_mut().zip(ws.ypd.iter().zip(ws.dc.iter())) {
            *a = *b + *c;
        }
        let en = error_norm(ws.er, y_view(ws.d, n), ws.yn, self.cx.atol, self.cx.rtol);
        if !(en <= T::ONE && ws.yn.iter().all(|v| v.is_finite())) {
            stats.rejected += 1;
            let q = from_usize::<T>(k + 1);
            let fac = if en.is_finite() {
                T::from_f64(0.2).max(T::from_f64(0.9) * en.powf(-T::ONE / q))
            } else {
                T::from_f64(0.2)
            };
            let fac = fac.min(T::from_f64(0.9));
            st.h = st.h * fac;
            rescale(ws, n, k, fac);
            st.equal = 0;
            return Ok(Attempt::Next);
        }
        stats.accepted += 1;
        let gk = gamma::<T>(k);
        for ((o, s), c) in ws.ypr.iter_mut().zip(ws.psi.iter()).zip(ws.dc.iter()) {
            *o = (*s + gk * *c) / st.h;
        }
        update_diffs(ws, n, k);
        (self.obs)(st.t, tn, k, ws.d.get(..(k + 1) * n).unwrap_or(&[]));
        st.t = tn;
        st.equal += 1;
        if last {
            return Ok(Attempt::Done);
        }
        self.next_step(ws, st, en);
        Ok(Attempt::Next)
    }

    /// Chooses the order and the next step after an accepted step.
    fn next_step(&self, ws: &mut Ws<'_, T>, st: &mut Ctl<T>, en: T) {
        let n = self.cx.n;
        let mut fac = T::ONE;
        if st.equal > st.order {
            let (order, best) = select_order(ws, &self.cx, st.order, en);
            st.order = order;
            fac = (T::from_f64(0.9) * best).min(T::from_f64(10.0));
            if fac < T::from_f64(1.2) && fac >= T::ONE {
                fac = T::ONE;
            }
        }
        let hn = (st.h.abs() * fac).min(self.options.max_step);
        let rho = hn / st.h.abs();
        if rho != T::ONE {
            rescale(ws, n, st.order, rho);
            st.h = if st.h > T::ZERO { hn } else { -hn };
            st.equal = 0;
        }
    }
}

/// The first step: `1e-3 |y| / |y'|` in root mean square, limited by the span and `max_step`.
fn first_step<T: Float>(y: &[T], yp: &[T], span: (T, T), options: &Options<T>) -> T {
    if options.first_step > T::ZERO {
        return options.first_step.min(options.max_step);
    }
    let rms = |v: &[T]| {
        let s = v.iter().fold(T::ZERO, |a, x| a + *x * *x);
        (s / from_usize::<T>(v.len().max(1))).sqrt()
    };
    let (d0, d1) = (rms(y), rms(yp));
    let h = if d0 < T::from_f64(1e-5) || d1 < T::from_f64(1e-5) {
        T::from_f64(1e-6)
    } else {
        T::from_f64(1e-3) * d0 / d1
    };
    h.min((span.1 - span.0).abs()).min(options.max_step)
}

/// The checks of the arguments, in order.
fn validate<T: Float>(
    span: (T, T),
    y: &[T],
    yp: &[T],
    options: &Options<T>,
    shape: Shape,
    lens: (usize, usize),
    need: usize,
) -> Result<(), Error<T>> {
    check_finite("t0", span.0)?;
    check_finite("t1", span.1)?;
    check_state(y)?;
    if yp.len() != y.len() {
        return Err(invalid("yp", "must have the length of y"));
    }
    if !yp.iter().all(|v| v.is_finite()) {
        return Err(invalid("yp", "must be finite"));
    }
    options.validate()?;
    let n = y.len();
    if let Shape::Band(kl, ku) = shape {
        if kl >= n {
            return Err(invalid("kl", "must be less than n"));
        }
        if ku >= n {
            return Err(invalid("ku", "must be less than n"));
        }
    }
    if lens.0 < need {
        return Err(invalid("work", "too short"));
    }
    if lens.1 < n {
        return Err(invalid("pivots", "too short"));
    }
    Ok(())
}

/// The adaptive loop shared by the public solvers.
fn drive<T, F, J, O>(
    mut res: F,
    jac: &mut J,
    obs: &mut O,
    run: &Run<'_, T>,
    span: (T, T),
    work: (&mut [T], &mut [usize]),
    vars: (&mut [T], &mut [T]),
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
    J: FnMut(&mut F, T, &[T], &[T], T, &mut [T]) -> Result<(), Error<T>>,
    O: FnMut(T, T, usize, &[T]),
{
    let (t0, t1) = span;
    let (wk, pv) = work;
    let (y, yp) = vars;
    let options = run.options;
    let n = y.len();
    let jl = run.shape.len(n);
    let need = jl.saturating_add(n.saturating_mul(24));
    validate(span, y, yp, options, run.shape, (wk.len(), pv.len()), need)?;
    if let Some(m) = run.mask {
        check_len("differential", m, n)?;
    }
    let mut stats = Stats::default();
    if t1 == t0 {
        return Ok(stats);
    }
    let mut ws = Ws::new(n, jl, wk, pv);
    res(t0, y, yp, ws.fv);
    stats.evaluations = 1;
    if !ws.fv.iter().all(|v| v.is_finite()) {
        return Err(Error::NonFiniteValue { t: t0 });
    }
    let limit = T::from_f64(100.0) * residual_scale(options.atol, options.rtol, y, yp);
    if max_abs(ws.fv) > limit {
        return Err(invalid(
            "y",
            "F(t0, y, yp) is not small: start values are not consistent, call dae_consistent_start",
        ));
    }
    let h0 = first_step(y, yp, span, options);
    let h = if t1 > t0 { h0 } else { -h0 };
    ws.d.fill(T::ZERO);
    ws.d.get_mut(..n).unwrap_or(&mut []).copy_from_slice(y);
    for (a, c) in ws.d.iter_mut().skip(n).zip(yp.iter()) {
        *a = h * *c;
    }
    let mut st = Ctl {
        t: t0,
        h,
        order: 1,
        equal: 0,
        lu_c: None,
    };
    let cx = Cx {
        shape: run.shape,
        n,
        atol: options.atol,
        rtol: options.rtol,
        mask: run.mask,
    };
    let mut env = Env {
        res,
        jac,
        obs,
        cx,
        jac_calls: run.jac_calls,
        options,
    };
    while matches!(
        env.attempt(&mut ws, &mut st, &mut stats, t1, t0)?,
        Attempt::Next
    ) {}
    y.copy_from_slice(y_view(ws.d, n));
    yp.copy_from_slice(ws.ypr);
    Ok(stats)
}

/// Runs the controller with a Jacobian from the caller.
fn run_jac<T, F, J, O>(
    res: F,
    mut jac: J,
    obs: &mut O,
    setup: (Shape, Option<&[bool]>),
    span: (T, T),
    state: (&mut [T], &mut [T]),
    options: &Options<T>,
    mem: (&mut [T], &mut [usize]),
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
    J: FnMut(T, &[T], &[T], T, &mut [T]),
    O: FnMut(T, T, usize, &[T]),
{
    let run = Run {
        options,
        shape: setup.0,
        jac_calls: 0,
        mask: setup.1,
    };
    let mut wrap = |_: &mut F, t: T, y: &[T], yp: &[T], c: T, j: &mut [T]| {
        jac(t, y, yp, c, j);
        Ok(())
    };
    drive(res, &mut wrap, obs, &run, span, mem, state)
}

/// Solves `F(t, y, y') = 0` of index 1 from `t0` to `t1` with BDF of variable order 1 to 5.
///
/// `residual(t, y, yp, out)` writes `F` (`n` values). `jacobian(t, y, yp, c, out)` writes
/// `dF/dy + c dF/dy'` row-major (`n * n`). At the start `F(t0, y, yp)` must be small against the
/// tolerance; otherwise call [`dae_consistent_start`] first. `y` and `yp` become the values at `t1`.
/// Work needs [`dae_work_len`] values, pivots `n`. Time and state are in the units of the caller.
/// The signature takes `span = (t0, t1)` as one pair, because the lint standard allows at most 8
/// arguments.
///
/// # Usage
/// Use it for index-1 problems: circuits, kinetics with balances, mechanisms with the constraint
/// differentiated once. For `M y' = f(t, y)` use `radau5_mass`. For a mechanism with a position
/// constraint (index 3) differentiate the constraint twice, or once to index 2 and again to index 1,
/// before the call. Without a Jacobian use [`dae_fd`], with a band [`dae_band`], with dense output
/// [`dae_observe`].
///
/// # Errors
/// Checks finite `t0`, `t1`, nonempty finite `y`, `yp` of the length of `y` and finite, options, work
/// and pivots in order. `t1 = t0` returns at once. Then [`Error::NonFiniteValue`] (nonfinite `F`), an
/// invalid-input error of `y` that names `dae_consistent_start` (start not consistent),
/// [`Error::TooManySteps`] and [`Error::StepSizeTooSmall`]. A problem of index above 1 ends with
/// [`Error::StepSizeTooSmall`] or [`Error::TooManySteps`], not with a wrong result.
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, dae::dae};
/// // y1' = -y1, 0 = y2 - 2 y1.
/// let (mut y, mut yp) = ([1.0_f64, 2.0], [-1.0, -2.0]);
/// let res = |_: f64, y: &[f64], yp: &[f64], f: &mut [f64]| { f[0] = yp[0] + y[0]; f[1] = y[1] - 2.0 * y[0]; };
/// let jac = |_: f64, _: &[f64], _: &[f64], c: f64, j: &mut [f64]| { j[0] = 1.0 + c; j[1] = 0.0; j[2] = -2.0; j[3] = 1.0; };
/// dae(res, jac, (0.0, 1.0), &mut y, &mut yp, &Options::default(), &mut [0.0; 52], &mut [0; 2]).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-2);
/// ```
///
/// # See also
/// [`dae_fd`], [`dae_band`], [`dae_observe`], [`dae_consistent_start`], [`dae_work_len`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn dae<T, F, J>(
    residual: F,
    jacobian: J,
    span: (T, T),
    y: &mut [T],
    yp: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
    J: FnMut(T, &[T], &[T], T, &mut [T]),
{
    dae_observe(
        residual,
        jacobian,
        &mut silent::<T>,
        span,
        (y, yp),
        options,
        (work, pivots),
    )
}

/// Like [`dae`], and calls `obs(t0, t1, order, d)` for each accepted step.
///
/// `d` holds the `order + 1` rows (`n` values each) of the backward differences at `t1`; pass
/// `s = (t - t1) / (t1 - t0)` with `order` and `d` to [`crate::bdf::bdf_interp`] for dense output.
///
/// # Usage
/// Use it to sample the solution at chosen times.
///
/// # Errors
/// The errors of [`dae`].
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, dae::dae_observe};
/// let (mut y, mut yp) = ([1.0_f64], [-1.0]);
/// let mut steps = 0;
/// dae_observe(|_, y, yp, f| f[0] = yp[0] + y[0], |_, _, _, c, j| j[0] = 1.0 + c,
///     &mut |_, _, _, _| steps += 1, (0.0, 1.0), (&mut y, &mut yp), &Options::default(),
///     (&mut [0.0; 25], &mut [0; 1])).unwrap();
/// assert!(steps > 0);
/// ```
///
/// # See also
/// [`dae`], [`crate::bdf::bdf_interp`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_observe`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn dae_observe<T, F, J, O>(
    residual: F,
    jacobian: J,
    obs: &mut O,
    span: (T, T),
    state: (&mut [T], &mut [T]),
    options: &Options<T>,
    mem: (&mut [T], &mut [usize]),
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
    J: FnMut(T, &[T], &[T], T, &mut [T]),
    O: FnMut(T, T, usize, &[T]),
{
    run_jac(
        residual,
        jacobian,
        obs,
        (Shape::Dense, None),
        span,
        state,
        options,
        mem,
    )
}

/// Like [`dae`], and leaves the algebraic variables out of the error test.
///
/// `differential[j]` is `true` for a variable whose error counts. The Newton test still uses all.
///
/// # Usage
/// Use it when the algebraic variables are slaves of the differential ones and need no accuracy of
/// their own.
///
/// # Errors
/// The errors of [`dae`], and `differential` of another length than `y` (name `"differential"`).
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, dae::dae_differential};
/// let (mut y, mut yp) = ([1.0_f64, 2.0], [-1.0, -2.0]);
/// let res = |_: f64, y: &[f64], yp: &[f64], f: &mut [f64]| { f[0] = yp[0] + y[0]; f[1] = y[1] - 2.0 * y[0]; };
/// let jac = |_: f64, _: &[f64], _: &[f64], c: f64, j: &mut [f64]| { j[0] = 1.0 + c; j[1] = 0.0; j[2] = -2.0; j[3] = 1.0; };
/// dae_differential(res, jac, &[true, false], (0.0, 1.0), (&mut y, &mut yp), &Options::default(),
///     (&mut [0.0; 52], &mut [0; 2])).unwrap();
/// assert!((y[1] - 2.0 * y[0]).abs() < 1e-6);
/// ```
///
/// # See also
/// [`dae`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_differential`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn dae_differential<T, F, J>(
    residual: F,
    jacobian: J,
    differential: &[bool],
    span: (T, T),
    state: (&mut [T], &mut [T]),
    options: &Options<T>,
    mem: (&mut [T], &mut [usize]),
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
    J: FnMut(T, &[T], &[T], T, &mut [T]),
{
    run_jac(
        residual,
        jacobian,
        &mut silent::<T>,
        (Shape::Dense, Some(differential)),
        span,
        state,
        options,
        mem,
    )
}

/// The forward-difference Jacobian `dF/dy + c dF/dy'`: column `j` moves `y_j` by `e` and `yp_j` by
/// `c e` together. `s` holds `y`, `yp`, `F0` and `F1` copies (`4 n` values).
fn fd_dae_jacobian<T: Float, F: FnMut(T, &[T], &[T], &mut [T])>(
    res: &mut F,
    point: (T, &[T], &[T], T),
    out: &mut [T],
    s: &mut [T],
) {
    let (t, y, yp, c) = point;
    let n = y.len();
    let (ya, rest) = s.split_at_mut(n);
    let (ypa, rest) = rest.split_at_mut(n);
    let (f0, rest) = rest.split_at_mut(n);
    let (f1, _) = rest.split_at_mut(n);
    ya.copy_from_slice(y);
    ypa.copy_from_slice(yp);
    res(t, y, yp, f0);
    let root = T::EPSILON.sqrt();
    for j in 0..n {
        let yj = y.get(j).copied().unwrap_or(T::ZERO);
        let pj = yp.get(j).copied().unwrap_or(T::ZERO);
        let slope = if c == T::ZERO {
            T::ZERO
        } else {
            (pj / c).abs()
        };
        let e = root * yj.abs().max(slope).max(T::from_f64(1e-3));
        if let (Some(a), Some(b)) = (ya.get_mut(j), ypa.get_mut(j)) {
            *a = yj + e;
            *b = pj + c * e;
        }
        res(t, ya, ypa, f1);
        for (i, (v1, v0)) in f1.iter().zip(f0.iter()).enumerate() {
            if let Some(o) = out.get_mut(i * n + j) {
                *o = (*v1 - *v0) / e;
            }
        }
        if let (Some(a), Some(b)) = (ya.get_mut(j), ypa.get_mut(j)) {
            *a = yj;
            *b = pj;
        }
    }
}

/// Like [`dae`] but estimates the Jacobian by forward differences.
///
/// Column `j` changes `y_j` by `e` and `yp_j` by `c e` together. Work needs [`dae_fd_work_len`]
/// values, pivots `n`. Each estimate costs `n + 1` calls of `residual`.
///
/// # Usage
/// Use it when you have no Jacobian.
///
/// # Errors
/// The errors of [`dae`].
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, dae::dae_fd};
/// let (mut y, mut yp) = ([1.0_f64], [-1.0]);
/// dae_fd(|_, y, yp, f| f[0] = yp[0] + y[0], (0.0, 1.0), (&mut y, &mut yp), &Options::default(),
///     (&mut [0.0; 29], &mut [0; 1])).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-2);
/// ```
///
/// # See also
/// [`dae`], [`dae_fd_work_len`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_fd`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn dae_fd<T, F>(
    residual: F,
    span: (T, T),
    state: (&mut [T], &mut [T]),
    options: &Options<T>,
    mem: (&mut [T], &mut [usize]),
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
{
    let (work, pivots) = mem;
    let (y, yp) = state;
    let n = y.len();
    let keep = dae_work_len(n);
    if work.len() < dae_fd_work_len(n) {
        validate(
            span,
            y,
            yp,
            options,
            Shape::Dense,
            (work.len(), pivots.len()),
            dae_fd_work_len(n),
        )?;
    }
    let (base, fd) = work.split_at_mut(keep);
    let mut wrap = |f: &mut F, t: T, y: &[T], yp: &[T], c: T, j: &mut [T]| {
        fd_dae_jacobian(f, (t, y, yp, c), j, fd);
        Ok(())
    };
    let run = Run {
        options,
        shape: Shape::Dense,
        jac_calls: u32::try_from(n).map_or(u32::MAX, |v| v.saturating_add(1)),
        mask: None,
    };
    drive(
        residual,
        &mut wrap,
        &mut silent::<T>,
        &run,
        span,
        (base, pivots),
        (y, yp),
    )
}

/// Like [`dae`] for a banded Jacobian with `band = (kl, ku)` lower and upper diagonals.
///
/// `jacobian(t, y, yp, c, ab)` writes `dF/dy + c dF/dy'` in the band layout of
/// [`crate::linalg::band_lu_factor`]. Work needs [`dae_band_work_len`] values, pivots `n`.
///
/// # Usage
/// Use it for systems from a discretised line, where each equation sees only its neighbours.
///
/// # Errors
/// The errors of [`dae`], with `kl` and `ku` checked after the options and before the work.
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, dae::dae_band};
/// let (mut y, mut yp) = ([1.0_f64, 2.0], [-1.0, -4.0]);
/// // y0' = -y0, y1' = -2 y1: diagonal matrix, kl = ku = 0.
/// dae_band(|_, y, yp, f| { f[0] = yp[0] + y[0]; f[1] = yp[1] + 2.0 * y[1]; },
///     |_, _, _, c, ab| { ab[0] = 1.0 + c; ab[1] = 2.0 + c; }, (0, 0), (0.0, 1.0),
///     (&mut y, &mut yp), &Options::default(), (&mut [0.0; 50], &mut [0; 2])).unwrap();
/// assert!((y[1] - 2.0 * libm::exp(-2.0)).abs() < 2e-2);
/// ```
///
/// # See also
/// [`dae`], [`dae_band_work_len`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_band`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn dae_band<T, F, J>(
    residual: F,
    jacobian: J,
    band: (usize, usize),
    span: (T, T),
    state: (&mut [T], &mut [T]),
    options: &Options<T>,
    mem: (&mut [T], &mut [usize]),
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
    J: FnMut(T, &[T], &[T], T, &mut [T]),
{
    run_jac(
        residual,
        jacobian,
        &mut silent::<T>,
        (Shape::Band(band.0, band.1), None),
        span,
        state,
        options,
        mem,
    )
}

/// Parts of the work of the consistent start.
struct StartWs<'a, T> {
    a: &'a mut [T],
    m: &'a mut [T],
    fv: &'a mut [T],
    dl: &'a mut [T],
    yt: &'a mut [T],
    ypt: &'a mut [T],
    ft: &'a mut [T],
}

/// The residual norm (largest absolute value) at `(y, yp)`.
fn start_resid<T: Float, F: FnMut(T, &[T], &[T], &mut [T])>(
    res: &mut F,
    t0: T,
    y: &[T],
    yp: &[T],
    out: &mut [T],
    stats: &mut Stats,
) -> Result<T, Error<T>> {
    res(t0, y, yp, out);
    stats.evaluations = stats.evaluations.saturating_add(1);
    if out.iter().all(|v| v.is_finite()) {
        Ok(max_abs(out))
    } else {
        Err(Error::NonFiniteValue { t: t0 })
    }
}

/// Builds the start matrix: column `j` is `dF/dy'_j` (differential) or `dF/dy_j` (algebraic).
fn start_matrix<T: Float, J>(
    jac: &mut J,
    t0: T,
    point: (&[T], &[T]),
    differential: &[bool],
    w: &mut StartWs<'_, T>,
) -> Result<(), Error<T>>
where
    J: FnMut(T, &[T], &[T], T, &mut [T]),
{
    let n = point.0.len();
    jac(t0, point.0, point.1, T::ZERO, w.a);
    jac(t0, point.0, point.1, T::ONE, w.m);
    for (idx, (mv, av)) in w.m.iter_mut().zip(w.a.iter()).enumerate() {
        let col = idx % n;
        if differential.get(col).copied().unwrap_or(true) {
            *mv = *mv - *av;
        } else {
            *mv = *av;
        }
    }
    if !w.m.iter().all(|v| v.is_finite()) {
        return Err(Error::NonFiniteValue { t: t0 });
    }
    Ok(())
}

/// Finds a consistent `yp` and algebraic `y` at `t0` with Newton and a halved step.
fn start_core<T, F, J>(
    res: &mut F,
    jac: &mut J,
    t0: T,
    vars: (&mut [T], &mut [T]),
    differential: &[bool],
    options: &Options<T>,
    mem: (&mut [T], &mut [usize]),
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
    J: FnMut(T, &[T], &[T], T, &mut [T]),
{
    let (y, yp) = vars;
    let n = y.len();
    let (work, pivots) = mem;
    let (a, rest) = work.split_at_mut(n * n);
    let (m, rest) = rest.split_at_mut(n * n);
    let (fv, rest) = rest.split_at_mut(n);
    let (dl, rest) = rest.split_at_mut(n);
    let (yt, rest) = rest.split_at_mut(n);
    let (ypt, rest) = rest.split_at_mut(n);
    let (ft, _) = rest.split_at_mut(n);
    let mut w = StartWs {
        a,
        m,
        fv,
        dl,
        yt,
        ypt,
        ft,
    };
    let mut stats = Stats::default();
    let conv = residual_scale(options.atol, options.rtol, y, yp);
    let mut norm = start_resid(res, t0, y, yp, w.fv, &mut stats)?;
    for _ in 0..START_MAX {
        if norm <= conv {
            return Ok(stats);
        }
        start_matrix(jac, t0, (y, yp), differential, &mut w)?;
        stats.jacobians += 1;
        lu_factor(w.m, n, pivots).map_err(|_| {
            invalid(
                "jacobian",
                "the start matrix is singular: the problem may have an index above 1",
            )
        })?;
        for (d, f) in w.dl.iter_mut().zip(w.fv.iter()) {
            *d = -*f;
        }
        lu_solve(w.m, n, pivots, w.dl)?;
        let mut lam = T::ONE;
        let mut trial = T::INFINITY;
        for _ in 0..12 {
            w.yt.copy_from_slice(y);
            w.ypt.copy_from_slice(yp);
            for (j, d) in w.dl.iter().enumerate() {
                let target = if differential.get(j).copied().unwrap_or(true) {
                    w.ypt.get_mut(j)
                } else {
                    w.yt.get_mut(j)
                };
                if let Some(v) = target {
                    *v = *v + lam * *d;
                }
            }
            trial = start_resid(res, t0, w.yt, w.ypt, w.ft, &mut stats)?;
            if trial <= norm {
                break;
            }
            lam = lam * T::HALF;
        }
        if trial > norm && norm > T::from_f64(100.0) * conv {
            return Err(Error::StepSizeTooSmall { t: t0, h: lam });
        }
        y.copy_from_slice(w.yt);
        yp.copy_from_slice(w.ypt);
        w.fv.copy_from_slice(w.ft);
        norm = trial;
    }
    if norm <= conv {
        Ok(stats)
    } else {
        Err(Error::TooManySteps { t: t0 })
    }
}

/// Repairs start values that do not satisfy `F(t0, y, yp) = 0`.
///
/// Keeps `y_j` of each differential variable and finds by Newton its `yp_j` together with `y_j` of
/// each algebraic variable (`yp_j` of an algebraic variable is not an unknown and does not change).
/// The matrix has column `j` equal to `dF/dy'_j` for a differential variable and `dF/dy_j` for an
/// algebraic one; both come from two calls of `jacobian` with `c = 0` and `c = 1`. The step halves
/// while the residual norm grows; at most 50 iterations. It stops when the largest `|F_i|` is below
/// `(atol + rtol) max(1, |y|, |yp|)`.
///
/// # Usage
/// Call it before [`dae`] when the start does not satisfy `F = 0`. Work needs
/// [`dae_consistent_start_work_len`] values, pivots `n`. `differential[j]` is `true` for a
/// differential variable.
///
/// # Errors
/// Checks finite `t0`, nonempty finite `y`, finite `yp` of the length of `y`, `differential` of the
/// length of `y`, options, work and pivots in order. A singular matrix gives an invalid-input error
/// of `jacobian` that says the problem may have an index above 1. [`Error::NonFiniteValue`],
/// [`Error::StepSizeTooSmall`] (no decrease of the residual) and [`Error::TooManySteps`] (50
/// iterations).
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, dae::dae_consistent_start};
/// // 0 = y1 - 2 y0 with a wrong y1; y0' = -y0.
/// let (mut y, mut yp) = ([1.0_f64, 5.0], [0.0, 0.0]);
/// dae_consistent_start(|_, y, yp, f| { f[0] = yp[0] + y[0]; f[1] = y[1] - 2.0 * y[0]; },
///     |_, _, _, c, j| { j[0] = 1.0 + c; j[1] = 0.0; j[2] = -2.0; j[3] = 1.0; }, 0.0,
///     (&mut y, &mut yp), &[true, false], &Options::default(), (&mut [0.0; 20], &mut [0; 2])).unwrap();
/// assert!((y[1] - 2.0).abs() < 1e-9 && (yp[0] + 1.0).abs() < 1e-9);
/// ```
///
/// # See also
/// [`dae`], [`dae_consistent_start_fd`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_consistent_start`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn dae_consistent_start<T, F, J>(
    mut residual: F,
    mut jacobian: J,
    t0: T,
    state: (&mut [T], &mut [T]),
    differential: &[bool],
    options: &Options<T>,
    mem: (&mut [T], &mut [usize]),
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
    J: FnMut(T, &[T], &[T], T, &mut [T]),
{
    start_checks(t0, &state, differential, options, &mem, false)?;
    start_core(
        &mut residual,
        &mut jacobian,
        t0,
        state,
        differential,
        options,
        mem,
    )
}

/// The argument checks of the consistent start.
fn start_checks<T: Float>(
    t0: T,
    state: &(&mut [T], &mut [T]),
    differential: &[bool],
    options: &Options<T>,
    mem: &(&mut [T], &mut [usize]),
    fd: bool,
) -> Result<(), Error<T>> {
    check_finite("t0", t0)?;
    check_state(state.0)?;
    let n = state.0.len();
    if state.1.len() != n {
        return Err(invalid("yp", "must have the length of y"));
    }
    if !state.1.iter().all(|v| v.is_finite()) {
        return Err(invalid("yp", "must be finite"));
    }
    check_len("differential", differential, n)?;
    options.validate()?;
    let need = if fd {
        dae_consistent_start_fd_work_len(n)
    } else {
        dae_consistent_start_work_len(n)
    };
    if mem.0.len() < need {
        return Err(invalid("work", "too short"));
    }
    if mem.1.len() < n {
        return Err(invalid("pivots", "too short"));
    }
    Ok(())
}

/// Like [`dae_consistent_start`] but estimates the Jacobian by forward differences.
///
/// Work needs [`dae_consistent_start_fd_work_len`] values, pivots `n`.
///
/// # Usage
/// Use it when you have no Jacobian.
///
/// # Errors
/// The errors of [`dae_consistent_start`].
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, dae::dae_consistent_start_fd};
/// let (mut y, mut yp) = ([1.0_f64, 5.0], [0.0, 0.0]);
/// dae_consistent_start_fd(|_, y, yp, f| { f[0] = yp[0] + y[0]; f[1] = y[1] - 2.0 * y[0]; }, 0.0,
///     (&mut y, &mut yp), &[true, false], &Options::default(), (&mut [0.0; 28], &mut [0; 2])).unwrap();
/// assert!((y[1] - 2.0).abs() < 1e-6);
/// ```
///
/// # See also
/// [`dae_consistent_start`].
///
/// # References
///
/// - Method: `docs/methods/dae.md#dae_consistent_start_fd`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn dae_consistent_start_fd<T, F>(
    residual: F,
    t0: T,
    state: (&mut [T], &mut [T]),
    differential: &[bool],
    options: &Options<T>,
    mem: (&mut [T], &mut [usize]),
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &[T], &mut [T]),
{
    start_checks(t0, &state, differential, options, &mem, true)?;
    let (work, pivots) = mem;
    let n = state.0.len();
    let keep = dae_consistent_start_work_len(n);
    let (base, fd) = work.split_at_mut(keep);
    let cell = core::cell::RefCell::new(residual);
    let mut jac = |t: T, y: &[T], yp: &[T], c: T, j: &mut [T]| {
        if let Ok(mut r) = cell.try_borrow_mut() {
            fd_dae_jacobian(&mut *r, (t, y, yp, c), j, fd);
        }
    };
    let mut res3 = |t: T, y: &[T], yp: &[T], out: &mut [T]| {
        if let Ok(mut r) = cell.try_borrow_mut() {
            (*r)(t, y, yp, out);
        }
    };
    start_core(
        &mut res3,
        &mut jac,
        t0,
        state,
        differential,
        options,
        (base, pivots),
    )
}
