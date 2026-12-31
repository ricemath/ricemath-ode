//! Radau IIA of order 5 (3 stages) for stiff problems `M y' = f(t, y)`.
//!
//! The stages solve the collocation equations `M Z = h (A (x) I) F(Z)` by a simplified Newton
//! iteration. The matrix `B = A^-1` is split by a real similarity into one real block and one
//! 2 by 2 block, so each iteration makes one real `n * n` solve and one solve of order `2 n` for the
//! complex pair (stored as a real matrix). The Jacobian is reused while Newton converges fast.
//! A singular `M` gives equations of index 1. Formulas: `spec/radau5.yaml`.

use crate::control::initial_step;
use crate::error::{Error, check_finite, check_len, check_state};
use crate::float::Float;
use crate::linalg::{lu_factor, lu_solve};
use crate::options::Options;
use crate::outcome::Stats;
use crate::radau5_coef::{Coef, apply3};
use crate::rosenbrock23::fd_jacobian;

/// Tells you how many values `work` must hold for the Radau IIA solvers with a given Jacobian.
///
/// Work length `6 n^2 + 16 n`, saturating on overflow; pivots need `3 n` values.
///
/// # Usage
/// Allocate this many values for [`radau5`] with st dimension `n`.
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::radau5::radau5_work_len;
/// assert_eq!(radau5_work_len(2), 56);
/// ```
///
/// # How it fits
/// [`radau5_fd_work_len`] adds the scratch of the finite-difference Jacobian.
///
/// # See also
/// [`radau5`], [`radau5_fd_work_len`].
///
/// # References
///
/// - Method: `docs/methods/radau5.md#radau5_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn radau5_work_len(n: usize) -> usize {
    n.saturating_mul(n)
        .saturating_mul(6)
        .saturating_add(n.saturating_mul(16))
}

/// Tells you how many values `work` must hold for the Radau IIA solvers without a Jacobian.
///
/// Work length `radau5_work_len(n) + 3 n`, saturating on overflow.
///
/// # Usage
/// Allocate this many values for [`radau5_fd`] and [`radau5_mass_fd`].
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::radau5::radau5_fd_work_len;
/// assert_eq!(radau5_fd_work_len(2), 62);
/// ```
///
/// # How it fits
/// Counterpart of [`radau5_work_len`].
///
/// # See also
/// [`radau5_fd`], [`radau5_work_len`].
///
/// # References
///
/// - Method: `docs/methods/radau5.md#radau5_fd_work_len`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub const fn radau5_fd_work_len(n: usize) -> usize {
    radau5_work_len(n).saturating_add(n.saturating_mul(3))
}

/// Gives the nodes `c` and the matrix `A` of Radau IIA with 3 stages, derived from the definition.
///
/// Nodes `(4 - sqrt 6) / 10`, `(4 + sqrt 6) / 10`, 1 (zeros of the right Radau polynomial);
/// `A[i][j]` is the integral of the Lagrange basis `L_j` from 0 to `c[i]`. The last row of `A`
/// is the weight vector (the method is stiffly accurate).
///
/// # Usage
/// Use it to check the method or to build your own stage code. Values are unit-free.
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_ode::radau5::radau5_tableau;
/// let (c, a) = radau5_tableau::<f64>();
/// assert_eq!(c[2], 1.0);
/// let sum: f64 = a[2].iter().sum();
/// assert!((sum - 1.0).abs() < 1e-14);
/// ```
///
/// # How it fits
/// The solvers derive the same values internally.
///
/// # See also
/// [`radau5`].
///
/// # References
///
/// - Method: `docs/methods/radau5.md#radau5_tableau`.
/// - Defined or derived in the method section; no outside source.
#[must_use]
pub fn radau5_tableau<T: Float>() -> ([T; 3], [[T; 3]; 3]) {
    let k = Coef::<T>::new();
    (k.c, k.a)
}

