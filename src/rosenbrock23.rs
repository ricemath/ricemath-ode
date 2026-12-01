//! A Rosenbrock 2(3) method for stiff problems (the method of MATLAB `ode23s`), with an adaptive step size.
//!
//! Status: planned. Row `ROSENBROCK-2-3` writes this module and its test file `tests/rosenbrock23.rs`, and
//! sets `status: implemented` in `spec/rosenbrock23.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const fn rosenbrock23_work_len(n: usize) -> usize
//! pub fn rosenbrock23_step<T: Float, F: FnMut(T, &[T], &mut [T]), J: FnMut(T, &[T], &mut [T], &mut [T])>(f: &mut F, jac: &mut J, t: T, h: T, y: &[T], out: &mut [T], work: &mut [T], pivots: &mut [usize]) -> Result<(), Error<T>>
//! pub fn rosenbrock23<T: Float, F: FnMut(T, &[T], &mut [T]), J: FnMut(T, &[T], &mut [T], &mut [T])>(f: F, jac: J, t0: T, t1: T, y: &mut [T], options: &Options<T>, work: &mut [T], pivots: &mut [usize]) -> Result<Stats, Error<T>>
//! ```
//!
//! `jac(t, y, dfdy, dfdt)` writes `df/dy` row by row (`n * n` values) and `df/dt` (`n`).
//! `rosenbrock23_work_len(n) = n * n + 9 * n` (saturating). `out` holds `y_new` then `err`
//! (`2 * n`). `pivots` holds `n` values. Uses `crate::linalg::{lu_factor, lu_solve}`.
//!
//! The step (this operation order; `d = 1 / (2 + sqrt(2))` as `T::ONE / (T::TWO +
//! T::TWO.sqrt())`, `e32 = T::from_f64(6.0) + T::TWO.sqrt()`, `hd = h * d`):
//!
//! ```text
//! jac(t, y, J, T_t);   W_ij = (1 if i == j else 0) - hd * J_ij;   lu_factor(W)
//! F0 = f(t, y)                                (the driver passes F0 from the step before)
//! k1 = W^-1 (F0 + hd * T_t)
//! hh = h * 0.5;  F1 = f(t + hh, y + hh * k1)
//! k2 = W^-1 (F1 - k1) + k1
//! y_new = y + h * k2;  F2 = f(t + h, y_new)
//! k3 = W^-1 (F2 - e32 * (k2 - F1) - 2 * (k1 - F0) + hd * T_t)
//! err = (h / 6) * ((k1 - 2 * k2) + k3)
//! ```
//!
//! Each vector expression is computed per component left to right as written. The solution
//! has order 2, the error estimate order 3 (local error slope 3.00 checked by the generator).
//!
//! The driver `rosenbrock23` is the driver of `crate::solve::solve_with` (read its doc and
//! code) with `q = 2`, one Jacobian and one factorization per step, two calls of `f` per step
//! (`F2` is the `F0` of the next step), `Stats::jacobians` counted, `initial_step` with
//! `q = 2`, and no observer. Inputs in the order of the arguments: `t0`, `t1` (`"t0"`, `"t1"`),
//! `y` (`"y"`), the options, `work` (`"work"`), `pivots` (`"pivots"`). A zero pivot gives
//! `Error::SingularMatrix`. Fixture rows: `rosenbrock23_step` (variants `y`, `err`) and
//! `rosenbrock23`; the step rows call `rosenbrock23_step` with `F0` computed inside.
