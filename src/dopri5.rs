//! The Dormand-Prince 5(4) pair (7 stages, first same as last).
//!
//! Status: planned. Row `DORMAND-PRINCE-5-4` writes this module and its test file `tests/dopri5.rs`, and
//! sets `status: implemented` in `spec/dopri5.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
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