/// Evaluates the dense output (the collocation polynomial) of one accepted step.
///
/// With `theta = (t - t0) / h`, `out = y0 + sum_j L_j(theta) z_j`, where `z` holds the three stage
/// increments (`3 n` values, stage after stage) and `L_j` is the Lagrange basis on the nodes
/// `0, c1, c2, c3`. The error is of order 3 inside the step.
///
/// # Usage
/// Call it from the observer of [`radau5_observe`] with the `y0` and `z` it gives. `theta` is
/// unit-free, normally in `[0, 1]`.
///
/// # Errors
/// Nonfinite `theta`, empty or nonfinite `y0`, short `z` (`3 n`) or short `out` return invalid
/// input errors in that order.
///
/// # Examples
/// ```
/// use ricemath_ode::radau5::radau5_interp;
/// let mut out = [0.0];
/// radau5_interp(0.0, &[2.0], &[0.0; 3], &mut out).unwrap();
/// assert_eq!(out[0], 2.0);
/// ```
///
/// # How it fits
/// The observer of [`radau5_observe`] gives `y0` and `z`.
///
/// # See also
/// [`radau5_observe`].
///
/// # References
///
/// - Method: `docs/methods/radau5.md#radau5_interp`.
/// - Defined or derived in the method section; no outside source.
pub fn radau5_interp<T: Float>(theta: T, y0: &[T], z: &[T], out: &mut [T]) -> Result<(), Error<T>> {
    check_finite("theta", theta)?;
    check_state(y0)?;
    let n = y0.len();
    check_len("z", z, n.saturating_mul(3))?;
    check_len("out", out, n)?;
    let w = Coef::<T>::new().basis(theta);
    for (p, (o, y)) in out.iter_mut().zip(y0).enumerate() {
        *o = *y + dot3(w, get3(z, n, p));
    }
    Ok(())
}

fn dot3<T: Float>(a: [T; 3], b: [T; 3]) -> T {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn get3<T: Float>(s: &[T], n: usize, p: usize) -> [T; 3] {
    let at = |k: usize| s.get(k * n + p).copied().unwrap_or(T::ZERO);
    [at(0), at(1), at(2)]
}

fn put3<T: Float>(s: &mut [T], n: usize, p: usize, v: [T; 3]) {
    for (k, x) in v.iter().enumerate() {
        if let Some(d) = s.get_mut(k * n + p) {
            *d = *x;
        }
    }
}

fn at<T: Float>(m: &[T], n: usize, i: usize, j: usize) -> T {
    m.get(i * n + j).copied().unwrap_or(T::ZERO)
}

/// Work memory split into the named parts.
struct Ws<'a, T> {
    z: &'a mut [T],
    r: &'a mut [T],
    fs: &'a mut [T],
    tmp: &'a mut [T],
    f0: &'a mut [T],
    e: &'a mut [T],
    y1: &'a mut [T],
    ys: &'a mut [T],
    jm: &'a mut [T],
    er: &'a mut [T],
    ec: &'a mut [T],
    pr: &'a mut [usize],
    pc: &'a mut [usize],
}

impl<'a, T> Ws<'a, T> {
    fn new(n: usize, work: &'a mut [T], piv: &'a mut [usize]) -> Self {
        let (z, work) = work.split_at_mut(3 * n);
        let (r, work) = work.split_at_mut(3 * n);
        let (fs, work) = work.split_at_mut(3 * n);
        let (tmp, work) = work.split_at_mut(3 * n);
        let (f0, work) = work.split_at_mut(n);
        let (e, work) = work.split_at_mut(n);
        let (y1, work) = work.split_at_mut(n);
        let (ys, work) = work.split_at_mut(n);
        let (jm, work) = work.split_at_mut(n * n);
        let (er, work) = work.split_at_mut(n * n);
        let (ec, _) = work.split_at_mut(4 * n * n);
        let (pr, piv) = piv.split_at_mut(n);
        let (pc, _) = piv.split_at_mut(2 * n);
        Self {
            z,
            r,
            fs,
            tmp,
            f0,
            e,
            y1,
            ys,
            jm,
            er,
            ec,
            pr,
            pc,
        }
    }
}

