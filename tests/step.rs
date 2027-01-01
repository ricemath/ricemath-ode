//! Tests of one step of an explicit pair (seed: the Bogacki-Shampine 3(2) tableau `BS23`): the
//! replay of every fixture row with the routes O and P, and properties of the step.

mod common;

use common::{Case, Outcome};
use ricemath_ode::{BS23, Error, Float, step};

/// One `step` row: the problem start at `t0`, `h = t1 - t0`, result `y_new` (variant `y`) or
/// `err` (variant `err`).
fn bs23_step<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a step row names a problem");
    let y = p.y0::<T>();
    let n = y.len();
    let (t, h) = (c.t0::<T>(), c.t1::<T>() - c.t0::<T>());
    let mut k = vec![T::ZERO; 4 * n];
    p.rhs(t, &y, &mut k[..n]);
    let (mut y_new, mut err) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    let mut f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    step(&BS23, &mut f, t, h, &y, &mut k, &mut y_new, &mut err)?;
    let values = if c.variant == "err" { err } else { y_new };
    Ok(Outcome {
        values,
        steps: None,
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("step", "bs23", bs23_step);
    assert_eq!((r.rows, r.error_rows), (88, 0));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("step", "bs23", bs23_step);
    assert_eq!((r.rows, r.error_rows), (88, 0));
}

/// Route P: the local error of `y' = -y` falls as `h^4` (order 3) and the estimate as `h^3`.
#[test]
fn local_error_order() {
    let run = |h: f64| {
        let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
        let mut k = [-1.0, 0.0, 0.0, 0.0];
        let (mut y, mut e) = ([0.0], [0.0]);
        step(&BS23, &mut f, 0.0, h, &[1.0], &mut k, &mut y, &mut e).unwrap();
        ((y[0] - (-h).exp()).abs(), e[0].abs())
    };
    let (a, ea) = run(0.02);
    let (b, eb) = run(0.01);
    assert!((a / b).log2() > 3.8 && (a / b).log2() < 4.2, "{a} {b}");
    assert!(
        (ea / eb).log2() > 2.8 && (ea / eb).log2() < 3.2,
        "{ea} {eb}"
    );
}

/// Given short stage or output storage, when stepping, then validation precedes the callback.
#[test]
fn invalid_storage_precedes_callback() {
    fn check<T: Float>() {
        for (klen, ylen, elen, expected) in [(3, 1, 1, "k"), (4, 0, 1, "y_new"), (4, 1, 0, "err")] {
            let result = step(
                &BS23,
                &mut |_, _, _| panic!("callback before validation"),
                T::ZERO,
                T::ONE,
                &[T::ONE],
                &mut vec![T::ZERO; klen],
                &mut vec![T::ZERO; ylen],
                &mut vec![T::ZERO; elen],
            );
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
        }
    }
    check::<f64>();
    check::<f32>();
}
