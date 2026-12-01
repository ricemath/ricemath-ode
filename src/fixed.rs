//! The classical Runge-Kutta method of order 4 and a fixed-step solve with any tableau.
//!
//! Status: planned. Row `FIXED-STEP-RK4` writes this module and its test file `tests/fixed.rs`, and
//! sets `status: implemented` in `spec/fixed.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const RK4: Tableau<4>
//! pub fn solve_fixed<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(tableau: &Tableau<S>, mut f: F, t0: T, t1: T, steps: u32, y: &mut [T], work: &mut [T]) -> Result<Stats, Error<T>>
//! ```
//!
//! `RK4`: `name: "rk4"`, `c = 0, 1/2, 1/2, 1`, `A` rows 2 to 4: `1/2`; `0, 1/2`; `0, 0, 1`;
//! `b = 1/6, 1/3, 1/3, 1/6`; `e = 0, 0, 0, 0`; `order: 4`, `error_order: 0`, `fsal: false`.
//!
//! `solve_fixed` (any tableau; the error weights are not used): inputs in the order of the
//! arguments with `crate::error::check_finite` (`"t0"`, `"t1"`), `steps == 0` gives
//! `InvalidInput` `"steps"`, `crate::error::check_state(y)` (`"y"`), and
//! `crate::error::check_len("work", work, crate::solve::work_len(S, n))`. Then
//!
//! ```text
//! h = (t1 - t0) / T::from_u32(steps)
//! for i in 0 .. steps:
//!     t = t0 + T::from_u32(i) * h        (not a running sum)
//!     f(t, y, k0)                        (k0: the first n values of work)
//!     crate::step::step(tableau, &mut f, t, h, y, k, y_new, err)   (k = S * n, then y_new, err)
//!     y <- y_new
//! ```
//!
//! `Stats`: `steps = accepted = steps`, `rejected = 0`, `evaluations = steps * S`,
//! `jacobians = 0` (a struct literal inside the crate). Fixture rows: `solve_fixed` with
//! methods `rk4` and `bs23` (`extra` = steps) and `step` with method `rk4`.
