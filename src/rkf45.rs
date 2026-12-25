//! The Fehlberg 4(5) pair (6 stages), used with the order 5 solution.
//!
//! The specification is in `spec/rkf45.yaml` and the tests are in `tests/rkf45.rs`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const RKF45: Tableau<6>
//! ```
//!
//! Use `crate::tableau::Tableau` (a struct literal inside the crate). Each coefficient is the
//! `f64` literal `p / q` of the fraction below; a zero is `0.0`. Fields: `name: "rkf45"`,
//! `order: 5`, `error_order: 4`, `fsal: false`. The solver keeps the order 5 solution (local
//! extrapolation; design point D2 of `PLAN.md`).
//!
//! ```text
//! c = 0, 1/4, 3/8, 12/13, 1, 1/2
//! A row 2: 1/4
//! A row 3: 3/32, 9/32
//! A row 4: 1932/2197, -7200/2197, 7296/2197
//! A row 5: 439/216, -8, 3680/513, -845/4104
//! A row 6: -8/27, 2, -3544/2565, 1859/4104, -11/40
//! b = 16/135, 0, 6656/12825, 28561/56430, -9/50, 2/55                     (order 5)
//! e = b - b_hat = 1/360, 0, -128/4275, -2197/75240, 1/50, 2/55
//! ```
//!
//! (`b_hat` = 25/216, 0, 1408/2565, 2197/4104, -1/5, 0, order 4.) The fixture generator checks
//! the order conditions in exact rational arithmetic. Fixture rows: `step` and `solve` with
//! method `rkf45`.

use crate::tableau::Tableau;

/// The six-stage Fehlberg 4(5) pair, keeping the order 5 solution with an order 4
/// embedded error estimate. This pair does not reuse the last stage as the first.
///
/// Citation (source text not read; locator missing): Fehlberg, E., *Low-order classical
/// Runge-Kutta formulas with stepsize control and their application to some heat transfer
/// problems*, NASA Technical Report R-315 (1969), as listed in `spec/rkf45.yaml`.
///
/// # Example
///
/// ```
/// use ricemath_ode::rkf45::RKF45;
/// use ricemath_ode::{Options, solve, work_len};
///
/// let mut y = [1.0_f64];
/// let mut work = [0.0; work_len(6, 1)];
/// let stats = solve(
///     &RKF45,
///     |_t, y, dy| dy[0] = -y[0],
///     0.0,
///     1.0,
///     &mut y,
///     &Options::default(),
///     &mut work,
/// )?;
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-3);
/// assert_eq!(stats.steps, stats.accepted + stats.rejected);
/// # Ok::<(), ricemath_ode::Error<f64>>(())
/// ```
pub const RKF45: Tableau<6> = Tableau {
    name: "rkf45",
    a: [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [1.0 / 4.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [3.0 / 32.0, 9.0 / 32.0, 0.0, 0.0, 0.0, 0.0],
        [
            1932.0 / 2197.0,
            -7200.0 / 2197.0,
            7296.0 / 2197.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            439.0 / 216.0,
            -8.0,
            3680.0 / 513.0,
            -845.0 / 4104.0,
            0.0,
            0.0,
        ],
        [
            -8.0 / 27.0,
            2.0,
            -3544.0 / 2565.0,
            1859.0 / 4104.0,
            -11.0 / 40.0,
            0.0,
        ],
    ],
    b: [
        16.0 / 135.0,
        0.0,
        6656.0 / 12825.0,
        28561.0 / 56430.0,
        -9.0 / 50.0,
        2.0 / 55.0,
    ],
    e: [
        1.0 / 360.0,
        0.0,
        -128.0 / 4275.0,
        -2197.0 / 75240.0,
        1.0 / 50.0,
        2.0 / 55.0,
    ],
    c: [0.0, 1.0 / 4.0, 3.0 / 8.0, 12.0 / 13.0, 1.0, 1.0 / 2.0],
    order: 5,
    error_order: 4,
    fsal: false,
};