/// Fixed inputs of a run.
struct Cx<'a, T> {
    coef: Coef<T>,
    mass: Option<&'a [T]>,
    n: usize,
    atol: T,
    rtol: T,
}

impl<'a, T: Float> Cx<'a, T> {
    fn new(cfg: &Cfg<'a, T>, n: usize) -> Self {
        Self {
            coef: Coef::new(),
            mass: cfg.mass,
            n,
            atol: cfg.options.atol,
            rtol: cfg.options.rtol,
        }
    }
}

/// `out = M x`.
fn apply_m<T: Float>(m: Option<&[T]>, n: usize, x: &[T], out: &mut [T]) {
    match m {
        None => out.copy_from_slice(x),
        Some(m) => {
            for (row, o) in m.chunks_exact(n).zip(out.iter_mut()) {
                *o = row.iter().zip(x).fold(T::ZERO, |acc, (a, b)| acc + *a * *b);
            }
        }
    }
}

/// The mass entry `M[i][j]`; the identity when there is no mass matrix.
fn mass_at<T: Float>(m: Option<&[T]>, n: usize, i: usize, j: usize) -> T {
    match m {
        None => {
            if i == j {
                T::ONE
            } else {
                T::ZERO
            }
        }
        Some(m) => at(m, n, i, j),
    }
}

/// Builds and factors `(gamma / h) M - J` and the embedded matrix of the pair.
fn factor<T: Float>(ws: &mut Ws<'_, T>, cx: &Cx<'_, T>, h: T) -> Result<(), Error<T>> {
    let n = cx.n;
    let g = cx.coef.gamma / h;
    for (i, row) in ws.er.chunks_exact_mut(n).enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = g * mass_at(cx.mass, n, i, j) - at(ws.jm, n, i, j);
        }
    }
    lu_factor(ws.er, n, ws.pr)?;
    let cb = cx.coef.cb;
    for (i, row) in ws.ec.chunks_exact_mut(2 * n).enumerate() {
        let (bi, ii) = (usize::from(i >= n), i % n);
        for (j, v) in row.iter_mut().enumerate() {
            let (bj, jj) = (usize::from(j >= n), j % n);
            let cij = cb
                .get(bi)
                .and_then(|r| r.get(bj))
                .copied()
                .unwrap_or(T::ZERO);
            let jac = if bi == bj {
                at(ws.jm, n, ii, jj)
            } else {
                T::ZERO
            };
            *v = cij / h * mass_at(cx.mass, n, ii, jj) - jac;
        }
    }
    lu_factor(ws.ec, 2 * n, ws.pc)
}

/// `F_i = f(t + c_i h, y + z_i)` for the three stages.
fn stage_f<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    ws: &mut Ws<'_, T>,
    cx: &Cx<'_, T>,
    time: (T, T),
    y: &[T],
) {
    let (t, h) = time;
    for ((zi, fi), ci) in
        ws.z.chunks_exact(cx.n)
            .zip(ws.fs.chunks_exact_mut(cx.n))
            .zip(cx.coef.c.iter())
    {
        for ((s, a), b) in ws.ys.iter_mut().zip(y).zip(zi) {
            *s = *a + *b;
        }
        f(t + *ci * h, ws.ys, fi);
    }
}

/// `r = F - (1 / h) (B (x) M) Z`, then to the transformed coordinates `T^-1`.
fn residual<T: Float>(ws: &mut Ws<'_, T>, cx: &Cx<'_, T>, h: T) {
    let n = cx.n;
    for (zi, ti) in ws.z.chunks_exact(n).zip(ws.tmp.chunks_exact_mut(n)) {
        apply_m(cx.mass, n, zi, ti);
    }
    for p in 0..n {
        let bz = apply3(&cx.coef.b, get3(ws.tmp, n, p));
        let fv = get3(ws.fs, n, p);
        let r = [0, 1, 2].map(|k| {
            fv.get(k).copied().unwrap_or(T::ZERO) - bz.get(k).copied().unwrap_or(T::ZERO) / h
        });
        put3(ws.r, n, p, apply3(&cx.coef.ti, r));
    }
}

