//! The extended public API is available directly from the crate root.
mod common;
use ricemath_ode::{
    EULER, EventOptions, HEUN, MIDPOINT, RALSTON, RK38, SSPRK3, band_len, band_lu_det,
    band_lu_factor, band_lu_solve, fd_jacobian, lu_det, lu_rcond1, lu_solve_transpose,
    matrix_norm1, richardson_work_len, rosenbrock23_fd, rosenbrock23_fd_work_len, solve_event_dir,
    solve_fixed_richardson, solve_integral,
};

/// Given the root API, when its names are imported, then compilation and fixture replay succeed.
#[test]
fn root_imports_compile() {
    type Rhs = fn(f64, &[f64], &mut [f64]);
    type Event = fn(f64, &[f64]) -> f64;
    let _ = (EULER, HEUN, MIDPOINT, RALSTON, RK38, SSPRK3);
    let _ = EventOptions::new(&ricemath_ode::Options::<f64>::default());
    let _ = (band_len, richardson_work_len, rosenbrock23_fd_work_len);
    let _ = (
        band_lu_det::<f64>,
        band_lu_factor::<f64>,
        band_lu_solve::<f64>,
        lu_det::<f64>,
        lu_rcond1::<f64>,
        lu_solve_transpose::<f64>,
        matrix_norm1::<f64>,
    );
    let _ = (
        fd_jacobian::<f64, Rhs>,
        rosenbrock23_fd::<f64, Rhs>,
        solve_event_dir::<f64, Rhs, Event, 4>,
        solve_fixed_richardson::<f64, Rhs, 4>,
        solve_integral::<f64, Rhs, 4>,
    );
    common::replay::<f64, _>("lu_solve", "-", |c| {
        let (n, mut a, mut b) = c.lu();
        let mut pivots = vec![0; n];
        ricemath_ode::lu_factor(&mut a, n, &mut pivots)?;
        ricemath_ode::lu_solve(&a, n, &pivots, &mut b)?;
        Ok(common::Outcome {
            values: b,
            steps: None,
        })
    });
}
