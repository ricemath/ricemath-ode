//! Thin C layer over `ricemath-ode`: no formulas. Status is zero, kind + 256 * (argument position + 1), or kind alone; optional caller-owned error details.
//! Callers own every aligned slice; writable outputs must not overlap borrowed inputs.
//! Null is rejected even for empty slices. No state or allocation; `no_std` without `std`.
#![cfg_attr(not(feature = "std"), no_std)]
// Hosted static and dynamic libraries need a panic runtime even without the std feature.
// Firmware supplies the handler below; the wrapper and core still use no_std APIs.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std as _;
use core::ffi::{c_char, c_void};
use ricemath_ode::fixed::{EULER, HEUN, MIDPOINT, RALSTON, RK38, SSPRK3};
use ricemath_ode::{Accepted, BS23, CASH_KARP, DOPRI5, Error, Float, Options, RK4, RKF45, Stats};
// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
#[rustfmt::skip]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! { loop { core::hint::spin_loop(); } }
macro_rules! codes {
    ($($name:ident = $value:expr, $doc:literal;)*) => { $(#[doc = $doc] pub const $name: i32 = $value;)* };
}
codes! {
    RM_ODE_OK = 0, "Success."; RM_ODE_INVALID_INPUT = 1, "Invalid input."; RM_ODE_STEP_SIZE_TOO_SMALL = 2, "Step size below time resolution."; RM_ODE_TOO_MANY_STEPS = 3, "Step limit reached.";
    RM_ODE_NON_FINITE_VALUE = 4, "Non-finite derivative."; RM_ODE_SINGULAR_MATRIX = 5, "Singular matrix."; RM_ODE_NULL_POINTER = 6, "Null pointer or callback."; RM_ODE_PANIC = 7, "Caught Rust panic.";
    RM_ODE_UNKNOWN_ERROR = 8, "Unrecognized core error variant."; RM_ODE_METHOD_BS23 = 0, "Bogacki-Shampine 3(2)."; RM_ODE_METHOD_DOPRI5 = 1, "Dormand-Prince 5(4)."; RM_ODE_METHOD_RKF45 = 2, "Fehlberg 4(5).";
    RM_ODE_METHOD_CASH_KARP = 3, "Cash-Karp 5(4)."; RM_ODE_METHOD_RK4 = 4, "Classical Runge-Kutta 4.";
    RM_ODE_METHOD_EULER = 5, "Fixed-step euler method.";
    RM_ODE_METHOD_MIDPOINT = 6, "Fixed-step midpoint method.";
    RM_ODE_METHOD_HEUN = 7, "Fixed-step heun method.";
    RM_ODE_METHOD_RALSTON = 8, "Fixed-step ralston method.";
    RM_ODE_METHOD_SSPRK3 = 9, "Fixed-step ssprk3 method.";
    RM_ODE_METHOD_RK38 = 10, "Fixed-step rk38 method.";
}
macro_rules! c_struct {
    ($doc:literal, $name:ident $(<$t:ident>)?, [$($derive:ident),*], {$($field:ident: $ty:ty => $help:literal),*}) => {
        #[doc = $doc] #[repr(C)] #[derive(Clone, Copy, Debug, $($derive),*)]
        pub struct $name $(<$t>)? { $(#[doc = $help] pub $field: $ty),* }
    };
}
c_struct!("C options with the core defaults.", RmOdeOptions<T>, [PartialEq], {
    rtol: T => "Relative tolerance.", atol: T => "Absolute tolerance.",
    first_step: T => "Initial step magnitude; zero selects automatic estimation.", max_step: T => "Maximum step magnitude.", max_steps: u32 => "Maximum attempted steps."
});
c_struct!("Solver counters.", RmOdeStats, [PartialEq, Eq, Default], {
    steps: u32 => "Attempted steps.", accepted: u32 => "Accepted steps.",
    rejected: u32 => "Rejected steps.", evaluations: u32 => "Right-hand-side calls.", jacobians: u32 => "Jacobian calls."
});
c_struct!("Event result.", RmOdeEvent<T>, [PartialEq], {
    t: T => "Event time or integration endpoint.", found: i32 => "Nonzero when an event was found.", stats: RmOdeStats => "Solver counters."
});
c_struct!("Borrowed accepted step; each array has n entries.", RmOdeAccepted<T>, [], {
    t0: T => "Start time.", t1: T => "End time.", y0: *const T => "Initial state.", y1: *const T => "Final state.",
    f0: *const T => "Initial derivative.", f1: *const T => "Final derivative.", n: usize => "Array length."
});
/// RHS callback: must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeRhs<T> =
    Option<unsafe extern "C" fn(t: T, y: *const T, dy: *mut T, n: usize, ctx: *mut c_void)>;
/// Jacobian callback: row-major `dfdy` has `n*n` entries, `dfdt` has `n`.
/// Must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeJac<T> = Option<
    unsafe extern "C" fn(t: T, y: *const T, dfdy: *mut T, dfdt: *mut T, n: usize, ctx: *mut c_void),
>;
/// Jacobian callback of the stiff solvers: row-major `dfdy` has `n*n` entries (band layout for the band solver).
/// Must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeJacobian<T> =
    Option<unsafe extern "C" fn(t: T, y: *const T, dfdy: *mut T, n: usize, ctx: *mut c_void)>;
/// Radau IIA observer: called after each accepted step with `y0` (n entries) and the stage increments `z` (3*n entries).
/// Must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeRadauObserver<T> = Option<
    unsafe extern "C" fn(t0: T, t1: T, y0: *const T, z: *const T, n: usize, ctx: *mut c_void),
>;
/// BDF observer: called after each accepted step with the order and `order + 1` rows of `n` backward differences `d`.
/// Must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeBdfObserver<T> = Option<
    unsafe extern "C" fn(t0: T, t1: T, order: usize, d: *const T, n: usize, ctx: *mut c_void),
>;
/// DAE residual callback F(t, y, yp) = 0: `out` has `n` entries. Must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeResidual<T> = Option<
    unsafe extern "C" fn(t: T, y: *const T, yp: *const T, out: *mut T, n: usize, ctx: *mut c_void),
>;
/// DAE Jacobian callback: writes dF/dy + c dF/dyp (row-major `n*n`, band layout for the band solver) into `out`.
/// Must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeDaeJacobian<T> = Option<
    unsafe extern "C" fn(
        t: T,
        y: *const T,
        yp: *const T,
        c: T,
        out: *mut T,
        n: usize,
        ctx: *mut c_void,
    ),
>;
/// Event callback: must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeEventFn<T> =
    Option<unsafe extern "C" fn(t: T, y: *const T, n: usize, ctx: *mut c_void) -> T>;
/// Observer: nonzero stops. Must not unwind or keep pointers; `ctx` passes unchanged and may be null.
pub type RmOdeObserver<T> =
    Option<unsafe extern "C" fn(step: *const RmOdeAccepted<T>, ctx: *mut c_void) -> i32>;
/// Converts core errors to status codes, mapping option fields and tableau names.
#[must_use] #[rustfmt::skip]
pub fn error_code<T>(e: &Error<T>, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let name = match *name {
                "rtol" | "atol" | "first_step" | "max_step" | "max_steps" => "options",
                "tableau" => "method", other => other,
            };
            inputs.iter().position(|v| *v == name).and_then(|k| i32::try_from(k).ok())
                .and_then(|k| k.checked_add(1)?.checked_mul(256)?.checked_add(1)).unwrap_or(1)
        }
        Error::StepSizeTooSmall { .. } => RM_ODE_STEP_SIZE_TOO_SMALL,
        Error::TooManySteps { .. } => RM_ODE_TOO_MANY_STEPS,
        Error::NonFiniteValue { .. } => RM_ODE_NON_FINITE_VALUE,
        Error::SingularMatrix { .. } => RM_ODE_SINGULAR_MATRIX,
        _ => RM_ODE_UNKNOWN_ERROR,
    }
}
/// Numeric detail field presence bits.
pub const RM_ODE_DETAIL_EXPECTED: u32 = 1;
/// The found count is present.
pub const RM_ODE_DETAIL_FOUND: u32 = 2;
/// The index is present.
pub const RM_ODE_DETAIL_INDEX: u32 = 4;
/// The expected value is present.
pub const RM_ODE_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found value is present.
pub const RM_ODE_DETAIL_FOUND_VALUE: u32 = 16;
c_struct!("Caller-owned error detail, shared by both precisions; absent numbers are zero.", RmOdeErrorDetail, [PartialEq], {
    code: i32 => "Returned status code.", set: u32 => "Presence bits for numeric fields.",
    expected: u64 => "Expected count when its bit is set.", found: u64 => "Found count when its bit is set.",
    index: u64 => "Zero-based index when its bit is set.", expected_value: f64 => "Expected value when its bit is set.",
    found_value: f64 => "Found value, including solver time, when its bit is set.",
    field: [c_char; 32] => "NUL-terminated UTF-8 core field name.", reason: [c_char; 128] => "NUL-terminated UTF-8 reason."
});
const EMPTY_DETAIL: RmOdeErrorDetail = RmOdeErrorDetail {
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
/// Compact transient error used before writing the caller's detail.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    index: Option<u64>,
    found_value: Option<f64>,
}
impl Fault {
    /// Builds a zero-filled C detail, preserving UTF-8 character boundaries.
    #[must_use]
    pub fn detail(&self) -> RmOdeErrorDetail {
        let mut d = EMPTY_DETAIL;
        d.code = self.code;
        if let Some(index) = self.index {
            d.index = index;
            d.set |= RM_ODE_DETAIL_INDEX;
        }
        if let Some(value) = self.found_value {
            d.found_value = value;
            d.set |= RM_ODE_DETAIL_FOUND_VALUE;
        }
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}
fn copy_text(out: &mut [c_char], text: &str) {
    out.fill(0);
    let mut len = text.len().min(out.len().saturating_sub(1));
    while !text.is_char_boundary(len) {
        len -= 1;
    }
    for (slot, byte) in out.iter_mut().zip(text.bytes().take(len)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
/// Converts a core error without losing its core field name or solver location.
#[must_use]
pub fn fault_of<T: Float>(e: &Error<T>, inputs: &[&str]) -> Fault {
    let mut fault = Fault {
        code: error_code(e, inputs),
        field: "",
        reason: "",
        index: None,
        found_value: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::StepSizeTooSmall { t, .. }
        | Error::TooManySteps { t }
        | Error::NonFiniteValue { t } => fault.found_value = Some(t.to_f64()),
        Error::SingularMatrix { column } => fault.index = u64::try_from(*column).ok(),
        _ => {}
    }
    fault
}
macro_rules! options_conversion {
    ($($field:ident),*) => {
        #[doc = "Copies C options into core options."] #[must_use]
        pub fn options_of<T: Float>(o: &RmOdeOptions<T>) -> Options<T> {
            let mut result = Options::default(); $(result.$field = o.$field;)* result
        }
        #[doc = "Copies core options into C options."] #[must_use]
        pub fn options_to<T: Float>(o: &Options<T>) -> RmOdeOptions<T> {
            RmOdeOptions { $($field: o.$field),* }
        }
    };
}
options_conversion!(rtol, atol, first_step, max_step, max_steps);
/// Copies core solver counters.
#[must_use] #[rustfmt::skip]
pub fn stats_to(s: &Stats) -> RmOdeStats {
    RmOdeStats { steps: s.steps, accepted: s.accepted, rejected: s.rejected, evaluations: s.evaluations, jacobians: s.jacobians }
}
#[rustfmt::skip]
macro_rules! with_method {
    ($method:expr, |$tableau:ident| $body:expr) => {
        match $method {
            RM_ODE_METHOD_BS23 => { let $tableau = &BS23; $body },
            RM_ODE_METHOD_DOPRI5 => { let $tableau = &DOPRI5; $body },
            RM_ODE_METHOD_RKF45 => { let $tableau = &RKF45; $body },
            RM_ODE_METHOD_CASH_KARP => { let $tableau = &CASH_KARP; $body },
            RM_ODE_METHOD_RK4 => { let $tableau = &RK4; $body },
            RM_ODE_METHOD_EULER => { let $tableau = &EULER; $body },
            RM_ODE_METHOD_MIDPOINT => { let $tableau = &MIDPOINT; $body },
            RM_ODE_METHOD_HEUN => { let $tableau = &HEUN; $body },
            RM_ODE_METHOD_RALSTON => { let $tableau = &RALSTON; $body },
            RM_ODE_METHOD_SSPRK3 => { let $tableau = &SSPRK3; $body },
            RM_ODE_METHOD_RK38 => { let $tableau = &RK38; $body },
            _ => Err(Error::InvalidInput { name: "method", reason: "must be a method code from 0 through 10" }),
        }
    };
}
/// Returns the number of stages of a method code.
/// # Errors
/// Returns `InvalidInput` for an unknown code.
pub fn method_stages(method: i32) -> Result<usize, Error<f64>> {
    with_method!(method, |tableau| Ok(tableau.stages()))
}
#[rustfmt::skip]
fn run(f: impl FnOnce() -> Result<(), Fault>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    { std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).unwrap_or(Err(Fault {
        code: RM_ODE_PANIC, field: "", reason: "the library had an internal error", index: None, found_value: None,
    })) }
    #[cfg(not(feature = "std"))]
    { f() }
}
fn finish(result: Result<(), Fault>, detail: *mut RmOdeErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| EMPTY_DETAIL);
    if !detail.is_null() {
        // SAFETY: exports require a non-null detail to be aligned, writable and disjoint.
        unsafe {
            detail.write(value);
        }
    }
    value.code
}
macro_rules! nulls {
    ($($pointer:expr => $position:expr => $field:expr),+ $(,)?) => { $(if $pointer.is_null() {
        return Err(Fault { code: RM_ODE_NULL_POINTER + 256 * ($position + 1), field: $field,
            reason: "the pointer is null", index: None, found_value: None });
    })+ };
}
// Boundary helpers require checked non-null pointers and caller-guaranteed alignment, lifetime, length and exclusive writable access.
fn read<T: Copy>(pointer: *const T) -> T {
    // SAFETY: used only after export null checks, with caller-guaranteed readable storage.
    unsafe { pointer.read() }
}
#[rustfmt::skip]
fn output<T>(out: *mut T, f: impl FnOnce() -> Result<T, Fault>) -> Result<(), Fault> {
    let value = f()?;
    // SAFETY: exports checked null and require writable, aligned output storage.
    unsafe { out.write(value); }
    Ok(())
}
fn slice<'a, T>(pointer: *const T, len: usize) -> &'a [T] {
    // SAFETY: boundary callers guarantee readable storage and a valid slice size and lifetime.
    unsafe { core::slice::from_raw_parts(pointer, len) }
}
fn slice_mut<'a, T>(pointer: *mut T, len: usize) -> &'a mut [T] {
    // SAFETY: boundary callers guarantee exclusive storage and a valid slice size and lifetime.
    unsafe { core::slice::from_raw_parts_mut(pointer, len) }
}
fn default_options_impl<T: Float>(out: *mut RmOdeOptions<T>) -> Result<(), Fault> {
    nulls!(out => 0 => "out");
    output(out, || Ok(options_to(&Options::default())))
}
macro_rules! default_options {
    (@one $doc:literal, $name:ident, $t:ty) => {
        #[doc = $doc]
        #[doc = "# Safety\n`out` must point to a writable aligned options object, or be null."]
        #[doc = "`detail` is null, or aligned and valid for one struct write, and overlaps no other argument (not checked). Each call in progress, including one inside a callback, uses its own struct."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(out: *mut RmOdeOptions<$t>, detail: *mut RmOdeErrorDetail) -> i32 { finish(run(|| default_options_impl(out)), detail) }
    };
    ($doc:literal, $f64:ident, $f32:ident) => { default_options!(@one $doc, $f64, f64); default_options!(@one $doc, $f32, f32); };
}
#[rustfmt::skip]
default_options!("Writes default options.", rm_ode_default_options, rm_ode_default_options_f32);
#[rustfmt::skip]
fn validate_options_impl<T: Float>(options: *const RmOdeOptions<T>) -> Result<(), Fault> {
    nulls!(options => 0 => "options");
    options_of(&read(options)).validate().map_err(|e| fault_of(&e, &["options"]))
}
macro_rules! validate_options {
    (@one $doc:literal, $name:ident, $t:ty) => {
        #[doc = $doc]
        #[doc = "# Safety\n`options` must point to a readable aligned options object, or be null."]
        #[doc = "`detail` is null, or aligned and valid for one struct write, and overlaps no other argument (not checked). Each call in progress, including one inside a callback, uses its own struct."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(options: *const RmOdeOptions<$t>, detail: *mut RmOdeErrorDetail) -> i32 { finish(run(|| validate_options_impl(options)), detail) }
    };
    ($doc:literal, $f64:ident, $f32:ident) => { validate_options!(@one $doc, $f64, f64); validate_options!(@one $doc, $f32, f32); };
}
#[rustfmt::skip]
validate_options!("Validates options.", rm_ode_validate_options, rm_ode_validate_options_f32);
/// Writes the stage count of a method code.
/// # Safety
/// `out` must point to a writable aligned usize, or be null.
/// `detail` is null, or aligned and valid for one struct write, and overlaps no other argument (not checked). Each call in progress, including one inside a callback, uses its own struct.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_ode_method_stages(method: i32, out: *mut usize, detail: *mut RmOdeErrorDetail) -> i32 { finish(run(|| { nulls!(out => 1 => "out"); output(out, || method_stages(method).map_err(|e| fault_of(&e, &["method", "out"]))) }), detail) }
/// Writes the core explicit solver workspace length.
/// # Safety
/// `out` must point to a writable aligned usize, or be null.
/// `detail` is null, or aligned and valid for one struct write, and overlaps no other argument (not checked). Each call in progress, including one inside a callback, uses its own struct.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_ode_work_len(stages: usize, n: usize, out: *mut usize, detail: *mut RmOdeErrorDetail) -> i32 { finish(run(|| { nulls!(out => 2 => "out"); output(out, || Ok(ricemath_ode::work_len(stages, n))) }), detail) }
/// Writes the core Rosenbrock workspace length.
/// # Safety
/// `out` must point to a writable aligned usize, or be null.
/// `detail` is null, or aligned and valid for one struct write, and overlaps no other argument (not checked). Each call in progress, including one inside a callback, uses its own struct.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_ode_rosenbrock23_work_len(n: usize, out: *mut usize, detail: *mut RmOdeErrorDetail) -> i32 { finish(run(|| { nulls!(out => 1 => "out"); output(out, || Ok(ricemath_ode::rosenbrock23_work_len(n))) }), detail) }
#[rustfmt::skip]
fn error_norm_impl<T: Float>(err: *const T, y0: *const T, y1: *const T, n: usize, atol: T, rtol: T, out: *mut T) -> Result<(), Fault> {
    nulls!(err => 0 => "err", y0 => 1 => "y0", y1 => 2 => "y1", out => 6 => "out");
    output(out, || Ok(ricemath_ode::error_norm(slice(err, n), slice(y0, n), slice(y1, n), atol, rtol)))
}
macro_rules! error_norm {
    (@one $doc:literal, $name:ident, $t:ty) => {
        #[doc = $doc]
        #[doc = "# Safety\nInputs must each hold n readable aligned values; out must be a distinct\nwritable aligned value. Slice sizes must fit isize. Null pointers are rejected."]
        #[doc = "`detail` is null, or aligned and valid for one struct write, and overlaps no other argument (not checked). Each call in progress, including one inside a callback, uses its own struct."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(err: *const $t, y0: *const $t, y1: *const $t, n: usize, atol: $t, rtol: $t, out: *mut $t, detail: *mut RmOdeErrorDetail) -> i32 { finish(run(|| error_norm_impl(err, y0, y1, n, atol, rtol, out)), detail) }
    };
    ($doc:literal, $f64:ident, $f32:ident) => { error_norm!(@one $doc, $f64, f64); error_norm!(@one $doc, $f32, f32); };
}
#[rustfmt::skip]
error_norm!("Writes the error norm.", rm_ode_error_norm, rm_ode_error_norm_f32);
#[rustfmt::skip]
fn hermite_impl<T: Float>(step: *const RmOdeAccepted<T>, t: T, out: *mut T, out_len: usize) -> Result<(), Fault> {
    nulls!(step => 0 => "step");
    let step = read(step);
    nulls!(step.y0 => 0 => "y0", step.y1 => 0 => "y1", step.f0 => 0 => "f0", step.f1 => 0 => "f1", out => 2 => "out");
    {
        let accepted = Accepted { t0: step.t0, t1: step.t1,
            y0: slice(step.y0, step.n), y1: slice(step.y1, step.n),
            f0: slice(step.f0, step.n), f1: slice(step.f1, step.n) };
        ricemath_ode::hermite(&accepted, t, slice_mut(out, out_len));
        Ok(())
    }
}
macro_rules! hermite {
    (@one $doc:literal, $name:ident, $t:ty) => {
        #[doc = $doc]
        #[doc = "# Safety\nstep and its n-element fields must be readable and aligned. out must hold\n`out_len` writable aligned values, disjoint from step and its fields.\nSlice sizes must fit isize. Null pointers are rejected even at length zero."]
        #[doc = "`detail` is null, or aligned and valid for one struct write, and overlaps no other argument (not checked). Each call in progress, including one inside a callback, uses its own struct."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(step: *const RmOdeAccepted<$t>, t: $t, out: *mut $t, out_len: usize, detail: *mut RmOdeErrorDetail) -> i32 { finish(run(|| hermite_impl(step, t, out, out_len)), detail) }
    };
    ($doc:literal, $f64:ident, $f32:ident) => { hermite!(@one $doc, $f64, f64); hermite!(@one $doc, $f32, f32); };
}
#[rustfmt::skip]
hermite!("Writes Hermite interpolation.", rm_ode_hermite, rm_ode_hermite_f32);
// Callback adapters are used only after the export checks the callback is present.
fn rhs<T>(f: RmOdeRhs<T>, ctx: *mut c_void) -> impl FnMut(T, &[T], &mut [T]) {
    move |t, y, dy| {
        if let Some(f) = f {
            // SAFETY: the checked callback receives live, disjoint slices for this call only.
            unsafe {
                f(t, y.as_ptr(), dy.as_mut_ptr(), y.len(), ctx);
            }
        }
    }
}
fn event_fn<T: Float>(g: RmOdeEventFn<T>, ctx: *mut c_void) -> impl FnMut(T, &[T]) -> T {
    move |t, y| {
        g.map_or(T::ZERO, |g| {
            // SAFETY: the checked callback borrows the live state only during this call.
            unsafe { g(t, y.as_ptr(), y.len(), ctx) }
        })
    }
}
fn jacobian<T>(jac: RmOdeJac<T>, ctx: *mut c_void) -> impl FnMut(T, &[T], &mut [T], &mut [T]) {
    move |t, y, dfdy, dfdt| {
        if let Some(jac) = jac {
            // SAFETY: the checked callback receives live state and disjoint writable Jacobian slices.
            unsafe {
                jac(
                    t,
                    y.as_ptr(),
                    dfdy.as_mut_ptr(),
                    dfdt.as_mut_ptr(),
                    y.len(),
                    ctx,
                );
            }
        }
    }
}
fn jacobian_n<T>(jac: RmOdeJacobian<T>, ctx: *mut c_void) -> impl FnMut(T, &[T], &mut [T]) {
    move |t, y, dfdy| {
        if let Some(jac) = jac {
            // SAFETY: the checked callback receives live state and a writable Jacobian slice.
            unsafe {
                jac(t, y.as_ptr(), dfdy.as_mut_ptr(), y.len(), ctx);
            }
        }
    }
}
fn dae_residual<T>(f: RmOdeResidual<T>, ctx: *mut c_void) -> impl FnMut(T, &[T], &[T], &mut [T]) {
    move |t, y, yp, out| {
        if let Some(f) = f {
            // SAFETY: the checked callback receives live, disjoint slices for this call only.
            unsafe {
                f(t, y.as_ptr(), yp.as_ptr(), out.as_mut_ptr(), y.len(), ctx);
            }
        }
    }
}
fn dae_jacobian<T>(
    jac: RmOdeDaeJacobian<T>,
    ctx: *mut c_void,
) -> impl FnMut(T, &[T], &[T], T, &mut [T]) {
    move |t, y, yp, c, out| {
        if let Some(jac) = jac {
            // SAFETY: the checked callback receives live slices and a writable Jacobian slice.
            unsafe {
                jac(
                    t,
                    y.as_ptr(),
                    yp.as_ptr(),
                    c,
                    out.as_mut_ptr(),
                    y.len(),
                    ctx,
                );
            }
        }
    }
}
fn flags<'a, T: Float>(pointer: *const u8, len: usize) -> Result<&'a [bool], Error<T>> {
    if slice(pointer, len).iter().any(|&flag| flag > 1) {
        return Err(Error::InvalidInput {
            name: "differential",
            reason: "each flag must be 0 or 1",
        });
    }
    // SAFETY: every byte is 0 or 1, so each is a valid `bool`; the slice is readable and has the same size.
    Ok(unsafe { core::slice::from_raw_parts(pointer.cast::<bool>(), len) })
}
fn radau_observer<T: Copy>(
    observe: RmOdeRadauObserver<T>,
    ctx: *mut c_void,
) -> impl FnMut(T, T, &[T], &[T]) {
    move |t0, t1, y0, z| {
        if let Some(observe) = observe {
            // SAFETY: the checked observer borrows the live slices only during this call.
            unsafe {
                observe(t0, t1, y0.as_ptr(), z.as_ptr(), y0.len(), ctx);
            }
        }
    }
}
fn bdf_observer<T: Copy>(
    observe: RmOdeBdfObserver<T>,
    ctx: *mut c_void,
) -> impl FnMut(T, T, usize, &[T]) {
    move |t0, t1, order, d| {
        if let Some(observe) = observe {
            // SAFETY: the checked observer borrows the live differences only during this call.
            unsafe {
                observe(t0, t1, order, d.as_ptr(), d.len() / (order + 1), ctx);
            }
        }
    }
}
fn observer<T: Copy>(
    observe: RmOdeObserver<T>,
    ctx: *mut c_void,
) -> impl FnMut(&Accepted<'_, T>) -> bool {
    move |step| {
        let accepted = RmOdeAccepted {
            t0: step.t0,
            t1: step.t1,
            y0: step.y0.as_ptr(),
            y1: step.y1.as_ptr(),
            f0: step.f0.as_ptr(),
            f1: step.f1.as_ptr(),
            n: step.y0.len(),
        };
        observe.is_some_and(|observe| {
            // SAFETY: the checked observer borrows the live step and its slices only during this call.
            unsafe { observe(&raw const accepted, ctx) != 0 }
        })
    }
}
// Each shape checks all pointers before conversion, and writes detail only through finish.
macro_rules! solver_export {
    ($doc:literal, $name:ident, ($($arg:ident: $ty:ty),*), [$($null:expr => $position:expr => $field:literal),*], |$fault:ident| $body:expr) => {
        #[doc = $doc]
        #[doc = "Times and states use the caller's units. Core errors preserve the state reached; scalar and stats outputs are written only on success."]
        #[doc = "# Safety\nEvery pointer except ctx and detail must be non-null, aligned and valid for its declared length (slice sizes fit isize). Writable storage must be exclusive and disjoint from all other arguments. y, `y_new`, err and f0 hold n entries; options and out hold one value. Callbacks must not unwind or retain pointers; f must write n derivative values. ctx must meet the callbacks' requirements. detail is null or valid for one disjoint struct write; concurrent and nested calls use separate details."]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* detail: *mut RmOdeErrorDetail) -> i32 {
            finish(run(|| {
                $(if $null { return Err(Fault { code: RM_ODE_NULL_POINTER + 256 * ($position + 1),
                    field: $field, reason: "the pointer is null", index: None, found_value: None }); })*
                let $fault = |e| fault_of(&e, &[$(stringify!($arg)),*]);
                $body
            }), detail)
        }
    };
}
#[rustfmt::skip]
macro_rules! solver_exports {
    ($t:ty, $factor:ident, $linear:ident, $step:ident, $initial:ident, $solve:ident, $with:ident, $fixed:ident) => {
        solver_export!("Factors a row-major n by n matrix in place; `a_len` matrix entries and `pivots_len` pivot entries are available.", $factor,
            (a: *mut $t, a_len: usize, n: usize, pivots: *mut usize, pivots_len: usize),
            [a.is_null() => 0 => "a", pivots.is_null() => 3 => "pivots"], |fault|
            ricemath_ode::linalg::lu_factor(slice_mut(a, a_len), n, slice_mut(pivots, pivots_len)).map_err(fault));
        solver_export!("Solves LU factors with `a_len` matrix entries and `pivots_len` pivot entries, replacing b (`b_len` entries).", $linear,
            (a: *const $t, a_len: usize, n: usize, pivots: *const usize, pivots_len: usize, b: *mut $t, b_len: usize),
            [a.is_null() => 0 => "a", pivots.is_null() => 3 => "pivots", b.is_null() => 5 => "b"], |fault|
            ricemath_ode::linalg::lu_solve(slice(a, a_len), n, slice(pivots, pivots_len), slice_mut(b, b_len)).map_err(fault));
        solver_export!("Computes one explicit step. k holds `k_len` entries, initially f(t,y) in its first n entries; `y_new` and err each hold n outputs.", $step,
            (method: i32, f: RmOdeRhs<$t>, ctx: *mut c_void, t: $t, h: $t, y: *const $t, n: usize, k: *mut $t, k_len: usize, y_new: *mut $t, err: *mut $t),
            [f.is_none() => 1 => "f", y.is_null() => 5 => "y", k.is_null() => 7 => "k", y_new.is_null() => 9 => "y_new", err.is_null() => 10 => "err"], |fault|
            with_method!(method, |tableau| ricemath_ode::step::step(tableau, &mut rhs(f, ctx), t, h, slice(y, n), slice_mut(k, k_len), slice_mut(y_new, n), slice_mut(err, n))).map_err(fault));
        solver_export!("Writes a positive initial step size. f0 holds f(t0,y); work has `work_len` entries (at least 2*n). q is the step rule order.", $initial,
            (f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *const $t, f0: *const $t, n: usize, q: u32, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, out: *mut $t),
            [f.is_none() => 0 => "f", y.is_null() => 4 => "y", f0.is_null() => 5 => "f0", options.is_null() => 8 => "options", work.is_null() => 9 => "work", out.is_null() => 11 => "out"], |fault|
            output(out, || ricemath_ode::control::initial_step(&mut rhs(f, ctx), t0, t1, slice(y, n), slice(f0, n), q, &options_of(&read(options)), slice_mut(work, work_len)).map_err(fault)));
        solver_export!("Integrates adaptively in place and writes counters. work holds `work_len` entries (at least (stages+2)*n).", $solve,
            (method: i32, f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 1 => "f", y.is_null() => 5 => "y", options.is_null() => 7 => "options", work.is_null() => 8 => "work", out.is_null() => 10 => "out"], |fault|
            output(out, || with_method!(method, |tableau| ricemath_ode::solve::solve(tableau, rhs(f, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len))).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Integrates adaptively with an observer of each accepted step; nonzero stops. Both callbacks receive ctx. work holds `work_len` entries (at least (stages+2)*n).", $with,
            (method: i32, f: RmOdeRhs<$t>, observe: RmOdeObserver<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 1 => "f", observe.is_none() => 2 => "observe", y.is_null() => 6 => "y", options.is_null() => 8 => "options", work.is_null() => 9 => "work", out.is_null() => 11 => "out"], |fault|
            output(out, || with_method!(method, |tableau| ricemath_ode::solve::solve_with(tableau, rhs(f, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), observer(observe, ctx))).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Integrates in place with exactly steps fixed steps, including RK4, and writes counters. work holds `work_len` entries (at least (stages+2)*n).", $fixed,
            (method: i32, f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, t1: $t, steps: u32, y: *mut $t, n: usize, work: *mut $t, work_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 1 => "f", y.is_null() => 6 => "y", work.is_null() => 8 => "work", out.is_null() => 10 => "out"], |fault|
            output(out, || with_method!(method, |tableau| ricemath_ode::fixed::solve_fixed(tableau, rhs(f, ctx), t0, t1, steps, slice_mut(y, n), slice_mut(work, work_len))).map(|stats| stats_to(&stats)).map_err(fault)));
    };
}
#[rustfmt::skip]
solver_exports!(f64, rm_ode_lu_factor, rm_ode_lu_solve, rm_ode_step, rm_ode_initial_step, rm_ode_solve, rm_ode_solve_with, rm_ode_solve_fixed);
#[rustfmt::skip]
solver_exports!(f32, rm_ode_lu_factor_f32, rm_ode_lu_solve_f32, rm_ode_step_f32, rm_ode_initial_step_f32, rm_ode_solve_f32, rm_ode_solve_with_f32, rm_ode_solve_fixed_f32);
#[rustfmt::skip]
macro_rules! advanced_exports {
    ($t:ty, $dense:ident, $event:ident, $step:ident, $solve:ident) => {
        solver_export!("Samples an adaptive solve at `t_out_len` times; `y_out_len` entries hold states grouped by output time. work needs (stages+2)*n entries.", $dense,
            (method: i32, f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, y: *mut $t, n: usize, t_out: *const $t, t_out_len: usize, y_out: *mut $t, y_out_len: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 1 => "f", y.is_null() => 4 => "y", t_out.is_null() => 6 => "t_out", y_out.is_null() => 8 => "y_out", options.is_null() => 10 => "options", work.is_null() => 11 => "work", out.is_null() => 13 => "out"], |fault|
            output(out, || with_method!(method, |tableau| ricemath_ode::dense::solve_dense(tableau, rhs(f, ctx), t0, slice_mut(y, n), slice(t_out, t_out_len), slice_mut(y_out, y_out_len), &options_of(&read(options)), slice_mut(work, work_len))).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Locates the first event crossing and writes its time, found flag and counters. Both callbacks receive ctx. work needs (stages+3)*n entries.", $event,
            (method: i32, f: RmOdeRhs<$t>, g: RmOdeEventFn<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, out: *mut RmOdeEvent<$t>),
            [f.is_none() => 1 => "f", g.is_none() => 2 => "g", y.is_null() => 6 => "y", options.is_null() => 8 => "options", work.is_null() => 9 => "work", out.is_null() => 11 => "out"], |fault|
            output(out, || with_method!(method, |tableau| ricemath_ode::event::solve_event(tableau, rhs(f, ctx), event_fn(g, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len))).map(|event| RmOdeEvent { t: event.t, found: i32::from(event.found), stats: stats_to(&event.stats) }).map_err(fault)));
        solver_export!("Takes one Rosenbrock step; out holds `out_len` entries (new state then error, each n). work needs n*n+9*n entries, pivots needs n. Both callbacks receive ctx.", $step,
            (f: RmOdeRhs<$t>, jac: RmOdeJac<$t>, ctx: *mut c_void, t: $t, h: $t, y: *const $t, n: usize, out: *mut $t, out_len: usize, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", y.is_null() => 5 => "y", out.is_null() => 7 => "out", work.is_null() => 9 => "work", pivots.is_null() => 11 => "pivots"], |fault|
            ricemath_ode::rosenbrock23::rosenbrock23_step(&mut rhs(f, ctx), &mut jacobian(jac, ctx), t, h, slice(y, n), slice_mut(out, out_len), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map_err(fault));
        solver_export!("Integrates with Rosenbrock and writes counters; y is updated in place. work needs n*n+9*n entries, pivots needs n. Both callbacks receive ctx; a zero pivot returns 5.", $solve,
            (f: RmOdeRhs<$t>, jac: RmOdeJac<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", y.is_null() => 5 => "y", options.is_null() => 7 => "options", work.is_null() => 8 => "work", pivots.is_null() => 10 => "pivots", out.is_null() => 12 => "out"], |fault|
            output(out, || ricemath_ode::rosenbrock23::rosenbrock23(rhs(f, ctx), jacobian(jac, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
    };
}
#[rustfmt::skip]
advanced_exports!(f64, rm_ode_solve_dense, rm_ode_solve_event, rm_ode_rosenbrock23_step, rm_ode_rosenbrock23);
#[rustfmt::skip]
advanced_exports!(f32, rm_ode_solve_dense_f32, rm_ode_solve_event_f32, rm_ode_rosenbrock23_step_f32, rm_ode_rosenbrock23_f32);
#[rustfmt::skip]
macro_rules! binding_exports {
    ($t:ty, $integral:ident, $directed:ident, $richardson:ident) => {
        solver_export!("Integrates the accepted Hermite form into integral (`integral_len` entries).", $integral,
            (method: i32, f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, integral: *mut $t, integral_len: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 1 => "f", y.is_null() => 5 => "y", integral.is_null() => 7 => "integral", options.is_null() => 9 => "options", work.is_null() => 10 => "work", out.is_null() => 12 => "out"], |fault|
            output(out, || with_method!(method, |tableau| ricemath_ode::dense::solve_integral(tableau, rhs(f, ctx), t0, t1, slice_mut(y, n), slice_mut(integral, integral_len), &options_of(&read(options)), slice_mut(work, work_len))).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Locates crossings in direction -1, 0 or 1 in integration order.", $directed,
            (method: i32, f: RmOdeRhs<$t>, g: RmOdeEventFn<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, direction: i32, work: *mut $t, work_len: usize, out: *mut RmOdeEvent<$t>),
            [f.is_none() => 1 => "f", g.is_none() => 2 => "g", y.is_null() => 6 => "y", options.is_null() => 8 => "options", work.is_null() => 10 => "work", out.is_null() => 12 => "out"], |fault| {
                if !(-1..=1).contains(&direction) { return Err(fault(Error::InvalidInput { name: "direction", reason: "must be -1, 0 or 1" })); }
                let options = options_of(&read(options));
                let direction = i8::try_from(direction).unwrap_or(0);
                output(out, || with_method!(method, |tableau| ricemath_ode::event::solve_event_dir(tableau, rhs(f, ctx), event_fn(g, ctx), t0, t1, slice_mut(y, n), &ricemath_ode::event::EventOptions::new(&options).with_direction(direction), slice_mut(work, work_len))).map(|event| RmOdeEvent { t: event.t, found: i32::from(event.found), stats: stats_to(&event.stats) }).map_err(fault))
            });
        solver_export!("Extrapolates fixed steps, writing n state values and `err_len` error entries; work needs (stages+4)*n entries.", $richardson,
            (method: i32, f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, t1: $t, steps: u32, y: *mut $t, n: usize, err: *mut $t, err_len: usize, work: *mut $t, work_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 1 => "f", y.is_null() => 6 => "y", err.is_null() => 8 => "err", work.is_null() => 10 => "work", out.is_null() => 12 => "out"], |fault|
            output(out, || with_method!(method, |tableau| ricemath_ode::fixed::solve_fixed_richardson(tableau, rhs(f, ctx), t0, t1, steps, slice_mut(y, n), slice_mut(err, err_len), slice_mut(work, work_len))).map(|stats| stats_to(&stats)).map_err(fault)));
    };
}
#[rustfmt::skip]
binding_exports!(f64, rm_ode_solve_integral, rm_ode_solve_event_dir, rm_ode_solve_fixed_richardson);
#[rustfmt::skip]
binding_exports!(f32, rm_ode_solve_integral_f32, rm_ode_solve_event_dir_f32, rm_ode_solve_fixed_richardson_f32);
/// Writes the DOP853 workspace length for a state of n values (26 * n, saturating).
/// # Safety
/// `out` must point to a writable aligned usize, or be null.
/// `detail` is null, or aligned and valid for one struct write, and overlaps no other argument (not checked). Each call in progress, including one inside a callback, uses its own struct.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_ode_dop853_work_len(n: usize, out: *mut usize, detail: *mut RmOdeErrorDetail) -> i32 { finish(run(|| { nulls!(out => 1 => "out"); output(out, || Ok(ricemath_ode::dop853::dop853_work_len(n))) }), detail) }
#[rustfmt::skip]
macro_rules! dop853_exports {
    ($t:ty, $step:ident, $norm:ident, $prepare:ident, $eval:ident, $solve:ident, $dense:ident, $event:ident) => {
        solver_export!("Computes one DOP853 step. k holds `k_len` entries (13*n or more), its first n entries f(t,y); `y_new`, err5 and err3 each hold n outputs (the error vectors include h).", $step,
            (f: RmOdeRhs<$t>, ctx: *mut c_void, t: $t, h: $t, y: *const $t, n: usize, k: *mut $t, k_len: usize, y_new: *mut $t, err5: *mut $t, err3: *mut $t),
            [f.is_none() => 0 => "f", y.is_null() => 4 => "y", k.is_null() => 6 => "k", y_new.is_null() => 8 => "y_new", err5.is_null() => 9 => "err5", err3.is_null() => 10 => "err3"], |fault|
            ricemath_ode::dop853::dop853_step(&mut rhs(f, ctx), t, h, slice(y, n), slice_mut(k, k_len), slice_mut(y_new, n), slice_mut(err5, n), slice_mut(err3, n)).map_err(fault));
        solver_export!("Writes the DOP853 error norm of a step; err5, err3, y0 and y1 hold n entries.", $norm,
            (err5: *const $t, err3: *const $t, y0: *const $t, y1: *const $t, n: usize, atol: $t, rtol: $t, out: *mut $t),
            [err5.is_null() => 0 => "err5", err3.is_null() => 1 => "err3", y0.is_null() => 2 => "y0", y1.is_null() => 3 => "y1", out.is_null() => 7 => "out"], |fault| {
                let _: fn(Error<$t>) -> Fault = fault;
                output(out, || Ok(ricemath_ode::dop853::dop853_error_norm(slice(err5, n), slice(err3, n), slice(y0, n), slice(y1, n), atol, rtol)))
            });
        solver_export!("Prepares the order 7 dense output of the step just made. k holds `k_len` entries (16*n or more, the first 13 stages from the step); rc holds `rc_len` entries (7*n or more).", $prepare,
            (f: RmOdeRhs<$t>, ctx: *mut c_void, t: $t, h: $t, y: *const $t, n: usize, y_new: *const $t, k: *mut $t, k_len: usize, rc: *mut $t, rc_len: usize),
            [f.is_none() => 0 => "f", y.is_null() => 4 => "y", y_new.is_null() => 6 => "y_new", k.is_null() => 7 => "k", rc.is_null() => 9 => "rc"], |fault|
            ricemath_ode::dop853::dop853_dense_prepare(&mut rhs(f, ctx), t, h, slice(y, n), slice(y_new, n), slice_mut(k, k_len), slice_mut(rc, rc_len)).map_err(fault));
        solver_export!("Evaluates the dense output at t from the rc of the prepare call; out holds `out_len` entries (n or more).", $eval,
            (t0: $t, h: $t, y0: *const $t, n: usize, rc: *const $t, rc_len: usize, t: $t, out: *mut $t, out_len: usize),
            [y0.is_null() => 2 => "y0", rc.is_null() => 4 => "rc", out.is_null() => 7 => "out"], |fault| {
                if rc_len < n.saturating_mul(7) { return Err(fault(Error::<$t>::InvalidInput { name: "rc", reason: "needs 7 * n entries" })); }
                if out_len < n { return Err(fault(Error::<$t>::InvalidInput { name: "out", reason: "needs n entries" })); }
                ricemath_ode::dop853::dop853_dense_eval(t0, h, slice(y0, n), slice(rc, rc_len), t, slice_mut(out, out_len));
                Ok(())
            });
        solver_export!("Integrates adaptively with DOP853 in place and writes counters. work holds `work_len` entries (at least 26*n).", $solve,
            (f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", y.is_null() => 4 => "y", options.is_null() => 6 => "options", work.is_null() => 7 => "work", out.is_null() => 9 => "out"], |fault|
            output(out, || ricemath_ode::dop853::dop853_solve(rhs(f, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Samples a DOP853 solve at `t_out_len` times; `y_out_len` entries hold states grouped by output time. work holds `work_len` entries (at least 26*n).", $dense,
            (f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, y: *mut $t, n: usize, t_out: *const $t, t_out_len: usize, y_out: *mut $t, y_out_len: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", y.is_null() => 3 => "y", t_out.is_null() => 5 => "t_out", y_out.is_null() => 7 => "y_out", options.is_null() => 9 => "options", work.is_null() => 10 => "work", out.is_null() => 12 => "out"], |fault|
            output(out, || ricemath_ode::dop853::dop853_solve_dense(rhs(f, ctx), t0, slice_mut(y, n), slice(t_out, t_out_len), slice_mut(y_out, y_out_len), &options_of(&read(options)), slice_mut(work, work_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Locates the first DOP853 event crossing and writes its time, found flag and counters. Both callbacks receive ctx. work holds `work_len` entries (at least 26*(n+1)).", $event,
            (f: RmOdeRhs<$t>, g: RmOdeEventFn<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, out: *mut RmOdeEvent<$t>),
            [f.is_none() => 0 => "f", g.is_none() => 1 => "g", y.is_null() => 5 => "y", options.is_null() => 7 => "options", work.is_null() => 8 => "work", out.is_null() => 10 => "out"], |fault|
            output(out, || ricemath_ode::dop853::dop853_solve_event(rhs(f, ctx), event_fn(g, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len)).map(|event| RmOdeEvent { t: event.t, found: i32::from(event.found), stats: stats_to(&event.stats) }).map_err(fault)));
    };
}
#[rustfmt::skip]
dop853_exports!(f64, rm_ode_dop853_step, rm_ode_dop853_error_norm, rm_ode_dop853_dense_prepare, rm_ode_dop853_dense_eval, rm_ode_dop853_solve, rm_ode_dop853_solve_dense, rm_ode_dop853_solve_event);
#[rustfmt::skip]
dop853_exports!(f32, rm_ode_dop853_step_f32, rm_ode_dop853_error_norm_f32, rm_ode_dop853_dense_prepare_f32, rm_ode_dop853_dense_eval_f32, rm_ode_dop853_solve_f32, rm_ode_dop853_solve_dense_f32, rm_ode_dop853_solve_event_f32);
#[rustfmt::skip]
macro_rules! stiff_exports {
    ($t:ty, $r_len:ident, $r_fdlen:ident, $r_tab:ident, $r_interp:ident, $r:ident, $r_obs:ident, $r_mass:ident, $r_fd:ident, $r_massfd:ident,
     $b_len:ident, $b_fdlen:ident, $b_bandlen:ident, $b_interp:ident, $b:ident, $b_obs:ident, $b_fd:ident, $b_band:ident, $b_fixed:ident) => {
        solver_export!("Writes the Radau IIA workspace length for n states (6*n*n+16*n, saturating).", $r_len, (n: usize, out: *mut usize), [out.is_null() => 1 => "out"], |fault|
            output(out, || Ok::<_, Error<$t>>(ricemath_ode::radau5::radau5_work_len(n)).map_err(fault)));
        solver_export!("Writes the Radau IIA workspace length with finite differences (3*n more than the plain length).", $r_fdlen, (n: usize, out: *mut usize), [out.is_null() => 1 => "out"], |fault|
            output(out, || Ok::<_, Error<$t>>(ricemath_ode::radau5::radau5_fd_work_len(n)).map_err(fault)));
        solver_export!("Writes the three Radau IIA nodes into c and the 3 by 3 matrix row-major into a (9 entries).", $r_tab, (c: *mut $t, a: *mut $t), [c.is_null() => 0 => "c", a.is_null() => 1 => "a"], |fault| {
            let (nodes, matrix) = ricemath_ode::radau5::radau5_tableau::<$t>();
            slice_mut(c, 3).copy_from_slice(&nodes);
            for (dst, row) in slice_mut(a, 9).chunks_exact_mut(3).zip(matrix.iter()) { dst.copy_from_slice(row); }
            Ok::<(), Error<$t>>(()).map_err(fault)
        });
        solver_export!("Evaluates the collocation polynomial at theta (0 to 1 over the step): y0 holds `y0_len` entries, z the 3*n stage increments (`z_len`), out `out_len` entries.", $r_interp,
            (theta: $t, y0: *const $t, y0_len: usize, z: *const $t, z_len: usize, out: *mut $t, out_len: usize),
            [y0.is_null() => 1 => "y0", z.is_null() => 3 => "z", out.is_null() => 5 => "out"], |fault|
            ricemath_ode::radau5::radau5_interp(theta, slice(y0, y0_len), slice(z, z_len), slice_mut(out, out_len)).map_err(fault));
        solver_export!("Integrates a stiff system with Radau IIA of order 5 and writes counters; y is updated in place. work needs the radau5 work length, pivots 3*n. jac writes row-major df/dy. Both callbacks receive ctx.", $r,
            (f: RmOdeRhs<$t>, jac: RmOdeJacobian<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", y.is_null() => 5 => "y", options.is_null() => 7 => "options", work.is_null() => 8 => "work", pivots.is_null() => 10 => "pivots", out.is_null() => 12 => "out"], |fault|
            output(out, || ricemath_ode::radau5::radau5(rhs(f, ctx), jacobian_n(jac, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like Radau IIA solve, and calls observe(t0, t1, y0, z, n, ctx) after each accepted step; z holds the 3*n stage increments.", $r_obs,
            (f: RmOdeRhs<$t>, jac: RmOdeJacobian<$t>, observe: RmOdeRadauObserver<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", observe.is_none() => 2 => "observe", y.is_null() => 6 => "y", options.is_null() => 8 => "options", work.is_null() => 9 => "work", pivots.is_null() => 11 => "pivots", out.is_null() => 13 => "out"], |fault|
            output(out, || ricemath_ode::radau5::radau5_observe(rhs(f, ctx), jacobian_n(jac, ctx), &mut radau_observer(observe, ctx), (t0, t1), slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Solves M y' = f(t,y) with Radau IIA; mass is a row-major n by n matrix of `mass_len` entries (a singular mass gives index 1).", $r_mass,
            (f: RmOdeRhs<$t>, jac: RmOdeJacobian<$t>, mass: *const $t, mass_len: usize, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", mass.is_null() => 2 => "mass", y.is_null() => 7 => "y", options.is_null() => 9 => "options", work.is_null() => 10 => "work", pivots.is_null() => 12 => "pivots", out.is_null() => 14 => "out"], |fault|
            output(out, || ricemath_ode::radau5::radau5_mass(rhs(f, ctx), jacobian_n(jac, ctx), slice(mass, mass_len), (t0, t1), slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like Radau IIA solve but estimates the Jacobian by finite differences. work needs the radau5 fd work length.", $r_fd,
            (f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", y.is_null() => 4 => "y", options.is_null() => 6 => "options", work.is_null() => 7 => "work", pivots.is_null() => 9 => "pivots", out.is_null() => 11 => "out"], |fault|
            output(out, || ricemath_ode::radau5::radau5_fd(rhs(f, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like Radau IIA mass solve but estimates the Jacobian by finite differences.", $r_massfd,
            (f: RmOdeRhs<$t>, mass: *const $t, mass_len: usize, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", mass.is_null() => 1 => "mass", y.is_null() => 6 => "y", options.is_null() => 8 => "options", work.is_null() => 9 => "work", pivots.is_null() => 11 => "pivots", out.is_null() => 13 => "out"], |fault|
            output(out, || ricemath_ode::radau5::radau5_mass_fd(rhs(f, ctx), slice(mass, mass_len), (t0, t1), slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Writes the BDF workspace length for n states (2*n*n+23*n, saturating).", $b_len, (n: usize, out: *mut usize), [out.is_null() => 1 => "out"], |fault|
            output(out, || Ok::<_, Error<$t>>(ricemath_ode::bdf::bdf_work_len(n)).map_err(fault)));
        solver_export!("Writes the BDF workspace length with finite differences (3*n more than the plain length).", $b_fdlen, (n: usize, out: *mut usize), [out.is_null() => 1 => "out"], |fault|
            output(out, || Ok::<_, Error<$t>>(ricemath_ode::bdf::bdf_fd_work_len(n)).map_err(fault)));
        solver_export!("Writes the BDF workspace length for a banded Jacobian with kl lower and ku upper diagonals.", $b_bandlen, (n: usize, kl: usize, ku: usize, out: *mut usize), [out.is_null() => 3 => "out"], |fault|
            output(out, || Ok::<_, Error<$t>>(ricemath_ode::bdf::bdf_band_work_len(n, kl, ku)).map_err(fault)));
        solver_export!("Evaluates the BDF dense output at s = (t - t1)/(t1 - t0) from `order`+1 rows of backward differences d (`d_len` entries); out has `out_len` entries.", $b_interp,
            (s: $t, order: usize, d: *const $t, d_len: usize, out: *mut $t, out_len: usize),
            [d.is_null() => 2 => "d", out.is_null() => 4 => "out"], |fault|
            ricemath_ode::bdf::bdf_interp(s, order, slice(d, d_len), slice_mut(out, out_len)).map_err(fault));
        solver_export!("Integrates a stiff system with BDF of variable order 1 to 5 and writes counters; y is updated in place. work needs the bdf work length, pivots n. jac writes row-major df/dy. Both callbacks receive ctx.", $b,
            (f: RmOdeRhs<$t>, jac: RmOdeJacobian<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", y.is_null() => 5 => "y", options.is_null() => 7 => "options", work.is_null() => 8 => "work", pivots.is_null() => 10 => "pivots", out.is_null() => 12 => "out"], |fault|
            output(out, || ricemath_ode::bdf::bdf(rhs(f, ctx), jacobian_n(jac, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like BDF solve, and calls observe(t0, t1, order, d, n, ctx) after each accepted step; d holds order+1 rows of n backward differences.", $b_obs,
            (f: RmOdeRhs<$t>, jac: RmOdeJacobian<$t>, observe: RmOdeBdfObserver<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", observe.is_none() => 2 => "observe", y.is_null() => 6 => "y", options.is_null() => 8 => "options", work.is_null() => 9 => "work", pivots.is_null() => 11 => "pivots", out.is_null() => 13 => "out"], |fault|
            output(out, || ricemath_ode::bdf::bdf_observe(rhs(f, ctx), jacobian_n(jac, ctx), &mut bdf_observer(observe, ctx), (t0, t1), slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like BDF solve but estimates the Jacobian by finite differences. work needs the bdf fd work length.", $b_fd,
            (f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", y.is_null() => 4 => "y", options.is_null() => 6 => "options", work.is_null() => 7 => "work", pivots.is_null() => 9 => "pivots", out.is_null() => 11 => "out"], |fault|
            output(out, || ricemath_ode::bdf::bdf_fd(rhs(f, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like BDF solve with a banded Jacobian; jac writes the band layout of the band LU (entry i,j at (kl+ku+i-j)+j*(2*kl+ku+1)). work needs the bdf band work length.", $b_band,
            (f: RmOdeRhs<$t>, jac: RmOdeJacobian<$t>, ctx: *mut c_void, kl: usize, ku: usize, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", y.is_null() => 7 => "y", options.is_null() => 9 => "options", work.is_null() => 10 => "work", pivots.is_null() => 12 => "pivots", out.is_null() => 14 => "out"], |fault|
            output(out, || ricemath_ode::bdf::bdf_band(rhs(f, ctx), jacobian_n(jac, ctx), (kl, ku), (t0, t1), slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Takes `steps` fixed BDF steps of order `order` (1 to 5) of size h from t0, starting from order+1 states hist (`hist_len` entries); y receives the result. work needs the bdf work length, pivots n.", $b_fixed,
            (order: usize, steps: u32, f: RmOdeRhs<$t>, jac: RmOdeJacobian<$t>, ctx: *mut c_void, t0: $t, h: $t, hist: *const $t, hist_len: usize, y: *mut $t, n: usize, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize),
            [f.is_none() => 2 => "f", jac.is_none() => 3 => "jac", hist.is_null() => 7 => "hist", y.is_null() => 9 => "y", work.is_null() => 11 => "work", pivots.is_null() => 13 => "pivots"], |fault|
            ricemath_ode::bdf::bdf_fixed((order, steps), rhs(f, ctx), jacobian_n(jac, ctx), (t0, h), slice(hist, hist_len), slice_mut(y, n), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map_err(fault));
    };
}
#[rustfmt::skip]
stiff_exports!(f64, rm_ode_radau5_work_len, rm_ode_radau5_fd_work_len, rm_ode_radau5_tableau, rm_ode_radau5_interp, rm_ode_radau5, rm_ode_radau5_observe, rm_ode_radau5_mass, rm_ode_radau5_fd, rm_ode_radau5_mass_fd, rm_ode_bdf_work_len, rm_ode_bdf_fd_work_len, rm_ode_bdf_band_work_len, rm_ode_bdf_interp, rm_ode_bdf, rm_ode_bdf_observe, rm_ode_bdf_fd, rm_ode_bdf_band, rm_ode_bdf_fixed);
#[rustfmt::skip]
stiff_exports!(f32, rm_ode_radau5_work_len_f32, rm_ode_radau5_fd_work_len_f32, rm_ode_radau5_tableau_f32, rm_ode_radau5_interp_f32, rm_ode_radau5_f32, rm_ode_radau5_observe_f32, rm_ode_radau5_mass_f32, rm_ode_radau5_fd_f32, rm_ode_radau5_mass_fd_f32, rm_ode_bdf_work_len_f32, rm_ode_bdf_fd_work_len_f32, rm_ode_bdf_band_work_len_f32, rm_ode_bdf_interp_f32, rm_ode_bdf_f32, rm_ode_bdf_observe_f32, rm_ode_bdf_fd_f32, rm_ode_bdf_band_f32, rm_ode_bdf_fixed_f32);
#[rustfmt::skip]
macro_rules! dae_exports {
    ($t:ty, $w_len:ident, $w_fd:ident, $w_band:ident, $w_cs:ident, $w_csfd:ident, $d:ident, $d_obs:ident, $d_diff:ident, $d_fd:ident, $d_band:ident, $d_cs:ident, $d_csfd:ident) => {
        solver_export!("Writes the DAE workspace length for n states (n*n+24*n, saturating); pivots need n entries.", $w_len, (n: usize, out: *mut usize), [out.is_null() => 1 => "out"], |fault|
            output(out, || Ok::<_, Error<$t>>(ricemath_ode::dae::dae_work_len(n)).map_err(fault)));
        solver_export!("Writes the DAE workspace length with a finite-difference Jacobian (4*n more than the plain length).", $w_fd, (n: usize, out: *mut usize), [out.is_null() => 1 => "out"], |fault|
            output(out, || Ok::<_, Error<$t>>(ricemath_ode::dae::dae_fd_work_len(n)).map_err(fault)));
        solver_export!("Writes the DAE workspace length for a banded Jacobian with kl lower and ku upper diagonals.", $w_band, (n: usize, kl: usize, ku: usize, out: *mut usize), [out.is_null() => 3 => "out"], |fault|
            output(out, || Ok::<_, Error<$t>>(ricemath_ode::dae::dae_band_work_len(n, kl, ku)).map_err(fault)));
        solver_export!("Writes the workspace length of the consistent start (2*n*n+6*n, saturating); pivots need n entries.", $w_cs, (n: usize, out: *mut usize), [out.is_null() => 1 => "out"], |fault|
            output(out, || Ok::<_, Error<$t>>(ricemath_ode::dae::dae_consistent_start_work_len(n)).map_err(fault)));
        solver_export!("Writes the workspace length of the consistent start with finite differences (4*n more).", $w_csfd, (n: usize, out: *mut usize), [out.is_null() => 1 => "out"], |fault|
            output(out, || Ok::<_, Error<$t>>(ricemath_ode::dae::dae_consistent_start_fd_work_len(n)).map_err(fault)));
        solver_export!("Integrates F(t, y, yp) = 0 (index 1) with variable-order BDF from consistent y and yp (both n entries, updated in place) and writes counters. work needs the dae work length, pivots n. jac writes dF/dy + c dF/dyp row-major. Both callbacks receive ctx.", $d,
            (f: RmOdeResidual<$t>, jac: RmOdeDaeJacobian<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, yp: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", y.is_null() => 5 => "y", yp.is_null() => 6 => "yp", options.is_null() => 8 => "options", work.is_null() => 9 => "work", pivots.is_null() => 11 => "pivots", out.is_null() => 13 => "out"], |fault|
            output(out, || ricemath_ode::dae::dae(dae_residual(f, ctx), dae_jacobian(jac, ctx), (t0, t1), slice_mut(y, n), slice_mut(yp, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like DAE solve, and calls observe(t0, t1, order, d, n, ctx) after each accepted step; d holds order+1 rows of n backward differences.", $d_obs,
            (f: RmOdeResidual<$t>, jac: RmOdeDaeJacobian<$t>, observe: RmOdeBdfObserver<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, yp: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", observe.is_none() => 2 => "observe", y.is_null() => 6 => "y", yp.is_null() => 7 => "yp", options.is_null() => 9 => "options", work.is_null() => 10 => "work", pivots.is_null() => 12 => "pivots", out.is_null() => 14 => "out"], |fault|
            output(out, || ricemath_ode::dae::dae_observe(dae_residual(f, ctx), dae_jacobian(jac, ctx), &mut bdf_observer(observe, ctx), (t0, t1), (slice_mut(y, n), slice_mut(yp, n)), &options_of(&read(options)), (slice_mut(work, work_len), slice_mut(pivots, pivots_len))).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like DAE solve, and the error test skips the variables whose differential flag (one byte each, `differential_len` entries, 1 is differential, 0 is algebraic; other values are an error) is zero.", $d_diff,
            (f: RmOdeResidual<$t>, jac: RmOdeDaeJacobian<$t>, ctx: *mut c_void, differential: *const u8, differential_len: usize, t0: $t, t1: $t, y: *mut $t, yp: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", differential.is_null() => 3 => "differential", y.is_null() => 7 => "y", yp.is_null() => 8 => "yp", options.is_null() => 10 => "options", work.is_null() => 11 => "work", pivots.is_null() => 13 => "pivots", out.is_null() => 15 => "out"], |fault|
            output(out, || ricemath_ode::dae::dae_differential(dae_residual(f, ctx), dae_jacobian(jac, ctx), flags::<$t>(differential, differential_len).map_err(fault)?, (t0, t1), (slice_mut(y, n), slice_mut(yp, n)), &options_of(&read(options)), (slice_mut(work, work_len), slice_mut(pivots, pivots_len))).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like DAE solve but estimates the Jacobian by finite differences. work needs the dae fd work length.", $d_fd,
            (f: RmOdeResidual<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, yp: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", y.is_null() => 4 => "y", yp.is_null() => 5 => "yp", options.is_null() => 7 => "options", work.is_null() => 8 => "work", pivots.is_null() => 10 => "pivots", out.is_null() => 12 => "out"], |fault|
            output(out, || ricemath_ode::dae::dae_fd(dae_residual(f, ctx), (t0, t1), (slice_mut(y, n), slice_mut(yp, n)), &options_of(&read(options)), (slice_mut(work, work_len), slice_mut(pivots, pivots_len))).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like DAE solve with a banded Jacobian; jac writes the band layout of the band LU. work needs the dae band work length.", $d_band,
            (f: RmOdeResidual<$t>, jac: RmOdeDaeJacobian<$t>, ctx: *mut c_void, kl: usize, ku: usize, t0: $t, t1: $t, y: *mut $t, yp: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", y.is_null() => 7 => "y", yp.is_null() => 8 => "yp", options.is_null() => 10 => "options", work.is_null() => 11 => "work", pivots.is_null() => 13 => "pivots", out.is_null() => 15 => "out"], |fault|
            output(out, || ricemath_ode::dae::dae_band(dae_residual(f, ctx), dae_jacobian(jac, ctx), (kl, ku), (t0, t1), (slice_mut(y, n), slice_mut(yp, n)), &options_of(&read(options)), (slice_mut(work, work_len), slice_mut(pivots, pivots_len))).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Finds consistent y and yp at t0: keeps y of each differential variable (flag nonzero) and solves for its yp and for y of each algebraic variable. work needs the consistent start work length, pivots n.", $d_cs,
            (f: RmOdeResidual<$t>, jac: RmOdeDaeJacobian<$t>, ctx: *mut c_void, t0: $t, y: *mut $t, yp: *mut $t, n: usize, differential: *const u8, differential_len: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", jac.is_none() => 1 => "jac", y.is_null() => 4 => "y", yp.is_null() => 5 => "yp", differential.is_null() => 7 => "differential", options.is_null() => 9 => "options", work.is_null() => 10 => "work", pivots.is_null() => 12 => "pivots", out.is_null() => 14 => "out"], |fault|
            output(out, || ricemath_ode::dae::dae_consistent_start(dae_residual(f, ctx), dae_jacobian(jac, ctx), t0, (slice_mut(y, n), slice_mut(yp, n)), flags::<$t>(differential, differential_len).map_err(fault)?, &options_of(&read(options)), (slice_mut(work, work_len), slice_mut(pivots, pivots_len))).map(|stats| stats_to(&stats)).map_err(fault)));
        solver_export!("Like the consistent start but estimates the Jacobian by finite differences. work needs the consistent start fd work length.", $d_csfd,
            (f: RmOdeResidual<$t>, ctx: *mut c_void, t0: $t, y: *mut $t, yp: *mut $t, n: usize, differential: *const u8, differential_len: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats),
            [f.is_none() => 0 => "f", y.is_null() => 3 => "y", yp.is_null() => 4 => "yp", differential.is_null() => 6 => "differential", options.is_null() => 8 => "options", work.is_null() => 9 => "work", pivots.is_null() => 11 => "pivots", out.is_null() => 13 => "out"], |fault|
            output(out, || ricemath_ode::dae::dae_consistent_start_fd(dae_residual(f, ctx), t0, (slice_mut(y, n), slice_mut(yp, n)), flags::<$t>(differential, differential_len).map_err(fault)?, &options_of(&read(options)), (slice_mut(work, work_len), slice_mut(pivots, pivots_len))).map(|stats| stats_to(&stats)).map_err(fault)));
    };
}
#[rustfmt::skip]
dae_exports!(f64, rm_ode_dae_work_len, rm_ode_dae_fd_work_len, rm_ode_dae_band_work_len, rm_ode_dae_consistent_start_work_len, rm_ode_dae_consistent_start_fd_work_len, rm_ode_dae, rm_ode_dae_observe, rm_ode_dae_differential, rm_ode_dae_fd, rm_ode_dae_band, rm_ode_dae_consistent_start, rm_ode_dae_consistent_start_fd);
#[rustfmt::skip]
dae_exports!(f32, rm_ode_dae_work_len_f32, rm_ode_dae_fd_work_len_f32, rm_ode_dae_band_work_len_f32, rm_ode_dae_consistent_start_work_len_f32, rm_ode_dae_consistent_start_fd_work_len_f32, rm_ode_dae_f32, rm_ode_dae_observe_f32, rm_ode_dae_differential_f32, rm_ode_dae_fd_f32, rm_ode_dae_band_f32, rm_ode_dae_consistent_start_f32, rm_ode_dae_consistent_start_fd_f32);
/// Writes the saturating Richardson work length.
/// # Safety
/// out must be aligned, writable and disjoint from detail. detail may be null;
/// otherwise it must be aligned and writable. Each call uses its own detail.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_ode_richardson_work_len(stages: usize, n: usize, out: *mut usize, detail: *mut RmOdeErrorDetail) -> i32 { finish(run(|| { nulls!(out => 2 => "out"); output(out, || Ok(ricemath_ode::fixed::richardson_work_len(stages, n))) }), detail) }
/// Extracts the low-byte error kind.
#[must_use]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_ode_error_kind(code: i32) -> i32 { code & 255 }
/// Returns a static NUL-terminated name of the error kind.
#[must_use]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_ode_error_kind_name(code: i32) -> *const c_char {
    match rm_ode_error_kind(code) {
        0 => c"ok", 1 => c"invalid_input", 2 => c"step_size_too_small", 3 => c"too_many_steps",
        4 => c"non_finite_value", 5 => c"singular_matrix", 6 => c"null_pointer", 7 => c"panic",
        8 => c"unknown_error", _ => c"unknown",
    }.as_ptr()
}
#[rustfmt::skip]
static VERSION: [u8; ricemath_ode::VERSION.len() + 1] = const {
    let mut bytes = [0; ricemath_ode::VERSION.len() + 1];
    let (mut source, mut target): (_, &mut [u8]) = (ricemath_ode::VERSION.as_bytes(), &mut bytes);
    while let ([value, rest @ ..], [slot, tail @ ..]) = (source, target) {
        *slot = *value; source = rest; target = tail;
    }
    bytes
};
/// Returns the static NUL-terminated core version.
#[must_use]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_ode_version() -> *const c_char { VERSION.as_ptr().cast() }
#[rustfmt::skip]
macro_rules! python_exports {
    ($t:ty, $band_len:ident, $rosenbrock23_fd_work_len:ident, $band_lu_factor:ident, $band_lu_solve:ident, $lu_det:ident, $lu_solve_transpose:ident, $band_lu_det:ident, $matrix_norm1:ident, $lu_rcond1:ident, $fd_jacobian:ident, $rosenbrock23_fd:ident) => {
        solver_export!("Calls core `band_len`; buffers have their declared lengths.", $band_len, (n: usize, kl: usize, ku: usize, out: *mut usize), [out.is_null() => 3 => "out"], |fault| output(out, || Ok::<_, Error<$t>>(ricemath_ode::linalg::band_len(n, kl, ku)).map_err(fault)));
        solver_export!("Calls core `rosenbrock23_fd_work_len`; buffers have their declared lengths.", $rosenbrock23_fd_work_len, (n: usize, out: *mut usize), [out.is_null() => 1 => "out"], |fault| output(out, || Ok::<_, Error<$t>>(ricemath_ode::rosenbrock23::rosenbrock23_fd_work_len(n)).map_err(fault)));
        solver_export!("Calls core `band_lu_factor`; buffers have their declared lengths.", $band_lu_factor, (ab: *mut $t, ab_len: usize, n: usize, kl: usize, ku: usize, pivots: *mut usize, pivots_len: usize), [ab.is_null() => 0 => "ab", pivots.is_null() => 5 => "pivots"], |fault| ricemath_ode::linalg::band_lu_factor(slice_mut(ab, ab_len), n, kl, ku, slice_mut(pivots, pivots_len)).map_err(fault));
        solver_export!("Calls core `band_lu_solve`; buffers have their declared lengths.", $band_lu_solve, (ab: *const $t, ab_len: usize, n: usize, kl: usize, ku: usize, pivots: *const usize, pivots_len: usize, b: *mut $t, b_len: usize), [ab.is_null() => 0 => "ab", pivots.is_null() => 5 => "pivots", b.is_null() => 7 => "b"], |fault| ricemath_ode::linalg::band_lu_solve(slice(ab, ab_len), n, kl, ku, slice(pivots, pivots_len), slice_mut(b, b_len)).map_err(fault));
        solver_export!("Calls core `lu_det`; buffers have their declared lengths.", $lu_det, (a: *const $t, a_len: usize, n: usize, pivots: *const usize, pivots_len: usize, out: *mut $t), [a.is_null() => 0 => "a", pivots.is_null() => 3 => "pivots", out.is_null() => 5 => "out"], |fault| output(out, || ricemath_ode::linalg::lu_det(slice(a, a_len), n, slice(pivots, pivots_len)).map_err(fault)));
        solver_export!("Calls core `lu_solve_transpose`; buffers have their declared lengths.", $lu_solve_transpose, (a: *const $t, a_len: usize, n: usize, pivots: *const usize, pivots_len: usize, b: *mut $t, b_len: usize), [a.is_null() => 0 => "a", pivots.is_null() => 3 => "pivots", b.is_null() => 5 => "b"], |fault| ricemath_ode::linalg::lu_solve_transpose(slice(a, a_len), n, slice(pivots, pivots_len), slice_mut(b, b_len)).map_err(fault));
        solver_export!("Calls core `band_lu_det`; buffers have their declared lengths.", $band_lu_det, (ab: *const $t, ab_len: usize, n: usize, kl: usize, ku: usize, pivots: *const usize, pivots_len: usize, out: *mut $t), [ab.is_null() => 0 => "ab", pivots.is_null() => 5 => "pivots", out.is_null() => 7 => "out"], |fault| output(out, || ricemath_ode::linalg::band_lu_det(slice(ab, ab_len), n, kl, ku, slice(pivots, pivots_len)).map_err(fault)));
        solver_export!("Calls core `matrix_norm1`; buffers have their declared lengths.", $matrix_norm1, (a: *const $t, a_len: usize, n: usize, out: *mut $t), [a.is_null() => 0 => "a", out.is_null() => 3 => "out"], |fault| output(out, || ricemath_ode::linalg::matrix_norm1(slice(a, a_len), n).map_err(fault)));
        solver_export!("Calls core `lu_rcond1`; buffers have their declared lengths.", $lu_rcond1, (a: *const $t, a_len: usize, n: usize, pivots: *const usize, pivots_len: usize, anorm: $t, work: *mut $t, work_len: usize, out: *mut $t), [a.is_null() => 0 => "a", pivots.is_null() => 3 => "pivots", work.is_null() => 6 => "work", out.is_null() => 8 => "out"], |fault| output(out, || ricemath_ode::linalg::lu_rcond1(slice(a, a_len), n, slice(pivots, pivots_len), anorm, slice_mut(work, work_len)).map_err(fault)));
        solver_export!("Calls core `fd_jacobian`; buffers have their declared lengths.", $fd_jacobian, (f: RmOdeRhs<$t>, ctx: *mut c_void, t: $t, y: *const $t, n: usize, f0: *const $t, f0_len: usize, jy: *mut $t, jy_len: usize, jt: *mut $t, jt_len: usize, work: *mut $t, work_len: usize), [f.is_none() => 0 => "f", y.is_null() => 3 => "y", f0.is_null() => 5 => "f0", jy.is_null() => 7 => "jy", jt.is_null() => 9 => "jt", work.is_null() => 11 => "work"], |fault| ricemath_ode::rosenbrock23::fd_jacobian(&mut rhs(f, ctx), t, slice(y, n), slice(f0, f0_len), slice_mut(jy, jy_len), slice_mut(jt, jt_len), slice_mut(work, work_len)).map_err(fault));
        solver_export!("Calls core `rosenbrock23_fd`; buffers have their declared lengths.", $rosenbrock23_fd, (f: RmOdeRhs<$t>, ctx: *mut c_void, t0: $t, t1: $t, y: *mut $t, n: usize, options: *const RmOdeOptions<$t>, work: *mut $t, work_len: usize, pivots: *mut usize, pivots_len: usize, out: *mut RmOdeStats), [f.is_none() => 0 => "f", y.is_null() => 4 => "y", options.is_null() => 6 => "options", work.is_null() => 7 => "work", pivots.is_null() => 9 => "pivots", out.is_null() => 11 => "out"], |fault| output(out, || ricemath_ode::rosenbrock23::rosenbrock23_fd(rhs(f, ctx), t0, t1, slice_mut(y, n), &options_of(&read(options)), slice_mut(work, work_len), slice_mut(pivots, pivots_len)).map(|stats| stats_to(&stats)).map_err(fault)));
    };
}
#[rustfmt::skip]
python_exports!(f64, rm_ode_band_len, rm_ode_rosenbrock23_fd_work_len, rm_ode_band_lu_factor, rm_ode_band_lu_solve, rm_ode_lu_det, rm_ode_lu_solve_transpose, rm_ode_band_lu_det, rm_ode_matrix_norm1, rm_ode_lu_rcond1, rm_ode_fd_jacobian, rm_ode_rosenbrock23_fd);
#[rustfmt::skip]
python_exports!(f32, rm_ode_band_len_f32, rm_ode_rosenbrock23_fd_work_len_f32, rm_ode_band_lu_factor_f32, rm_ode_band_lu_solve_f32, rm_ode_lu_det_f32, rm_ode_lu_solve_transpose_f32, rm_ode_band_lu_det_f32, rm_ode_matrix_norm1_f32, rm_ode_lu_rcond1_f32, rm_ode_fd_jacobian_f32, rm_ode_rosenbrock23_fd_f32);
/// Writes the Rosenbrock workspace length for single-precision callers.
/// # Safety
/// out is writable and aligned; detail is null or writable and disjoint from out.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_ode_rosenbrock23_work_len_f32(n: usize, out: *mut usize, detail: *mut RmOdeErrorDetail) -> i32 { finish(run(|| { nulls!(out => 1 => "out"); output(out, || Ok(ricemath_ode::rosenbrock23_work_len(n))) }), detail) }
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    #[cfg(not(feature = "std"))]
    extern crate std;
    use std::vec::Vec;
    use super::*;
    use core::{ffi::CStr, mem::{size_of, offset_of}, ptr};
    macro_rules! call {
        ($name:ident($($arg:expr),*), $expected:expr) => {
            // SAFETY: tests supply live, disjoint objects, or null pointers rejected by the export.
            let code = unsafe { $name($($arg),*, ptr::null_mut()) };
            assert_eq!(code, $expected);
        };
    }
    macro_rules! precision_tests {
        ($module:ident, $t:ty, $default:ident, $validate:ident, $norm:ident, $hermite:ident, $os:expr, $oo:expr, $es:expr, $eo:expr, $as:expr, $ao:expr) => {
            mod $module { use super::*;
                #[test]
                fn options_and_errors() {
                    let original = Options::<$t>::default(); let mut out = options_to(&original);
                    call!($default(&raw mut out), 0);
                    assert_eq!([out.rtol.to_bits(), out.atol.to_bits()], [original.rtol.to_bits(), original.atol.to_bits()]);
                    assert_eq!([out.first_step.to_bits(), out.max_step.to_bits()], [original.first_step.to_bits(), original.max_step.to_bits()]);
                    assert_eq!(out.max_steps, 100_000); assert_eq!(options_of(&out), original);
                    call!($validate(&raw const out), 0);
                    for field in 0..3 {
                        out = options_to(&original);
                        match field { 0 => out.rtol = -1.0, 1 => out.atol = <$t>::NAN, _ => out.max_steps = 0 }
                        call!($validate(&raw const out), 257);
                    }
                    call!($validate(ptr::null()), 262); call!($default(ptr::null_mut()), 262);
                }
                #[test]
                fn norm_and_hermite_bits() {
                    let (err, y0, y1) = ([<$t>::from_f64(1e-7), -3e-8], [1.0, 2.0], [1.1, 1.9]);
                    let mut out: $t = 9.0;
                    call!($norm(err.as_ptr(), y0.as_ptr(), y1.as_ptr(), 2, 1e-6, 1e-3, &raw mut out), 0);
                    assert_eq!(out.to_bits(), ricemath_ode::error_norm(&err, &y0, &y1, 1e-6, 1e-3).to_bits());
                    let (y0, y1, f0, f1) = ([<$t>::ONE], [0.5], [-1.0], [-0.25]);
                    let mut step = RmOdeAccepted { t0: 0.0, t1: 1.0, y0: y0.as_ptr(), y1: y1.as_ptr(), f0: f0.as_ptr(), f1: f1.as_ptr(), n: 1 };
                    let accepted = Accepted { t0: 0.0, t1: 1.0, y0: &y0, y1: &y1, f0: &f0, f1: &f1 };
                    for t in [0.0, 0.25, 1.0] {
                        let mut expected = [0.0]; ricemath_ode::hermite(&accepted, t, &mut expected);
                        call!($hermite(&raw const step, t, &raw mut out, 1), 0);
                        assert_eq!(out.to_bits(), expected[0].to_bits());
                    }
                    let saved = out.to_bits(); call!($hermite(&raw const step, 0.0, &raw mut out, 0), 0);
                    assert_eq!(out.to_bits(), saved);
                    call!($hermite(ptr::null(), 0.0, &raw mut out, 1), 262);
                    call!($hermite(&raw const step, 0.0, ptr::null_mut(), 0), 774);
                    step.y1 = ptr::null(); call!($hermite(&raw const step, 0.0, &raw mut out, 1), 262);
                    assert_eq!(out.to_bits(), saved);
                }
                #[test]
                fn layouts() {
                    assert_eq!((size_of::<RmOdeOptions<$t>>(), offset_of!(RmOdeOptions<$t>, max_steps)), ($os, $oo));
                    assert_eq!((size_of::<RmOdeEvent<$t>>(), offset_of!(RmOdeEvent<$t>, found), offset_of!(RmOdeEvent<$t>, stats)), ($es, size_of::<$t>(), $eo));
                    #[cfg(target_pointer_width = "64")]
                    assert_eq!((size_of::<RmOdeAccepted<$t>>(), offset_of!(RmOdeAccepted<$t>, y0), offset_of!(RmOdeAccepted<$t>, f1), offset_of!(RmOdeAccepted<$t>, n)), ($as, $ao, $ao + 24, $ao + 32));
                }
            }
        };
    }
    precision_tests!(double, f64, rm_ode_default_options, rm_ode_validate_options, rm_ode_error_norm, rm_ode_hermite, 40, 32, 32, 12, 56, 16);
    precision_tests!(single, f32, rm_ode_default_options_f32, rm_ode_validate_options_f32, rm_ode_error_norm_f32, rm_ode_hermite_f32, 20, 16, 28, 8, 48, 8);
    #[test]
    fn codes_lengths_and_text() {
        let mut out = 99;
        for (method, stages) in [4, 7, 6, 6, 4, 1, 2, 2, 2, 3, 4].into_iter().enumerate() {
            call!(rm_ode_method_stages(i32::try_from(method).unwrap(), &raw mut out), 0); assert_eq!(out, stages);
        }
        for method in [99, -1] {
            out = 99; call!(rm_ode_method_stages(method, &raw mut out), 257); assert_eq!(out, 99);
        }
        call!(rm_ode_work_len(4, 3, &raw mut out), 0); assert_eq!(out, ricemath_ode::work_len(4, 3));
        call!(rm_ode_rosenbrock23_work_len(2, &raw mut out), 0); assert_eq!(out, 22);
        let inputs = ["method", "f", "ctx", "t0", "t1", "y", "n", "options"];
        for (name, expected) in [("atol", 2049), ("tableau", 257)] {
            assert_eq!(error_code(&Error::<f64>::InvalidInput { name, reason: "bad" }, &inputs), expected);
        }
        assert_eq!(error_code(&Error::TooManySteps { t: 1.0 }, &inputs), 3);
        assert_eq!(error_code(&Error::<f64>::SingularMatrix { column: 2 }, &inputs), 5);
        for (code, name) in [(0, "ok"), (1, "invalid_input"), (2, "step_size_too_small"), (3, "too_many_steps"), (4, "non_finite_value"), (5, "singular_matrix"), (6, "null_pointer"), (7, "panic"), (8, "unknown_error"), (2049, "invalid_input"), (99, "unknown")] {
            // SAFETY: the export returns a static NUL-terminated string.
            let text = unsafe { CStr::from_ptr(rm_ode_error_kind_name(code)) };
            assert_eq!(text.to_str().unwrap(), name);
        }
        assert_eq!(rm_ode_error_kind(2049), 1); assert_eq!(size_of::<RmOdeStats>(), 20);
        // SAFETY: the export returns a static NUL-terminated version string.
        let text = unsafe { CStr::from_ptr(rm_ode_version()) };
        assert_eq!(text.to_str().unwrap(), ricemath_ode::VERSION);
    }
    fn used_detail() -> RmOdeErrorDetail {
        RmOdeErrorDetail { code: 99, set: 31, expected: 9, found: 9, index: 9,
            expected_value: 9.0, found_value: 9.0, field: [1; 32], reason: [1; 128] }
    }
    fn text_is(bytes: &[c_char], expected: &str) {
        let actual: Vec<u8> = bytes.iter().map(|b| b.to_ne_bytes()[0]).collect();
        assert_eq!(core::str::from_utf8(&actual[..expected.len()]).unwrap(), expected);
        assert!(actual.iter().skip(expected.len()).all(|b| *b == 0));
    }
    fn detail_is(d: &RmOdeErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!((d.code, d.set, d.expected, d.found, d.index), (code, 0, 0, 0, 0));
        assert_eq!((d.expected_value.to_bits(), d.found_value.to_bits()), (0, 0));
        text_is(&d.field, field); text_is(&d.reason, reason);
    }
    macro_rules! invoke {
        ($call:expr) => {{
            // SAFETY: tests supply disjoint live objects or null pointers rejected before use.
            unsafe { $call }
        }};
    }
    macro_rules! detail_tests {
        ($test:ident, $t:ty, $default:ident, $validate:ident, $norm:ident, $hermite:ident) => {
            #[test]
            fn $test() {
                let mut d = used_detail(); let mut options = options_to(&Options::<$t>::default());
                for (field, reason) in [("rtol", "must be finite and at least 0"), ("max_steps", "must be at least 1")] {
                    options = options_to(&Options::<$t>::default());
                    if field == "rtol" { options.rtol = -1.0; } else { options.max_steps = 0; }
                    d = used_detail();
                    assert_eq!(invoke!($validate(&raw const options, &raw mut d)), 257);
                    detail_is(&d, 257, field, reason);
                    assert_eq!(invoke!($validate(&raw const options, ptr::null_mut())), 257);
                }
                let y = [<$t>::ONE]; let mut out: $t = 91.0;
                for detail in [&raw mut d, ptr::null_mut()] {
                    assert_eq!(invoke!($norm(y.as_ptr(), y.as_ptr(), y.as_ptr(), 1, 0.0, 1.0, ptr::null_mut(), detail)), 1798);
                }
                detail_is(&d, 1798, "out", "the pointer is null");
                let step = RmOdeAccepted { t0: 0.0, t1: 1.0, y0: y.as_ptr(), y1: ptr::null(), f0: y.as_ptr(), f1: y.as_ptr(), n: 1 };
                d = used_detail();
                for detail in [&raw mut d, ptr::null_mut()] {
                    assert_eq!(invoke!($hermite(&raw const step, 0.5, &raw mut out, 1, detail)), 262);
                    assert_eq!(out.to_bits(), <$t>::from_f64(91.0).to_bits());
                }
                detail_is(&d, 262, "y1", "the pointer is null");
                assert_eq!(invoke!($default(&raw mut options, &raw mut d)), 0);
                detail_is(&d, 0, "", ""); d = used_detail();
                assert_eq!(invoke!($validate(&raw const options, &raw mut d)), 0);
                detail_is(&d, 0, "", "");
                for detail in [&raw mut d, ptr::null_mut()] {
                    assert_eq!(invoke!($default(ptr::null_mut(), detail)), 262);
                    assert_eq!(invoke!($validate(ptr::null(), detail)), 262);
                }
                detail_is(&d, 262, "options", "the pointer is null");
                for (err, y0, y1, field, code) in [(ptr::null(), y.as_ptr(), y.as_ptr(), "err", 262), (y.as_ptr(), ptr::null(), y.as_ptr(), "y0", 518), (y.as_ptr(), y.as_ptr(), ptr::null(), "y1", 774)] {
                    d = used_detail();
                    for detail in [&raw mut d, ptr::null_mut()] {
                        assert_eq!(invoke!($norm(err, y0, y1, 1, 0.0, 1.0, &raw mut out, detail)), code);
                        assert_eq!(out.to_bits(), <$t>::from_f64(91.0).to_bits());
                    }
                    detail_is(&d, code, field, "the pointer is null");
                }
                d = used_detail();
                assert_eq!(invoke!($norm(y.as_ptr(), y.as_ptr(), y.as_ptr(), 1, 0.0, 1.0, &raw mut out, &raw mut d)), 0);
                detail_is(&d, 0, "", ""); assert_eq!(out.to_bits(), <$t>::ONE.to_bits());
                let step = RmOdeAccepted { y1: y.as_ptr(), ..step }; d = used_detail();
                assert_eq!(invoke!($hermite(&raw const step, 0.0, &raw mut out, 1, &raw mut d)), 0);
                detail_is(&d, 0, "", ""); assert_eq!(out.to_bits(), <$t>::ONE.to_bits());
            }
        };
    }
    detail_tests!(details_f64, f64, rm_ode_default_options, rm_ode_validate_options, rm_ode_error_norm, rm_ode_hermite);
    detail_tests!(details_f32, f32, rm_ode_default_options_f32, rm_ode_validate_options_f32, rm_ode_error_norm_f32, rm_ode_hermite_f32);
    #[test]
    fn detail_layout_and_method() {
        assert_eq!(size_of::<RmOdeErrorDetail>(), 208);
        assert_eq!([offset_of!(RmOdeErrorDetail, code), offset_of!(RmOdeErrorDetail, set), offset_of!(RmOdeErrorDetail, expected), offset_of!(RmOdeErrorDetail, found), offset_of!(RmOdeErrorDetail, index), offset_of!(RmOdeErrorDetail, expected_value), offset_of!(RmOdeErrorDetail, found_value), offset_of!(RmOdeErrorDetail, field), offset_of!(RmOdeErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        let mut d = used_detail(); let mut out = 91;
        for detail in [&raw mut d, ptr::null_mut()] {
            assert_eq!(invoke!(rm_ode_method_stages(99, &raw mut out, detail)), 257); assert_eq!(out, 91);
        }
        detail_is(&d, 257, "method", "must be a method code from 0 through 10");
        for detail in [&raw mut d, ptr::null_mut()] {
            assert_eq!(invoke!(rm_ode_method_stages(0, ptr::null_mut(), detail)), 518);
            assert_eq!(invoke!(rm_ode_work_len(4, 1, ptr::null_mut(), detail)), 774);
            assert_eq!(invoke!(rm_ode_rosenbrock23_work_len(1, ptr::null_mut(), detail)), 518);
        }
        for operation in 0..3 {
            d = used_detail();
            let code = match operation {
                0 => invoke!(rm_ode_method_stages(0, &raw mut out, &raw mut d)),
                1 => invoke!(rm_ode_work_len(4, 1, &raw mut out, &raw mut d)),
                _ => invoke!(rm_ode_rosenbrock23_work_len(1, &raw mut out, &raw mut d)),
            };
            assert_eq!(code, 0); detail_is(&d, 0, "", "");
        }
    }
    #[test]
    fn core_details_and_utf8() {
        for column in [0, 2] {
            let d = fault_of(&Error::<f64>::SingularMatrix { column }, &[]).detail();
            assert_eq!((d.code, d.set, d.index), (5, RM_ODE_DETAIL_INDEX, u64::try_from(column).unwrap()));
            text_is(&d.field, ""); text_is(&d.reason, "");
        }
        for (error, code, time) in [(Error::TooManySteps { t: 1.5_f64 }, 3, 1.5_f64), (Error::StepSizeTooSmall { t: 2.0, h: 1e-300 }, 2, 2.0), (Error::NonFiniteValue { t: 0.0 }, 4, 0.0)] {
            let d = fault_of(&error, &[]).detail();
            assert_eq!((d.code, d.set, d.found_value.to_bits()), (code, RM_ODE_DETAIL_FOUND_VALUE, time.to_bits()));
        }
        assert_eq!(fault_of(&Error::TooManySteps { t: 0.5_f32 }, &[]).detail().found_value.to_bits(), 0.5_f64.to_bits());
        let d = fault_of(&Error::<f64>::InvalidInput { name: "atol", reason: "rtol + atol must be greater than 0" }, &["method", "f", "ctx", "t0", "t1", "y", "n", "options"]).detail();
        detail_is(&d, 2049, "atol", "rtol + atol must be greater than 0");
        for text in ["a".repeat(31), "a".repeat(32), "a".repeat(40), std::format!("{}é", "a".repeat(30))] {
            let mut f = fault_of(&Error::<f64>::SingularMatrix { column: 0 }, &[]);
            let mut field = [0; 32]; copy_text(&mut field, &text);
            let len = if text.ends_with('é') { 30 } else { 31 };
            text_is(&field, &"a".repeat(len));
            f.field = "abcdefghijklmnopqrstuvwxyzabcdef";
            text_is(&f.detail().field, "abcdefghijklmnopqrstuvwxyzabcde");
        }
        for text in ["a".repeat(127), "a".repeat(128), "a".repeat(136), std::format!("{}é", "a".repeat(126))] {
            let mut reason = [1; 128]; copy_text(&mut reason, &text);
            text_is(&reason, &"a".repeat(if text.ends_with('é') { 126 } else { 127 }));
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_and_threads() {
        let mut d = used_detail();
        assert_eq!(finish(run(|| { assert_eq!(1, 2); Ok(()) }), &raw mut d), 7);
        detail_is(&d, 7, "", "the library had an internal error");
        let threads: Vec<_> = (0..4).map(|i| std::thread::spawn(move || {
            let mut d = used_detail(); let mut out = 91;
            let mut options = options_to(&Options::<f64>::default()); options.rtol = -1.0;
            let (code, field) = match i {
                0 => (invoke!(rm_ode_validate_options(&raw const options, &raw mut d)), "rtol"),
                1 => (invoke!(rm_ode_method_stages(99, &raw mut out, &raw mut d)), "method"),
                2 => (invoke!(rm_ode_work_len(1, 1, ptr::null_mut(), &raw mut d)), "out"),
                _ => (invoke!(rm_ode_default_options(ptr::null_mut(), &raw mut d)), "out"),
            };
            assert_eq!(d.code, code); assert_eq!(code, match i { 0 | 1 => 257, 2 => 774, _ => 262 }); text_is(&d.field, field);
        })).collect();
        for thread in threads { thread.join().unwrap(); }
    }

    macro_rules! solver_tests {
        ($module:ident, $t:ty, $factor:ident, $linear:ident, $step:ident, $initial:ident, $solve:ident, $observe:ident, $fixed:ident) => {
            mod $module {
                use super::*;
                fn decay_core(_: $t, y: &[$t], dy: &mut [$t]) { dy[0] = -y[0]; }
                fn oscillator_core(_: $t, y: &[$t], dy: &mut [$t]) { dy[0] = y[1]; dy[1] = -y[0]; }
                unsafe extern "C" fn decay(_: $t, y: *const $t, dy: *mut $t, n: usize, _: *mut c_void) {
                    decay_core(0.0, slice(y, n), slice_mut(dy, n));
                }
                unsafe extern "C" fn oscillator(_: $t, y: *const $t, dy: *mut $t, n: usize, ctx: *mut c_void) {
                    oscillator_core(0.0, slice(y, n), slice_mut(dy, n));
                    if !ctx.is_null() { slice_mut(ctx.cast::<u32>(), 2)[0] += 1; }
                }
                unsafe extern "C" fn observe(step: *const RmOdeAccepted<$t>, ctx: *mut c_void) -> i32 {
                    let step = read(step); assert_eq!(step.n, 2); assert!(step.t1 > step.t0);
                    for (y, f) in [(slice(step.y0, 2), slice(step.f0, 2)), (slice(step.y1, 2), slice(step.f1, 2))] {
                        bits(f, &[y[1], -y[0]]);
                    }
                    let counts = slice_mut(ctx.cast::<u32>(), 2); counts[1] += 1; 0
                }
                unsafe extern "C" fn stop(step: *const RmOdeAccepted<$t>, ctx: *mut c_void) -> i32 {
                    // SAFETY: the solver supplies a live step and the test supplies two counters.
                    unsafe { observe(step, ctx) }; 1
                }
                fn bits(a: &[$t], b: &[$t]) {
                    assert_eq!(a.len(), b.len());
                    for (a, b) in a.iter().zip(b) { assert_eq!(a.to_bits(), b.to_bits()); }
                }
                #[test]
                fn solvers_match_core() {
                    let mut options = Options::<$t>::default(); options.rtol = 1e-6; options.atol = 1e-9;
                    let c_options = options_to(&options);
                    for method in 0..5 {
                        let (mut y, mut expected) = ([1.0, 0.0], [1.0, 0.0]);
                        let (mut work, mut core_work) = ([0.0; 18], [0.0; 18]); let mut out = RmOdeStats::default();
                        let mut counts = [0_u32; 2]; let ctx = counts.as_mut_ptr().cast();
                        let core = with_method!(method, |tableau| ricemath_ode::fixed::solve_fixed(tableau, oscillator_core, 0.0, 10.0, 10, &mut expected, &mut core_work)).unwrap();
                        call!($fixed(method, Some(oscillator), ctx, 0.0, 10.0, 10, y.as_mut_ptr(), 2, work.as_mut_ptr(), 18, &raw mut out), 0);
                        bits(&y, &expected); assert_eq!(out, stats_to(&core)); assert_eq!(counts[0], out.evaluations);
                        if method == 4 { continue; }
                        for mode in 0..3 {
                            y = [1.0, 0.0]; expected = y; counts = [0; 2];
                            let mut accepted = 0;
                            let core = if mode == 0 {
                                with_method!(method, |tableau| ricemath_ode::solve::solve(tableau, oscillator_core, 0.0, 10.0, &mut expected, &options, &mut core_work))
                            } else {
                                with_method!(method, |tableau| ricemath_ode::solve::solve_with(tableau, oscillator_core, 0.0, 10.0, &mut expected, &options, &mut core_work, |_: &Accepted<'_, $t>| { accepted += 1; mode == 2 }))
                            }.unwrap();
                            if mode == 0 {
                                call!($solve(method, Some(oscillator), ctx, 0.0, 10.0, y.as_mut_ptr(), 2, &raw const c_options, work.as_mut_ptr(), 18, &raw mut out), 0);
                            } else {
                                let observer: RmOdeObserver<$t> = Some(if mode == 2 { stop } else { observe });
                                call!($observe(method, Some(oscillator), observer, ctx, 0.0, 10.0, y.as_mut_ptr(), 2, &raw const c_options, work.as_mut_ptr(), 18, &raw mut out), 0);
                                assert_eq!(counts[1], accepted); if mode == 2 { assert_eq!(accepted, 1); }
                            }
                            bits(&y, &expected); assert_eq!(out, stats_to(&core)); assert_eq!(counts[0], out.evaluations);
                        }
                    }
                }
                #[test]
                fn step_initial_and_lu() {
                    let (mut k, mut core_k) = ([-1.0, 0.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]);
                    let (mut y, mut err, mut cy, mut ce) = ([0.0], [0.0], [0.0], [0.0]);
                    ricemath_ode::step::step(&BS23, &mut decay_core, 0.0, 0.1, &[1.0], &mut core_k, &mut cy, &mut ce).unwrap();
                    call!($step(0, Some(decay), ptr::null_mut(), 0.0, 0.1, [1.0].as_ptr(), 1, k.as_mut_ptr(), 4, y.as_mut_ptr(), err.as_mut_ptr()), 0);
                    bits(&k, &core_k); bits(&y, &cy); bits(&err, &ce);
                    let options = Options::<$t>::default(); let c_options = options_to(&options); let mut work = [0.0; 2]; let mut out = 91.0;
                    let expected = ricemath_ode::control::initial_step(&mut decay_core, 0.0, 5.0, &[1.0], &[-1.0], 4, &options, &mut work).unwrap();
                    call!($initial(Some(decay), ptr::null_mut(), 0.0, 5.0, [1.0].as_ptr(), [-1.0].as_ptr(), 1, 4, &raw const c_options, work.as_mut_ptr(), 2, &raw mut out), 0);
                    bits(&[out], &[expected]);
                    let (mut a, mut ca, mut pivots, mut cp) = ([0.0, 1.0, 2.0, 3.0], [0.0, 1.0, 2.0, 3.0], [0; 2], [0; 2]);
                    ricemath_ode::linalg::lu_factor(&mut ca, 2, &mut cp).unwrap();
                    call!($factor(a.as_mut_ptr(), 4, 2, pivots.as_mut_ptr(), 2), 0); bits(&a, &ca); assert_eq!(pivots, cp);
                    let (mut b, mut cb) = ([1.0, 5.0], [1.0, 5.0]); ricemath_ode::linalg::lu_solve(&ca, 2, &cp, &mut cb).unwrap();
                    call!($linear(a.as_ptr(), 4, 2, pivots.as_ptr(), 2, b.as_mut_ptr(), 2), 0); bits(&b, &cb);
                    call!($factor(a.as_mut_ptr(), 4, 0, pivots.as_mut_ptr(), 2), 769);
                }
                #[test]
                fn boundary_nulls_and_success_detail() {
                    let mut d = used_detail(); let mut a = [1.0]; let mut pivots = [0];
                    assert_eq!(invoke!($factor(a.as_mut_ptr(), 1, 1, pivots.as_mut_ptr(), 1, &raw mut d)), 0);
                    detail_is(&d, 0, "", "");
                    call!($factor(ptr::null_mut(), 0, 0, pivots.as_mut_ptr(), 1), 262);
                    call!($factor(a.as_mut_ptr(), 1, 1, ptr::null_mut(), 0), 1030);
                    call!($linear(a.as_ptr(), 1, 1, pivots.as_ptr(), 1, ptr::null_mut(), 0), 1542);
                    let mut work = [0.0; 6]; let mut out = RmOdeStats::default(); let options = options_to(&Options::<$t>::default());
                    call!($observe(0, Some(decay), None, ptr::null_mut(), 0.0, 1.0, a.as_mut_ptr(), 1, &raw const options, work.as_mut_ptr(), 6, &raw mut out), 774);
                    call!($fixed(0, None, ptr::null_mut(), 0.0, 1.0, 1, a.as_mut_ptr(), 1, work.as_mut_ptr(), 6, &raw mut out), 518);
                    call!($step(0, None, ptr::null_mut(), 0.0, 0.1, a.as_ptr(), 1, work.as_mut_ptr(), 6, ptr::null_mut(), ptr::null_mut()), 518);
                    call!($initial(None, ptr::null_mut(), 0.0, 1.0, a.as_ptr(), a.as_ptr(), 1, 4, &raw const options, work.as_mut_ptr(), 6, ptr::null_mut()), 262);
                    d = used_detail();
                    assert_eq!(invoke!($solve(0, Some(decay), ptr::null_mut(), 0.0, 1.0, a.as_mut_ptr(), 1, &raw const options, work.as_mut_ptr(), 6, &raw mut out, &raw mut d)), 0);
                    detail_is(&d, 0, "", "");
                }
                #[test]
                fn errors_and_details() {
                    let mut d = used_detail();
                    for case in 0..9 {
                        for detail in [&raw mut d, ptr::null_mut()] {
                            let mut y = [1.0, 0.0]; let mut work = [0.0; 18]; let mut options = Options::<$t>::default();
                            if case == 3 { options.rtol = -1.0; } if case == 5 { options.max_steps = 1; }
                            let core = ricemath_ode::solve::solve(&BS23, oscillator_core, 0.0, 10.0, &mut y, &options, &mut work);
                            let core_y = y; let mut y = [1.0, 0.0]; let options = options_to(&options);
                            let marker = RmOdeStats { steps: 91, ..RmOdeStats::default() }; let mut out = marker;
                            let code = invoke!($solve(if case == 0 { 4 } else if case == 8 { 99 } else { 0 }, if case == 6 { None } else { Some(oscillator) }, ptr::null_mut(), 0.0, if case == 1 { <$t>::NAN } else { 10.0 }, y.as_mut_ptr(), if case == 2 { 0 } else { 2 }, &raw const options, work.as_mut_ptr(), if case == 4 { 0 } else { 18 }, if case == 7 { ptr::null_mut() } else { &raw mut out }, detail));
                            assert_eq!(code, [257, 1281, 1537, 2049, 2305, 3, 518, 2822, 257][case]); assert_eq!(out, marker);
                            if case == 5 { bits(&y, &core_y); }
                            if !detail.is_null() {
                                if case == 0 { detail_is(&d, 257, "tableau", "has no error estimate"); }
                                if case == 1 { detail_is(&d, 1281, "t1", "must be finite"); }
                                if case == 8 { text_is(&d.field, "method"); }
                                if case == 5 {
                                    let Error::TooManySteps { t } = core.unwrap_err() else { panic!("wrong core error"); };
                                    assert_eq!(d, fault_of(&Error::TooManySteps { t }, &[]).detail());
                                    assert_eq!(d.set, RM_ODE_DETAIL_FOUND_VALUE);
                                }
                            }
                        }
                    }
                    for detail in [&raw mut d, ptr::null_mut()] {
                        let mut a = [1.0, 2.0, 2.0, 4.0]; let mut pivots = [0; 2];
                        assert_eq!(invoke!($factor(a.as_mut_ptr(), 4, 2, pivots.as_mut_ptr(), 2, detail)), 5);
                    }
                    assert_eq!(d, fault_of(&Error::<$t>::SingularMatrix { column: 1 }, &[]).detail());
                    assert_eq!((d.set, d.index), (RM_ODE_DETAIL_INDEX, 1));
                }
            }
        };
    }
    solver_tests!(solvers_f64, f64, rm_ode_lu_factor, rm_ode_lu_solve, rm_ode_step, rm_ode_initial_step, rm_ode_solve, rm_ode_solve_with, rm_ode_solve_fixed);
    solver_tests!(solvers_f32, f32, rm_ode_lu_factor_f32, rm_ode_lu_solve_f32, rm_ode_step_f32, rm_ode_initial_step_f32, rm_ode_solve_f32, rm_ode_solve_with_f32, rm_ode_solve_fixed_f32);

    macro_rules! advanced_tests {
        ($module:ident, $t:ty, $dense:ident, $event:ident, $step:ident, $solve:ident) => {
            mod $module {
                use super::*;
                fn decay_core(_: $t, y: &[$t], dy: &mut [$t]) { dy[0] = -y[0]; }
                fn oscillator_core(_: $t, y: &[$t], dy: &mut [$t]) { dy[0] = y[1]; dy[1] = -y[0]; }
                fn stiff_core(t: $t, y: &[$t], dy: &mut [$t]) { dy[0] = -1000.0 * (y[0] - Float::cos(t)); }
                fn jac_core(t: $t, _: &[$t], j: &mut [$t], jt: &mut [$t]) { j[0] = -1000.0; jt[0] = -1000.0 * Float::sin(t); }
                fn decay_jac(_: $t, _: &[$t], j: &mut [$t], jt: &mut [$t]) { j[0] = -1.0; jt[0] = 0.0; }
                unsafe extern "C" fn decay(t: $t, y: *const $t, dy: *mut $t, n: usize, _: *mut c_void) {
                    decay_core(t, slice(y, n), slice_mut(dy, n));
                }
                unsafe extern "C" fn oscillator(t: $t, y: *const $t, dy: *mut $t, n: usize, _: *mut c_void) {
                    oscillator_core(t, slice(y, n), slice_mut(dy, n));
                }
                unsafe extern "C" fn stiff(t: $t, y: *const $t, dy: *mut $t, n: usize, ctx: *mut c_void) {
                    stiff_core(t, slice(y, n), slice_mut(dy, n)); slice_mut(ctx.cast::<u32>(), 2)[0] += 1;
                }
                unsafe extern "C" fn jac(t: $t, y: *const $t, j: *mut $t, jt: *mut $t, n: usize, ctx: *mut c_void) {
                    jac_core(t, slice(y, n), slice_mut(j, n * n), slice_mut(jt, n)); slice_mut(ctx.cast::<u32>(), 2)[1] += 1;
                }
                unsafe extern "C" fn dj(t: $t, y: *const $t, j: *mut $t, jt: *mut $t, n: usize, _: *mut c_void) {
                    decay_jac(t, slice(y, n), slice_mut(j, n * n), slice_mut(jt, n));
                }
                unsafe extern "C" fn crossing(_: $t, y: *const $t, n: usize, ctx: *mut c_void) -> $t {
                    slice_mut(ctx.cast::<u32>(), 1)[0] += 1; slice(y, n)[0] - 0.5
                }
                unsafe extern "C" fn no_crossing(_: $t, y: *const $t, n: usize, _: *mut c_void) -> $t { slice(y, n)[0] + 1.0 }
                fn bits(a: &[$t], b: &[$t]) {
                    assert_eq!(a.len(), b.len());
                    for (a, b) in a.iter().zip(b) { assert_eq!(a.to_bits(), b.to_bits()); }
                }
                #[test]
                fn dense_matches_core() {
                    let mut options = Options::<$t>::default(); options.rtol = 1e-6; options.atol = 1e-9;
                    let c_options = options_to(&options); let times = [0.0, 0.5, 1.0, 2.5];
                    for method in 0..2 {
                        let (mut y, mut cy) = ([1.0, 0.0], [1.0, 0.0]);
                        let (mut samples, mut cs) = ([0.0; 8], [0.0; 8]);
                        let (mut work, mut cw) = ([0.0; 18], [0.0; 18]); let mut stats = RmOdeStats::default(); let mut d = used_detail();
                        let core = with_method!(method, |tableau| ricemath_ode::dense::solve_dense(tableau, oscillator_core, 0.0, &mut cy, &times, &mut cs, &options, &mut cw)).unwrap();
                        assert_eq!(invoke!($dense(method, Some(oscillator), ptr::null_mut(), 0.0, y.as_mut_ptr(), 2, times.as_ptr(), 4, samples.as_mut_ptr(), 8, &raw const c_options, work.as_mut_ptr(), 18, &raw mut stats, &raw mut d)), 0);
                        bits(&y, &cy); bits(&samples, &cs); assert_eq!(stats, stats_to(&core)); detail_is(&d, 0, "", "");
                    }
                }
                #[test]
                fn event_matches_core() {
                    let mut options = Options::<$t>::default(); options.rtol = 1e-8; options.atol = 1e-10;
                    let c_options = options_to(&options);
                    for method in 0..2 {
                        for found in [false, true] {
                            let (mut y, mut cy) = ([1.0], [1.0]); let (mut work, mut cw) = ([0.0; 10], [0.0; 10]);
                            let mut core_calls = 0;
                            let core = with_method!(method, |tableau| ricemath_ode::event::solve_event(tableau, decay_core, |_, y| { core_calls += 1; if found { y[0] - 0.5 } else { y[0] + 1.0 } }, 0.0, 2.0, &mut cy, &options, &mut cw)).unwrap();
                            let mut out = RmOdeEvent { t: 91.0, found: -1, stats: RmOdeStats::default() }; let mut calls = [0_u32];
                            let callback: RmOdeEventFn<$t> = Some(if found { crossing } else { no_crossing });
                            call!($event(method, Some(decay), callback, calls.as_mut_ptr().cast(), 0.0, 2.0, y.as_mut_ptr(), 1, &raw const c_options, work.as_mut_ptr(), 10, &raw mut out), 0);
                            bits(&y, &cy); bits(&[out.t], &[core.t]); assert_eq!(out.found, i32::from(found)); assert_eq!(core.found, found); assert_eq!(out.stats, stats_to(&core.stats));
                            if found { assert_eq!(calls[0], core_calls); } else { bits(&[out.t], &[2.0]); }
                        }
                    }
                }
                #[test]
                fn rosenbrock_matches_core() {
                    let (mut out, mut expected) = ([0.0; 2], [0.0; 2]); let (mut work, mut cw) = ([0.0; 10], [0.0; 10]); let mut pivots = [0];
                    ricemath_ode::rosenbrock23::rosenbrock23_step(&mut decay_core, &mut decay_jac, 0.0, 0.01, &[1.0], &mut expected, &mut cw, &mut pivots).unwrap();
                    call!($step(Some(decay), Some(dj), ptr::null_mut(), 0.0, 0.01, [1.0].as_ptr(), 1, out.as_mut_ptr(), 2, work.as_mut_ptr(), 10, pivots.as_mut_ptr(), 1), 0); bits(&out, &expected);
                    let options = Options::<$t>::default(); let c_options = options_to(&options); let (mut y, mut cy) = ([0.0], [0.0]);
                    let core = ricemath_ode::rosenbrock23::rosenbrock23(stiff_core, jac_core, 0.0, 1.0, &mut cy, &options, &mut cw, &mut pivots).unwrap();
                    let mut counts = [0_u32; 2]; let mut stats = RmOdeStats::default();
                    call!($solve(Some(stiff), Some(jac), counts.as_mut_ptr().cast(), 0.0, 1.0, y.as_mut_ptr(), 1, &raw const c_options, work.as_mut_ptr(), 10, pivots.as_mut_ptr(), 1, &raw mut stats), 0);
                    bits(&y, &cy); assert_eq!(stats, stats_to(&core)); assert!(stats.jacobians > 0); assert_eq!(counts, [stats.evaluations, stats.jacobians]);
                }
                #[test]
                fn errors_preserve_outputs_and_details() {
                    let options = options_to(&Options::<$t>::default()); let mut work = [0.0; 10]; let mut pivots = [0];
                    let marker = RmOdeStats { steps: 91, ..RmOdeStats::default() }; let mut d = used_detail();
                    for case in 0..6 {
                        for detail in [&raw mut d, ptr::null_mut()] {
                            let mut y = [1.0]; let mut samples = [91.0; 2]; let mut stats = marker;
                            let event_marker = RmOdeEvent { t: 91.0, found: -1, stats: marker }; let mut event = event_marker;
                            let code = match case {
                                0 | 1 => invoke!($dense(0, Some(decay), ptr::null_mut(), 0.0, y.as_mut_ptr(), 1, [0.0, 1.0].as_ptr(), if case == 0 { 0 } else { 2 }, samples.as_mut_ptr(), if case == 1 { 1 } else { 2 }, &raw const options, work.as_mut_ptr(), 10, &raw mut stats, detail)),
                                2 | 3 => invoke!($solve(Some(decay), if case == 3 { None } else { Some(dj) }, ptr::null_mut(), 0.0, 1.0, y.as_mut_ptr(), 1, &raw const options, work.as_mut_ptr(), 10, pivots.as_mut_ptr(), if case == 2 { 0 } else { 1 }, &raw mut stats, detail)),
                                4 => invoke!($event(0, Some(decay), None, ptr::null_mut(), 0.0, 2.0, y.as_mut_ptr(), 1, &raw const options, work.as_mut_ptr(), 10, &raw mut event, detail)),
                                _ => invoke!($step(Some(decay), Some(dj), ptr::null_mut(), 0.0, <$t>::NAN, y.as_ptr(), 1, samples.as_mut_ptr(), 2, work.as_mut_ptr(), 10, pivots.as_mut_ptr(), 1, detail)),
                            };
                            assert_eq!(code, [1793, 2305, 2817, 518, 774, 1281][case]); assert_eq!(stats, marker); assert_eq!(event, event_marker); bits(&samples, &[91.0; 2]);
                        }
                        match case {
                            0 => detail_is(&d, 1793, "t_out", "must not be empty"),
                            3 => detail_is(&d, 518, "jac", "the pointer is null"),
                            5 => detail_is(&d, 1281, "h", "must be finite"),
                            _ => {}
                        }
                    }
                }
            }
        };
    }
    advanced_tests!(advanced_f64, f64, rm_ode_solve_dense, rm_ode_solve_event, rm_ode_rosenbrock23_step, rm_ode_rosenbrock23);
    advanced_tests!(advanced_f32, f32, rm_ode_solve_dense_f32, rm_ode_solve_event_f32, rm_ode_rosenbrock23_step_f32, rm_ode_rosenbrock23_f32);

}
