//! The Cash-Karp 5(4) pair (6 stages), used with the order 5 solution.
//!
//! Implemented for row `CASH-KARP-5-4`; validation is in `tests/cash_karp.rs` and
//! the specification is in `spec/cash_karp.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const CASH_KARP: Tableau<6>
//! ```
//!
//! Use `crate::tableau::Tableau` (a struct literal inside the crate). Each coefficient is the
//! `f64` literal `p / q` of the fraction below; a zero is `0.0`. Fields: `name: "cash_karp"`,
//! `order: 5`, `error_order: 4`, `fsal: false`.
//!
//! ```text
//! c = 0, 1/5, 3/10, 3/5, 1, 7/8
//! A row 2: 1/5
//! A row 3: 3/40, 9/40
//! A row 4: 3/10, -9/10, 6/5
//! A row 5: -11/54, 5/2, -70/27, 35/27
//! A row 6: 1631/55296, 175/512, 575/13824, 44275/110592, 253/4096
//! b = 37/378, 0, 250/621, 125/594, 0, 512/1771                            (order 5)
//! e = b - b_hat = -277/64512, 0, 6925/370944, -6925/202752, -277/14336, 277/7084
//! ```
//!
//! (`b_hat` = 2825/27648, 0, 18575/48384, 13525/55296, 277/14336, 1/4, order 4.) The fixture
//! generator checks the order conditions in exact rational arithmetic. Fixture rows: `step` and
//! `solve` with method `cash_karp`.

use crate::tableau::Tableau;

/// The six-stage Cash-Karp 5(4) pair: solution order 5, embedded error order 4.
///
/// Cash, J. R. and Karp, A. H., *A variable order Runge-Kutta method for initial value
/// problems with rapidly varying right-hand sides*, ACM Transactions on Mathematical
/// Software (1990). Source text not read; locator missing (see `spec/cash_karp.yaml`).
///
/// # Example
///
/// ```
/// use ricemath_ode::cash_karp::CASH_KARP;
/// use ricemath_ode::{Options, solve, work_len};
///
/// let mut y = [1.0];
/// let mut work = [0.0; work_len(6, 1)];
/// let mut options = Options::<f64>::default();
/// options.rtol = 1e-8;
/// options.atol = 1e-10;
/// let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
/// let stats = solve(&CASH_KARP, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
/// assert!((y[0] - libm::exp(-1.0)).abs() < 1e-7);
/// assert_eq!(stats.steps, stats.accepted + stats.rejected);
/// ```
pub const CASH_KARP: Tableau<6> = Tableau {
    name: "cash_karp",
    a: [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [1.0 / 5.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [3.0 / 40.0, 9.0 / 40.0, 0.0, 0.0, 0.0, 0.0],
        [3.0 / 10.0, -9.0 / 10.0, 6.0 / 5.0, 0.0, 0.0, 0.0],
        [-11.0 / 54.0, 5.0 / 2.0, -70.0 / 27.0, 35.0 / 27.0, 0.0, 0.0],
        [
            1631.0 / 55296.0,
            175.0 / 512.0,
            575.0 / 13824.0,
            44275.0 / 110_592.0,
            253.0 / 4096.0,
            0.0,
        ],
    ],
    b: [
        37.0 / 378.0,
        0.0,
        250.0 / 621.0,
        125.0 / 594.0,
        0.0,
        512.0 / 1771.0,
    ],
    e: [
        -277.0 / 64512.0,
        0.0,
        6925.0 / 370_944.0,
        -6925.0 / 202_752.0,
        -277.0 / 14336.0,
        277.0 / 7084.0,
    ],
    c: [0.0, 1.0 / 5.0, 3.0 / 10.0, 3.0 / 5.0, 1.0, 7.0 / 8.0],
    order: 5,
    error_order: 4,
    fsal: false,
};
