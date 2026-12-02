//! Thin C layer over `ricemath-ode`, with no formulas of its own.
//! Status is zero on success, otherwise kind + 256 * (argument position + 1),
//! or just kind when no argument is named. Error payloads are not retained.
//! Callers own every slice: pointers must be aligned, valid for their lengths,
//! and writable outputs must not overlap any borrowed input. Null is rejected even
//! for empty slices. No state or allocation; `no_std` without feature `std`.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::{c_char, c_void};
use ricemath_ode::{Accepted, BS23, CASH_KARP, DOPRI5, Error, Float, Options, RK4, RKF45, Stats};
// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
macro_rules! codes {
    ($($name:ident = $value:expr, $doc:literal;)*) => { $(#[doc = $doc] pub const $name: i32 = $value;)* };
}
codes! {
    RM_ODE_OK = 0, "Success.";
    RM_ODE_INVALID_INPUT = 1, "Invalid input.";
    RM_ODE_STEP_SIZE_TOO_SMALL = 2, "Step size below time resolution.";
    RM_ODE_TOO_MANY_STEPS = 3, "Step limit reached.";
    RM_ODE_NON_FINITE_VALUE = 4, "Non-finite derivative.";
    RM_ODE_SINGULAR_MATRIX = 5, "Singular matrix.";
    RM_ODE_NULL_POINTER = 6, "Null pointer or callback.";
    RM_ODE_PANIC = 7, "Caught Rust panic.";
    RM_ODE_UNKNOWN_ERROR = 8, "Unrecognized core error variant.";
    RM_ODE_METHOD_BS23 = 0, "Bogacki-Shampine 3(2).";
    RM_ODE_METHOD_DOPRI5 = 1, "Dormand-Prince 5(4).";
    RM_ODE_METHOD_RKF45 = 2, "Fehlberg 4(5).";
    RM_ODE_METHOD_CASH_KARP = 3, "Cash-Karp 5(4).";
    RM_ODE_METHOD_RK4 = 4, "Classical Runge-Kutta 4.";
}
/// C options, with the same defaults and meanings as [`Options`].
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOdeOptions<T> {
    /// Relative tolerance.
    pub rtol: T,
    /// Absolute tolerance.
    pub atol: T,
    /// Initial step magnitude; zero selects automatic estimation.
    pub first_step: T,
    /// Maximum step magnitude.
    pub max_step: T,
    /// Maximum number of attempted steps.
    pub max_steps: u32,
}
/// Solver counters.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct RmOdeStats {
    /// Attempted steps.
    pub steps: u32,
    /// Accepted steps.
    pub accepted: u32,
    /// Rejected steps.
    pub rejected: u32,
    /// Right-hand-side calls.
    pub evaluations: u32,
    /// Jacobian calls.
    pub jacobians: u32,
}
/// Event result.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOdeEvent<T> {
    /// Event time or integration endpoint.
    pub t: T,
    /// Nonzero when an event was found.
    pub found: i32,
    /// Solver counters.
    pub stats: RmOdeStats,
}
/// Borrowed accepted step; all four arrays have `n` elements.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmOdeAccepted<T> {
    /// Start time.
    pub t0: T,
    /// End time.
    pub t1: T,
    /// Initial state.
    pub y0: *const T,
    /// Final state.
    pub y1: *const T,
    /// Initial derivative.
    pub f0: *const T,
    /// Final derivative.
    pub f1: *const T,
    /// Array length.
    pub n: usize,
}
/// RHS callback: must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeRhs<T> =
    Option<unsafe extern "C" fn(t: T, y: *const T, dy: *mut T, n: usize, ctx: *mut c_void)>;
/// Jacobian callback: row-major `dfdy` has `n*n` entries, `dfdt` has `n`.
/// Must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeJac<T> = Option<
    unsafe extern "C" fn(t: T, y: *const T, dfdy: *mut T, dfdt: *mut T, n: usize, ctx: *mut c_void),
>;
/// Event callback: must not unwind or keep pointers. `ctx` passes unchanged and may be null.
pub type RmOdeEventFn<T> =
    Option<unsafe extern "C" fn(t: T, y: *const T, n: usize, ctx: *mut c_void) -> T>;
