//! Backward differentiation formulas (BDF) of variable order 1 to 5 for stiff problems `y' = f(t, y)`.
//!
//! The method of order `k` is `sum_{j=1..k} (1/j) nabla^j y_{n+1} = h f(t_{n+1}, y_{n+1})`, where
//! `nabla` is the backward difference. It follows from `h D = -ln(1 - nabla)`. The state is kept as
//! the differences `nabla^j y_n` (the backward-difference form); a step size change re-evaluates the
//! interpolation polynomial of those differences at the new nodes. The corrector is a simplified
//! Newton iteration whose Jacobian and LU factors are reused while they stay close to the present
//! step. The local error of order `q` is `nabla^(q+1) y_{n+1} / ((q+1) gamma_q)` with
//! `gamma_q = 1 + 1/2 + ... + 1/q`; it is computed for the orders `k - 1`, `k` and `k + 1`.
//! Formulas: `spec/bdf.yaml`.

use crate::control::{error_norm, initial_step};
use crate::error::{Error, check_finite, check_len, check_state, invalid};
use crate::float::Float;
use crate::linalg::{band_len, band_lu_factor, band_lu_solve, lu_factor, lu_solve};
use crate::options::Options;
use crate::outcome::Stats;
use crate::rosenbrock23::fd_jacobian;

/// The highest order.
pub(crate) const MAX_ORDER: usize = 5;
/// Rows of differences held: `nabla^0` to `nabla^7` (the order plus 2, at most).
pub(crate) const ROWS: usize = MAX_ORDER + 3;
/// Newton stops when the estimated remaining error is below this part of the error tolerance.
const NEWTON_TOL: f64 = 0.01;
/// Newton gives up after this many iterations.
const NEWTON_MAX: u32 = 6;

/// Tells you how many values `work` must hold for [`bdf`] and [`bdf_observe`].
///
/// Work length `2 n^2 + 23 n`, saturating on overflow; pivots need `n` values.
///
/// # Usage
/// Allocate this many values for [`bdf`] with a state of `n` values.
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::bdf::bdf_work_len;
/// assert_eq!(bdf_work_len(2), 54);
/// ```
///
/// # See also
/// [`bdf`], [`bdf_fd_work_len`], [`bdf_band_work_len`].
///
/// # References
///
/// - Method: `docs/methods/bdf.md#bdf_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn bdf_work_len(n: usize) -> usize {
    n.saturating_mul(n)
        .saturating_mul(2)
        .saturating_add(n.saturating_mul(23))
}

/// Tells you how many values `work` must hold for [`bdf_fd`].
///
/// Work length `bdf_work_len(n) + 3 n`, saturating on overflow; pivots need `n` values.
///
/// # Usage
/// Allocate this many values for [`bdf_fd`].
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::bdf::bdf_fd_work_len;
/// assert_eq!(bdf_fd_work_len(2), 60);
/// ```
///
/// # See also
/// [`bdf_fd`], [`bdf_work_len`].
///
/// # References
///
/// - Method: `docs/methods/bdf.md#bdf_fd_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn bdf_fd_work_len(n: usize) -> usize {
    bdf_work_len(n).saturating_add(n.saturating_mul(3))
}

/// Tells you how many values `work` must hold for [`bdf_band`].
///
/// Work length `2 band_len(n, kl, ku) + 23 n`, saturating on overflow; pivots need `n` values.
///
/// # Usage
/// Allocate this many values for [`bdf_band`] with `kl` lower and `ku` upper diagonals.
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::bdf::bdf_band_work_len;
/// assert_eq!(bdf_band_work_len(4, 1, 1), 2 * 16 + 92);
/// ```
///
/// # See also
/// [`bdf_band`], [`band_len`].
///
/// # References
///
/// - Method: `docs/methods/bdf.md#bdf_band_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn bdf_band_work_len(n: usize, kl: usize, ku: usize) -> usize {
    band_len(n, kl, ku)
        .saturating_mul(2)
        .saturating_add(n.saturating_mul(23))
}

/// The storage of the Jacobian and of the Newton matrix.
#[derive(Clone, Copy)]
pub(crate) enum Shape {
    Dense,
    Band(usize, usize),
}

impl Shape {
    pub(crate) fn len(self, n: usize) -> usize {
        match self {
            Self::Dense => n.saturating_mul(n),
            Self::Band(kl, ku) => band_len(n, kl, ku),
        }
    }

    /// The index of the diagonal entry `j` in the storage.
    fn diag(self, n: usize, j: usize) -> usize {
        match self {
            Self::Dense => j * n + j,
            Self::Band(kl, ku) => kl + ku + j * (2 * kl + ku + 1),
        }
    }
}

