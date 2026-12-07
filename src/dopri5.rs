//! The Dormand-Prince 5(4) pair (7 stages, first same as last).
//!
//! Row `DORMAND-PRINCE-5-4`; validated by `tests/dopri5.rs`. The spec file holds the
//! formula, input rules, citations and validation routes:
//!
//! ```text
//! pub const DOPRI5: Tableau<7>
//! ```
//!
//! Use `crate::tableau::Tableau` (a struct literal inside the crate). Each coefficient is the
//! `f64` literal `p / q` of the fraction below (for example `-56.0 / 15.0`); a zero is `0.0`.
//! Fields: `name: "dopri5"`, `order: 5`, `error_order: 4`, `fsal: true`.
//!
//! ```text
//! c = 0, 1/5, 3/10, 4/5, 8/9, 1, 1
//! A row 2: 1/5
//! A row 3: 3/40, 9/40
//! A row 4: 44/45, -56/15, 32/9
//! A row 5: 19372/6561, -25360/2187, 64448/6561, -212/729
//! A row 6: 9017/3168, -355/33, 46732/5247, 49/176, -5103/18656
//! A row 7: 35/384, 0, 500/1113, 125/192, -2187/6784, 11/84
//! b = 35/384, 0, 500/1113, 125/192, -2187/6784, 11/84, 0                  (order 5)
//! e = b - b_hat = 71/57600, 0, -71/16695, 71/1920, -17253/339200, 22/525, -1/40
//! ```
//!
//! (`b_hat` = 5179/57600, 0, 7571/16695, 393/640, -92097/339200, 187/2100, 1/40, order 4.)
//! Row 1 of `A` and the entries on and above the diagonal are 0. The fixture generator checks
//! all 17 order conditions of order 5 for `b` and all 8 of order 4 for `b_hat` in exact
//! rational arithmetic. Fixture rows: `step` and `solve` with method `dopri5` (the driver and
//! the step are the seed functions `crate::solve::solve` and `crate::step::step`).

use crate::tableau::Tableau;

/// The Dormand-Prince 5(4) pair: seven stages, first same as last, with a solution of order
/// 5 and an embedded error order of 4.
///
/// Dormand, J. R. and Prince, P. J., *A family of embedded Runge-Kutta formulae*, Journal of
/// Computational and Applied Mathematics (1980). Citation recorded in `spec/dopri5.yaml`;
/// source text not read.
///
/// # Example
///
/// ```
/// use ricemath_ode::dopri5::DOPRI5;
/// use ricemath_ode::{Options, solve, work_len};
///
/// let mut options = Options::default();
/// options.rtol = 1e-8;
/// options.atol = 1e-10;
/// let mut y = [1.0_f64];
/// let mut work = [0.0; work_len(7, 1)];
/// let stats = solve(
///     &DOPRI5,
///     |_t, y, dy| dy[0] = -y[0],
///     0.0,
///     1.0,
///     &mut y,
///     &options,
///     &mut work,
/// )?;
/// assert!(stats.accepted > 0);
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-7);
/// # Ok::<(), ricemath_ode::Error<f64>>(())
/// ```
pub const DOPRI5: Tableau<7> = Tableau {
    name: "dopri5",
    a: [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [1.0 / 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [3.0 / 40.0, 9.0 / 40.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0, 0.0, 0.0, 0.0, 0.0],
        [
            19372.0 / 6561.0,
            -25360.0 / 2187.0,
            64448.0 / 6561.0,
            -212.0 / 729.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            9017.0 / 3168.0,
            -355.0 / 33.0,
            46732.0 / 5247.0,
            49.0 / 176.0,
            -5103.0 / 18656.0,
            0.0,
            0.0,
        ],
        [
            35.0 / 384.0,
            0.0,
            500.0 / 1113.0,
            125.0 / 192.0,
            -2187.0 / 6784.0,
            11.0 / 84.0,
            0.0,
        ],
    ],
    b: [
        35.0 / 384.0,
        0.0,
        500.0 / 1113.0,
        125.0 / 192.0,
        -2187.0 / 6784.0,
        11.0 / 84.0,
        0.0,
    ],
    e: [
        71.0 / 57600.0,
        0.0,
        -71.0 / 16695.0,
        71.0 / 1920.0,
        -17253.0 / 339_200.0,
        22.0 / 525.0,
        -1.0 / 40.0,
    ],
    c: [0.0, 1.0 / 5.0, 3.0 / 10.0, 4.0 / 5.0, 8.0 / 9.0, 1.0, 1.0],
    order: 5,
    error_order: 4,
    fsal: true,
};