/// Solves the two blocks, goes back with `T` and adds the update to `Z`.
fn solve_update<T: Float>(ws: &mut Ws<'_, T>, cx: &Cx<'_, T>) -> Result<(), Error<T>> {
    let n = cx.n;
    let (r0, r12) = ws.r.split_at_mut(n);
    lu_solve(ws.er, n, ws.pr, r0)?;
    lu_solve(ws.ec, 2 * n, ws.pc, r12)?;
    for p in 0..n {
        let dz = apply3(&cx.coef.t, get3(ws.r, n, p));
        put3(ws.r, n, p, dz);
    }
    for (z, d) in ws.z.iter_mut().zip(ws.r.iter()) {
        *z = *z + *d;
    }
    Ok(())
}

/// The root mean square of `dz_i / (atol + rtol |y_p|)`.
fn scaled_rms<T: Float>(dz: &[T], y: &[T], atol: T, rtol: T) -> T {
    let mut sum = T::ZERO;
    let mut count = 0_u32;
    for chunk in dz.chunks_exact(y.len()) {
        for (d, yi) in chunk.iter().zip(y) {
            let s = *d / (atol + rtol * yi.abs());
            sum = sum + s * s;
            count += 1;
        }
    }
    (sum / T::from_u32(count.max(1))).sqrt()
}

/// The simplified Newton iteration; the iteration count when it converged.
fn newton<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    ws: &mut Ws<'_, T>,
    cx: &Cx<'_, T>,
    time: (T, T),
    y: &[T],
) -> Option<u32> {
    let mut prev = T::ZERO;
    for k in 0..8_u32 {
        stage_f(f, ws, cx, time, y);
        if !ws.fs.iter().all(|v| v.is_finite()) {
            return None;
        }
        residual(ws, cx, time.1);
        solve_update(ws, cx).ok()?;
        let d = scaled_rms(ws.r, y, cx.atol, cx.rtol);
        let floor = scaled_rms(ws.r, y, cx.atol, T::ONE);
        if !d.is_finite() {
            return None;
        }
        let theta = d / prev;
        let slow = k > 0 && theta >= T::from_f64(0.9);
        let done = floor <= T::from_f64(16.0) * T::EPSILON
            || d <= T::from_f64(1e-4)
            || (k > 0 && theta < T::ONE && d * theta / (T::ONE - theta) <= T::from_f64(1e-2));
        if done {
            return Some(k + 1);
        }
        if slow {
            return None;
        }
        prev = d;
    }
    None
}

/// The scaled error of the step: `(gamma / h M - J)^-1 (f0 - sum_i L_i(0) F_i)` in `ws.e`.
fn estimate<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: &mut F,
    ws: &mut Ws<'_, T>,
    cx: &Cx<'_, T>,
    time: (T, T),
    y: &[T],
) -> Result<(), Error<T>> {
    let n = cx.n;
    stage_f(f, ws, cx, time, y);
    for (p, (e, f0)) in ws.e.iter_mut().zip(ws.f0.iter()).enumerate() {
        let fv = get3(ws.fs, n, p);
        let l = cx.coef.l0;
        *e = *f0 - (l[0] * fv[0] + l[1] * fv[1] + l[2] * fv[2]);
    }
    lu_solve(ws.er, n, ws.pr, ws.e)
}

/// The start guess from the previous collocation polynomial.
fn guess<T: Float>(ws: &mut Ws<'_, T>, cx: &Cx<'_, T>, ratio: Option<T>) {
    let n = cx.n;
    let Some(ratio) = ratio else {
        ws.z.fill(T::ZERO);
        return;
    };
    for p in 0..n {
        let old = get3(ws.z, n, p);
        let last = old[2];
        let new = cx.coef.c.map(|ci| {
            let w = cx.coef.basis(T::ONE + ci * ratio);
            dot3(w, old) - last
        });
        put3(ws.tmp, n, p, new);
    }
    ws.z.copy_from_slice(ws.tmp);
}

