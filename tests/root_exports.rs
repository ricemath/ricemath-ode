//! The extended public API is available directly from the crate root.
mod common;
use ricemath_ode::{
    EULER as _, EventOptions as _, HEUN as _, MIDPOINT as _, RALSTON as _, RK38 as _,
    SSPRK3 as _, band_len as _, band_lu_det as _, band_lu_factor as _, band_lu_solve as _,
    fd_jacobian as _, lu_det as _, lu_rcond1 as _, lu_solve_transpose as _, matrix_norm1 as _,
    richardson_work_len as _, rosenbrock23_fd as _, rosenbrock23_fd_work_len as _,
    solve_event_dir as _, solve_fixed_richardson as _, solve_integral as _,
};

/// Given the root API, when its names are imported, then compilation and fixture replay succeed.
#[test]
fn root_imports_compile() {
    common::replay::<f64, _>("lu_solve", "-", |c| {
        let (n, mut a, mut b) = c.lu();
        let mut pivots = vec![0; n];
        ricemath_ode::lu_factor(&mut a, n, &mut pivots)?;
        ricemath_ode::lu_solve(&a, n, &pivots, &mut b)?;
        Ok(common::Outcome { values: b, steps: None })
    });
}
