//! Plain C ABI WebAssembly module over the ricemath ODE solvers: one numbered call over f64 lists.
//! No formula lives here: [`call`] converts the list, runs the core function and writes the result list.
//! The layout of each function is in `docs/wasm.md`.
use core::cell::RefCell;
use core::ffi::CStr;
use core::slice::from_ref;
use ricemath_ode::event::EventOptions;
use ricemath_ode::linalg as la;
use ricemath_ode::{Accepted, BS23, CASH_KARP, DOPRI5, Error, Float, Options, RK4, RKF45, Stats};
use ricemath_ode::{control, dense, event, fixed, hermite, rosenbrock23 as rb, solve, step};
use ricemath_ode_capi::{Fault as CoreFault, RmOdeErrorDetail, fault_of};

/// Status of a call with a wrong count, an unknown function number or a list that is too long.
pub const RM_ODE_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
type Res = Result<(), Fault>;
/// The names of the functions; the index is the function number.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 30] = [
    c"error_norm", c"initial_step", c"hermite", c"step", c"work_len", c"solve", c"solve_with", c"solve_dense", c"solve_integral",
    c"solve_event", c"solve_event_dir", c"solve_fixed", c"richardson_work_len", c"solve_fixed_richardson", c"lu_factor", c"lu_solve",
    c"band_len", c"band_lu_factor", c"band_lu_solve", c"lu_det", c"lu_solve_transpose", c"band_lu_det", c"matrix_norm1", c"lu_rcond1",
    c"rosenbrock23_work_len", c"fd_jacobian", c"rosenbrock23_step", c"rosenbrock23", c"rosenbrock23_fd_work_len", c"rosenbrock23_fd",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is wrong: count, function number or size.
    BadCall(&'static str),
    /// A core error with its C library code and detail.
    Core(CoreFault),
}
impl<T: Float> From<Error<T>> for Fault {
    fn from(e: Error<T>) -> Self {
        Self::Core(fault_of(&e, &[]))
    }
}
const BAD_COUNT: Fault = Fault::BadCall("wrong argument count");

/// Integer value of an f64 slot: a whole number from 0 to 16777216.
fn whole(v: f64) -> Option<usize> {
    let bits = v.to_bits();
    if bits << 1 == 0 {
        return Some(0);
    }
    let exp = i64::from(u32::try_from((bits >> 52) & 0x7ff).ok()?) - 1075;
    let mant = (bits & ((1 << 52) - 1)) | (1 << 52);
    let value = mant.checked_shr(u32::try_from(-exp).ok()?)?;
    let exact = value.checked_shl(u32::try_from(-exp).ok()?)? == mant;
    usize::try_from(value).ok().filter(|v| exact && bits >> 63 == 0 && *v <= LIMIT)
}
fn float_of(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap_or(u32::MAX))
}
fn zeros<T: Copy + Default>(len: usize) -> Result<Vec<T>, Fault> {
    let mut v = Vec::new();
    if len > 4 * LIMIT || v.try_reserve_exact(len).is_err() {
        return Err(Fault::BadCall("work memory too large"));
    }
    v.resize(len, T::default());
    Ok(v)
}
fn emit<T: Float>(out: &mut Vec<f64>, v: &[T]) {
    out.extend(v.iter().map(|x| x.to_f64()));
}
fn emit_stats(out: &mut Vec<f64>, s: &Stats) {
    out.extend([s.steps, s.accepted, s.rejected, s.evaluations, s.jacobians].map(f64::from));
}
fn nonzero(x: f64) -> bool {
    x.to_bits() << 1 != 0
}