/// `gamma_q = 1 + 1/2 + ... + 1/q`.
pub(crate) fn gamma<T: Float>(q: usize) -> T {
    (1..=q).fold(T::ZERO, |s, j| s + T::ONE / from_usize::<T>(j))
}

pub(crate) fn from_usize<T: Float>(v: usize) -> T {
    T::from_u32(u32::try_from(v).unwrap_or(u32::MAX))
}

/// The generalised binomial coefficient `x (x - 1) ... (x - j + 1) / j!`.
pub(crate) fn binom<T: Float>(x: T, j: usize) -> T {
    (0..j).fold(T::ONE, |p, l| {
        p * (x - from_usize::<T>(l)) / from_usize::<T>(l + 1)
    })
}

/// Evaluates the dense output of one accepted step.
///
/// The polynomial through the points of the backward differences is
/// `y(t1 + s h) = sum_j nabla^j y * s (s + 1) ... (s + j - 1) / j!`, with `s = (t - t1) / h`
/// (`h = t1 - t0`). `d` holds the `order + 1` rows of `n` differences that the observer of
/// [`bdf_observe`] gets. The error inside the step is of order `order + 1`.
///
/// # Usage
/// Call it from the observer of [`bdf_observe`]. `s` is unit-free, normally in `[-1, 0]`; `order`
/// is 1 to 5.
///
/// # Errors
/// Nonfinite `s`, `order` outside 1 to 5, empty `out` and a short `d` (`(order + 1) n`) return
/// invalid input errors in that order.
///
/// # Examples
/// ```
/// use ricemath_ode::bdf::bdf_interp;
/// let mut out = [0.0];
/// bdf_interp(0.0, 1, &[2.0, 0.5], &mut out).unwrap();
/// assert_eq!(out[0], 2.0);
/// ```
///
/// # See also
/// [`bdf_observe`].
///
/// # References
///
/// - Method: `docs/methods/bdf.md#bdf_interp`.
/// - Defined or derived in the method section; no outside source.
pub fn bdf_interp<T: Float>(s: T, order: usize, d: &[T], out: &mut [T]) -> Result<(), Error<T>> {
    check_finite("s", s)?;
    if order == 0 || order > MAX_ORDER {
        return Err(invalid("order", "must be 1 to 5"));
    }
    let n = out.len();
    if n == 0 {
        return Err(invalid("out", "must hold at least one value"));
    }
    check_len("d", d, n.saturating_mul(order + 1))?;
    out.fill(T::ZERO);
    let mut w = T::ONE;
    for (j, row) in d.chunks_exact(n).take(order + 1).enumerate() {
        if j > 0 {
            w = w * (s + from_usize::<T>(j - 1)) / from_usize::<T>(j);
        }
        for (o, v) in out.iter_mut().zip(row) {
            *o = *o + w * *v;
        }
    }
    Ok(())
}

/// Work memory split into the named parts.
struct Ws<'a, T> {
    d: &'a mut [T],
    tmp: &'a mut [T],
    yp: &'a mut [T],
    dc: &'a mut [T],
    psi: &'a mut [T],
    fv: &'a mut [T],
    dl: &'a mut [T],
    er: &'a mut [T],
    yn: &'a mut [T],
    jm: &'a mut [T],
    lu: &'a mut [T],
    pr: &'a mut [usize],
}

impl<'a, T> Ws<'a, T> {
    fn new(n: usize, jl: usize, work: &'a mut [T], piv: &'a mut [usize]) -> Self {
        let (d, work) = work.split_at_mut(ROWS * n);
        let (tmp, work) = work.split_at_mut(ROWS * n);
        let (yp, work) = work.split_at_mut(n);
        let (dc, work) = work.split_at_mut(n);
        let (psi, work) = work.split_at_mut(n);
        let (fv, work) = work.split_at_mut(n);
        let (dl, work) = work.split_at_mut(n);
        let (er, work) = work.split_at_mut(n);
        let (yn, work) = work.split_at_mut(n);
        let (jm, work) = work.split_at_mut(jl);
        let (lu, _) = work.split_at_mut(jl);
        let (pr, _) = piv.split_at_mut(n);
        Self {
            d,
            tmp,
            yp,
            dc,
            psi,
            fv,
            dl,
            er,
            yn,
            jm,
            lu,
            pr,
        }
    }
}

/// Fixed inputs of a run.
#[derive(Clone, Copy)]
struct Cx<T> {
    shape: Shape,
    n: usize,
    atol: T,
    rtol: T,
}