/// Observer: nonzero stops. Must not unwind or keep pointers; `ctx` passes unchanged and may be null.
pub type RmOdeObserver<T> =
    Option<unsafe extern "C" fn(step: *const RmOdeAccepted<T>, ctx: *mut c_void) -> i32>;
/// Converts core errors to status codes, mapping option fields and tableau names.
#[must_use]
pub fn error_code<T>(e: &Error<T>, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let name = match *name {
                "rtol" | "atol" | "first_step" | "max_step" | "max_steps" => "options",
                "tableau" => "method",
                other => other,
            };
            let position = inputs
                .iter()
                .position(|v| *v == name)
                .and_then(|k| i32::try_from(k).ok());
            position
                .and_then(|k| k.checked_add(1)?.checked_mul(256)?.checked_add(1))
                .unwrap_or(RM_ODE_INVALID_INPUT)
        }
        Error::StepSizeTooSmall { .. } => RM_ODE_STEP_SIZE_TOO_SMALL,
        Error::TooManySteps { .. } => RM_ODE_TOO_MANY_STEPS,
        Error::NonFiniteValue { .. } => RM_ODE_NON_FINITE_VALUE,
        Error::SingularMatrix { .. } => RM_ODE_SINGULAR_MATRIX,
        _ => RM_ODE_UNKNOWN_ERROR,
    }
}
/// Copies C options into core options.
#[must_use]
pub fn options_of<T: Float>(o: &RmOdeOptions<T>) -> Options<T> {
    let mut result = Options::default();
    result.rtol = o.rtol;
    result.atol = o.atol;
    result.first_step = o.first_step;
    result.max_step = o.max_step;
    result.max_steps = o.max_steps;
    result
}
/// Copies core options into C options.
#[must_use]
pub fn options_to<T: Float>(o: &Options<T>) -> RmOdeOptions<T> {
    RmOdeOptions {
        rtol: o.rtol,
        atol: o.atol,
        first_step: o.first_step,
        max_step: o.max_step,
        max_steps: o.max_steps,
    }
}
/// Copies core solver counters.
#[must_use]
pub fn stats_to(s: &Stats) -> RmOdeStats {
    RmOdeStats {
        steps: s.steps,
        accepted: s.accepted,
        rejected: s.rejected,
        evaluations: s.evaluations,
        jacobians: s.jacobians,
    }
}
macro_rules! with_method {
    ($method:expr, |$tableau:ident| $body:expr) => {
        match $method {
            RM_ODE_METHOD_BS23 => {
                let $tableau = &BS23;
                $body
            }
            RM_ODE_METHOD_DOPRI5 => {
                let $tableau = &DOPRI5;
                $body
            }
            RM_ODE_METHOD_RKF45 => {
                let $tableau = &RKF45;
                $body
            }
            RM_ODE_METHOD_CASH_KARP => {
                let $tableau = &CASH_KARP;
                $body
            }
            RM_ODE_METHOD_RK4 => {
                let $tableau = &RK4;
                $body
            }
            _ => Err(Error::InvalidInput {
                name: "method",
                reason: "must be 0 (bs23), 1 (dopri5), 2 (rkf45), 3 (cash_karp) or 4 (rk4)",
            }),
        }
    };
}
/// Returns the number of stages of a method code.
/// # Errors
/// Returns `InvalidInput` for an unknown code.
pub fn method_stages(method: i32) -> Result<usize, Error<f64>> {
    with_method!(method, |tableau| Ok(tableau.stages()))
}
fn run(f: impl FnOnce() -> i32) -> i32 {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).unwrap_or(RM_ODE_PANIC)
    }
    #[cfg(not(feature = "std"))]
    {
        f()
    }
}
macro_rules! nulls {
    ($($pointer:expr => $position:expr),+ $(,)?) => { $(if $pointer.is_null() { return RM_ODE_NULL_POINTER + 256 * ($position + 1); })+ };
}
fn default_options_impl<T: Float>(out: *mut RmOdeOptions<T>) -> i32 {
    nulls!(out => 0);
    run(|| {
        let value = options_to(&Options::default());
        // SAFETY: the export requires a writable, aligned out object; null was rejected.
        unsafe {
            out.write(value);
        }
        RM_ODE_OK
    })
}
macro_rules! default_options {
    (@one $doc:literal, $name:ident, $t:ty) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must point to a writable aligned options object, or be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(out: *mut RmOdeOptions<$t>) -> i32 { default_options_impl(out) }
    };
    ($doc:literal, $f64:ident, $f32:ident) => { default_options!(@one $doc, $f64, f64); default_options!(@one $doc, $f32, f32); };
}
default_options!(
    "Writes the core default options.",
    rm_ode_default_options,
    rm_ode_default_options_f32
);
fn validate_options_impl<T: Float>(options: *const RmOdeOptions<T>) -> i32 {
    nulls!(options => 0);
    run(|| {
        // SAFETY: the export requires a readable aligned options object; null was rejected.
        let options = unsafe { &*options };
        options_of(options)
            .validate()
            .map_or_else(|e| error_code(&e, &["options"]), |()| RM_ODE_OK)
    })
}
macro_rules! validate_options {
    (@one $doc:literal, $name:ident, $t:ty) => {
        #[doc = $doc]
        /// # Safety
        /// `options` must point to a readable aligned options object, or be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(options: *const RmOdeOptions<$t>) -> i32 { validate_options_impl(options) }
    };
    ($doc:literal, $f64:ident, $f32:ident) => { validate_options!(@one $doc, $f64, f64); validate_options!(@one $doc, $f32, f32); };
}
validate_options!(
    "Validates the C options with the core validator.",
    rm_ode_validate_options,
    rm_ode_validate_options_f32
);
/// Writes the stage count of a method code.
/// # Safety
/// `out` must point to a writable aligned usize, or be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_ode_method_stages(method: i32, out: *mut usize) -> i32 {
    nulls!(out => 1);
    run(|| match method_stages(method) {
        Ok(value) => {
            // SAFETY: out is writable and aligned by the caller contract, and non-null.
            unsafe {
                out.write(value);
            }
            RM_ODE_OK
        }
        Err(e) => error_code(&e, &["method", "out"]),
    })
}
/// Writes the core explicit solver workspace length.
/// # Safety
/// `out` must point to a writable aligned usize, or be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_ode_work_len(stages: usize, n: usize, out: *mut usize) -> i32 {
    nulls!(out => 2);
    run(|| {
        let value = ricemath_ode::work_len(stages, n);
        // SAFETY: out is writable and aligned by the caller contract, and non-null.
        unsafe {
            out.write(value);
        }
        RM_ODE_OK
    })
}
/// Writes the core Rosenbrock workspace length.
/// # Safety
/// `out` must point to a writable aligned usize, or be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_ode_rosenbrock23_work_len(n: usize, out: *mut usize) -> i32 {
    nulls!(out => 1);
    run(|| {
        let value = ricemath_ode::rosenbrock23_work_len(n);
        // SAFETY: out is writable and aligned by the caller contract, and non-null.
        unsafe {
            out.write(value);
        }
        RM_ODE_OK
    })
}
fn error_norm_impl<T: Float>(
    err: *const T,
    y0: *const T,
    y1: *const T,
    n: usize,
    atol: T,
    rtol: T,
    out: *mut T,
) -> i32 {
    nulls!(err => 0, y0 => 1, y1 => 2, out => 6);
    run(|| {
        // SAFETY: caller provides n readable aligned entries at err; null was rejected.
        let err = unsafe { core::slice::from_raw_parts(err, n) };
        // SAFETY: caller provides n readable aligned entries at y0; null was rejected.
        let y0 = unsafe { core::slice::from_raw_parts(y0, n) };
        // SAFETY: caller provides n readable aligned entries at y1; null was rejected.
        let y1 = unsafe { core::slice::from_raw_parts(y1, n) };
        let value = ricemath_ode::error_norm(err, y0, y1, atol, rtol);
        // SAFETY: caller provides a distinct writable aligned out; null was rejected.
        unsafe {
            out.write(value);
        }
        RM_ODE_OK
    })
}
macro_rules! error_norm {
    (@one $doc:literal, $name:ident, $t:ty) => {
        #[doc = $doc]
        /// # Safety
        /// Inputs must each hold n readable aligned values; out must be a distinct
        /// writable aligned value. Slice sizes must fit isize. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(err: *const $t, y0: *const $t, y1: *const $t, n: usize, atol: $t, rtol: $t, out: *mut $t) -> i32 { error_norm_impl(err, y0, y1, n, atol, rtol, out) }
    };
    ($doc:literal, $f64:ident, $f32:ident) => { error_norm!(@one $doc, $f64, f64); error_norm!(@one $doc, $f32, f32); };
}
error_norm!(
    "Writes the core scaled error norm.",
    rm_ode_error_norm,
    rm_ode_error_norm_f32
);
fn hermite_impl<T: Float>(step: *const RmOdeAccepted<T>, t: T, out: *mut T, out_len: usize) -> i32 {
    nulls!(step => 0);
    // SAFETY: caller provides a readable aligned step; null was rejected.
    let step = unsafe { &*step };
    nulls!(step.y0 => 0, step.y1 => 0, step.f0 => 0, step.f1 => 0, out => 2);
    run(|| {
        // SAFETY: caller provides step.n readable aligned y0 entries; null was rejected.
        let y0 = unsafe { core::slice::from_raw_parts(step.y0, step.n) };
        // SAFETY: caller provides step.n readable aligned y1 entries; null was rejected.
        let y1 = unsafe { core::slice::from_raw_parts(step.y1, step.n) };
        // SAFETY: caller provides step.n readable aligned f0 entries; null was rejected.
        let f0 = unsafe { core::slice::from_raw_parts(step.f0, step.n) };
        // SAFETY: caller provides step.n readable aligned f1 entries; null was rejected.
        let f1 = unsafe { core::slice::from_raw_parts(step.f1, step.n) };
        let accepted = Accepted {
            t0: step.t0,
            t1: step.t1,
            y0,
            y1,
            f0,
            f1,
        };
        // SAFETY: caller provides out_len distinct writable aligned entries; null was rejected.
        let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
        ricemath_ode::hermite(&accepted, t, out);
        RM_ODE_OK
    })
}
macro_rules! hermite {
    (@one $doc:literal, $name:ident, $t:ty) => {
        #[doc = $doc]
        /// # Safety
        /// step and its n-element fields must be readable and aligned. out must hold
        /// `out_len` writable aligned values, disjoint from step and its fields.
        /// Slice sizes must fit isize. Null pointers are rejected even at length zero.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(step: *const RmOdeAccepted<$t>, t: $t, out: *mut $t, out_len: usize) -> i32 { hermite_impl(step, t, out, out_len) }
    };
    ($doc:literal, $f64:ident, $f32:ident) => { hermite!(@one $doc, $f64, f64); hermite!(@one $doc, $f32, f32); };
}
hermite!(
    "Writes the core Hermite interpolation, up to `min(out_len, n)` values.",
    rm_ode_hermite,
    rm_ode_hermite_f32
);
/// Extracts the low-byte error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static NUL-terminated name of the error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_error_kind_name(code: i32) -> *const c_char {
    match rm_ode_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"step_size_too_small",
        3 => c"too_many_steps",
        4 => c"non_finite_value",
        5 => c"singular_matrix",
        6 => c"null_pointer",
        7 => c"panic",
        8 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: [u8; ricemath_ode::VERSION.len() + 1] = const {
    let mut bytes = [0; ricemath_ode::VERSION.len() + 1];
    let mut source = ricemath_ode::VERSION.as_bytes();
    let mut target: &mut [u8] = &mut bytes;
    while let ([value, rest @ ..], [slot, tail @ ..]) = (source, target) {
        *slot = *value;
        source = rest;
        target = tail;
    }
    bytes
};
/// Returns the static NUL-terminated core version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ode_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    use ricemath_ode::{Accepted, Error, Options, error_norm, hermite};
    macro_rules! precision_tests {
        ($module:ident, $t:ty, $default:ident, $validate:ident, $norm:ident, $hermite:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn options_and_errors() {
                    let original = Options::<$t>::default();
                    let mut out = options_to(&original);
                    // SAFETY: out is a valid writable options object.
                    assert_eq!(unsafe { $default(&raw mut out) }, 0);
                    assert_eq!(out.rtol.to_bits(), original.rtol.to_bits());
                    assert_eq!(out.atol.to_bits(), original.atol.to_bits());
                    assert_eq!(out.first_step.to_bits(), original.first_step.to_bits());
                    assert_eq!(out.max_step.to_bits(), original.max_step.to_bits());
                    assert_eq!(out.max_steps, 100_000);
                    assert_eq!(options_of(&out), original);
                    // SAFETY: out is a live options object.
                    assert_eq!(unsafe { $validate(&raw const out) }, 0);
                    for field in 0..3 {
                        out = options_to(&original);
                        match field {
                            0 => out.rtol = -1.0,
                            1 => out.atol = <$t>::NAN,
                            _ => out.max_steps = 0,
                        }
                        // SAFETY: out is a live options object.
                        assert_eq!(unsafe { $validate(&raw const out) }, 257);
                    }
                    // SAFETY: null is rejected before dereference.
                    assert_eq!(unsafe { $validate(ptr::null()) }, 262);
                    // SAFETY: null is rejected before dereference.
                    assert_eq!(unsafe { $default(ptr::null_mut()) }, 262);
                }
                #[test]
                fn norm_and_hermite_bits() {
                    let (err, y0, y1) = ([<$t>::from_f64(1e-7), -3e-8], [1.0, 2.0], [1.1, 1.9]);
                    let mut out: $t = 9.0;
                    // SAFETY: inputs contain two values and out is distinct writable memory.
                    assert_eq!(
                        // SAFETY: inputs contain two values and out is distinct writable memory.
                        unsafe {
                            $norm(
                                err.as_ptr(),
                                y0.as_ptr(),
                                y1.as_ptr(),
                                2,
                                1e-6,
                                1e-3,
                                &raw mut out,
                            )
                        },
                        0
                    );
                    assert_eq!(
                        out.to_bits(),
                        error_norm(&err, &y0, &y1, 1e-6, 1e-3).to_bits()
                    );
                    let (y0, y1, f0, f1) = ([<$t>::ONE], [0.5], [-1.0], [-0.25]);
                    let mut step = RmOdeAccepted {
                        t0: 0.0,
                        t1: 1.0,
                        y0: y0.as_ptr(),
                        y1: y1.as_ptr(),
                        f0: f0.as_ptr(),
                        f1: f1.as_ptr(),
                        n: 1,
                    };
                    let accepted = Accepted {
                        t0: 0.0,
                        t1: 1.0,
                        y0: &y0,
                        y1: &y1,
                        f0: &f0,
                        f1: &f1,
                    };
                    for t in [0.0, 0.25, 1.0] {
                        let mut expected = [0.0];
                        hermite(&accepted, t, &mut expected);
                        // SAFETY: step and its slices are live, out is distinct writable memory.
                        assert_eq!(unsafe { $hermite(&raw const step, t, &raw mut out, 1) }, 0);
                        assert_eq!(out.to_bits(), expected[0].to_bits());
                    }
                    let saved = out.to_bits();
                    // SAFETY: non-null out is valid; zero length writes nothing.
                    assert_eq!(
                        // SAFETY: non-null out is valid; zero length writes nothing.
                        unsafe { $hermite(&raw const step, 0.0, &raw mut out, 0) },
                        0
                    );
                    assert_eq!(out.to_bits(), saved);
                    // SAFETY: null step is rejected before dereference.
                    assert_eq!(unsafe { $hermite(ptr::null(), 0.0, &raw mut out, 1) }, 262);
                    // SAFETY: null out is rejected before dereference.
                    assert_eq!(
                        // SAFETY: null out is rejected before dereference.
                        unsafe { $hermite(&raw const step, 0.0, ptr::null_mut(), 0) },
                        774
                    );
                    step.y1 = ptr::null();
                    // SAFETY: the null field is rejected before slice creation.
                    assert_eq!(
                        // SAFETY: the null field is rejected before slice creation.
                        unsafe { $hermite(&raw const step, 0.0, &raw mut out, 1) },
                        262
                    );
                    assert_eq!(out.to_bits(), saved);
                }
            }
        };
    }
    precision_tests!(
        double,
        f64,
        rm_ode_default_options,
        rm_ode_validate_options,
        rm_ode_error_norm,
        rm_ode_hermite
    );
    precision_tests!(
        single,
        f32,
        rm_ode_default_options_f32,
        rm_ode_validate_options_f32,
        rm_ode_error_norm_f32,
        rm_ode_hermite_f32
    );
    #[test]
    fn codes_lengths_and_text() {
        let mut out = 99;
        for (method, stages) in [4, 7, 6, 6, 4].into_iter().enumerate() {
            // SAFETY: out is valid writable memory.
            assert_eq!(
                // SAFETY: out is valid writable memory.
                unsafe { rm_ode_method_stages(i32::try_from(method).unwrap(), &raw mut out) },
                0
            );
            assert_eq!(out, stages);
        }
        for method in [5, -1] {
            out = 99;
            // SAFETY: out is valid writable memory.
            assert_eq!(unsafe { rm_ode_method_stages(method, &raw mut out) }, 257);
            assert_eq!(out, 99);
        }
        // SAFETY: out is valid writable memory.
        assert_eq!(unsafe { rm_ode_work_len(4, 3, &raw mut out) }, 0);
        assert_eq!(out, ricemath_ode::work_len(4, 3));
        // SAFETY: out is valid writable memory.
        assert_eq!(unsafe { rm_ode_rosenbrock23_work_len(2, &raw mut out) }, 0);
        assert_eq!(out, 22);
        let inputs = ["method", "f", "ctx", "t0", "t1", "y", "n", "options"];
        assert_eq!(
            error_code(
                &Error::<f64>::InvalidInput {
                    name: "atol",
                    reason: "bad"
                },
                &inputs
            ),
            2049
        );
        assert_eq!(
            error_code(
                &Error::<f64>::InvalidInput {
                    name: "tableau",
                    reason: "bad"
                },
                &inputs
            ),
            257
        );
        assert_eq!(error_code(&Error::TooManySteps { t: 1.0 }, &inputs), 3);
        assert_eq!(
            error_code(&Error::<f64>::SingularMatrix { column: 2 }, &inputs),
            5
        );
        for (code, name) in [
            (0, "ok"),
            (1, "invalid_input"),
            (2, "step_size_too_small"),
            (3, "too_many_steps"),
            (4, "non_finite_value"),
            (5, "singular_matrix"),
            (6, "null_pointer"),
            (7, "panic"),
            (8, "unknown_error"),
            (2049, "invalid_input"),
            (99, "unknown"),
        ] {
            // SAFETY: the export returns a static NUL-terminated string.
            assert_eq!(
                // SAFETY: the export returns a static NUL-terminated string.
                unsafe { CStr::from_ptr(rm_ode_error_kind_name(code)) }
                    .to_str()
                    .unwrap(),
                name
            );
        }
        assert_eq!(rm_ode_error_kind(2049), 1);
        // SAFETY: the export returns a static NUL-terminated version string.
        assert_eq!(
            // SAFETY: the export returns a static NUL-terminated version string.
            unsafe { CStr::from_ptr(rm_ode_version()) }
                .to_str()
                .unwrap(),
            ricemath_ode::VERSION
        );
    }
    #[test]
    fn layouts() {
        assert_eq!(
            (
                size_of::<RmOdeOptions<f64>>(),
                offset_of!(RmOdeOptions<f64>, max_steps)
            ),
            (40, 32)
        );
        assert_eq!(
            (
                size_of::<RmOdeOptions<f32>>(),
                offset_of!(RmOdeOptions<f32>, max_steps)
            ),
            (20, 16)
        );
        assert_eq!(size_of::<RmOdeStats>(), 20);
        assert_eq!(
            (
                size_of::<RmOdeEvent<f64>>(),
                offset_of!(RmOdeEvent<f64>, found),
                offset_of!(RmOdeEvent<f64>, stats)
            ),
            (32, 8, 12)
        );
        assert_eq!(
            (
                size_of::<RmOdeEvent<f32>>(),
                offset_of!(RmOdeEvent<f32>, found),
                offset_of!(RmOdeEvent<f32>, stats)
            ),
            (28, 4, 8)
        );
        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!(
                (
                    size_of::<RmOdeAccepted<f64>>(),
                    offset_of!(RmOdeAccepted<f64>, y0),
                    offset_of!(RmOdeAccepted<f64>, f1),
                    offset_of!(RmOdeAccepted<f64>, n)
                ),
                (56, 16, 40, 48)
            );
            assert_eq!(
                (
                    size_of::<RmOdeAccepted<f32>>(),
                    offset_of!(RmOdeAccepted<f32>, y0),
                    offset_of!(RmOdeAccepted<f32>, f1),
                    offset_of!(RmOdeAccepted<f32>, n)
                ),
                (48, 8, 32, 40)
            );
        }
    }
}
