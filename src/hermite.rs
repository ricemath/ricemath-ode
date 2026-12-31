//! The cubic Hermite form of an accepted step (dense output). Design point D6 of `PLAN.md`.

use crate::float::Float;
use crate::outcome::Accepted;

/// Gives the state at a time inside one accepted step, by a cubic curve through both ends of that
/// step.
///
/// The cubic Hermite value at `t` of an accepted step: the cubic that matches `y0`, `f0` at
/// `t0` and `y1`, `f1` at `t1`.
///
/// With `h = t1 - t0` and `th = (t - t0) / h`, for each component (this operation order):
///
/// ```text
/// inner = (1 - 2 th) (y1 - y0) + (th - 1) h f0 + th h f1
/// out   = (1 - th) y0 + th y1 + th (th - 1) inner
/// ```
///
/// `th = 0` gives `y0` and `th = 1` gives `y1` exactly. The local error is `O(h^4)`: one
/// order below the solution of a 5(4) pair (design point D6). `t` outside the step
/// extrapolates. `out` gets `min(out.len(), y0.len())` values; `t0 == t1` gives NaN or
/// infinite values.
///
/// # Usage
///
/// Use it to read the state inside an accepted step, for example in an observer of
/// [`solve_with`](crate::solve_with). `t` should be in `[t0, t1]` of the step (units of time); outside it the cubic
/// extrapolates and the error grows fast. The local error is `O(h^4)`, one order below a 5(4)
/// pair, so do not use it to check a 5th order result. `t0 == t1` gives NaN or infinite values.
/// `out` gets `min(out.len(), y0.len())` values. A common mistake is a `step` whose `f1` is not
/// the derivative at `t1`.
///
/// # Examples
///
/// ```
/// use ricemath_ode::{Accepted, hermite};
/// // y = t^3 on [0, 1]: y0 = 0, y1 = 1, f0 = 0, f1 = 3. The cubic is exact.
/// let step = Accepted { t0: 0.0, t1: 1.0, y0: &[0.0], y1: &[1.0], f0: &[0.0], f1: &[3.0] };
/// let mut out = [0.0];
/// hermite(&step, 0.5, &mut out);
/// assert!((out[0] - 0.125_f64).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`solve_with`](crate::solve_with()) gives you the accepted steps.
/// [`solve_dense`](crate::solve_dense()), [`solve_integral`](crate::solve_integral()) and
/// [`solve_event`](crate::solve_event()) use this function inside.
/// [`hermite_batch`](crate::hermite_batch()) does the same for many steps at once. The method is
/// [Hermite interpolation](https://en.wikipedia.org/wiki/Hermite_interpolation) with a cubic.
///
/// # See also
///
/// - [`solve_dense`](crate::solve_dense): output at chosen times, built on this function
/// - [`solve_event`](crate::solve_event): finds a zero on this cubic
/// - [`solve_with`](crate::solve_with): gives the accepted steps
///
/// # References
///
/// - Method: `docs/methods/hermite.md#hermite`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: see-also. Read: none, no one has read it for this library yet.
pub fn hermite<T: Float>(step: &Accepted<'_, T>, t: T, out: &mut [T]) {
    let h = step.t1 - step.t0;
    let th = (t - step.t0) / h;
    let values = step.y0.iter().zip(step.y1).zip(step.f0.iter().zip(step.f1));
    for (o, ((a, b), (fa, fb))) in out.iter_mut().zip(values) {
        let inner = (T::ONE - T::TWO * th) * (*b - *a) + (th - T::ONE) * h * *fa + th * h * *fb;
        *o = (T::ONE - th) * *a + th * *b + th * (th - T::ONE) * inner;
    }
}

#[rustfmt::skip]
#[path = "generated/hermite.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::hermite;
    use crate::outcome::Accepted;

    #[test]
    fn ends_are_exact() {
        let s = Accepted {
            t0: 1.0_f64,
            t1: 1.5,
            y0: &[0.3, -2.0],
            y1: &[0.7, 4.0],
            f0: &[1.0, 9.0],
            f1: &[-1.0, 3.0],
        };
        let mut out = [0.0; 2];
        hermite(&s, 1.0, &mut out);
        assert_eq!(
            out.map(f64::to_bits),
            [0.3_f64.to_bits(), (-2.0_f64).to_bits()]
        );
        hermite(&s, 1.5, &mut out);
        assert_eq!(
            out.map(f64::to_bits),
            [0.7_f64.to_bits(), 4.0_f64.to_bits()]
        );
    }
}