/// Builds and factors `I - c J` from the stored Jacobian.
fn factor<T: Float>(ws: &mut Ws<'_, T>, cx: &Cx<T>, c: T) -> Result<(), Error<T>> {
    for (a, b) in ws.lu.iter_mut().zip(ws.jm.iter()) {
        *a = -c * *b;
    }
    for j in 0..cx.n {
        if let Some(v) = ws.lu.get_mut(cx.shape.diag(cx.n, j)) {
            *v = *v + T::ONE;
        }
    }
    match cx.shape {
        Shape::Dense => lu_factor(ws.lu, cx.n, ws.pr),
        Shape::Band(kl, ku) => band_lu_factor(ws.lu, cx.n, kl, ku, ws.pr),
    }
}

/// Solves with the factors, in place in `dl`.
fn solve_dl<T: Float>(ws: &mut Ws<'_, T>, cx: &Cx<T>) -> Result<(), Error<T>> {
    match cx.shape {
        Shape::Dense => lu_solve(ws.lu, cx.n, ws.pr, ws.dl),
        Shape::Band(kl, ku) => band_lu_solve(ws.lu, cx.n, kl, ku, ws.pr, ws.dl),
    }
}

/// Re-evaluates the polynomial of the differences for a new step `rho` times the old one.
///
/// New row `i` is `sum_m (-1)^m C(i, m) p(t_n - m rho h)` and
/// `p(t_n - m rho h) = sum_j (-1)^j C(rho m, j) nabla^j y_n`. Rows `0` to `order + 1` change.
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

/// The predictor `yp = sum_j nabla^j y_n` and `psi = sum_i gamma_i nabla^i y_n`.
fn predict<T: Float>(ws: &mut Ws<'_, T>, n: usize, order: usize) {
    for p in 0..n {
        let (mut y, mut s) = (T::ZERO, T::ZERO);
        for j in 0..=order {
            let v = ws.d.get(j * n + p).copied().unwrap_or(T::ZERO);
            y = y + v;
            s = s + gamma::<T>(j) * v;
        }
        if let (Some(a), Some(b)) = (ws.yp.get_mut(p), ws.psi.get_mut(p)) {
            *a = y;
            *b = s;
        }
    }
}

/// Simplified Newton iteration for the correction `dc` (`y_{n+1} = yp + dc`). Gives the number of
/// iterations, or `None` when it does not converge.
fn newton<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    ws: &mut Ws<'_, T>,
    cx: &Cx<T>,
    time: (T, T),
    order: usize,
    stats: &mut Stats,
) -> Option<u32> {
    let (tn, hs) = time;
    let gk = gamma::<T>(order);
    ws.dc.fill(T::ZERO);
    let mut prev: Option<T> = None;
    let tol = T::from_f64(NEWTON_TOL);
    for it in 1..=NEWTON_MAX {
        for ((e, a), b) in ws.er.iter_mut().zip(ws.yp.iter()).zip(ws.dc.iter()) {
            *e = *a + *b;
        }
        f(tn, ws.er, ws.fv);
        stats.evaluations = stats.evaluations.saturating_add(1);
        if !ws.fv.iter().all(|v| v.is_finite()) {
            return None;
        }
        for (((l, c), p), v) in ws
            .dl
            .iter_mut()
            .zip(ws.dc.iter())
            .zip(ws.psi.iter())
            .zip(ws.fv.iter())
        {
            *l = -(*c + (*p - hs * *v) / gk);
        }
        solve_dl(ws, cx).ok()?;
        for (c, l) in ws.dc.iter_mut().zip(ws.dl.iter()) {
            *c = *c + *l;
        }
        let norm = error_norm(ws.dl, ws.yp, ws.yp, cx.atol, cx.rtol);
        if !norm.is_finite() {
            return None;
        }
        let done = match prev {
            None => norm == T::ZERO || norm <= tol * T::from_f64(1e-3),
            Some(p) => {
                let rate = norm / p;
                if rate >= T::from_f64(0.95) {
                    return None;
                }
                rate / (T::ONE - rate) * norm <= tol
            }
        };
        if done {
            return Some(it);
        }
        prev = Some(norm);
    }
    None
}

/// The checks of the arguments, in order.
fn validate<T: Float>(
    span: (T, T),
    y: &[T],
    options: &Options<T>,
    shape: Shape,
    lens: (usize, usize),
    need: usize,
) -> Result<(), Error<T>> {
    check_finite("t0", span.0)?;
    check_finite("t1", span.1)?;
    check_state(y)?;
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

/// Observer that does nothing.
fn silent<T>(_: T, _: T, _: usize, _: &[T]) {}

/// Run settings besides the span and state.
struct Run<'a, T> {
    options: &'a Options<T>,
    shape: Shape,
    jac_calls: u32,
}

