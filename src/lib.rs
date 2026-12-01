//! Ordinary differential equation solvers for `f32` and `f64`.
//!
//! Initial value problems `y' = f(t, y)`, `y(t0) = y0`, for a state `y` of `n` values:
//! embedded explicit Runge-Kutta pairs with an adaptive step size (the Bogacki-Shampine 3(2)
//! pair [`BS23`] now; the Dormand-Prince 5(4), Fehlberg 4(5) and Cash-Karp 5(4) pairs by the
//! rows of `PLAN.md`), one step of any tableau ([`step`](fn@step)), the start step rule and the error
//! norm ([`initial_step`], [`error_norm`]), and the cubic Hermite form of an accepted step
//! ([`hermite`](fn@hermite)). The rows of `PLAN.md` add fixed-step RK4, dense output, event location, an
//! LU solve and a Rosenbrock 2(3) method for stiff problems.
//!
//! The caller gives the right-hand side as a closure `f(t, y, dy)` that writes `f(t, y)` into
//! `dy`, and the work memory as a slice ([`work_len`]). The crate allocates nothing. It is
//! `no_std` without the default feature `std`. All transcendental math goes through `libm`,
//! so results are the same bits on every platform. The crate is unit-neutral: `t` and `y` are
//! in the units of the caller.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it. The
//! modules of the rows hold the description of what a row writes.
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
#![forbid(unsafe_code)]

mod error;
mod float;
mod options;
mod outcome;
mod tableau;

pub mod control;
pub mod hermite;
pub mod solve;
pub mod step;

pub mod cash_karp;
pub mod dense;
pub mod dopri5;
pub mod event;
pub mod fixed;
pub mod linalg;
pub mod rkf45;
pub mod rosenbrock23;

pub use error::Error;
pub use float::Float;
pub use options::Options;
pub use outcome::{Accepted, Event, Stats};
pub use tableau::{BS23, Tableau};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use control::{error_norm, initial_step};
pub use hermite::hermite;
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
