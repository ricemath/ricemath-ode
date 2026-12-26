//! Null pointer per C function (D5.5): every exported function that takes a pointer returns
//! `RM_ODE_NULL_POINTER` (kind 6) for null required pointers and callbacks, in both precisions, without
//! an abort or a caught panic. The header inventory at the end proves that no function is left out.
#![cfg(test)]
#[rustfmt::skip]
mod suite {
use core::ptr::{null, null_mut};
use ricemath_ode_capi::*;

const NULL_KIND: i32 = 6;
const PANIC_KIND: i32 = 7;

fn check(name: &str, code: i32, seen: &mut Vec<String>) {
    assert_ne!(rm_ode_error_kind(code), PANIC_KIND, "{name}: caught panic for null pointers");
    assert_eq!(rm_ode_error_kind(code), NULL_KIND, "{name}: code {code} is not RM_ODE_NULL_POINTER");
    assert!(code >= 256, "{name}: code {code} names no argument position");
    seen.push(name.to_string());
}

/// Calls the f64 and the f32 function with the same null arguments and checks both codes.
macro_rules! both {
    ($seen:ident, $a:ident, $b:ident, |$d:ident| ($($arg:expr),*)) => {{
        let mut d64 = core::mem::MaybeUninit::<RmOdeErrorDetail>::zeroed();
        let $d = d64.as_mut_ptr();
        // SAFETY: every pointer argument is null or points to a live detail; the function must check them.
        check(stringify!($a), unsafe { $a($($arg),*) }, &mut $seen);
        let mut d32 = core::mem::MaybeUninit::<RmOdeErrorDetail>::zeroed();
        let $d = d32.as_mut_ptr();
        // SAFETY: as above, for the f32 export.
        check(stringify!($b), unsafe { $b($($arg),*) }, &mut $seen);
    }};
    ($seen:ident, $a:ident, |$d:ident| ($($arg:expr),*)) => {{
        let mut d64 = core::mem::MaybeUninit::<RmOdeErrorDetail>::zeroed();
        let $d = d64.as_mut_ptr();
        // SAFETY: every pointer argument is null or points to a live detail; the function must check them.
        check(stringify!($a), unsafe { $a($($arg),*) }, &mut $seen);
    }};
}

fn call_all() -> Vec<String> {
    let mut s = Vec::new();
    both!(s, rm_ode_default_options, rm_ode_default_options_f32, |d| (null_mut(), d));
    both!(s, rm_ode_validate_options, rm_ode_validate_options_f32, |d| (null(), d));
    both!(s, rm_ode_method_stages, |d| (1, null_mut(), d));
    both!(s, rm_ode_work_len, |d| (1, 1, null_mut(), d));
    both!(s, rm_ode_richardson_work_len, |d| (1, 1, null_mut(), d));
    both!(s, rm_ode_rosenbrock23_work_len, rm_ode_rosenbrock23_work_len_f32, |d| (1, null_mut(), d));
    both!(s, rm_ode_rosenbrock23_fd_work_len, rm_ode_rosenbrock23_fd_work_len_f32, |d| (1, null_mut(), d));
    both!(s, rm_ode_band_len, rm_ode_band_len_f32, |d| (1, 0, 0, null_mut(), d));
    both!(s, rm_ode_error_norm, rm_ode_error_norm_f32, |d| (null(), null(), null(), 1, 1.0, 1.0, null_mut(), d));
    both!(s, rm_ode_hermite, rm_ode_hermite_f32, |d| (null(), 0.0, null_mut(), 1, d));
    both!(s, rm_ode_lu_factor, rm_ode_lu_factor_f32, |d| (null_mut(), 1, 1, null_mut(), 1, d));
    both!(s, rm_ode_lu_solve, rm_ode_lu_solve_f32, |d| (null(), 1, 1, null(), 1, null_mut(), 1, d));
    both!(s, rm_ode_lu_det, rm_ode_lu_det_f32, |d| (null(), 1, 1, null(), 1, null_mut(), d));
    both!(s, rm_ode_lu_solve_transpose, rm_ode_lu_solve_transpose_f32, |d| (null(), 1, 1, null(), 1, null_mut(), 1, d));
    both!(s, rm_ode_matrix_norm1, rm_ode_matrix_norm1_f32, |d| (null(), 1, 1, null_mut(), d));
    both!(s, rm_ode_lu_rcond1, rm_ode_lu_rcond1_f32, |d| (null(), 1, 1, null(), 1, 1.0, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_band_lu_factor, rm_ode_band_lu_factor_f32, |d| (null_mut(), 1, 1, 0, 0, null_mut(), 1, d));
    both!(s, rm_ode_band_lu_solve, rm_ode_band_lu_solve_f32, |d| (null(), 1, 1, 0, 0, null(), 1, null_mut(), 1, d));
    both!(s, rm_ode_band_lu_det, rm_ode_band_lu_det_f32, |d| (null(), 1, 1, 0, 0, null(), 1, null_mut(), d));
    both!(s, rm_ode_step, rm_ode_step_f32, |d| (1, None, null_mut(), 0.0, 0.1, null(), 1, null_mut(), 1, null_mut(), null_mut(), d));
    both!(s, rm_ode_initial_step, rm_ode_initial_step_f32, |d| (None, null_mut(), 0.0, 1.0, null(), null(), 1, 1, null(), null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_solve, rm_ode_solve_f32, |d| (1, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_solve_with, rm_ode_solve_with_f32, |d| (1, None, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_solve_fixed, rm_ode_solve_fixed_f32, |d| (1, None, null_mut(), 0.0, 1.0, 1, null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_solve_dense, rm_ode_solve_dense_f32, |d| (1, None, null_mut(), 0.0, null_mut(), 1, null(), 1, null_mut(), 1, null(), null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_solve_event, rm_ode_solve_event_f32, |d| (1, None, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_solve_event_dir, rm_ode_solve_event_dir_f32, |d| (1, None, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), 0, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_solve_integral, rm_ode_solve_integral_f32, |d| (1, None, null_mut(), 0.0, 1.0, null_mut(), 1, null_mut(), 1, null(), null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_solve_fixed_richardson, rm_ode_solve_fixed_richardson_f32, |d| (1, None, null_mut(), 0.0, 1.0, 1, null_mut(), 1, null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_rosenbrock23_step, rm_ode_rosenbrock23_step_f32, |d| (None, None, null_mut(), 0.0, 0.1, null(), 1, null_mut(), 1, null_mut(), 1, null_mut(), 1, d));
    both!(s, rm_ode_rosenbrock23, rm_ode_rosenbrock23_f32, |d| (None, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_fd_jacobian, rm_ode_fd_jacobian_f32, |d| (None, null_mut(), 0.0, null(), 1, null(), 1, null_mut(), 1, null_mut(), 1, null_mut(), 1, d));
    both!(s, rm_ode_rosenbrock23_fd, rm_ode_rosenbrock23_fd_f32, |d| (None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_dop853_work_len, |d| (1, null_mut(), d));
    both!(s, rm_ode_dop853_step, rm_ode_dop853_step_f32, |d| (None, null_mut(), 0.0, 0.1, null(), 1, null_mut(), 1, null_mut(), null_mut(), null_mut(), d));
    both!(s, rm_ode_dop853_error_norm, rm_ode_dop853_error_norm_f32, |d| (null(), null(), null(), null(), 1, 1.0, 1.0, null_mut(), d));
    both!(s, rm_ode_dop853_dense_prepare, rm_ode_dop853_dense_prepare_f32, |d| (None, null_mut(), 0.0, 0.1, null(), 1, null(), null_mut(), 1, null_mut(), 1, d));
    both!(s, rm_ode_dop853_dense_eval, rm_ode_dop853_dense_eval_f32, |d| (0.0, 0.1, null(), 1, null(), 1, 0.0, null_mut(), 1, d));
    both!(s, rm_ode_dop853_solve, rm_ode_dop853_solve_f32, |d| (None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_dop853_solve_dense, rm_ode_dop853_solve_dense_f32, |d| (None, null_mut(), 0.0, null_mut(), 1, null(), 1, null_mut(), 1, null(), null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_dop853_solve_event, rm_ode_dop853_solve_event_f32, |d| (None, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_radau5_work_len, rm_ode_radau5_work_len_f32, |d| (1, null_mut(), d));
    both!(s, rm_ode_radau5_fd_work_len, rm_ode_radau5_fd_work_len_f32, |d| (1, null_mut(), d));
    both!(s, rm_ode_radau5_tableau, rm_ode_radau5_tableau_f32, |d| (null_mut(), null_mut(), d));
    both!(s, rm_ode_radau5_interp, rm_ode_radau5_interp_f32, |d| (0.5, null(), 1, null(), 3, null_mut(), 1, d));
    both!(s, rm_ode_radau5, rm_ode_radau5_f32, |d| (None, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_radau5_observe, rm_ode_radau5_observe_f32, |d| (None, None, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_radau5_mass, rm_ode_radau5_mass_f32, |d| (None, None, null(), 1, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_radau5_fd, rm_ode_radau5_fd_f32, |d| (None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_radau5_mass_fd, rm_ode_radau5_mass_fd_f32, |d| (None, null(), 1, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_bdf_work_len, rm_ode_bdf_work_len_f32, |d| (1, null_mut(), d));
    both!(s, rm_ode_bdf_fd_work_len, rm_ode_bdf_fd_work_len_f32, |d| (1, null_mut(), d));
    both!(s, rm_ode_bdf_band_work_len, rm_ode_bdf_band_work_len_f32, |d| (1, 0, 0, null_mut(), d));
    both!(s, rm_ode_bdf_interp, rm_ode_bdf_interp_f32, |d| (0.5, 1, null(), 1, null_mut(), 1, d));
    both!(s, rm_ode_bdf, rm_ode_bdf_f32, |d| (None, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_bdf_observe, rm_ode_bdf_observe_f32, |d| (None, None, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_bdf_fd, rm_ode_bdf_fd_f32, |d| (None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_bdf_band, rm_ode_bdf_band_f32, |d| (None, None, null_mut(), 0, 0, 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_bdf_fixed, rm_ode_bdf_fixed_f32, |d| (1, 1, None, None, null_mut(), 0.0, 0.1, null(), 1, null_mut(), 1, null_mut(), 1, null_mut(), 1, d));
    both!(s, rm_ode_dae_work_len, rm_ode_dae_work_len_f32, |d| (1, null_mut(), d));
    both!(s, rm_ode_dae_fd_work_len, rm_ode_dae_fd_work_len_f32, |d| (1, null_mut(), d));
    both!(s, rm_ode_dae_band_work_len, rm_ode_dae_band_work_len_f32, |d| (1, 0, 0, null_mut(), d));
    both!(s, rm_ode_dae_consistent_start_work_len, rm_ode_dae_consistent_start_work_len_f32, |d| (1, null_mut(), d));
    both!(s, rm_ode_dae_consistent_start_fd_work_len, rm_ode_dae_consistent_start_fd_work_len_f32, |d| (1, null_mut(), d));
    both!(s, rm_ode_dae, rm_ode_dae_f32, |d| (None, None, null_mut(), 0.0, 1.0, null_mut(), null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_dae_observe, rm_ode_dae_observe_f32, |d| (None, None, None, null_mut(), 0.0, 1.0, null_mut(), null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_dae_differential, rm_ode_dae_differential_f32, |d| (None, None, null_mut(), null(), 1, 0.0, 1.0, null_mut(), null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_dae_fd, rm_ode_dae_fd_f32, |d| (None, null_mut(), 0.0, 1.0, null_mut(), null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_dae_band, rm_ode_dae_band_f32, |d| (None, None, null_mut(), 0, 0, 0.0, 1.0, null_mut(), null_mut(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_dae_consistent_start, rm_ode_dae_consistent_start_f32, |d| (None, None, null_mut(), 0.0, null_mut(), null_mut(), 1, null(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    both!(s, rm_ode_dae_consistent_start_fd, rm_ode_dae_consistent_start_fd_f32, |d| (None, null_mut(), 0.0, null_mut(), null_mut(), 1, null(), 1, null(), null_mut(), 1, null_mut(), 1, null_mut(), d));
    s
}

#[test]
fn d5_5_every_c_function_returns_null_pointer_without_abort() {
    let seen = call_all();
    let header = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/include/ricemath_ode.h")).unwrap();
    let mut missing = Vec::new();
    for line in header.lines().filter(|l| l.starts_with("int32_t rm_ode_") || l.starts_with("const char *rm_ode_")) {
        let name: String = line.split("rm_ode_").nth(1).unwrap().chars().take_while(|c| *c != '(').collect();
        let args = line.split_once('(').unwrap().1;
        // A function with no pointer argument has no required pointer (error_kind, error_kind_name, version).
        if args.contains('*') && !seen.contains(&format!("rm_ode_{name}")) { missing.push(name); }
    }
    assert!(missing.is_empty(), "no null-pointer check for: {missing:?}");
    assert_eq!(seen.len(), 138, "null-pointer matrix size changed");
}

#[test]
fn d5_5_null_detail_is_accepted_and_null_output_is_still_reported() {
    // The detail pointer is optional: with a null detail the code alone carries NULL_POINTER.
    // SAFETY: all pointers are null; the export must check them before any access.
    let code = unsafe { rm_ode_solve(1, None, null_mut(), 0.0, 1.0, null_mut(), 1, null(), null_mut(), 1, null_mut(), null_mut()) };
    assert_eq!(rm_ode_error_kind(code), NULL_KIND);
    // SAFETY: as above, for the f32 export.
    let code = unsafe { rm_ode_lu_factor_f32(null_mut(), 1, 1, null_mut(), 1, null_mut()) };
    assert_eq!(rm_ode_error_kind(code), NULL_KIND);
}
}