/// The controller state of a run.
struct Ctl<T> {
    t: T,
    h: T,
    order: usize,
    equal: usize,
    fresh: bool,
    lu_c: Option<T>,
}

/// The closures of a run and its fixed inputs.
struct Env<'a, F, J, O, T> {
    f: F,
    jac: &'a mut J,
    obs: &'a mut O,
    cx: Cx<T>,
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
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(&mut F, T, &[T], &[T], &mut [T]) -> Result<(), Error<T>>,
    O: FnMut(T, T, usize, &[T]),
{
    /// Renews the Jacobian at the present point `(t, y_n)`.
    fn renew(
        &mut self,
        ws: &mut Ws<'_, T>,
        st: &mut Ctl<T>,
        stats: &mut Stats,
    ) -> Result<(), Error<T>> {
        let n = self.cx.n;
        (self.f)(st.t, y_view(ws.d, n), ws.fv);
        (self.jac)(&mut self.f, st.t, y_view(ws.d, n), ws.fv, ws.jm)?;
        stats.jacobians += 1;
        stats.evaluations = stats.evaluations.saturating_add(self.jac_calls + 1);
        st.fresh = true;
        st.lu_c = None;
        Ok(())
    }

    /// Newton failed: renew an old Jacobian, or halve the step.
    fn newton_failed(
        &mut self,
        ws: &mut Ws<'_, T>,
        st: &mut Ctl<T>,
        stats: &mut Stats,
    ) -> Result<(), Error<T>> {
        stats.rejected += 1;
        if st.fresh {
            st.h = st.h * T::HALF;
            rescale(ws, self.cx.n, st.order, T::HALF);
            st.equal = 0;
            st.lu_c = None;
            Ok(())
        } else {
            self.renew(ws, st, stats)
        }
    }

    /// The error test failed: shrink the step.
    fn rejected(
        &mut self,
        ws: &mut Ws<'_, T>,
        st: &mut Ctl<T>,
        stats: &mut Stats,
        en: T,
    ) -> Result<(), Error<T>> {
        stats.rejected += 1;
        let q = from_usize::<T>(st.order + 1);
        let fac = if en.is_finite() {
            T::from_f64(0.2).max(T::from_f64(0.9) * en.powf(-T::ONE / q))
        } else {
            T::from_f64(0.2)
        };
        let fac = fac.min(T::from_f64(0.9));
        st.h = st.h * fac;
        rescale(ws, self.cx.n, st.order, fac);
        st.equal = 0;
        if st.fresh {
            Ok(())
        } else {
            self.renew(ws, st, stats)
        }
    }

    /// Factors when the step moved away from the factored one, then runs Newton.
    fn correct(&mut self, ws: &mut Ws<'_, T>, st: &mut Ctl<T>, stats: &mut Stats, tn: T) -> bool {
        predict(ws, self.cx.n, st.order);
        let c = st.h / gamma::<T>(st.order);
        let moved = st
            .lu_c
            .is_none_or(|lc| (c / lc - T::ONE).abs() > T::from_f64(0.25));
        if moved {
            st.lu_c = Some(c);
            if factor(ws, &self.cx, c).is_err() {
                return false;
            }
        }
        newton(&mut self.f, ws, &self.cx, (tn, st.h), st.order, stats).is_some()
    }

    /// One attempt of a step from `t` towards `t1`.
    fn attempt(
        &mut self,
        ws: &mut Ws<'_, T>,
        st: &mut Ctl<T>,
        stats: &mut Stats,
        t1: T,
    ) -> Result<Attempt, Error<T>> {
        let n = self.cx.n;
        if stats.steps >= self.options.max_steps {
            return Err(Error::TooManySteps { t: st.t });
        }
        if st.h.abs() <= T::from_f64(16.0) * T::EPSILON * st.t.abs() {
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
        if !self.correct(ws, st, stats, tn) {
            self.newton_failed(ws, st, stats)?;
            return Ok(Attempt::Next);
        }
        let k = st.order;
        let inv = T::ONE / (from_usize::<T>(k + 1) * gamma::<T>(k));
        for ((e, c), (a, b)) in ws
            .er
            .iter_mut()
            .zip(ws.dc.iter())
            .zip(ws.yn.iter_mut().zip(ws.yp.iter()))
        {
            *e = *c * inv;
            *a = *b + *c;
        }
        let en = error_norm(ws.er, y_view(ws.d, n), ws.yn, self.cx.atol, self.cx.rtol);
        if !(en <= T::ONE && ws.yn.iter().all(|v| v.is_finite())) {
            self.rejected(ws, st, stats, en)?;
            return Ok(Attempt::Next);
        }
        stats.accepted += 1;
        update_diffs(ws, n, k);
        (self.obs)(st.t, tn, k, ws.d.get(..(k + 1) * n).unwrap_or(&[]));
        st.t = tn;
        st.equal += 1;
        st.fresh = false;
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

/// The scaled error norm of order `q` from the difference row `row`.
fn row_error<T: Float>(ws: &mut Ws<'_, T>, cx: &Cx<T>, row: usize, q: usize) -> T {
    let sc = T::ONE / (from_usize::<T>(q + 1) * gamma::<T>(q));
    for (e, v) in ws
        .er
        .iter_mut()
        .zip(ws.d.chunks_exact(cx.n).nth(row).unwrap_or(&[]))
    {
        *e = *v * sc;
    }
    error_norm(ws.er, ws.yn, ws.yn, cx.atol, cx.rtol)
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
fn select_order<T: Float>(ws: &mut Ws<'_, T>, cx: &Cx<T>, k: usize, en: T) -> (usize, T) {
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

/// The adaptive loop shared by the public solvers.
fn drive<T, F, J, O>(
    mut f: F,
    jac: &mut J,
    obs: &mut O,
    run: &Run<'_, T>,
    span: (T, T),
    work: (&mut [T], &mut [usize]),
    y: &mut [T],
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(&mut F, T, &[T], &[T], &mut [T]) -> Result<(), Error<T>>,
    O: FnMut(T, T, usize, &[T]),
{
    let (t0, t1) = span;
    let (wk, pv) = work;
    let options = run.options;
    let n = y.len();
    let jl = run.shape.len(n);
    let need = jl.saturating_mul(2).saturating_add(n.saturating_mul(23));
    validate(span, y, options, run.shape, (wk.len(), pv.len()), need)?;
    let mut stats = Stats::default();
    if t1 == t0 {
        return Ok(stats);
    }
    let mut ws = Ws::new(n, jl, wk, pv);
    f(t0, y, ws.fv);
    stats.evaluations = 1;
    if !ws.fv.iter().all(|v| v.is_finite()) {
        return Err(Error::NonFiniteValue { t: t0 });
    }
    let h0 = if options.first_step > T::ZERO {
        options.first_step
    } else {
        stats.evaluations += 1;
        initial_step(&mut f, t0, t1, y, ws.fv, 1, options, ws.tmp)?
    }
    .min(options.max_step);
    let h = if t1 > t0 { h0 } else { -h0 };
    ws.d.fill(T::ZERO);
    ws.d.get_mut(..n).unwrap_or(&mut []).copy_from_slice(y);
    for (a, c) in ws.d.iter_mut().skip(n).zip(ws.fv.iter()) {
        *a = h * *c;
    }
    jac(&mut f, t0, y, ws.fv, ws.jm)?;
    stats.jacobians += 1;
    stats.evaluations = stats.evaluations.saturating_add(run.jac_calls);
    let mut st = Ctl {
        t: t0,
        h,
        order: 1,
        equal: 0,
        fresh: true,
        lu_c: None,
    };
    let cx = Cx {
        shape: run.shape,
        n,
        atol: options.atol,
        rtol: options.rtol,
    };
    let mut env = Env {
        f,
        jac,
        obs,
        cx,
        jac_calls: run.jac_calls,
        options,
    };
    while matches!(
        env.attempt(&mut ws, &mut st, &mut stats, t1)?,
        Attempt::Next
    ) {}
    y.copy_from_slice(y_view(ws.d, n));
    Ok(stats)
}

/// The state `y_n` held as the row 0 of the differences.
fn y_view<T>(d: &[T], n: usize) -> &[T] {
    d.get(..n).unwrap_or(&[])
}

/// Runs the controller with a Jacobian from the caller.
fn run_jac<
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(T, &[T], &mut [T]),
    O: FnMut(T, T, usize, &[T]),
>(
    f: F,
    mut jac: J,
    obs: &mut O,
    shape: Shape,
    span: (T, T),
    y: &mut [T],
    options: &Options<T>,
    mem: (&mut [T], &mut [usize]),
) -> Result<Stats, Error<T>> {
    let run = Run {
        options,
        shape,
        jac_calls: 0,
    };
    let mut wrap = |_: &mut F, t: T, y: &[T], _: &[T], j: &mut [T]| {
        jac(t, y, j);
        Ok(())
    };
    drive(f, &mut wrap, obs, &run, span, mem, y)
}

/// Follows a stiff system with BDF of variable order 1 to 5. You give the Jacobian.
///
/// Integrates `y' = f(t, y)` from `t0` to `t1` with variable step and order, a simplified Newton
/// iteration, the error estimates of the orders `k - 1`, `k` and `k + 1` and the step factor
/// `0.9 err^(-1/(q+1))` of the best order `q`. `jac(t, y, j)` writes `df/dy` row-major (`n * n`).
/// The Jacobian and the LU factors are reused while the step changes by less than 25 percent and
/// Newton converges; a Newton failure with an old Jacobian renews it, with a new one halves the
/// step. The order changes only after `k + 1` steps of equal size. `y` becomes the state at `t1`.
/// Work needs [`bdf_work_len`] values, pivots `n`. Time and `y` are in the units of the caller.
///
/// # Usage
/// Use it for stiff problems with a Jacobian. `Options` sets `rtol`, `atol`, `first_step`,
/// `max_step` and `max_steps`. Without a Jacobian use [`bdf_fd`], for a banded Jacobian
/// [`bdf_band`], for dense output [`bdf_observe`]. Choose BDF for large systems with a cheap
/// Jacobian and moderate accuracy (`rtol` of `1e-3` to `1e-6`): one implicit solve of order `n` per
/// step and one function call per Newton iteration. Choose `radau5` for small or medium systems,
/// high accuracy or oscillating stiff modes (A-stable, order 5, three stages). Choose
/// `rosenbrock23` when the Jacobian is cheap and low accuracy is enough: it needs no Newton iteration.
///
/// # Errors
/// Checks finite `t0`, `t1`, nonempty finite `y`, options, work and pivots in order. Then
/// [`Error::NonFiniteValue`] (nonfinite `f0`), [`Error::TooManySteps`] and
/// [`Error::StepSizeTooSmall`] (below `16 EPSILON |t|`).
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, bdf::bdf};
/// let mut y = [1.0_f64];
/// let mut work = [0.0; 25];
/// let stats = bdf(|_, y, dy| dy[0] = -y[0], |_, _, j| j[0] = -1.0, 0.0, 1.0, &mut y,
///     &Options::default(), &mut work, &mut [0; 1]).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-2 && stats.accepted > 0);
/// ```
///
/// # See also
/// [`bdf_fd`], [`bdf_band`], [`bdf_observe`], [`bdf_work_len`].
///
/// # References
///
/// - Method: `docs/methods/bdf.md#bdf`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn bdf<T: Float, F: FnMut(T, &[T], &mut [T]), J: FnMut(T, &[T], &mut [T])>(
    f: F,
    jac: J,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    bdf_observe(f, jac, &mut silent::<T>, (t0, t1), y, options, work, pivots)
}

/// Like [`bdf`], and calls `obs(t0, t1, order, d)` for each accepted step.
///
/// `d` holds the `order + 1` rows (`n` values each) of the backward differences at `t1`; pass
/// `s = (t - t1) / (t1 - t0)` with `order` and `d` to [`bdf_interp`] for dense output.
///
/// # Usage
/// Use it to sample the solution at chosen times.
///
/// # Errors
/// The errors of [`bdf`].
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, bdf::bdf_observe};
/// let mut y = [1.0_f64];
/// let mut steps = 0;
/// bdf_observe(|_, y, dy| dy[0] = -y[0], |_, _, j| j[0] = -1.0, &mut |_, _, _, _| steps += 1,
///     (0.0, 1.0), &mut y, &Options::default(), &mut [0.0; 25], &mut [0; 1]).unwrap();
/// assert!(steps > 0);
/// ```
///
/// # See also
/// [`bdf`], [`bdf_interp`].
///
/// # References
///
/// - Method: `docs/methods/bdf.md#bdf_observe`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn bdf_observe<
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(T, &[T], &mut [T]),
    O: FnMut(T, T, usize, &[T]),
>(
    f: F,
    jac: J,
    obs: &mut O,
    span: (T, T),
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    run_jac(f, jac, obs, Shape::Dense, span, y, options, (work, pivots))
}

/// Like [`bdf`] but estimates the Jacobian by forward differences ([`fd_jacobian`]).
///
/// Work needs [`bdf_fd_work_len`] values, pivots `n`. Each estimate costs `n + 1` calls of `f`.
///
/// # Usage
/// Use it when you have no Jacobian.
///
/// # Errors
/// The errors of [`bdf`].
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, bdf::bdf_fd};
/// let mut y = [1.0_f64];
/// bdf_fd(|_, y, dy| dy[0] = -y[0], 0.0, 1.0, &mut y, &Options::default(),
///     &mut [0.0; 28], &mut [0; 1]).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-2);
/// ```
///
/// # See also
/// [`bdf`], [`bdf_fd_work_len`].
///
/// # References
///
/// - Method: `docs/methods/bdf.md#bdf_fd`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn bdf_fd<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    let n = y.len();
    let keep = bdf_work_len(n);
    if work.len() < bdf_fd_work_len(n) {
        validate(
            (t0, t1),
            y,
            options,
            Shape::Dense,
            (work.len(), pivots.len()),
            bdf_fd_work_len(n),
        )?;
    }
    let (base, fd) = work.split_at_mut(keep);
    let (jt, fdw) = fd.split_at_mut(n);
    let mut wrap =
        |f: &mut F, t: T, y: &[T], f0: &[T], j: &mut [T]| fd_jacobian(f, t, y, f0, j, jt, fdw);
    let run = Run {
        options,
        shape: Shape::Dense,
        jac_calls: u32::try_from(n).map_or(u32::MAX, |v| v.saturating_add(1)),
    };
    drive(
        f,
        &mut wrap,
        &mut silent::<T>,
        &run,
        (t0, t1),
        (base, pivots),
        y,
    )
}

/// Like [`bdf`] for a banded Jacobian with `band = (kl, ku)` lower and upper diagonals.
///
/// `jac(t, y, ab)` writes the Jacobian in the band layout of [`band_lu_factor`]: `df_i/dy_j` is at
/// `ab[(kl + ku + i - j) + j (2 kl + ku + 1)]`. The Newton matrix is factored by
/// [`band_lu_factor`]. Work needs [`bdf_band_work_len`] values, pivots `n`. `kl` and `ku` are below
/// `n`.
///
/// # Usage
/// Use it for systems from a discretised line, where each equation sees only its neighbours.
///
/// # Errors
/// The errors of [`bdf`], with `kl` and `ku` checked after the options and before the work.
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, bdf::bdf_band};
/// let mut y = [1.0_f64, 2.0];
/// // y0' = -y0, y1' = -2 y1: diagonal Jacobian, kl = ku = 0.
/// bdf_band(|_, y, dy| { dy[0] = -y[0]; dy[1] = -2.0 * y[1]; },
///     |_, _, ab| { ab[0] = -1.0; ab[1] = -2.0; }, (0, 0), (0.0, 1.0), &mut y,
///     &Options::default(), &mut [0.0; 50], &mut [0; 2]).unwrap();
/// assert!((y[1] - 2.0 * libm::exp(-2.0)).abs() < 2e-2);
/// ```
///
/// # See also
/// [`bdf`], [`bdf_band_work_len`].
///
/// # References
///
/// - Method: `docs/methods/bdf.md#bdf_band`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn bdf_band<T: Float, F: FnMut(T, &[T], &mut [T]), J: FnMut(T, &[T], &mut [T])>(
    f: F,
    jac: J,
    band: (usize, usize),
    span: (T, T),
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    let shape = Shape::Band(band.0, band.1);
    run_jac(
        f,
        jac,
        &mut silent::<T>,
        shape,
        span,
        y,
        options,
        (work, pivots),
    )
}

