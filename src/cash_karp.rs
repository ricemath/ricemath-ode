//! The Cash-Karp 5(4) pair (6 stages), used with the order 5 solution.
//!
//! Status: planned. Row `CASH-KARP-5-4` writes this module and its test file `tests/cash_karp.rs`, and
//! sets `status: implemented` in `spec/cash_karp.yaml`. Nothing else is in this file yet.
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
