//! Event location: the first sign change of `g(t, y)` along the solution, found on the cubic Hermite form.
//!
//! Status: planned. Row `EVENT-LOCATION` writes this module and its test file `tests/event.rs`, and
//! sets `status: implemented` in `spec/event.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn solve_event<T: Float, F: FnMut(T, &[T], &mut [T]), G: FnMut(T, &[T]) -> T, const S: usize>(tableau: &Tableau<S>, f: F, mut g: G, t0: T, t1: T, y: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Event<T>, Error<T>>
//! ```
//!
//! Inputs in the order of the arguments: `t0`, `t1` finite (`"t0"`, `"t1"`), `y`
//! (`check_state`), the options (`Options::validate`), `work` at least
//! `crate::solve::work_len(S, n) + n` values (`"work"`; the last `n` values are the buffer of
//! the event state).
//!
//! Method: `g_prev = g(t0, y)`. Run `crate::solve::solve_with(tableau, f, t0, t1, y, options,
//! work_head, observe)`. For an accepted step `s`: `ga = g_prev`, `gb = g(s.t1, s.y1)`,
//! `g_prev = gb`. If `ga * gb > 0` or `ga == 0`: return false (no event in this step; an event
//! exactly at the start is not reported). If `gb == 0`: the event is at `s.t1` with the state
//! `s.y1`. Else bisect on the Hermite form: `lo = s.t0`, `hi = s.t1`, `glo = ga`; at most 200
//! times: `mid = lo + (hi - lo) / 2`; stop when `mid == lo` or `mid == hi`;
//! `gm = g(mid, hermite(s, mid))`; if `(gm < 0) == (glo < 0)` then `lo = mid, glo = gm` else
//! `hi = mid`. The event is at `lo` with the state `hermite(s, lo)` (in the buffer); return
//! true. After the run: with an event, copy the buffer into `y` and return
//! `Event::new(true, t_event, stats)`; else `y` holds `y(t1)` and the result is
//! `Event::new(false, t1, stats)`.
//!
//! Fixture rows: `solve_event` with methods `bs23` and `dopri5`, variants `found` (1 or 0),
//! `t` (the event time, or `t1`) and `y` (the state, `index` = component). The event function
//! of each problem is `common::problems::Problem::event`.