/// The argument list as a cursor.
struct Args<'a>(&'a [f64]);
impl Args<'_> {
    fn raw(&mut self) -> Result<f64, Fault> {
        let (v, rest) = self.0.split_first().ok_or(BAD_COUNT)?;
        self.0 = rest;
        Ok(*v)
    }
    fn float<T: Float>(&mut self) -> Result<T, Fault> {
        self.raw().map(T::from_f64)
    }
    fn count(&mut self) -> Result<usize, Fault> {
        whole(self.raw()?).ok_or(Fault::BadCall("not a count"))
    }
    fn small(&mut self) -> Result<u32, Fault> {
        u32::try_from(self.count()?).map_err(|_| Fault::BadCall("not a count"))
    }
    fn take(&mut self, n: usize) -> Result<&[f64], Fault> {
        let (head, rest) = self.0.split_at_checked(n).ok_or(BAD_COUNT)?;
        self.0 = rest;
        Ok(head)
    }
    fn floats<T: Float>(&mut self, n: usize) -> Result<Vec<T>, Fault> {
        Ok(self.take(n)?.iter().map(|v| T::from_f64(*v)).collect())
    }
    fn rest<T: Float>(&mut self) -> Result<Vec<T>, Fault> {
        self.floats(self.0.len())
    }
    fn indexes(&mut self, n: usize) -> Result<Vec<usize>, Fault> {
        self.take(n)?.iter().map(|v| whole(*v).ok_or(Fault::BadCall("not an index"))).collect()
    }
    fn options<T: Float>(&mut self) -> Result<Options<T>, Fault> {
        let (rtol, atol, first_step, max_step, max_steps) = (self.float()?, self.float()?, self.float()?, self.float()?, self.small()?);
        let mut o = Options::default();
        o.rtol = rtol;
        o.atol = atol;
        o.first_step = first_step;
        o.max_step = max_step;
        o.max_steps = max_steps;
        Ok(o)
    }
}

thread_local! {
    static IO: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: EMPTY }) };
}
struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmOdeErrorDetail,
}
const EMPTY: RmOdeErrorDetail =
    RmOdeErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] };

// The host import: it reads the inputs from the io buffer and writes the outputs after them.
#[cfg(target_arch = "wasm32")]
unsafe extern "C" {
    #[link_name = "rm_ode_host_call"]
    safe fn host(slot: u32, x: f64) -> f64;
}
#[cfg(all(not(target_arch = "wasm32"), test))]
use tests::stub as host;
#[cfg(all(not(target_arch = "wasm32"), not(test)))]
fn host(_slot: u32, _x: f64) -> f64 {
    f64::NAN
}
/// Calls the host: the io buffer holds the inputs, then room for the outputs, which are copied back in order.
fn invoke<T: Float>(slot: u32, x: T, input: &[&[T]], outs: &mut [&mut [T]]) -> f64 {
    let offset = IO.with(|io| {
        let mut io = io.borrow_mut();
        io.clear();
        io.extend(input.iter().flat_map(|s| s.iter().map(|v| v.to_f64())));
        let offset = io.len();
        let size = offset.saturating_add(outs.iter().map(|o| o.len()).sum::<usize>());
        io.resize(size, 0.0);
        offset
    });
    let result = host(slot, x.to_f64());
    IO.with(|io| {
        let io = io.borrow();
        let mut rest = io.iter().skip(offset);
        for out in outs.iter_mut() {
            out.iter_mut().zip(rest.by_ref()).for_each(|(d, v)| *d = T::from_f64(*v));
        }
    });
    result
}
fn rhs<T: Float>(slot: u32) -> impl FnMut(T, &[T], &mut [T]) {
    move |t, y, dy| {
        invoke(slot, t, &[from_ref(&t), y], &mut [dy]);
    }
}
fn guard<T: Float>(slot: u32) -> impl FnMut(T, &[T]) -> T {
    move |t, y| T::from_f64(invoke(slot, t, &[from_ref(&t), y], &mut []))
}
fn jacobian<T: Float>(slot: u32) -> impl FnMut(T, &[T], &mut [T], &mut [T]) {
    move |t, y, dfdy, dfdt| {
        invoke(slot, t, &[from_ref(&t), y], &mut [dfdy, dfdt]);
    }
}
fn observer<T: Float>(slot: u32) -> impl FnMut(&Accepted<'_, T>) -> bool {
    move |s| nonzero(invoke(slot, s.t1, &[&[s.t0, s.t1], s.y0, s.y1, s.f0, s.f1], &mut []))
}
macro_rules! tableau {
    ($code:expr, |$tb:ident| $body:expr) => {
        match $code {
            0 => { let $tb = &BS23; $body.map_err(Fault::from) }
            1 => { let $tb = &DOPRI5; $body.map_err(Fault::from) }
            2 => { let $tb = &RKF45; $body.map_err(Fault::from) }
            3 => { let $tb = &CASH_KARP; $body.map_err(Fault::from) }
            4 => { let $tb = &RK4; $body.map_err(Fault::from) }
            _ => Err(Fault::BadCall("unknown method")),
        }
    };
}

