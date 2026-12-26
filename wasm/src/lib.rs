//! Plain C ABI WebAssembly module over the ricemath ODE solvers: one numbered call over f64 lists.
//! No formula lives here: [`call`] converts the list, runs the core function and writes the result list.
//! The layout of each function is in `docs/wasm.md`.
use core::cell::RefCell;
use core::ffi::CStr;
use core::slice::from_ref;
use ricemath_ode::bdf as bd;
use ricemath_ode::dae as da;
use ricemath_ode::dop853 as dp;
use ricemath_ode::event::EventOptions;
use ricemath_ode::fixed::{EULER, HEUN, MIDPOINT, RALSTON, RK38, SSPRK3};
use ricemath_ode::linalg as la;
use ricemath_ode::radau5 as ra;
use ricemath_ode::{Accepted, BS23, CASH_KARP, DOPRI5, Error, Float, Options, RK4, RKF45, Stats};
use ricemath_ode::{control, dense, event, fixed, hermite, rosenbrock23 as rb, solve, step};
use ricemath_ode_capi::{Fault as CoreFault, RmOdeErrorDetail, fault_of};

/// Status of a call with a wrong count, an unknown function number or a list that is too long.
pub const RM_ODE_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
type Res = Result<(), Fault>;
/// The names of the functions; the index is the function number.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 64] = [
    c"error_norm", c"initial_step", c"hermite", c"step", c"work_len", c"solve", c"solve_with", c"solve_dense", c"solve_integral",
    c"solve_event", c"solve_event_dir", c"solve_fixed", c"richardson_work_len", c"solve_fixed_richardson", c"lu_factor", c"lu_solve",
    c"band_len", c"band_lu_factor", c"band_lu_solve", c"lu_det", c"lu_solve_transpose", c"band_lu_det", c"matrix_norm1", c"lu_rcond1",
    c"rosenbrock23_work_len", c"fd_jacobian", c"rosenbrock23_step", c"rosenbrock23", c"rosenbrock23_fd_work_len", c"rosenbrock23_fd",
    c"dop853_work_len", c"dop853_step", c"dop853_error_norm", c"dop853_dense_prepare", c"dop853_dense_eval", c"dop853_solve",
    c"dop853_solve_dense", c"dop853_solve_event",
    c"radau5_work_len", c"radau5_fd_work_len", c"bdf_work_len", c"bdf_fd_work_len", c"bdf_band_work_len",
    c"radau5_interp", c"bdf_interp", c"radau5", c"radau5_fd", c"radau5_mass", c"radau5_mass_fd", c"bdf", c"bdf_fd", c"bdf_band",
    c"bdf_fixed",
    c"dae_work_len", c"dae_fd_work_len", c"dae_band_work_len", c"dae_consistent_start_work_len",
    c"dae_consistent_start_fd_work_len", c"dae", c"dae_fd", c"dae_band", c"dae_differential",
    c"dae_consistent_start", c"dae_consistent_start_fd",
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
    usize::try_from(value)
        .ok()
        .filter(|v| exact && bits >> 63 == 0 && *v <= LIMIT)
}
fn float_of(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap_or(u32::MAX))
}
fn zeroed<T: Copy>(len: usize, zero: T) -> Result<Vec<T>, Fault> {
    let mut v = Vec::new();
    if len > 4 * LIMIT || v.try_reserve_exact(len).is_err() {
        return Err(Fault::BadCall("work memory too large"));
    }
    v.resize(len, zero);
    Ok(v)
}
fn zeros<T: Float>(len: usize) -> Result<Vec<T>, Fault> {
    zeroed(len, T::ZERO)
}
fn index_zeros(len: usize) -> Result<Vec<usize>, Fault> {
    zeroed(len, 0)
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
        self.take(n)?
            .iter()
            .map(|v| whole(*v).ok_or(Fault::BadCall("not an index")))
            .collect()
    }
    fn options<T: Float>(&mut self) -> Result<Options<T>, Fault> {
        let (rtol, atol, first_step, max_step, max_steps) = (
            self.float()?,
            self.float()?,
            self.float()?,
            self.float()?,
            self.small()?,
        );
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
const EMPTY: RmOdeErrorDetail = RmOdeErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

// The host import: it reads the inputs from the io buffer and writes the outputs after them.
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    #[link_name = "rm_ode_host_call"]
    safe fn host(slot: u32, x: f64) -> f64;
}
#[cfg(all(not(target_arch = "wasm32"), test))]
use tests::stub as host;
#[cfg(all(not(target_arch = "wasm32"), not(test)))]
type NativeHost = fn(u32, f64, &mut [f64]) -> f64;
#[cfg(all(not(target_arch = "wasm32"), not(test)))]
thread_local! {
    static NATIVE_HOST: core::cell::Cell<NativeHost> =
        const { core::cell::Cell::new(|_, _, _| f64::NAN) };
}
#[cfg(all(not(target_arch = "wasm32"), not(test)))]
fn host(slot: u32, x: f64) -> f64 {
    NATIVE_HOST.with(|host| IO.with(|io| host.get()(slot, x, &mut io.borrow_mut())))
}
/// Runs a native replay call with a scoped callback over the ABI input/output buffer.
/// # Errors
/// Returns the same conversion or core error as [`call`].
#[cfg(all(not(target_arch = "wasm32"), not(test)))]
pub fn call_with_host<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
    host: fn(u32, f64, &mut [f64]) -> f64,
) -> Result<(), Fault> {
    struct Restore(fn(u32, f64, &mut [f64]) -> f64);
    impl Drop for Restore {
        fn drop(&mut self) {
            NATIVE_HOST.with(|host| host.set(self.0));
        }
    }
    let _restore = Restore(NATIVE_HOST.with(|current| current.replace(host)));
    call::<T>(function, args, out)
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
            out.iter_mut()
                .zip(rest.by_ref())
                .for_each(|(d, v)| *d = T::from_f64(*v));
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
    move |s| {
        nonzero(invoke(
            slot,
            s.t1,
            &[&[s.t0, s.t1], s.y0, s.y1, s.f0, s.f1],
            &mut [],
        ))
    }
}
macro_rules! tableau {
    ($code:expr, |$tb:ident| $body:expr) => {
        match $code {
            0 => {
                let $tb = &BS23;
                $body.map_err(Fault::from)
            }
            1 => {
                let $tb = &DOPRI5;
                $body.map_err(Fault::from)
            }
            2 => {
                let $tb = &RKF45;
                $body.map_err(Fault::from)
            }
            3 => {
                let $tb = &CASH_KARP;
                $body.map_err(Fault::from)
            }
            4 => {
                let $tb = &RK4;
                $body.map_err(Fault::from)
            }
            5 => {
                let $tb = &EULER;
                $body.map_err(Fault::from)
            }
            6 => {
                let $tb = &MIDPOINT;
                $body.map_err(Fault::from)
            }
            7 => {
                let $tb = &HEUN;
                $body.map_err(Fault::from)
            }
            8 => {
                let $tb = &RALSTON;
                $body.map_err(Fault::from)
            }
            9 => {
                let $tb = &SSPRK3;
                $body.map_err(Fault::from)
            }
            10 => {
                let $tb = &RK38;
                $body.map_err(Fault::from)
            }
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
    let done = if args.len() > LIMIT {
        Err(Fault::BadCall("list too long"))
    } else {
        dispatch::<T>(function, &mut a, out)
    };
    let result = done.and({
        if a.0.is_empty() {
            Ok(())
        } else {
            Err(BAD_COUNT)
        }
    });
    if result.is_err() {
        out.clear();
    }
    result
}
#[rustfmt::skip]
fn dispatch<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    match function {
        0 => error_norm::<T>(a, out), 1 => initial_step::<T>(a, out), 2 => hermite_call::<T>(a, out), 3 => step_call::<T>(a, out),
        4 => lens(a, out, solve::work_len, 2), 5 => solve_call::<T>(a, out, false), 6 => solve_call::<T>(a, out, true),
        7 => dense_call::<T>(a, out), 8 => integral_call::<T>(a, out), 9 => event_call::<T>(a, out, false), 10 => event_call::<T>(a, out, true),
        11 => fixed_call::<T>(a, out, false), 12 => lens(a, out, fixed::richardson_work_len, 2), 13 => fixed_call::<T>(a, out, true),
        14 => lu_factor::<T>(a, out), 15 => lu_solve::<T>(a, out), 16 => lens(a, out, |n, kl| la::band_len(n, kl, 0), 3),
        17 => band_factor::<T>(a, out), 18 => band_solve::<T>(a, out), 19 | 21 | 22 | 23 => scalar_linalg::<T>(function, a, out),
        20 => lu_solve_t::<T>(a, out), 24 => lens(a, out, |n, _| rb::rosenbrock23_work_len(n), 1),
        25 => fd_jacobian::<T>(a, out), 26 => rosenbrock_step::<T>(a, out), 27 => rosenbrock_call::<T>(a, out, true),
        28 => lens(a, out, |n, _| rb::rosenbrock23_fd_work_len(n), 1), 29 => rosenbrock_call::<T>(a, out, false),
        30 => lens(a, out, |n, _| dp::dop853_work_len(n), 1), 31 => dop853_step_call::<T>(a, out), 32 => dop853_norm_call::<T>(a, out),
        33 => dop853_prepare_call::<T>(a, out), 34 => dop853_eval_call::<T>(a, out), 35 => dop853_solve_call::<T>(a, out),
        36 => dop853_dense_call::<T>(a, out), 37 => dop853_event_call::<T>(a, out),
        38 => lens(a, out, |n, _| ra::radau5_work_len(n), 1), 39 => lens(a, out, |n, _| ra::radau5_fd_work_len(n), 1),
        40 => lens(a, out, |n, _| bd::bdf_work_len(n), 1), 41 => lens(a, out, |n, _| bd::bdf_fd_work_len(n), 1),
        42 => bdf_band_len_call(a, out), 43 => radau5_interp_call::<T>(a, out),
        44 => bdf_interp_call::<T>(a, out), 45..=48 => radau5_call::<T>(function, a, out),
        49..=51 => bdf_call::<T>(function, a, out), 52 => bdf_fixed_call::<T>(a, out),
        53 => lens(a, out, |n, _| da::dae_work_len(n), 1), 54 => lens(a, out, |n, _| da::dae_fd_work_len(n), 1),
        55 => dae_band_len_call(a, out), 56 => lens(a, out, |n, _| da::dae_consistent_start_work_len(n), 1),
        57 => lens(a, out, |n, _| da::dae_consistent_start_fd_work_len(n), 1),
        58..=61 => dae_call::<T>(function, a, out), 62 | 63 => dae_start_call::<T>(function, a, out),
        _ => Err(Fault::BadCall("unknown function")),
    }
}
/// The length functions: `count` integers in, one length out (`band_len` takes `n`, `kl`, `ku`).
fn lens(
    a: &mut Args<'_>,
    out: &mut Vec<f64>,
    f: impl Fn(usize, usize) -> usize,
    count: usize,
) -> Res {
    let (x, y) = (a.count()?, if count > 1 { a.count()? } else { 0 });
    let len = if count == 3 {
        la::band_len(x, y, a.count()?)
    } else {
        f(x, y)
    };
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
    let (slot, t0, t1, q, o, n) = (
        a.small()?,
        a.float::<T>()?,
        a.float::<T>()?,
        a.small()?,
        a.options::<T>()?,
        a.count()?,
    );
    let (y, f0) = (a.floats::<T>(n)?, a.floats::<T>(n)?);
    let mut work = zeros::<T>(n.saturating_mul(2))?;
    out.push(control::initial_step(&mut rhs(slot), t0, t1, &y, &f0, q, &o, &mut work)?.to_f64());
    Ok(())
}
fn hermite_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (t, t0, t1, n) = (
        a.float::<T>()?,
        a.float::<T>()?,
        a.float::<T>()?,
        a.count()?,
    );
    let (y0, y1, f0, f1) = (
        a.floats::<T>(n)?,
        a.floats::<T>(n)?,
        a.floats::<T>(n)?,
        a.floats::<T>(n)?,
    );
    let mut o = zeros::<T>(n)?;
    hermite(
        &Accepted {
            t0,
            t1,
            y0: &y0,
            y1: &y1,
            f0: &f0,
            f1: &f1,
        },
        t,
        &mut o,
    );
    emit(out, &o);
    Ok(())
}
fn step_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (m, slot, t, h, n) = (
        a.count()?,
        a.small()?,
        a.float::<T>()?,
        a.float::<T>()?,
        a.count()?,
    );
    let y = a.floats::<T>(n)?;
    let mut k = a.rest::<T>()?;
    let (mut y_new, mut err) = (zeros::<T>(n)?, zeros::<T>(n)?);
    tableau!(m, |tb| step(
        tb,
        &mut rhs(slot),
        t,
        h,
        &y,
        &mut k,
        &mut y_new,
        &mut err
    ))?;
    emit(out, &y_new);
    emit(out, &err);
    Ok(())
}
fn solve_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>, with: bool) -> Res {
    let (m, slot) = (a.count()?, a.small()?);
    let watch = if with { a.small()? } else { 0 };
    let (t0, t1, o, n) = (
        a.float::<T>()?,
        a.float::<T>()?,
        a.options::<T>()?,
        a.count()?,
    );
    let mut y = a.floats::<T>(n)?;
    let stats = tableau!(m, |tb| {
        let mut work = zeros::<T>(solve::work_len(tb.stages(), n))?;
        if with {
            solve::solve_with(
                tb,
                rhs(slot),
                t0,
                t1,
                &mut y,
                &o,
                &mut work,
                observer(watch),
            )
        } else {
            solve(tb, rhs(slot), t0, t1, &mut y, &o, &mut work)
        }
    })?;
    emit(out, &y);
    emit_stats(out, &stats);
    Ok(())
}
fn dense_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (m, slot, t0, o, n, k) = (
        a.count()?,
        a.small()?,
        a.float::<T>()?,
        a.options::<T>()?,
        a.count()?,
        a.count()?,
    );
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
    let (m, slot, t0, t1, o, n) = (
        a.count()?,
        a.small()?,
        a.float::<T>()?,
        a.float::<T>()?,
        a.options::<T>()?,
        a.count()?,
    );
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
    let direction = (-128_i8..=127).find(|v| f64::from(*v).to_bits() == direction.to_bits());
    let direction = direction.ok_or(Fault::BadCall("direction must be -1, 0 or 1"))?;
    let n = a.count()?;
    let mut y = a.floats::<T>(n)?;
    let found = tableau!(m, |tb| {
        let mut work = zeros::<T>(solve::work_len(tb.stages().saturating_add(1), n))?;
        event::solve_event_dir(
            tb,
            rhs(slot),
            guard(g),
            t0,
            t1,
            &mut y,
            &EventOptions::new(&o).with_direction(direction),
            &mut work,
        )
    })?;
    emit(out, &y);
    out.extend([f64::from(u8::from(found.found)), found.t.to_f64()]);
    emit_stats(out, &found.stats);
    Ok(())
}
fn bdf_band_len_call(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (n, kl, ku) = (a.count()?, a.count()?, a.count()?);
    out.push(float_of(bd::bdf_band_work_len(n, kl, ku)));
    Ok(())
}
fn radau5_interp_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (theta, n) = (a.float::<T>()?, a.count()?);
    let (y0, z) = (a.floats::<T>(n)?, a.floats::<T>(n.saturating_mul(3))?);
    let mut o = zeros::<T>(n)?;
    ra::radau5_interp(theta, &y0, &z, &mut o)?;
    emit(out, &o);
    Ok(())
}
fn bdf_interp_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (s, order, n) = (a.float::<T>()?, a.count()?, a.count()?);
    let d = a.floats::<T>(n.saturating_mul(order.saturating_add(1)))?;
    let mut o = zeros::<T>(n)?;
    bd::bdf_interp(s, order, &d, &mut o)?;
    emit(out, &o);
    Ok(())
}
/// A Jacobian callback with one output, the `n * n` matrix by rows.
fn jacobian1<T: Float>(slot: u32) -> impl FnMut(T, &[T], &mut [T]) {
    move |t, y, j| {
        invoke(slot, t, &[from_ref(&t), y], &mut [j]);
    }
}
/// Functions 45 to 48: `radau5` (`f j`), `radau5_fd` (`f`), `radau5_mass` (`f j`, mass) and `radau5_mass_fd` (`f`, mass).
fn radau5_call<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (analytic, massive) = (function == 45 || function == 47, function >= 47);
    let f = a.small()?;
    let j = if analytic { a.small()? } else { 0 };
    let (t0, t1, o, n) = (
        a.float::<T>()?,
        a.float::<T>()?,
        a.options::<T>()?,
        a.count()?,
    );
    let mass = if massive {
        a.floats::<T>(n.saturating_mul(n))?
    } else {
        Vec::new()
    };
    let mut y = a.floats::<T>(n)?;
    let (mut work, mut pivots) = (
        zeros::<T>(ra::radau5_fd_work_len(n))?,
        index_zeros(n.saturating_mul(3))?,
    );
    let span = (t0, t1);
    let stats = match function {
        45 => ra::radau5(
            rhs(f),
            jacobian1(j),
            t0,
            t1,
            &mut y,
            &o,
            &mut work,
            &mut pivots,
        ),
        46 => ra::radau5_fd(rhs(f), t0, t1, &mut y, &o, &mut work, &mut pivots),
        47 => ra::radau5_mass(
            rhs(f),
            jacobian1(j),
            &mass,
            span,
            &mut y,
            &o,
            &mut work,
            &mut pivots,
        ),
        _ => ra::radau5_mass_fd(rhs(f), &mass, span, &mut y, &o, &mut work, &mut pivots),
    }?;
    emit(out, &y);
    emit_stats(out, &stats);
    Ok(())
}
/// Functions 49 to 51: `bdf` (`f j`), `bdf_fd` (`f`) and `bdf_band` (`f j`, `kl`, `ku`).
fn bdf_call<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let f = a.small()?;
    let j = if function == 50 { 0 } else { a.small()? };
    let (t0, t1, o) = (a.float::<T>()?, a.float::<T>()?, a.options::<T>()?);
    let band = if function == 51 {
        (a.count()?, a.count()?)
    } else {
        (0, 0)
    };
    let n = a.count()?;
    let mut y = a.floats::<T>(n)?;
    let len = match function {
        51 => bd::bdf_band_work_len(n, band.0, band.1),
        50 => bd::bdf_fd_work_len(n),
        _ => bd::bdf_work_len(n),
    };
    let (mut work, mut pivots) = (zeros::<T>(len)?, index_zeros(n)?);
    let stats = match function {
        49 => bd::bdf(
            rhs(f),
            jacobian1(j),
            t0,
            t1,
            &mut y,
            &o,
            &mut work,
            &mut pivots,
        ),
        50 => bd::bdf_fd(rhs(f), t0, t1, &mut y, &o, &mut work, &mut pivots),
        _ => bd::bdf_band(
            rhs(f),
            jacobian1(j),
            band,
            (t0, t1),
            &mut y,
            &o,
            &mut work,
            &mut pivots,
        ),
    }?;
    emit(out, &y);
    emit_stats(out, &stats);
    Ok(())
}
fn dae_band_len_call(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (n, kl, ku) = (a.count()?, a.count()?, a.count()?);
    out.push(float_of(da::dae_band_work_len(n, kl, ku)));
    Ok(())
}
fn dae_res<T: Float>(slot: u32) -> impl FnMut(T, &[T], &[T], &mut [T]) {
    move |t, y, yp, f| {
        invoke(slot, t, &[from_ref(&t), y, yp], &mut [f]);
    }
}
fn dae_jac<T: Float>(slot: u32) -> impl FnMut(T, &[T], &[T], T, &mut [T]) {
    move |t, y, yp, c, j| {
        invoke(slot, t, &[from_ref(&t), y, yp, from_ref(&c)], &mut [j]);
    }
}
fn flags(a: &mut Args<'_>, n: usize) -> Result<Vec<bool>, Fault> {
    Ok(a.take(n)?.iter().map(|v| nonzero(*v)).collect())
}
/// Functions 58 to 61: `dae` (`f j`, `t0 t1`, options, `n`, `y yp`), `dae_fd` (`f`), `dae_band` (`f j`, `kl`, `ku` before `n`)
/// and `dae_differential` (`f j`, `n`, then `n` flags before `y yp`).
fn dae_call<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let f = a.small()?;
    let j = if function == 59 { 0 } else { a.small()? };
    let (t0, t1, o) = (a.float::<T>()?, a.float::<T>()?, a.options::<T>()?);
    let band = if function == 60 {
        (a.count()?, a.count()?)
    } else {
        (0, 0)
    };
    let n = a.count()?;
    let mask = if function == 61 {
        flags(a, n)?
    } else {
        Vec::new()
    };
    let (mut y, mut yp) = (a.floats::<T>(n)?, a.floats::<T>(n)?);
    let len = match function {
        60 => da::dae_band_work_len(n, band.0, band.1),
        59 => da::dae_fd_work_len(n),
        _ => da::dae_work_len(n),
    };
    let (mut work, mut pivots) = (zeros::<T>(len)?, index_zeros(n)?);
    let state = (&mut y[..], &mut yp[..]);
    let mem = (&mut work[..], &mut pivots[..]);
    let stats = match function {
        58 => da::dae(
            dae_res(f),
            dae_jac(j),
            (t0, t1),
            state.0,
            state.1,
            &o,
            mem.0,
            mem.1,
        ),
        59 => da::dae_fd(dae_res(f), (t0, t1), state, &o, mem),
        60 => da::dae_band(dae_res(f), dae_jac(j), band, (t0, t1), state, &o, mem),
        _ => da::dae_differential(dae_res(f), dae_jac(j), &mask, (t0, t1), state, &o, mem),
    }?;
    emit(out, &y);
    emit(out, &yp);
    emit_stats(out, &stats);
    Ok(())
}
/// Functions 62 and 63: `dae_consistent_start` (`f j`, `t0`, options, `n`, `n` flags, `y yp`) and `dae_consistent_start_fd` (`f`).
fn dae_start_call<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let f = a.small()?;
    let j = if function == 62 { a.small()? } else { 0 };
    let (t0, o, n) = (a.float::<T>()?, a.options::<T>()?, a.count()?);
    let mask = flags(a, n)?;
    let (mut y, mut yp) = (a.floats::<T>(n)?, a.floats::<T>(n)?);
    let len = if function == 62 {
        da::dae_consistent_start_work_len(n)
    } else {
        da::dae_consistent_start_fd_work_len(n)
    };
    let (mut work, mut pivots) = (zeros::<T>(len)?, index_zeros(n)?);
    let state = (&mut y[..], &mut yp[..]);
    let mem = (&mut work[..], &mut pivots[..]);
    let stats = if function == 62 {
        da::dae_consistent_start(dae_res(f), dae_jac(j), t0, state, &mask, &o, mem)
    } else {
        da::dae_consistent_start_fd(dae_res(f), t0, state, &mask, &o, mem)
    }?;
    emit(out, &y);
    emit(out, &yp);
    emit_stats(out, &stats);
    Ok(())
}
/// Function 52: `bdf_fixed` (`f j`, `order`, `steps`, `t0`, `h`, `n`, then the history of `n * (order + 1)` values and `y`).
fn bdf_fixed_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (f, j) = (a.small()?, a.small()?);
    let (order, steps) = (a.count()?, a.small()?);
    let (t0, h, n) = (a.float::<T>()?, a.float::<T>()?, a.count()?);
    let hist = a.floats::<T>(n.saturating_mul(order.saturating_add(1)))?;
    let mut y = a.floats::<T>(n)?;
    let (mut work, mut pivots) = (zeros::<T>(bd::bdf_work_len(n))?, index_zeros(n)?);
    bd::bdf_fixed(
        (order, steps),
        rhs(f),
        jacobian1(j),
        (t0, h),
        &hist,
        &mut y,
        &mut work,
        &mut pivots,
    )?;
    emit(out, &y);
    Ok(())
}
fn dop853_step_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (slot, t, h, n) = (a.small()?, a.float::<T>()?, a.float::<T>()?, a.count()?);
    let y = a.floats::<T>(n)?;
    let mut k = a.rest::<T>()?;
    let (mut y_new, mut err5, mut err3) = (zeros::<T>(n)?, zeros::<T>(n)?, zeros::<T>(n)?);
    dp::dop853_step(
        &mut rhs(slot),
        t,
        h,
        &y,
        &mut k,
        &mut y_new,
        &mut err5,
        &mut err3,
    )?;
    emit(out, &y_new);
    emit(out, &err5);
    emit(out, &err3);
    emit(out, &k);
    Ok(())
}
fn dop853_norm_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (atol, rtol, n) = (a.float::<T>()?, a.float::<T>()?, a.count()?);
    let (e5, e3) = (a.floats::<T>(n)?, a.floats::<T>(n)?);
    let (y0, y1) = (a.floats::<T>(n)?, a.floats::<T>(n)?);
    out.push(dp::dop853_error_norm(&e5, &e3, &y0, &y1, atol, rtol).to_f64());
    Ok(())
}
fn dop853_prepare_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (slot, t, h, n) = (a.small()?, a.float::<T>()?, a.float::<T>()?, a.count()?);
    let (y, y_new) = (a.floats::<T>(n)?, a.floats::<T>(n)?);
    let mut k = a.rest::<T>()?;
    let mut rc = zeros::<T>(n.saturating_mul(7))?;
    dp::dop853_dense_prepare(&mut rhs(slot), t, h, &y, &y_new, &mut k, &mut rc)?;
    emit(out, &rc);
    Ok(())
}
fn dop853_eval_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (t0, h, t, n) = (
        a.float::<T>()?,
        a.float::<T>()?,
        a.float::<T>()?,
        a.count()?,
    );
    let y0 = a.floats::<T>(n)?;
    let rc = a.floats::<T>(n.saturating_mul(7))?;
    let mut o = zeros::<T>(n)?;
    dp::dop853_dense_eval(t0, h, &y0, &rc, t, &mut o);
    emit(out, &o);
    Ok(())
}
fn dop853_solve_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (slot, t0, t1, o, n) = (
        a.small()?,
        a.float::<T>()?,
        a.float::<T>()?,
        a.options::<T>()?,
        a.count()?,
    );
    let mut y = a.floats::<T>(n)?;
    let mut work = zeros::<T>(dp::dop853_work_len(n))?;
    let stats = dp::dop853_solve(rhs(slot), t0, t1, &mut y, &o, &mut work)?;
    emit(out, &y);
    emit_stats(out, &stats);
    Ok(())
}
fn dop853_dense_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (slot, t0, o, n, k) = (
        a.small()?,
        a.float::<T>()?,
        a.options::<T>()?,
        a.count()?,
        a.count()?,
    );
    let (mut y, t_out) = (a.floats::<T>(n)?, a.floats::<T>(k)?);
    let mut y_out = zeros::<T>(n.saturating_mul(k))?;
    let mut work = zeros::<T>(dp::dop853_work_len(n))?;
    let stats = dp::dop853_solve_dense(rhs(slot), t0, &mut y, &t_out, &mut y_out, &o, &mut work)?;
    emit(out, &y_out);
    emit(out, &y);
    emit_stats(out, &stats);
    Ok(())
}
fn dop853_event_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (slot, g, t0, t1, o, n) = (
        a.small()?,
        a.small()?,
        a.float::<T>()?,
        a.float::<T>()?,
        a.options::<T>()?,
        a.count()?,
    );
    let mut y = a.floats::<T>(n)?;
    let mut work = zeros::<T>(dp::dop853_work_len(n.saturating_add(1)))?;
    let found = dp::dop853_solve_event(rhs(slot), guard(g), t0, t1, &mut y, &o, &mut work)?;
    emit(out, &y);
    out.extend([f64::from(u8::from(found.found)), found.t.to_f64()]);
    emit_stats(out, &found.stats);
    Ok(())
}
fn fixed_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>, richardson: bool) -> Res {
    let (m, slot, t0, t1, steps, n) = (
        a.count()?,
        a.small()?,
        a.float::<T>()?,
        a.float::<T>()?,
        a.small()?,
        a.count()?,
    );
    let (mut y, mut err) = (a.floats::<T>(n)?, zeros::<T>(n)?);
    let stats = tableau!(m, |tb| {
        let mut work = zeros::<T>(fixed::richardson_work_len(tb.stages(), n))?;
        if richardson {
            fixed::solve_fixed_richardson(tb, rhs(slot), t0, t1, steps, &mut y, &mut err, &mut work)
        } else {
            fixed::solve_fixed(tb, rhs(slot), t0, t1, steps, &mut y, &mut work)
        }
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
    let mut pivots = index_zeros(n)?;
    la::lu_factor(&mut m, n, &mut pivots)?;
    emit(out, &m);
    out.extend(pivots.into_iter().map(float_of));
    Ok(())
}
fn lu_solve<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let n = a.count()?;
    let (m, p, mut b) = (
        a.floats::<T>(n.saturating_mul(n))?,
        a.indexes(n)?,
        a.floats::<T>(n)?,
    );
    la::lu_solve(&m, n, &p, &mut b)?;
    emit(out, &b);
    Ok(())
}
fn lu_solve_t<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let n = a.count()?;
    let (m, p, mut b) = (
        a.floats::<T>(n.saturating_mul(n))?,
        a.indexes(n)?,
        a.floats::<T>(n)?,
    );
    la::lu_solve_transpose(&m, n, &p, &mut b)?;
    emit(out, &b);
    Ok(())
}
fn band_factor<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (n, kl, ku) = (a.count()?, a.count()?, a.count()?);
    let mut ab = a.floats::<T>(la::band_len(n, kl, ku))?;
    let mut pivots = index_zeros(n)?;
    la::band_lu_factor(&mut ab, n, kl, ku, &mut pivots)?;
    emit(out, &ab);
    out.extend(pivots.into_iter().map(float_of));
    Ok(())
}
fn band_solve<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (n, kl, ku) = (a.count()?, a.count()?, a.count()?);
    let (ab, p, mut b) = (
        a.floats::<T>(la::band_len(n, kl, ku))?,
        a.indexes(n)?,
        a.floats::<T>(n)?,
    );
    la::band_lu_solve(&ab, n, kl, ku, &p, &mut b)?;
    emit(out, &b);
    Ok(())
}
/// `lu_det` (19), `band_lu_det` (21), `matrix_norm1` (22) and `lu_rcond1` (23): one value out.
fn scalar_linalg<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let n = a.count()?;
    let (kl, ku) = if function == 21 {
        (a.count()?, a.count()?)
    } else {
        (0, 0)
    };
    let anorm = if function == 23 {
        a.float::<T>()?
    } else {
        T::ZERO
    };
    let m = a.floats::<T>(if function == 21 {
        la::band_len(n, kl, ku)
    } else {
        n.saturating_mul(n)
    })?;
    let p = if function == 22 {
        Vec::new()
    } else {
        a.indexes(n)?
    };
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
    let (mut jy, mut jt, mut work) = (
        zeros::<T>(n.saturating_mul(n))?,
        zeros::<T>(n)?,
        zeros::<T>(n.saturating_mul(2))?,
    );
    rb::fd_jacobian(&mut rhs(slot), t, &y, &f0, &mut jy, &mut jt, &mut work)?;
    emit(out, &jy);
    emit(out, &jt);
    Ok(())
}
fn rosenbrock_step<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Res {
    let (f, j, t, h, n) = (
        a.small()?,
        a.small()?,
        a.float::<T>()?,
        a.float::<T>()?,
        a.count()?,
    );
    let y = a.floats::<T>(n)?;
    let (mut o, mut work, mut pivots) = (
        zeros::<T>(n.saturating_mul(2))?,
        zeros::<T>(rb::rosenbrock23_work_len(n))?,
        index_zeros(n)?,
    );
    rb::rosenbrock23_step(
        &mut rhs(f),
        &mut jacobian(j),
        t,
        h,
        &y,
        &mut o,
        &mut work,
        &mut pivots,
    )?;
    emit(out, &o);
    Ok(())
}
fn rosenbrock_call<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>, analytic: bool) -> Res {
    let (f, j) = (a.small()?, if analytic { a.small()? } else { 0 });
    let (t0, t1, o, n) = (
        a.float::<T>()?,
        a.float::<T>()?,
        a.options::<T>()?,
        a.count()?,
    );
    let mut y = a.floats::<T>(n)?;
    let (mut work, mut pivots) = (
        zeros::<T>(rb::rosenbrock23_fd_work_len(n))?,
        index_zeros(n)?,
    );
    let stats = if analytic {
        rb::rosenbrock23(
            rhs(f),
            jacobian(j),
            t0,
            t1,
            &mut y,
            &o,
            &mut work,
            &mut pivots,
        )
    } else {
        rb::rosenbrock23_fd(rhs(f), t0, t1, &mut y, &o, &mut work, &mut pivots)
    }?;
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
        let done = if single {
            call::<f32>(function, &s.args, &mut s.result)
        } else {
            call::<f64>(function, &s.args, &mut s.result)
        };
        s.detail = match done {
            Ok(()) => EMPTY,
            Err(Fault::BadCall(_)) => RmOdeErrorDetail {
                code: RM_ODE_WASM_BAD_CALL,
                ..EMPTY
            },
            Err(Fault::Core(c)) => c.detail(),
        };
        s.detail.code
    })
}
/// Sizes the argument list to `count` values and returns its address; 0 when `count` is above 16777216.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_args(count: u32) -> u32 {
    let Some(count) = usize::try_from(count).ok().filter(|c| *c <= LIMIT) else {
        return 0;
    };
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
    usize::try_from(function)
        .ok()
        .and_then(|f| FUNCTION_NAMES.get(f))
        .map_or(0, |name| address(name.as_ptr()))
}
/// Returns the address of the NUL-terminated name of a status.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_status_name(status: i32) -> u32 {
    address(if status == RM_ODE_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        ricemath_ode_capi::rm_ode_error_kind_name(status)
    })
}
/// Returns the address of the NUL-terminated version of the core crate.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_wasm_version() -> u32 {
    address(ricemath_ode_capi::rm_ode_version())
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    const OPTS: [f64; 5] = [1e-3, 1e-6, 0.0, f64::INFINITY, 100_000.0];
    fn at(io: &[f64], i: usize) -> f64 { io.get(i).copied().unwrap_or(0.0) }
    fn put(io: &mut [f64], at: usize, vals: &[f64]) { io.iter_mut().skip(at).zip(vals).for_each(|(d, v)| *d = *v); }
    /// The test host: slot 0 is `y' = (y1, -y0)`, slot 1 its Jacobian, slot 2 the event function `y0`, slot 3 an observer that never stops.
    pub(super) fn stub(slot: u32, _x: f64) -> f64 {
        IO.with(|io| {
            let mut io = io.borrow_mut();
            let (y0, y1) = (at(&io, 1), at(&io, 2));
            match slot {
                0 => { put(&mut io, 3, &[y1, -y0]); 0.0 }
                1 => { put(&mut io, 3, &[0.0, 1.0, -1.0, 0.0, 0.0, 0.0]); 0.0 }
                2 => y0,
                _ => 0.0,
            }
        })
    }
    fn f<T: Float>(_: T, y: &[T], dy: &mut [T]) { if let ([a, b], [da, db]) = (y, dy) { *da = *b; *db = T::ZERO - *a; } }
    fn jac<T: Float>(_: T, _: &[T], jy: &mut [T], jt: &mut [T]) { jy.copy_from_slice(&[T::ZERO, T::ONE, T::ZERO - T::ONE, T::ZERO]); jt.fill(T::ZERO); }
    fn g<T: Float>(_: T, y: &[T]) -> T { y.first().copied().unwrap_or(T::ZERO) }
    fn same(a: &[f64], b: &[f64]) -> bool { a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits()) }
    fn st(s: &Stats) -> Vec<f64> { let mut v = Vec::new(); emit_stats(&mut v, s); v }
    fn check<T: Float>(function: u32, args: &[f64], want: &[f64]) {
        let mut out = Vec::new();
        let done = call::<T>(function, args, &mut out);
        assert!(done.is_ok(), "function {function} failed: {done:?}");
        assert!(same(&out, want), "function {function}: {out:?} != {want:?}");
    }
    fn cat(parts: &[&[f64]]) -> Vec<f64> { parts.concat() }
    fn all_linalg<T: Float>() {
        let t = T::from_f64;
        let v = |x: &[f64]| -> Vec<T> { x.iter().map(|a| t(*a)).collect() };
        let w = |x: &[T]| -> Vec<f64> { x.iter().map(|a| a.to_f64()).collect() };
        let c = |a: &[&[f64]]| cat(a);
        let mut lu = v(&[4.0, 3.0, 6.0, 3.0]);
        let mut piv = [0_usize; 2];
        let _ = la::lu_factor(&mut lu, 2, &mut piv);
        let pf: Vec<f64> = piv.iter().map(|p| float_of(*p)).collect();
        check::<T>(14, &[2.0, 4.0, 3.0, 6.0, 3.0], &c(&[&w(&lu), &pf]));
        let mut b = v(&[1.0, 2.0]);
        let _ = la::lu_solve(&lu, 2, &piv, &mut b);
        let (lua, lub) = (w(&lu), [1.0, 2.0]);
        check::<T>(15, &c(&[&[2.0], &lua, &pf, &lub]), &w(&b));
        b = v(&lub);
        let _ = la::lu_solve_transpose(&lu, 2, &piv, &mut b);
        check::<T>(20, &c(&[&[2.0], &lua, &pf, &lub]), &w(&b));
        check::<T>(19, &c(&[&[2.0], &lua, &pf]), &[la::lu_det(&lu, 2, &piv).map_or(0.0, Float::to_f64)]);
        check::<T>(22, &c(&[&[2.0], &[4.0, 3.0, 6.0, 3.0]]), &[la::matrix_norm1(&v(&[4.0, 3.0, 6.0, 3.0]), 2).map_or(0.0, Float::to_f64)]);
        let rc = la::lu_rcond1(&lu, 2, &piv, t(9.0), &mut [T::ZERO; 4]).map_or(0.0, Float::to_f64);
        check::<T>(23, &c(&[&[2.0, 9.0], &lua, &pf]), &[rc]);
        check::<T>(16, &[3.0, 1.0, 1.0], &[float_of(la::band_len(3, 1, 1))]);
        let mut ab = v(&[5.0, 7.0, 9.0, 11.0, 13.0, 17.0, 19.0, 23.0, 29.0, 31.0, 37.0, 41.0]);
        assert_eq!(ab.len(), la::band_len(3, 1, 1));
        let abf = w(&ab);
        let mut piv3 = [0_usize; 3];
        let _ = la::band_lu_factor(&mut ab, 3, 1, 1, &mut piv3);
        let p3: Vec<f64> = piv3.iter().map(|p| float_of(*p)).collect();
        check::<T>(17, &c(&[&[3.0, 1.0, 1.0], &abf]), &c(&[&w(&ab), &p3]));
        let (abw, mut b3) = (w(&ab), v(&[1.0, 2.0, 3.0]));
        let _ = la::band_lu_solve(&ab, 3, 1, 1, &piv3, &mut b3);
        check::<T>(18, &c(&[&[3.0, 1.0, 1.0], &abw, &p3, &[1.0, 2.0, 3.0]]), &w(&b3));
        check::<T>(21, &c(&[&[3.0, 1.0, 1.0], &abw, &p3]), &[la::band_lu_det(&ab, 3, 1, 1, &piv3).map_or(0.0, Float::to_f64)]);
    }
    fn all<T: Float>() {
        let t = |x: f64| T::from_f64(x);
        let v = |x: &[f64]| -> Vec<T> { x.iter().map(|a| t(*a)).collect() };
        let w = |x: &[T]| -> Vec<f64> { x.iter().map(|a| a.to_f64()).collect() };
        let o = Options::<T>::default();
        let (m, mut y) = (&DOPRI5, v(&[1.0, 0.0]));
        let stages = m.stages();
        let c = |a: &[&[f64]]| cat(a);
        let (e, y0, y1) = ([1e-4, 2e-4], [1.0, 2.0], [1.1, 2.1]);
        check::<T>(0, &c(&[&[1e-6, 1e-3, 2.0], &e, &y0, &y1]), &[control::error_norm(&v(&e), &v(&y0), &v(&y1), t(1e-6), t(1e-3)).to_f64()]);
        let h = control::initial_step(&mut f, t(0.0), t(1.0), &y, &v(&[0.0, -1.0]), 5, &o, &mut [T::ZERO; 4]).map_or(0.0, Float::to_f64);
        check::<T>(1, &c(&[&[0.0, 0.0, 1.0, 5.0], &OPTS, &[2.0, 1.0, 0.0, 0.0, -1.0]]), &[h]);
        let (a0, a1, d0, d1) = ([1.0, 0.0], [0.9, 0.1], [0.0, -1.0], [0.1, -0.9]);
        let mut hv = [T::ZERO; 2];
        hermite(&Accepted { t0: t(0.0), t1: t(0.1), y0: &v(&a0), y1: &v(&a1), f0: &v(&d0), f1: &v(&d1) }, t(0.05), &mut hv);
        check::<T>(2, &c(&[&[0.05, 0.0, 0.1, 2.0], &a0, &a1, &d0, &d1]), &w(&hv));
        let (mut k, mut yn, mut er) = (vec![T::ZERO; 2 * stages + 2], [T::ZERO; 2], [T::ZERO; 2]);
        f(t(0.0), &y, &mut k);
        let kk = w(&k);
        let _ = step(m, &mut f, t(0.0), t(0.1), &y, &mut k, &mut yn, &mut er);
        check::<T>(3, &c(&[&[1.0, 0.0, 0.0, 0.1, 2.0, 1.0, 0.0], &kk]), &c(&[&w(&yn), &w(&er)]));
        check::<T>(4, &[7.0, 2.0], &[18.0]);
        let mut work = vec![T::ZERO; solve::work_len(stages, 2)];
        let s = solve(m, f, t(0.0), t(1.0), &mut y, &o, &mut work).map_or(vec![], |s| st(&s));
        let (solve_args, state) = (c(&[&[1.0, 0.0, 0.0, 1.0], &OPTS, &[2.0, 1.0, 0.0]]), w(&y));
        check::<T>(5, &solve_args, &c(&[&state, &s]));
        y = v(&[1.0, 0.0]);
        let s = solve::solve_with(m, f, t(0.0), t(1.0), &mut y, &o, &mut work, |_: &Accepted<'_, T>| false).map_or(vec![], |s| st(&s));
        check::<T>(6, &c(&[&[1.0, 0.0, 3.0, 0.0, 1.0], &OPTS, &[2.0, 1.0, 0.0]]), &c(&[&w(&y), &s]));
        y = v(&[1.0, 0.0]);
        let (mut yo, tt) = ([T::ZERO; 4], [0.5, 1.0]);
        let s = dense::solve_dense(m, f, t(0.0), &mut y, &v(&tt), &mut yo, &o, &mut work).map_or(vec![], |s| st(&s));
        check::<T>(7, &c(&[&[1.0, 0.0, 0.0], &OPTS, &[2.0, 2.0, 1.0, 0.0], &tt]), &c(&[&w(&yo), &w(&y), &s]));
        y = v(&[1.0, 0.0]);
        let mut integral = v(&[0.0, 0.0]);
        let s = dense::solve_integral(m, f, t(0.0), t(1.0), &mut y, &mut integral, &o, &mut work).map_or(vec![], |s| st(&s));
        check::<T>(8, &c(&[&[1.0, 0.0, 0.0, 1.0], &OPTS, &[2.0, 1.0, 0.0, 0.0, 0.0], ]), &c(&[&w(&y), &w(&integral), &s]));
        y = v(&[1.0, 0.0]);
        let mut work = vec![T::ZERO; solve::work_len(stages + 1, 2)];
        let ev = event::solve_event(m, f, g, t(0.0), t(3.0), &mut y, &o, &mut work);
        let ev = ev.map_or(vec![], |e| c(&[&w(&y), &[f64::from(u8::from(e.found)), e.t.to_f64()], &st(&e.stats)]));
        check::<T>(9, &c(&[&[1.0, 0.0, 2.0, 0.0, 3.0], &OPTS, &[2.0, 1.0, 0.0]]), &ev);
        check::<T>(10, &c(&[&[1.0, 0.0, 2.0, 0.0, 3.0], &OPTS, &[0.0, 2.0, 1.0, 0.0]]), &ev);
        y = v(&[1.0, 0.0]);
        let mut work = vec![T::ZERO; fixed::richardson_work_len(stages, 2)];
        let s = fixed::solve_fixed(m, f, t(0.0), t(1.0), 10, &mut y, &mut work).map_or(vec![], |s| st(&s));
        check::<T>(11, &[1.0, 0.0, 0.0, 1.0, 10.0, 2.0, 1.0, 0.0], &c(&[&w(&y), &s]));
        check::<T>(12, &[7.0, 2.0], &[22.0]);
        y = v(&[1.0, 0.0]);
        let mut err = [T::ZERO; 2];
        let s = fixed::solve_fixed_richardson(m, f, t(0.0), t(1.0), 10, &mut y, &mut err, &mut work).map_or(vec![], |s| st(&s));
        check::<T>(13, &[1.0, 0.0, 0.0, 1.0, 10.0, 2.0, 1.0, 0.0], &c(&[&w(&y), &w(&err), &s]));
        all_linalg::<T>();
        check::<T>(24, &[2.0], &[float_of(rb::rosenbrock23_work_len(2))]);
        check::<T>(28, &[2.0], &[float_of(rb::rosenbrock23_fd_work_len(2))]);
        let (mut jy, mut jt) = ([T::ZERO; 4], [T::ZERO; 2]);
        let _ = rb::fd_jacobian(&mut f, t(0.0), &y, &v(&[0.0, -1.0]), &mut jy, &mut jt, &mut [T::ZERO; 4]);
        check::<T>(25, &c(&[&[0.0, 0.0, 2.0], &w(&y), &[0.0, -1.0]]), &c(&[&w(&jy), &w(&jt)]));
        y = v(&[1.0, 0.0]);
        let (mut out, mut work, mut pv) = ([T::ZERO; 4], vec![T::ZERO; rb::rosenbrock23_fd_work_len(2)], [0_usize; 2]);
        let _ = rb::rosenbrock23_step(&mut f, &mut jac, t(0.0), t(0.1), &y, &mut out, &mut work, &mut pv);
        check::<T>(26, &[0.0, 1.0, 0.0, 0.1, 2.0, 1.0, 0.0], &w(&out));
        let s = rb::rosenbrock23(f, jac, t(0.0), t(1.0), &mut y, &o, &mut work, &mut pv).map_or(vec![], |s| st(&s));
        check::<T>(27, &c(&[&[0.0, 1.0, 0.0, 1.0], &OPTS, &[2.0, 1.0, 0.0]]), &c(&[&w(&y), &s]));
        y = v(&[1.0, 0.0]);
        let s = rb::rosenbrock23_fd(f, t(0.0), t(1.0), &mut y, &o, &mut work, &mut pv).map_or(vec![], |s| st(&s));
        check::<T>(29, &c(&[&[0.0, 0.0, 1.0], &OPTS, &[2.0, 1.0, 0.0]]), &c(&[&w(&y), &s]));
        let _ = jac::<T>;
    }
    #[test]
    fn every_function_gives_the_core_bits_f64() { all::<f64>(); }
    #[test]
    fn every_function_gives_the_core_bits_f32() { all::<f32>(); }
    fn status(function: u32, args: &[f64]) -> (i32, Vec<u8>, usize) {
        STATE.with(|s| s.borrow_mut().args = args.to_vec());
        let code = run(function, false);
        STATE.with(|s| {
            let s = s.borrow();
            (code, s.detail.field.iter().flat_map(|c| c.to_ne_bytes()).collect(), s.result.len())
        })
    }
    #[test]
    fn core_errors_give_their_c_code_and_field() {
        let bad = [-1.0, 1e-6, 0.0, f64::INFINITY, 100.0];
        let cases: [(u32, Vec<f64>, i32, &[u8]); 7] = [
            (1, cat(&[&[0.0, f64::NAN, 1.0, 5.0], &OPTS, &[1.0, 1.0, 0.0]]), 1, b"t0\0"),
            (5, cat(&[&[1.0, 0.0, 0.0, 1.0], &bad, &[1.0, 1.0]]), 1, b"rtol\0"),
            (14, vec![2.0, 0.0, 0.0, 0.0, 0.0], 5, b"\0"),
            (11, cat(&[&[1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0]]), 1, b"steps\0"),
            (9, cat(&[&[1.0, 0.0, 2.0, 0.0, 1.0], &bad, &[1.0, 1.0]]), 1, b"rtol\0"),
            (29, cat(&[&[0.0, 0.0, 1.0], &bad, &[1.0, 1.0]]), 1, b"rtol\0"),
            (3, vec![1.0, 0.0, 0.0, 0.1, 1.0, 1.0], 1, b"k\0"),
        ];
        for (function, args, code, field) in cases {
            let (got, name, len) = status(function, &args);
            assert_eq!((got, len), (code, 0), "function {function}");
            assert!(name.starts_with(field), "function {function}: {name:?}");
        }
    }
    #[test]
    fn a_wrong_call_gives_100_and_an_empty_result() {
        for function in 0..=64 {
            assert_eq!(status(function, &[]).0, RM_ODE_WASM_BAD_CALL, "function {function}");
        }
        let (code, _, len) = status(4, &[1.0, 2.0, 3.0]);
        assert_eq!((code, len), (RM_ODE_WASM_BAD_CALL, 0));
        assert_eq!(status(99, &[1.0, 2.0]).0, RM_ODE_WASM_BAD_CALL);
        assert_eq!(status(4, &[1.5, 2.0]).0, RM_ODE_WASM_BAD_CALL);
        let mut out = vec![1.0];
        assert!(matches!(call::<f64>(4, &vec![0.0; LIMIT + 1], &mut out), Err(Fault::BadCall(_))));
        assert_eq!(out, Vec::<f64>::new());
    }
    #[test]
    fn the_name_table_has_the_function_count() {
        assert_eq!(FUNCTION_NAMES.len(), 64);
        assert_eq!(rm_ode_wasm_function_count(), 64);
        assert!(FUNCTION_NAMES.iter().enumerate().all(|(i, a)| FUNCTION_NAMES.iter().skip(i + 1).all(|b| a != b)));
        assert_eq!(rm_ode_wasm_function_name(64), 0);
        assert_eq!(rm_ode_wasm_args(16_777_217), 0);
    }
}
