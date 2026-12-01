//! The Fehlberg 4(5) pair (6 stages), used with the order 5 solution.
//!
//! Status: planned. Row `FEHLBERG-4-5` writes this module and its test file `tests/rkf45.rs`, and
//! sets `status: implemented` in `spec/rkf45.yaml`. Nothing else is in this file yet.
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
