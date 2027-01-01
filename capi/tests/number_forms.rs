//! The C forms follow the number index, including its unavailable forms and examples.

use std::path::Path;
use std::process::Command;

#[test]
fn index_coverage_and_generated_examples_are_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let output = Command::new("python3")
        .current_dir(root)
        .args(["-I", "tools/gen_c_number_forms.py", "--check", "--self-test"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_tolerance_above_float_range_is_rejected_by_the_native_float_form() {
    let wide = ricemath_ode_capi::options_to(&ricemath_ode::Options::<f64> {
        rtol: 3.5e38,
        ..ricemath_ode::Options::default()
    });
    let single = ricemath_ode_capi::options_to(&ricemath_ode::Options::<f32> {
        rtol: "3.5e38".parse().unwrap(),
        ..ricemath_ode::Options::default()
    });
    assert!(single.rtol.is_infinite());
    // SAFETY: both options have live aligned storage; optional detail is null.
    let (wide_code, single_code) = unsafe {
        (
            ricemath_ode_capi::rm_ode_validate_options(&wide, core::ptr::null_mut()),
            ricemath_ode_capi::rm_ode_validate_options_f32(&single, core::ptr::null_mut()),
        )
    };
    assert_eq!(wide_code, 0);
    assert_eq!(
        ricemath_ode_capi::rm_ode_error_kind(single_code),
        ricemath_ode_capi::RM_ODE_INVALID_INPUT
    );
}
