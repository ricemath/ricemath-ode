//! Ordinary differential equation solvers for `f32` and `f64`.
//!
//! Initial value problems `y' = f(t, y)`, `y(t0) = y0`, for a state `y` of `n` values:
//! embedded explicit Runge-Kutta pairs with adaptive steps ([`BS23`], [`DOPRI5`], [`RKF45`],
//! [`CASH_KARP`]), one [`step`](fn@step) of any tableau, the start step rule and error norm
//! ([`initial_step`], [`error_norm`]), and the cubic [`hermite`](fn@hermite) form.
//! Fixed steps use [`solve_fixed`] and [`RK4`]; [`solve_dense`] samples accepted steps and
//! [`solve_event`] locates events. Stiff problems use [`rosenbrock23`](fn@rosenbrock23),
//! [`rosenbrock23_step`] and [`rosenbrock23_work_len`], with [`lu_factor`] and [`lu_solve`].
//!
//! Additional root functions extend the solvers and linear algebra API. The original
//! function index and examples are in the README; these entries link to the full contracts.
//!
//! | Function | Purpose |
//! |---|---|
//! | `solve_integral` | [`solve_integral`] accumulates the solution integral. |
//! | `solve_fixed_richardson` | [`solve_fixed_richardson`] extrapolates fixed steps and estimates error. |
//! | `richardson_work_len` | [`richardson_work_len`] sizes Richardson scratch memory. |
//! | `solve_event_dir` | [`solve_event_dir`] filters events by crossing direction. |
//! | `fd_jacobian` | [`fd_jacobian`] estimates state and time derivatives by finite differences. |
//! | `rosenbrock23_fd` | [`rosenbrock23_fd`] integrates without a supplied Jacobian. |
//! | `rosenbrock23_fd_work_len` | [`rosenbrock23_fd_work_len`] sizes its scratch memory. |
//! | `band_len` | [`band_len`] sizes band matrix storage. |
//! | `band_lu_factor` | [`band_lu_factor`] factors a band matrix with pivoting. |
//! | `band_lu_solve` | [`band_lu_solve`] solves using band LU factors. |
//! | `band_lu_det` | [`band_lu_det`] computes a determinant from band LU factors. |
//! | `lu_det` | [`lu_det`] computes a determinant from dense LU factors. |
//! | `lu_solve_transpose` | [`lu_solve_transpose`] solves the transposed system. |
//! | `matrix_norm1` | [`matrix_norm1`] computes the maximum absolute column sum. |
//! | `lu_rcond1` | [`lu_rcond1`] estimates the reciprocal condition number. |
//!
//! Fixed steps also accept [`EULER`], [`MIDPOINT`], [`HEUN`], [`RALSTON`], [`SSPRK3`]
//! and [`RK38`]. Directional events use [`EventOptions`].
//!
//! The caller gives the right-hand side as a closure `f(t, y, dy)` that writes `f(t, y)` into
//! `dy`, and the work memory as a slice ([`work_len`]). The crate allocates nothing. It is
//! `no_std` without the default feature `std`. All transcendental math goes through `libm`,
//! so results are the same bits on every platform. The crate is unit-neutral: `t` and `y` are
//! in the units of the caller.
//!
//! ```
//! use ricemath_ode::{
//!     DOPRI5, RKF45, CASH_KARP, RK4, BS23, solve, solve_fixed, solve_dense,
//!     solve_event, lu_factor, lu_solve, rosenbrock23, rosenbrock23_step,
//!     rosenbrock23_work_len,
//! };
//! ```
//!
//! ```
//! use ricemath_ode::{BS23, Options, solve, work_len};
//! // The harmonic oscillator y0' = y1, y1' = -y0 from (1, 0) over one period.
//! let f = |_t: f64, y: &[f64], dy: &mut [f64]| {
//!     dy[0] = y[1];
//!     dy[1] = -y[0];
//! };
//! let mut y = [1.0, 0.0];
//! let mut work = [0.0; work_len(4, 2)];
//! let mut options = Options::default();
//! options.rtol = 1e-9;
//! options.atol = 1e-12;
//! let two_pi = 2.0 * core::f64::consts::PI;
//! solve(&BS23, f, 0.0, two_pi, &mut y, &options, &mut work).unwrap();
//! assert!((y[0] - 1.0).abs() < 1e-7 && y[1].abs() < 1e-7);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod dop853_coeffs;
mod dop853_solve;
mod error;
mod float;
mod options;
mod outcome;
mod tableau;

pub mod batch;
pub mod control;
pub mod hermite;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
pub mod solve;
pub mod step;

pub mod cash_karp;
pub mod dense;
pub mod dop853;
pub mod dopri5;
pub mod event;
pub mod fixed;
pub mod linalg;
pub mod rkf45;
pub mod rosenbrock23;

pub use batch::{BatchError, batch_kernel, error_norm_batch, hermite_batch};
pub use error::Error;
pub use float::Float;
pub use options::Options;
pub use outcome::{Accepted, Event, Stats};
pub use tableau::{BS23, Tableau};

// Root-level solver, tableau and linear algebra exports.
pub use cash_karp::CASH_KARP;
pub use control::{error_norm, initial_step};
pub use dense::{solve_dense, solve_integral};
pub use dop853::{
    dop853_dense_eval, dop853_dense_prepare, dop853_error_norm, dop853_solve, dop853_solve_dense,
    dop853_solve_event, dop853_step, dop853_work_len,
};
pub use dopri5::DOPRI5;
pub use event::{EventOptions, solve_event, solve_event_dir};
pub use fixed::{
    EULER, HEUN, MIDPOINT, RALSTON, RK4, RK38, SSPRK3, richardson_work_len, solve_fixed,
    solve_fixed_richardson,
};
pub use hermite::hermite;
pub use linalg::{
    band_len, band_lu_det, band_lu_factor, band_lu_solve, lu_det, lu_factor, lu_rcond1, lu_solve,
    lu_solve_transpose, matrix_norm1,
};
pub use rkf45::RKF45;
pub use rosenbrock23::{
    fd_jacobian, rosenbrock23, rosenbrock23_fd, rosenbrock23_fd_work_len, rosenbrock23_step,
    rosenbrock23_work_len,
};
pub use solve::{solve, solve_with, work_len};
pub use step::step;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}
