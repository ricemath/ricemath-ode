//! One step of an explicit Runge-Kutta method with its error estimate. Design point D7 of
//! `PLAN.md`.

use crate::error::{Error, check_finite, check_len, invalid};
use crate::float::Float;
use crate::tableau::Tableau;

/// `out_m = sum_j w_j k_j[m]` over the stages `j` in their order, from 0 (one value per `m`).
fn combine<T: Float>(w: &[f64], k: &[T], n: usize, out: &mut [T]) {
    out.fill(T::ZERO);
    for (wj, kj) in w.iter().zip(k.chunks_exact(n)) {
        let c = T::from_f64(*wj);
        for (acc, v) in out.iter_mut().zip(kj) {
            *acc = *acc + c * *v;
        }
    }
}

/// Makes one Runge-Kutta step of size `h` from the state `y` at time `t`, and also gives an
/// estimate of the error of that step.
///
/// One step of size `h` (negative: a step back in time) from `(t, y)` with the tableau.
///
/// On entry the first `n = y.len()` values of `k` hold `f(t, y)`. The step computes the
/// stages `i = 1 .. S - 1` in their order:
///
/// ```text
/// acc_m = sum_{j < i} a_ij k_j[m]      (summed from j = 0; a_ij converted with T::from_f64)
/// Y_m   = y_m + h * acc_m
/// k_i   = f(t + c_i * h, Y)
/// ```
///
/// and then `y_new_m = y_m + h * sum_j b_j k_j[m]` and `err_m = h * sum_j e_j k_j[m]` (each
/// sum from `j = 0` in the order of the stages, all `S` terms). It calls `f` `S - 1` times.
/// `k` holds the `S` stages afterwards (stage `j` at `j * n .. (j + 1) * n`); for a first same
/// as last tableau the last stage is `f(t + h, y_new)`.
///
/// # Usage
///
/// Use it for one step of a custom loop with any [`Tableau`]; use [`solve`](crate::solve()) for a full run.
/// `k[..n]` must hold `f(t, y)` on entry. `h` has the unit of time. `y_new` is the new state and
/// `err` the error estimate (zero for a tableau without one, such as [`RK4`](crate::RK4)). It does not
/// accept or reject steps: use [`error_norm`](crate::error_norm) to decide. A common mistake is to leave `k` empty
/// on entry.
///
/// # Errors
///
/// [`Error::InvalidInput`] in the order of the arguments: `t` or `h` not finite (`"t"`,
/// `"h"`); `y` empty (`"y"`); `k` shorter than `S * n` (`"k"`); `y_new` or `err` shorter than
/// `n` (`"y_new"`, `"err"`).
///
/// # Examples
///
/// ```
/// use ricemath_ode::{BS23, step};
/// let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
/// let mut k = [-1.0, 0.0, 0.0, 0.0];
/// let (mut y_new, mut err) = ([0.0], [0.0]);
/// step(&BS23, &mut f, 0.0, 0.1, &[1.0], &mut k, &mut y_new, &mut err).unwrap();
/// assert!((y_new[0] - (-0.1_f64).exp()).abs() < 1e-5);
/// ```
///
/// # How it fits
///
/// [`solve`](crate::solve()) and [`solve_fixed`](crate::solve_fixed()) call it in a loop. Use
/// [`error_norm`](crate::error_norm()) to judge its `err` result. For a
/// [stiff](https://en.wikipedia.org/wiki/Stiff_equation) problem use
/// [`rosenbrock23_step`](crate::rosenbrock23_step()) instead. The method is the explicit
/// [Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) of the tableau.
///
/// # See also
///
/// - [`solve`](crate::solve()): the adaptive loop built on this function
/// - [`solve_fixed`](crate::solve_fixed): fixed steps built on it
/// - [`error_norm`](crate::error_norm): judge the `err` result
///
/// # References
///
/// - Method: `docs/methods/step.md#step`.
/// - Hairer, E.; Norsett, S. P.; Wanner, G. (no year). Solving Ordinary Differential Equations I: Nonstiff Problems. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `hairer_ode1`.
pub fn step<T: Float, F: FnMut(T, &[T], &mut [T]), const S: usize>(
    tableau: &Tableau<S>,
    f: &mut F,
    t: T,
    h: T,
    y: &[T],
    k: &mut [T],
    y_new: &mut [T],
    err: &mut [T],
) -> Result<(), Error<T>> {
    check_finite("t", t)?;
    check_finite("h", h)?;
    let n = y.len();
    if n == 0 {
        return Err(invalid("y", "must hold at least one value"));
    }
    check_state(y)?;
    check_len("k", k, S.saturating_mul(n))?;
    check_len("y_new", y_new, n)?;
    check_len("err", err, n)?;
    let (k, _) = k.split_at_mut(S * n);
    let (y_new, _) = y_new.split_at_mut(n);
    let (err, _) = err.split_at_mut(n);
    for (i, (row, ci)) in tableau.a.iter().zip(tableau.c).enumerate().skip(1) {
        let (done, rest) = k.split_at_mut(i * n);
        combine(row, done, n, y_new);
        for (stage, ym) in y_new.iter_mut().zip(y) {
            *stage = *ym + h * *stage;
        }
        if let Some(ki) = rest.chunks_exact_mut(n).next() {
            f(t + T::from_f64(ci) * h, y_new, ki);
        }
    }
    combine(&tableau.b, k, n, y_new);
    for (out, ym) in y_new.iter_mut().zip(y) {
        *out = *ym + h * *out;
    }
    combine(&tableau.e, k, n, err);
    for out in err.iter_mut() {
        *out = h * *out;
    }
    // An overflow or a NaN of the right-hand side must not leave the function as a value.
    if y_new.iter().chain(err.iter()).any(|v| v.is_nan()) {
        return Err(Error::NonFiniteValue { t });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::step;
    use crate::error::Error;
    use crate::tableau::BS23;

    #[test]
    fn step_inputs() {
        let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| {
            for (d, v) in dy.iter_mut().zip(y) {
                *d = *v;
            }
        };
        let mut k = [1.0, 0.0, 0.0, 0.0];
        let (mut a, mut b) = ([0.0], [0.0]);
        assert!(step(&BS23, &mut f, 0.0, 0.5, &[1.0], &mut k, &mut a, &mut b).is_ok());
        let e = step(&BS23, &mut f, 0.0, f64::NAN, &[1.0], &mut k, &mut a, &mut b);
        assert!(matches!(e, Err(Error::InvalidInput { name: "h", .. })));
        let e = step(&BS23, &mut f, 0.0, 0.5, &[], &mut k, &mut a, &mut b);
        assert!(matches!(e, Err(Error::InvalidInput { name: "y", .. })));
        let e = step(&BS23, &mut f, 0.0, 0.5, &[1.0], &mut k[..3], &mut a, &mut b);
        assert!(matches!(e, Err(Error::InvalidInput { name: "k", .. })));
        let e = step(&BS23, &mut f, 0.0, 0.5, &[1.0], &mut k, &mut [], &mut b);
        assert!(matches!(e, Err(Error::InvalidInput { name: "y_new", .. })));
        let e = step(&BS23, &mut f, 0.0, 0.5, &[1.0], &mut k, &mut a, &mut []);
        assert!(matches!(e, Err(Error::InvalidInput { name: "err", .. })));
    }
}
