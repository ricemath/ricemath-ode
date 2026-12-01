//! Dense output: the solution at the caller's output times, from the cubic Hermite form of each accepted step.
//!
//! Status: planned. Row `HERMITE-DENSE-OUTPUT` writes this module and its test file `tests/dense.rs`, and
//! sets `status: implemented` in `spec/dense.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn solve_dense<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(tableau: &Tableau<S>, f: F, t0: T, y: &mut [T], t_out: &[T], y_out: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Stats, Error<T>>
//! ```
//!
//! Inputs in the order of the arguments: `t0` finite (`"t0"`); `y` (`check_state`, `"y"`);
//! `t_out` not empty, each value finite, and `t_out[0] - t0`, `t_out[j + 1] - t_out[j]` all of
//! one sign or 0 (the direction is the sign of `t_out[last] - t0`), else `InvalidInput`
//! `"t_out"`; `y_out.len() >= n * t_out.len()` (`"y_out"`); then `solve_with` checks the
//! options and `work` (length `crate::solve::work_len(S, n)`).
//!
//! Method: the leading entries of `t_out` equal to `t0` get `y`; if all entries equal `t0`,
//! return `Stats::default()`. Else call `crate::solve::solve_with(tableau, f, t0, t_last, y,
//! options, work, observe)` with `t_last = t_out[last]`. For each accepted step `s`, `observe`
//! fills every pending output `j` (in order) with `(t_out[j] - s.t1) * (s.t1 - s.t0) <= 0`:
//! `crate::hermite::hermite(s, t_out[j], y_out[j * n .. (j + 1) * n])`, and returns false.
//! On return `y` holds `y(t_last)`. The result is the `Stats` of `solve_with`.
//!
//! The Hermite form has a local error `O(h^4)`, one order below a 5(4) pair (design point D6):
//! the fixture bounds were measured with a float mirror of exactly this method. Fixture rows:
//! `solve_dense` with methods `bs23` and `dopri5` (`extra` = the output time; the times of a
//! group are all its rows).