/// Run settings that are not the problem.
struct Cfg<'a, T> {
    mass: Option<&'a [T]>,
    options: &'a Options<T>,
    jac_calls: u32,
}

fn next_factor<T: Float>(en: T, rejected_last: bool) -> T {
    let fac = if en == T::ZERO {
        T::from_f64(8.0)
    } else {
        T::from_f64(8.0).min(T::from_f64(0.2).max(T::from_f64(0.9) * en.powf(-T::from_f64(0.25))))
    };
    if rejected_last { fac.min(T::ONE) } else { fac }
}

/// The checks of the arguments, in order.
fn validate<T: Float>(
    cfg: &Cfg<'_, T>,
    span: (T, T),
    y: &[T],
    lens: (usize, usize),
) -> Result<(), Error<T>> {
    check_finite("t0", span.0)?;
    check_finite("t1", span.1)?;
    check_state(y)?;
    cfg.options.validate()?;
    let n = y.len();
    if let Some(m) = cfg.mass {
        check_len("mass", m, n.saturating_mul(n))?;
        if !m.iter().all(|v| v.is_finite()) {
            return Err(Error::InvalidInput {
                name: "mass",
                reason: "must be finite",
            });
        }
    }
    if lens.0 < radau5_work_len(n) {
        return Err(Error::InvalidInput {
            name: "work",
            reason: "too short",
        });
    }
    if lens.1 < n.saturating_mul(3) {
        return Err(Error::InvalidInput {
            name: "pivots",
            reason: "too short",
        });
    }
    Ok(())
}

/// Fills `y1 = y + z_3` and returns the scaled error norm of the step.
fn step_error<T: Float>(ws: &mut Ws<'_, T>, y: &[T], tol: (T, T)) -> T {
    let n = y.len();
    for ((o, a), b) in ws
        .y1
        .iter_mut()
        .zip(y.iter())
        .zip(ws.z.chunks_exact(n).nth(2).unwrap_or(&[]))
    {
        *o = *a + *b;
    }
    crate::control::error_norm(ws.e, y, ws.y1, tol.0, tol.1)
}

/// Takes the accepted step: new st, and `f` at its end as the next `f0`.
fn commit<T: Float>(ws: &mut Ws<'_, T>, y: &mut [T]) {
    y.copy_from_slice(ws.y1);
    if let Some(f3) = ws.fs.chunks_exact(y.len()).nth(2) {
        ws.f0.copy_from_slice(f3);
    }
}

/// The end time of a step of size `h` from `t` towards `t1`.
fn target<T: Float>(t: T, t1: T, h: T, last: bool) -> T {
    if last {
        t1
    } else if t1 > t {
        t + h
    } else {
        t - h
    }
}