/// Takes `steps` steps of a fixed size `h` and a fixed order, for tests of the order.
///
/// `plan = (order, steps)` and `time = (t0, h)`.
///
/// `hist` holds the `order + 1` states at `t0, t0 + h, ...` (oldest first, `n` values each, the
/// exact values or good starting values). The solution at `t0 + (order + steps) h` goes to `y`.
/// Each step solves the corrector to rounding (at most 20 Newton iterations, a new Jacobian for each
/// iteration of the step). Work needs [`bdf_work_len`] values, pivots `n`. `h` is in the units of the
/// caller.
///
/// # Usage
/// Use it to check the order of the method on a problem with a known solution: the global error
/// falls as `h^order`.
///
/// # Errors
/// Nonfinite `t0` or `h` (names `"t0"`, `"h"`), `h` equal to 0 (`"h"`), `order` outside 1 to 5
/// (`"order"`), a short `hist` (`"hist"`), an `y` that is empty or not finite (`"y"`), short work
/// or pivots; [`Error::TooManySteps`] when Newton does not converge.
///
/// # Examples
/// ```
/// use ricemath_ode::bdf::bdf_fixed;
/// let mut y = [0.0_f64];
/// let hist = [1.0, libm::exp(-0.1)];
/// bdf_fixed((1, 9), |_, y, dy| dy[0] = -y[0], |_, _, j| j[0] = -1.0, (0.0, 0.1), &hist, &mut y,
///     &mut [0.0; 25], &mut [0; 1]).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 3e-2);
/// ```
///
/// # See also
/// [`bdf`].
///
/// # References
///
/// - Method: `docs/methods/bdf.md#bdf_fixed`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn bdf_fixed<T: Float, F: FnMut(T, &[T], &mut [T]), J: FnMut(T, &[T], &mut [T])>(
    plan: (usize, u32),
    mut f: F,
    mut jac: J,
    time: (T, T),
    hist: &[T],
    y: &mut [T],
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<(), Error<T>> {
    let ((order, steps), (t0, h)) = (plan, time);
    check_finite("t0", t0)?;
    check_finite("h", h)?;
    if h == T::ZERO {
        return Err(invalid("h", "must not be 0"));
    }
    if order == 0 || order > MAX_ORDER {
        return Err(invalid("order", "must be 1 to 5"));
    }
    check_state(y)?;
    let n = y.len();
    check_len("hist", hist, n.saturating_mul(order + 1))?;
    check_len("work", work, bdf_work_len(n))?;
    check_len("pivots", pivots, n)?;
    let mut ws = Ws::new(n, n * n, work, pivots);
    let cx = Cx {
        shape: Shape::Dense,
        n,
        atol: T::ONE,
        rtol: T::ZERO,
    };
    // Differences at the newest state: row j = nabla^j y_n, by repeated differencing of the history.
    ws.d.fill(T::ZERO);
    if let (Some(t), Some(h)) = (
        ws.tmp.get_mut(..(order + 1) * n),
        hist.get(..(order + 1) * n),
    ) {
        t.copy_from_slice(h);
    }
    for j in 0..=order {
        let (lo, hi) = (
            ws.tmp.get((order - j) * n..),
            ws.d.get_mut(j * n..(j + 1) * n),
        );
        if let (Some(lo), Some(hi)) = (lo, hi) {
            hi.copy_from_slice(lo.get(..n).unwrap_or(&[]));
        }
        for k in 0..order * n {
            let (a, b) = (ws.tmp.get(k), ws.tmp.get(k + n));
            if let (Some(&a), Some(&b)) = (a, b) {
                if let Some(dst) = ws.tmp.get_mut(k) {
                    *dst = b - a;
                }
            }
        }
    }
    let tol = T::from_f64(16.0) * T::EPSILON;
    let mut t = t0 + h * from_usize::<T>(order);
    for _ in 0..steps {
        let tn = t + h;
        predict(&mut ws, n, order);
        if newton_fixed(&mut f, &mut jac, &mut ws, &cx, (tn, h), order, tol).is_none() {
            return Err(Error::TooManySteps { t });
        }
        for p in 0..n {
            let dk = ws.dc.get(p).copied().unwrap_or(T::ZERO);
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
        t = tn;
    }
    y.copy_from_slice(y_view(ws.d, n));
    Ok(())
}

/// Newton for [`bdf_fixed`]: the Jacobian is renewed at each iteration, so convergence is
/// quadratic and the corrector is solved to rounding.
fn newton_fixed<T: Float, F: FnMut(T, &[T], &mut [T]), J: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    jac: &mut J,
    ws: &mut Ws<'_, T>,
    cx: &Cx<T>,
    time: (T, T),
    order: usize,
    tol: T,
) -> Option<u32> {
    let (tn, h) = time;
    let gk = gamma::<T>(order);
    ws.dc.fill(T::ZERO);
    for it in 1..=20 {
        for ((e, a), b) in ws.er.iter_mut().zip(ws.yp.iter()).zip(ws.dc.iter()) {
            *e = *a + *b;
        }
        f(tn, ws.er, ws.fv);
        jac(tn, ws.er, ws.jm);
        factor(ws, cx, h / gk).ok()?;
        for (((l, c), p), v) in ws
            .dl
            .iter_mut()
            .zip(ws.dc.iter())
            .zip(ws.psi.iter())
            .zip(ws.fv.iter())
        {
            *l = -(*c + (*p - h * *v) / gk);
        }
        solve_dl(ws, cx).ok()?;
        let mut size = T::ZERO;
        for ((c, l), yv) in ws.dc.iter_mut().zip(ws.dl.iter()).zip(ws.yp.iter()) {
            *c = *c + *l;
            size = size.max(l.abs() / yv.abs().max(T::ONE));
        }
        if size <= tol {
            return Some(it);
        }
    }
    None
}

#[rustfmt::skip]
#[path = "generated/bdf.rs"]
mod forms;
pub use forms::*;