/// Runs function number `function` with the argument list `args` and writes the result list to `out`.
/// # Errors
/// `BadCall` for a wrong count, an unknown number or a list above 16777216 values; `Core` for a core error.
/// The result list is empty after an error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let mut a = Args(args);
    let done = if args.len() > LIMIT { Err(Fault::BadCall("list too long")) } else { dispatch::<T>(function, &mut a, out) };
    let result = done.and_then(|()| if a.0.is_empty() { Ok(()) } else { Err(BAD_COUNT) });
    if result.is_err() {
        out.clear();
    }
    result
}
#[rustfmt::skip]
fn dispatch<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    match function {
        0 => error_norm::<T>(a, out), 1 => initial_step::<T>(a, out), 2 => hermite_call::<T>(a, out), 3 => step_call::<T>(a, out),
        4 => lens(a, out, |s, n| solve::work_len(s, n), 2), 5 => solve_call::<T>(a, out, false), 6 => solve_call::<T>(a, out, true),
        7 => dense_call::<T>(a, out), 8 => integral_call::<T>(a, out), 9 => event_call::<T>(a, out, false), 10 => event_call::<T>(a, out, true),
        11 => fixed_call::<T>(a, out, false), 12 => lens(a, out, fixed::richardson_work_len, 2), 13 => fixed_call::<T>(a, out, true),
        14 => lu_factor::<T>(a, out), 15 => lu_solve::<T>(a, out), 16 => lens(a, out, |n, kl| la::band_len(n, kl, 0), 3),
        17 => band_factor::<T>(a, out), 18 => band_solve::<T>(a, out), 19 | 21 | 22 | 23 => scalar_linalg::<T>(function, a, out),
        20 => lu_solve_t::<T>(a, out), 24 => lens(a, out, |n, _| rb::rosenbrock23_work_len(n), 1),
        25 => fd_jacobian::<T>(a, out), 26 => rosenbrock_step::<T>(a, out), 27 => rosenbrock_call::<T>(a, out, true),
        28 => lens(a, out, |n, _| rb::rosenbrock23_fd_work_len(n), 1), 29 => rosenbrock_call::<T>(a, out, false),
        _ => Err(Fault::BadCall("unknown function")),
    }
}
/// The length functions: `count` integers in, one length out (`band_len` takes `n`, `kl`, `ku`).
fn lens(a: &mut Args<'_>, out: &mut Vec<f64>, f: impl Fn(usize, usize) -> usize, count: usize) -> Res {
    let (x, y) = (a.count()?, if count > 1 { a.count()? } else { 0 });
    let len = if count == 3 { la::band_len(x, y, a.count()?) } else { f(x, y) };
    out.push(float_of(len));
    Ok(())
}
fn error_norm<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (atol, rtol, n) = (a.float::<T>()?, a.float::<T>()?, a.count()?);
    let (e, y0, y1) = (a.floats::<T>(n)?, a.floats::<T>(n)?, a.floats::<T>(n)?);
    out.push(control::error_norm(&e, &y0, &y1, atol, rtol).to_f64());
    Ok(())
}
fn initial_step<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (slot, t0, t1, q, o, n) = (a.small()?, a.float::<T>()?, a.float::<T>()?, a.small()?, a.options::<T>()?, a.count()?);
    let (y, f0) = (a.floats::<T>(n)?, a.floats::<T>(n)?);
    let mut work = zeros::<T>(n.saturating_mul(2))?;
    out.push(control::initial_step(&mut rhs(slot), t0, t1, &y, &f0, q, &o, &mut work)?.to_f64());
    Ok(())
}
fn hermite_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (t, t0, t1, n) = (a.float::<T>()?, a.float::<T>()?, a.float::<T>()?, a.count()?);
    let (y0, y1, f0, f1) = (a.floats::<T>(n)?, a.floats::<T>(n)?, a.floats::<T>(n)?, a.floats::<T>(n)?);
    let mut o = zeros::<T>(n)?;
    hermite::hermite(&Accepted { t0, t1, y0: &y0, y1: &y1, f0: &f0, f1: &f1 }, t, &mut o);
    emit(out, &o);
    Ok(())
}
fn step_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (m, slot, t, h, n) = (a.count()?, a.small()?, a.float::<T>()?, a.float::<T>()?, a.count()?);
    let y = a.floats::<T>(n)?;
    let mut k = a.rest::<T>()?;
    let (mut y_new, mut err) = (zeros::<T>(n)?, zeros::<T>(n)?);
    tableau!(m, |tb| step::step(tb, &mut rhs(slot), t, h, &y, &mut k, &mut y_new, &mut err))?;
    emit(out, &y_new);
    emit(out, &err);
    Ok(())
}
fn solve_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>, with: bool) -> Res {
    let (m, slot) = (a.count()?, a.small()?);
    let watch = if with { a.small()? } else { 0 };
    let (t0, t1, o, n) = (a.float::<T>()?, a.float::<T>()?, a.options::<T>()?, a.count()?);
    let mut y = a.floats::<T>(n)?;
    let stats = tableau!(m, |tb| {
        let mut work = zeros::<T>(solve::work_len(tb.stages(), n))?;
        if with { solve::solve_with(tb, rhs(slot), t0, t1, &mut y, &o, &mut work, observer(watch)) } else { solve::solve(tb, rhs(slot), t0, t1, &mut y, &o, &mut work) }
    })?;
    emit(out, &y);
    emit_stats(out, &stats);
    Ok(())
}
fn dense_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (m, slot, t0, o, n, k) = (a.count()?, a.small()?, a.float::<T>()?, a.options::<T>()?, a.count()?, a.count()?);
    let (mut y, t_out) = (a.floats::<T>(n)?, a.floats::<T>(k)?);
    let mut y_out = zeros::<T>(n.saturating_mul(k))?;
    let stats = tableau!(m, |tb| {
        let mut work = zeros::<T>(solve::work_len(tb.stages(), n))?;
        dense::solve_dense(tb, rhs(slot), t0, &mut y, &t_out, &mut y_out, &o, &mut work)
    })?;
    emit(out, &y_out);
    emit(out, &y);
    emit_stats(out, &stats);
    Ok(())
}
fn integral_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (m, slot, t0, t1, o, n) = (a.count()?, a.small()?, a.float::<T>()?, a.float::<T>()?, a.options::<T>()?, a.count()?);
    let (mut y, mut integral) = (a.floats::<T>(n)?, a.floats::<T>(n)?);
    let stats = tableau!(m, |tb| {
        let mut work = zeros::<T>(solve::work_len(tb.stages(), n))?;
        dense::solve_integral(tb, rhs(slot), t0, t1, &mut y, &mut integral, &o, &mut work)
    })?;
    emit(out, &y);
    emit(out, &integral);
    emit_stats(out, &stats);
    Ok(())
}
fn event_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>, directed: bool) -> Res {
    let (m, slot, g) = (a.count()?, a.small()?, a.small()?);
    let (t0, t1, o) = (a.float::<T>()?, a.float::<T>()?, a.options::<T>()?);
    let direction = if directed { a.raw()? } else { 0.0 };
    let direction = [-1.0_f64, 0.0, 1.0].iter().zip([-1_i8, 0, 1]).find(|(d, _)| d.to_bits() == direction.to_bits()).map(|(_, v)| v);
    let direction = direction.ok_or(Fault::BadCall("direction must be -1, 0 or 1"))?;
    let n = a.count()?;
    let mut y = a.floats::<T>(n)?;
    let found = tableau!(m, |tb| {
        let mut work = zeros::<T>(solve::work_len(tb.stages().saturating_add(1), n))?;
        event::solve_event_dir(tb, rhs(slot), guard(g), t0, t1, &mut y, &EventOptions::new(&o).with_direction(direction), &mut work)
    })?;
    emit(out, &y);
    out.extend([f64::from(u8::from(found.found)), found.t.to_f64()]);
    emit_stats(out, &found.stats);
    Ok(())
}
fn fixed_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>, richardson: bool) -> Res {
    let (m, slot, t0, t1, steps, n) = (a.count()?, a.small()?, a.float::<T>()?, a.float::<T>()?, a.small()?, a.count()?);
    let (mut y, mut err) = (a.floats::<T>(n)?, zeros::<T>(n)?);
    let stats = tableau!(m, |tb| {
        let mut work = zeros::<T>(fixed::richardson_work_len(tb.stages(), n))?;
        if richardson { fixed::solve_fixed_richardson(tb, rhs(slot), t0, t1, steps, &mut y, &mut err, &mut work) } else { fixed::solve_fixed(tb, rhs(slot), t0, t1, steps, &mut y, &mut work) }
    })?;
    emit(out, &y);
    if richardson {
        emit(out, &err);
    }
    emit_stats(out, &stats);
    Ok(())
}
fn lu_factor<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let n = a.count()?;
    let mut m = a.floats::<T>(n.saturating_mul(n))?;
    let mut pivots = zeros::<usize>(n)?;
    la::lu_factor(&mut m, n, &mut pivots)?;
    emit(out, &m);
    out.extend(pivots.into_iter().map(float_of));
    Ok(())
}
fn lu_solve<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let n = a.count()?;
    let (m, p, mut b) = (a.floats::<T>(n.saturating_mul(n))?, a.indexes(n)?, a.floats::<T>(n)?);
    la::lu_solve(&m, n, &p, &mut b)?;
    emit(out, &b);
    Ok(())
}
fn lu_solve_t<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let n = a.count()?;
    let (m, p, mut b) = (a.floats::<T>(n.saturating_mul(n))?, a.indexes(n)?, a.floats::<T>(n)?);
    la::lu_solve_transpose(&m, n, &p, &mut b)?;
    emit(out, &b);
    Ok(())
}
fn band_factor<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (n, kl, ku) = (a.count()?, a.count()?, a.count()?);
    let mut ab = a.floats::<T>(la::band_len(n, kl, ku))?;
    let mut pivots = zeros::<usize>(n)?;
    la::band_lu_factor(&mut ab, n, kl, ku, &mut pivots)?;
    emit(out, &ab);
    out.extend(pivots.into_iter().map(float_of));
    Ok(())
}
fn band_solve<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (n, kl, ku) = (a.count()?, a.count()?, a.count()?);
    let (ab, p, mut b) = (a.floats::<T>(la::band_len(n, kl, ku))?, a.indexes(n)?, a.floats::<T>(n)?);
    la::band_lu_solve(&ab, n, kl, ku, &p, &mut b)?;
    emit(out, &b);
    Ok(())
}
/// `lu_det` (19), `band_lu_det` (21), `matrix_norm1` (22) and `lu_rcond1` (23): one value out.
fn scalar_linalg<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let n = a.count()?;
    let (kl, ku) = if function == 21 { (a.count()?, a.count()?) } else { (0, 0) };
    let anorm = if function == 23 { a.float::<T>()? } else { T::ZERO };
    let m = a.floats::<T>(if function == 21 { la::band_len(n, kl, ku) } else { n.saturating_mul(n) })?;
    let p = if function == 22 { Vec::new() } else { a.indexes(n)? };
    let v = match function {
        19 => la::lu_det(&m, n, &p)?,
        21 => la::band_lu_det(&m, n, kl, ku, &p)?,
        22 => la::matrix_norm1(&m, n)?,
        _ => la::lu_rcond1(&m, n, &p, anorm, &mut zeros::<T>(n.saturating_mul(2))?)?,
    };
    out.push(v.to_f64());
    Ok(())
}
fn fd_jacobian<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (slot, t, n) = (a.small()?, a.float::<T>()?, a.count()?);
    let (y, f0) = (a.floats::<T>(n)?, a.floats::<T>(n)?);
    let (mut jy, mut jt, mut work) = (zeros::<T>(n.saturating_mul(n))?, zeros::<T>(n)?, zeros::<T>(n.saturating_mul(2))?);
    rb::fd_jacobian(&mut rhs(slot), t, &y, &f0, &mut jy, &mut jt, &mut work)?;
    emit(out, &jy);
    emit(out, &jt);
    Ok(())
}
fn rosenbrock_step<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (f, j, t, h, n) = (a.small()?, a.small()?, a.float::<T>()?, a.float::<T>()?, a.count()?);
    let y = a.floats::<T>(n)?;
    let (mut o, mut work, mut pivots) = (zeros::<T>(n.saturating_mul(2))?, zeros::<T>(rb::rosenbrock23_work_len(n))?, zeros::<usize>(n)?);
    rb::rosenbrock23_step(&mut rhs(f), &mut jacobian(j), t, h, &y, &mut o, &mut work, &mut pivots)?;
    emit(out, &o);
    Ok(())
}
fn rosenbrock_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>, analytic: bool) -> Res {
    let (f, j) = (a.small()?, if analytic { a.small()? } else { 0 });
    let (t0, t1, o, n) = (a.float::<T>()?, a.float::<T>()?, a.options::<T>()?, a.count()?);
    let mut y = a.floats::<T>(n)?;
    let (mut work, mut pivots) = (zeros::<T>(rb::rosenbrock23_fd_work_len(n))?, zeros::<usize>(n)?);
    let stats = if analytic { rb::rosenbrock23(rhs(f), jacobian(j), t0, t1, &mut y, &o, &mut work, &mut pivots) } else { rb::rosenbrock23_fd(rhs(f), t0, t1, &mut y, &o, &mut work, &mut pivots) }?;
    emit(out, &y);
    emit_stats(out, &stats);
    Ok(())
}

fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn run(function: u32, single: bool) -> i32 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let s = &mut *state;
        let done = if single { call::<f32>(function, &s.args, &mut s.result) } else { call::<f64>(function, &s.args, &mut s.result) };
        s.detail = match done {
            Ok(()) => EMPTY,
            Err(Fault::BadCall(_)) => RmOdeErrorDetail { code: RM_ODE_WASM_BAD_CALL, ..EMPTY },
            Err(Fault::Core(c)) => c.detail(),
        };
        s.detail.code
    })
}
/// Sizes the argument list to `count` values and returns its address; 0 when `count` is above 16777216.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_args(count: u32) -> u32 {
    let Some(count) = usize::try_from(count).ok().filter(|c| *c <= LIMIT) else { return 0 };
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args.resize(count, 0.0);
        address(s.args.as_ptr())
    })
}
/// Runs a function with f64 values; returns the status (0, a C library error code or 100).
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_call(function: u32) -> i32 {
    run(function, false)
}
/// Runs a function with each float argument rounded to f32; returns the status.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_call_f32(function: u32) -> i32 {
    run(function, true)
}
/// Returns the address of the result list.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_result_ptr() -> u32 {
    STATE.with(|s| address(s.borrow().result.as_ptr()))
}
/// Returns the number of values of the result list.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_result_len() -> u32 {
    STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0))
}
/// Returns the address of the error detail record of the C library, written by the last call.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_error_ptr() -> u32 {
    STATE.with(|s| address(&raw const s.borrow().detail))
}
/// Returns the address of the io buffer that the host import reads and writes.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_io_ptr() -> u32 {
    IO.with(|io| address(io.borrow().as_ptr()))
}
/// Returns the number of values of the io buffer.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_io_len() -> u32 {
    IO.with(|io| u32::try_from(io.borrow().len()).unwrap_or(0))
}
/// Returns the number of functions.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Returns the address of the NUL-terminated name of a function, or 0 for an unknown number.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function).ok().and_then(|f| FUNCTION_NAMES.get(f)).map_or(0, |name| address(name.as_ptr()))
}
/// Returns the address of the NUL-terminated name of a status.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_status_name(status: i32) -> u32 {
    address(if status == RM_ODE_WASM_BAD_CALL { c"bad_call".as_ptr() } else { ricemath_ode_capi::rm_ode_error_kind_name(status) })
}
/// Returns the address of the NUL-terminated version of the core crate.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_version() -> u32 {
    address(ricemath_ode_capi::rm_ode_version())
}

#[cfg(test)]
mod tests;