/// The adaptive loop shared by the public solvers.
fn drive<T, F, J, O>(
    mut f: F,
    jac: &mut J,
    obs: &mut O,
    cfg: &Cfg<'_, T>,
    span: (T, T),
    y: &mut [T],
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>>
where
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(&mut F, T, &[T], &[T], &mut [T]) -> Result<(), Error<T>>,
    O: FnMut(T, T, &[T], &[T]),
{
    let (t0, t1) = span;
    let options = cfg.options;
    let n = y.len();
    validate(cfg, span, y, (work.len(), pivots.len()))?;
    let mut stats = Stats::default();
    if t1 == t0 {
        return Ok(stats);
    }
    let mut ws = Ws::new(n, work, pivots);
    let cx = Cx::new(cfg, n);
    f(t0, y, ws.f0);
    stats.evaluations = 1;
    if !ws.f0.iter().all(|v| v.is_finite()) {
        return Err(Error::NonFiniteValue { t: t0 });
    }
    let mut h = if options.first_step > T::ZERO {
        options.first_step
    } else {
        stats.evaluations += 1;
        initial_step(&mut f, t0, t1, y, ws.f0, 3, options, ws.tmp)?
    }
    .min(options.max_step);
    let mut t = t0;
    let mut st = (false, false, None::<T>); // (jacobian valid, rejected last, previous step)
    loop {
        if stats.steps >= options.max_steps {
            return Err(Error::TooManySteps { t });
        }
        if h <= T::from_f64(16.0) * T::EPSILON * t.abs() {
            return Err(Error::StepSizeTooSmall { t, h });
        }
        let last = h >= (t1 - t).abs();
        let tn = target(t, t1, h, last);
        let hs = tn - t;
        stats.steps += 1;
        let fresh = !st.0;
        if fresh {
            jac(&mut f, t, y, ws.f0, ws.jm)?;
            stats.jacobians += 1;
            stats.evaluations = stats.evaluations.saturating_add(cfg.jac_calls);
            st.0 = true;
        }
        let ratio = st.2.map(|hp| hs / hp);
        guess(&mut ws, &cx, ratio);
        let iters = if factor(&mut ws, &cx, hs).is_ok() {
            newton(&mut f, &mut ws, &cx, (t, hs), y)
        } else {
            None
        };
        let Some(iters) = iters else {
            stats.rejected += 1;
            stats.evaluations = stats.evaluations.saturating_add(3);
            st = (fresh, true, None);
            h = hs.abs() * T::HALF;
            continue;
        };
        stats.evaluations = stats.evaluations.saturating_add(3 * (iters + 1));
        estimate(&mut f, &mut ws, &cx, (t, hs), y)?;
        let en = step_error(&mut ws, y, (options.atol, options.rtol));
        let accepted = en <= T::ONE && ws.y1.iter().all(|v| v.is_finite());
        if accepted {
            stats.accepted += 1;
            obs(t, tn, y, ws.z);
            commit(&mut ws, y);
            t = tn;
            if last {
                return Ok(stats);
            }
            h = (hs.abs() * next_factor(en, st.1)).min(options.max_step);
            st = (iters <= 3, false, Some(hs));
        } else {
            stats.rejected += 1;
            h = hs.abs() * next_factor(en, true);
            st = (true, true, None);
        }
    }
}

fn silent<T>(_: T, _: T, _: &[T], _: &[T]) {}

/// Follows a stiff system with the Radau IIA method of order 5. You give the Jacobian.
///
/// Integrates `y' = f(t, y)` from `t0` to `t1` with 3 stages, a simplified Newton iteration,
/// an order 3 embedded error estimate, and the step size factor `0.9 err^(-1/4)` limited to
/// `[0.2, 8]`. `jac(t, y, j)` writes `df/dy` row-major (`n * n`). Newton failure halves the
/// step; the Jacobian is reused while Newton needs at most 3 iterations. `y` becomes the last
/// accepted st. Work needs [`radau5_work_len`] values, pivots `3 n`. Time and `y` are in
/// the units of the caller.
///
/// # Usage
/// Use it for stiff problems with a Jacobian. `Options` sets `rtol` and `atol`. For the mass
/// matrix use [`radau5_mass`]; without a Jacobian use [`radau5_fd`].
///
/// # Errors
/// Checks finite `t0`, `t1`, nonempty finite `y`, options, work and pivots in order. Then
/// [`Error::NonFiniteValue`] (nonfinite `f0`), [`Error::TooManySteps`] (the step limit, also
/// when Newton fails again and again) and [`Error::StepSizeTooSmall`] (below `16 EPSILON |t|`).
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, radau5::radau5};
/// let mut y = [1.0_f64];
/// let mut work = [0.0; 22];
/// radau5(|_, y, dy| dy[0] = -y[0], |_, _, j| j[0] = -1.0, 0.0, 1.0, &mut y,
///     &Options::default(), &mut work, &mut [0; 3]).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-3);
/// ```
///
/// # How it fits
/// [`rosenbrock23`](crate::rosenbrock23()) is cheaper per step but has order 2. The method is
/// [Radau IIA](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods).
///
/// # See also
/// [`radau5_fd`], [`radau5_mass`], [`radau5_observe`], [`radau5_work_len`].
///
/// # References
///
/// - Method: `docs/methods/radau5.md#radau5`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn radau5<T: Float, F: FnMut(T, &[T], &mut [T]), J: FnMut(T, &[T], &mut [T])>(
    f: F,
    mut jac: J,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    let cfg = Cfg {
        mass: None,
        options,
        jac_calls: 0,
    };
    let mut wrap = |_: &mut F, t: T, y: &[T], _: &[T], j: &mut [T]| {
        jac(t, y, j);
        Ok(())
    };
    drive(
        f,
        &mut wrap,
        &mut silent::<T>,
        &cfg,
        (t0, t1),
        y,
        work,
        pivots,
    )
}

