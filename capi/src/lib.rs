//! Tests for the C boundary; implementation follows after the initial failing run.
#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{size_of, offset_of}, ptr};
    use ricemath_ode::{Accepted, Options, Error, error_norm, hermite};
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
                        match field { 0 => out.rtol = -1.0, 1 => out.atol = <$t>::NAN, _ => out.max_steps = 0 }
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
                    let (err, y0, y1) = ([1e-7 as $t, -3e-8], [1.0, 2.0], [1.1, 1.9]);
                    let mut out: $t = 9.0;
                    // SAFETY: inputs contain two values and out is distinct writable memory.
                    assert_eq!(unsafe { $norm(err.as_ptr(), y0.as_ptr(), y1.as_ptr(), 2, 1e-6, 1e-3, &raw mut out) }, 0);
                    assert_eq!(out.to_bits(), error_norm(&err, &y0, &y1, 1e-6, 1e-3).to_bits());
                    let (y0, y1, f0, f1) = ([1.0 as $t], [0.5], [-1.0], [-0.25]);
                    let mut step = RmOdeAccepted { t0: 0.0, t1: 1.0, y0: y0.as_ptr(), y1: y1.as_ptr(), f0: f0.as_ptr(), f1: f1.as_ptr(), n: 1 };
                    let accepted = Accepted { t0: 0.0, t1: 1.0, y0: &y0, y1: &y1, f0: &f0, f1: &f1 };
                    for t in [0.0, 0.25, 1.0] {
                        let mut expected = [0.0];
                        hermite(&accepted, t, &mut expected);
                        // SAFETY: step and its slices are live, out is distinct writable memory.
                        assert_eq!(unsafe { $hermite(&raw const step, t, &raw mut out, 1) }, 0);
                        assert_eq!(out.to_bits(), expected[0].to_bits());
                    }
                    let saved = out.to_bits();
                    // SAFETY: non-null out is valid; zero length writes nothing.
                    assert_eq!(unsafe { $hermite(&raw const step, 0.0, &raw mut out, 0) }, 0);
                    assert_eq!(out.to_bits(), saved);
                    // SAFETY: null step is rejected before dereference.
                    assert_eq!(unsafe { $hermite(ptr::null(), 0.0, &raw mut out, 1) }, 262);
                    // SAFETY: null out is rejected before dereference.
                    assert_eq!(unsafe { $hermite(&raw const step, 0.0, ptr::null_mut(), 0) }, 774);
                    step.y1 = ptr::null();
                    // SAFETY: the null field is rejected before slice creation.
                    assert_eq!(unsafe { $hermite(&raw const step, 0.0, &raw mut out, 1) }, 262);
                    assert_eq!(out.to_bits(), saved);
                }
            }
        };
    }
    precision_tests!(double, f64, rm_ode_default_options, rm_ode_validate_options, rm_ode_error_norm, rm_ode_hermite);
    precision_tests!(single, f32, rm_ode_default_options_f32, rm_ode_validate_options_f32, rm_ode_error_norm_f32, rm_ode_hermite_f32);
    #[test]
    fn codes_lengths_and_text() {
        let mut out = 99;
        for (method, stages) in [4, 7, 6, 6, 4].into_iter().enumerate() {
            // SAFETY: out is valid writable memory.
            assert_eq!(unsafe { rm_ode_method_stages(i32::try_from(method).unwrap(), &raw mut out) }, 0);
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
        assert_eq!(error_code(&Error::<f64>::InvalidInput { name: "atol", reason: "bad" }, &inputs), 2049);
        assert_eq!(error_code(&Error::<f64>::InvalidInput { name: "tableau", reason: "bad" }, &inputs), 257);
        assert_eq!(error_code(&Error::TooManySteps { t: 1.0 }, &inputs), 3);
        assert_eq!(error_code(&Error::<f64>::SingularMatrix { column: 2 }, &inputs), 5);
        for (code, name) in [(0, "ok"), (1, "invalid_input"), (2, "step_size_too_small"), (3, "too_many_steps"), (4, "non_finite_value"), (5, "singular_matrix"), (6, "null_pointer"), (7, "panic"), (8, "unknown_error"), (2049, "invalid_input"), (99, "unknown")] {
            // SAFETY: the export returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_ode_error_kind_name(code)) }.to_str().unwrap(), name);
        }
        assert_eq!(rm_ode_error_kind(2049), 1);
        // SAFETY: the export returns a static NUL-terminated version string.
        assert_eq!(unsafe { CStr::from_ptr(rm_ode_version()) }.to_str().unwrap(), ricemath_ode::VERSION);
    }
    #[test]
    fn layouts() {
        assert_eq!((size_of::<RmOdeOptions<f64>>(), offset_of!(RmOdeOptions<f64>, max_steps)), (40, 32));
        assert_eq!((size_of::<RmOdeOptions<f32>>(), offset_of!(RmOdeOptions<f32>, max_steps)), (20, 16));
        assert_eq!(size_of::<RmOdeStats>(), 20);
        assert_eq!((size_of::<RmOdeEvent<f64>>(), offset_of!(RmOdeEvent<f64>, found), offset_of!(RmOdeEvent<f64>, stats)), (32, 8, 12));
        assert_eq!((size_of::<RmOdeEvent<f32>>(), offset_of!(RmOdeEvent<f32>, found), offset_of!(RmOdeEvent<f32>, stats)), (28, 4, 8));
        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!((size_of::<RmOdeAccepted<f64>>(), offset_of!(RmOdeAccepted<f64>, y0), offset_of!(RmOdeAccepted<f64>, f1), offset_of!(RmOdeAccepted<f64>, n)), (56, 16, 40, 48));
            assert_eq!((size_of::<RmOdeAccepted<f32>>(), offset_of!(RmOdeAccepted<f32>, y0), offset_of!(RmOdeAccepted<f32>, f1), offset_of!(RmOdeAccepted<f32>, n)), (48, 8, 32, 40));
        }
    }
}
