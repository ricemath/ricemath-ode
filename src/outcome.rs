//! The results of the solvers: the counters of a run, an accepted step, an event.

/// The counters of a run. Design point D5 of `PLAN.md`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Stats {
    /// The steps made (accepted and rejected).
    pub steps: u32,
    /// The accepted steps.
    pub accepted: u32,
    /// The rejected steps.
    pub rejected: u32,
    /// The calls of the right-hand side `f`.
    pub evaluations: u32,
    /// The calls of the Jacobian (Rosenbrock method only; 0 for the explicit methods).
    pub jacobians: u32,
}

/// One accepted step of an adaptive solver, as [`solve_with`](crate::solve::solve_with) gives
/// it to the observer. Design point D6 of `PLAN.md`.
///
/// The cubic Hermite form of [`hermite`](crate::hermite::hermite) gives the solution at a time
/// between `t0` and `t1` from these values.
#[derive(Clone, Copy, Debug)]
pub struct Accepted<'a, T> {
    /// The time at the start of the step.
    pub t0: T,
    /// The time at the end of the step.
    pub t1: T,
    /// The state at `t0`.
    pub y0: &'a [T],
    /// The state at `t1`.
    pub y1: &'a [T],
    /// `f(t0, y0)`.
    pub f0: &'a [T],
    /// `f(t1, y1)`.
    pub f1: &'a [T],
}

/// The result of an event search (row `EVENT-LOCATION` of `PLAN.md`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Event<T> {
    /// True when the event function changed its sign (or became 0) before `t1`.
    pub found: bool,
    /// The event time when `found`, else `t1`.
    pub t: T,
    /// The counters of the run.
    pub stats: Stats,
}

impl<T> Event<T> {
    /// An event result from its parts.
    ///
    /// # Usage
    /// Store the search flag, event time and counters in one result.
    ///
    /// # Examples
    /// ```
    /// use ricemath_ode::{Event, Stats};
    /// let event = Event::new(true, 1.0_f64, Stats::default());
    /// assert!(event.found);
    /// ```
    ///
    /// # See also
    /// [`Stats`], [`solve_event`](crate::solve_event).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/outcome.md#eventnew`.
    /// - Defined or derived in the method section; no outside source.
    pub const fn new(found: bool, t: T, stats: Stats) -> Self {
        Self { found, t, stats }
    }
}

#[cfg(test)]
mod tests {
    use super::{Event, Stats};

    #[test]
    fn event_parts() {
        let e = Event::new(true, 1.5_f64, Stats::default());
        assert!(e.found);
        assert_eq!(e.t.to_bits(), 1.5_f64.to_bits());
        assert_eq!(e.stats, Stats::default());
    }
}