/// Like [`radau5`], and calls `obs(t0, t1, y0, z)` for each accepted step.
///
/// `y0` is the st at `t0` and `z` the `3 n` stage increments; pass them with
/// `theta = (t - t0) / (t1 - t0)` to [`radau5_interp`] for dense output.
///
/// # Usage
/// Use it to sample the solution at chosen times.
///
/// # Errors
/// The errors of [`radau5`].
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, radau5::radau5_observe};
/// let mut y = [1.0_f64];
/// let mut steps = 0;
/// radau5_observe(|_, y, dy| dy[0] = -y[0], |_, _, j| j[0] = -1.0, &mut |_, _, _, _| steps += 1,
///     (0.0, 1.0), &mut y, &Options::default(), &mut [0.0; 22], &mut [0; 3]).unwrap();
/// assert!(steps > 0);
/// ```
///
/// # How it fits
/// Dense output of the collocation polynomial, order 3.
///
/// # See also
/// [`radau5`], [`radau5_interp`].
///
/// # References
///
/// - Method: `docs/methods/radau5.md#radau5_observe`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn radau5_observe<
    T: Float,
    F: FnMut(T, &[T], &mut [T]),
    J: FnMut(T, &[T], &mut [T]),
    O: FnMut(T, T, &[T], &[T]),
>(
    f: F,
    mut jac: J,
    obs: &mut O,
    span: (T, T),
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    let cfg = Cfg {
        mass: None,
        options,
        jac_calls: 0,
    };
    let mut wrap = |_: &mut F, t: T, y: &[T], _: &[T], j: &mut [T]| {
        jac(t, y, j);
        Ok(())
    };
    drive(f, &mut wrap, obs, &cfg, span, y, work, pivots)
}

/// Solves `M y' = f(t, y)` with a mass matrix `M` (row-major `n * n`, may be singular).
///
/// A singular `M` gives equations of index 1: the rows of `M` that are zero are algebraic
/// constraints. Start values must satisfy them. Everything else is as in [`radau5`].
///
/// # Usage
/// Give the mass matrix after the Jacobian. `jac` writes `df/dy`.
///
/// # Errors
/// The errors of [`radau5`], and invalid `mass` (short or nonfinite).
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, radau5::radau5_mass};
/// // y0' = -y0, 0 = y0 - y1 (index 1)
/// let mut y = [1.0_f64, 1.0];
/// radau5_mass(|_, y, dy| { dy[0] = -y[0]; dy[1] = y[0] - y[1]; },
///     |_, _, j| { j.copy_from_slice(&[-1.0, 0.0, 1.0, -1.0]); },
///     &[1.0, 0.0, 0.0, 0.0], (0.0, 1.0), &mut y, &Options::default(),
///     &mut [0.0; 56], &mut [0; 6]).unwrap();
/// assert!((y[1] - y[0]).abs() < 1e-6);
/// ```
///
/// # How it fits
/// Same method as [`radau5`] with `M` in the Newton matrices.
///
/// # See also
/// [`radau5`], [`radau5_mass_fd`].
///
/// # References
///
/// - Method: `docs/methods/radau5.md#radau5_mass`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn radau5_mass<T: Float, F: FnMut(T, &[T], &mut [T]), J: FnMut(T, &[T], &mut [T])>(
    f: F,
    mut jac: J,
    mass: &[T],
    span: (T, T),
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    let cfg = Cfg {
        mass: Some(mass),
        options,
        jac_calls: 0,
    };
    let mut wrap = |_: &mut F, t: T, y: &[T], _: &[T], j: &mut [T]| {
        jac(t, y, j);
        Ok(())
    };
    drive(f, &mut wrap, &mut silent::<T>, &cfg, span, y, work, pivots)
}

