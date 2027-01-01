//! The C forms follow the number index, including its unavailable forms and examples.

use std::path::Path;
use std::process::Command;

#[test]
fn index_coverage_and_generated_examples_are_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let output = Command::new("python3")
        .current_dir(root)
        .args([
            "-I",
            "tools/gen_c_number_forms.py",
            "--check",
            "--self-test",
        ])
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
    let mut wide = ricemath_ode_capi::options_to(&ricemath_ode::Options::<f64>::default());
    wide.rtol = 3.5e38;
    let mut single = ricemath_ode_capi::options_to(&ricemath_ode::Options::<f32>::default());
    single.rtol = "3.5e38".parse().unwrap();
    assert!(single.rtol.is_infinite());
    // SAFETY: wide has live aligned storage; optional detail is null.
    let wide_code = unsafe {
        ricemath_ode_capi::rm_ode_validate_options(&raw const wide, core::ptr::null_mut())
    };
    // SAFETY: single has live aligned storage; optional detail is null.
    let single_code = unsafe {
        ricemath_ode_capi::rm_ode_validate_options_f32(&raw const single, core::ptr::null_mut())
    };
    assert_eq!(wide_code, 0);
    assert_eq!(
        ricemath_ode_capi::rm_ode_error_kind(single_code),
        ricemath_ode_capi::RM_ODE_INVALID_INPUT
    );
}

#[test]
fn number_type_pages_explain_unavailable_forms() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for name in ["docs/c-api.md", "capi/README.md"] {
        let page = std::fs::read_to_string(root.join(name)).unwrap();
        let section = page.split("## Number types\n").nth(1).unwrap();
        for text in [
            "disables every ratio and integer form",
            "9007199254740993",
            "`int32_t` fits exactly",
            "`error_norm_batch`",
            "`hermite_batch`",
            "double 6; float 6",
            "FLT_MAX",
        ] {
            assert!(section.contains(text), "{name}: missing {text}");
        }
    }
}