fn fd_run<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: F,
    mass: Option<&[T]>,
    span: (T, T),
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    let n = y.len();
    check_len("work", work, radau5_fd_work_len(n))?;
    let (fd, base) = work.split_at_mut(n.saturating_mul(3));
    let (jt, fdw) = fd.split_at_mut(n);
    let mut jac =
        |f: &mut F, t: T, y: &[T], f0: &[T], j: &mut [T]| fd_jacobian(f, t, y, f0, j, jt, fdw);
    let jac_calls = u32::try_from(n).map_or(u32::MAX, |v| v.saturating_add(1));
    let cfg = Cfg {
        mass,
        options,
        jac_calls,
    };
    drive(f, &mut jac, &mut silent::<T>, &cfg, span, y, base, pivots)
}

/// Like [`radau5`] but estimates the Jacobian by forward differences ([`fd_jacobian`]).
///
/// Work needs [`radau5_fd_work_len`] values. `Stats.evaluations` counts the `n + 1` calls of `f`
/// for each Jacobian.
///
/// # Usage
/// Use it when you cannot write the Jacobian; the Jacobian has about `sqrt(EPSILON)` error.
///
/// # Errors
/// The errors of [`radau5`].
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, radau5::radau5_fd};
/// let mut y = [1.0_f64];
/// radau5_fd(|_, y, dy| dy[0] = -y[0], 0.0, 1.0, &mut y, &Options::default(),
///     &mut [0.0; 25], &mut [0; 3]).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-3);
/// ```
///
/// # How it fits
/// [`radau5`] without the `jac` argument.
///
/// # See also
/// [`radau5`], [`radau5_mass_fd`].
///
/// # References
///
/// - Method: `docs/methods/radau5.md#radau5_fd`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn radau5_fd<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: F,
    t0: T,
    t1: T,
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    fd_run(f, None, (t0, t1), y, options, work, pivots)
}

/// Like [`radau5_mass`] but estimates the Jacobian by forward differences.
///
/// # Usage
/// Use it for `M y' = f` without a hand-written Jacobian.
///
/// # Errors
/// The errors of [`radau5_mass`].
///
/// # Examples
/// ```
/// use ricemath_ode::{Options, radau5::radau5_mass_fd};
/// let mut y = [1.0_f64, 1.0];
/// radau5_mass_fd(|_, y, dy| { dy[0] = -y[0]; dy[1] = y[0] - y[1]; },
///     &[1.0, 0.0, 0.0, 0.0], (0.0, 1.0), &mut y, &Options::default(),
///     &mut [0.0; 62], &mut [0; 6]).unwrap();
/// assert!((y[1] - y[0]).abs() < 1e-6);
/// ```
///
/// # How it fits
/// [`radau5_mass`] without `jac`.
///
/// # See also
/// [`radau5_mass`], [`radau5_fd`].
///
/// # References
///
/// - Method: `docs/methods/radau5.md#radau5_mass_fd`.
/// - Defined or derived in the method section; no outside source.
/// - Gap: no source named.
pub fn radau5_mass_fd<T: Float, F: FnMut(T, &[T], &mut [T])>(
    f: F,
    mass: &[T],
    span: (T, T),
    y: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    pivots: &mut [usize],
) -> Result<Stats, Error<T>> {
    fd_run(f, Some(mass), span, y, options, work, pivots)
}

#[rustfmt::skip]
#[path = "generated/radau5.rs"]
mod forms;
pub use forms::*;
