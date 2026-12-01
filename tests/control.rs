//! Tests of the error norm and the start step rule (seed): the replay of every fixture row
//! with the routes O and X.

mod common;

use common::{Case, Outcome};
use ricemath_ode::{Error, Float, Options, error_norm, initial_step};

/// One `error_norm` row: `extra` holds `err0,err1,y00,y01,y10,y11`.
fn norm<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let v = c.list::<T>();
    if v.len() != 6 {
        return Err(Error::InvalidInput {
            name: "extra",
            reason: "an error_norm row holds 6 numbers",
        });
    }
    let mut o = Options::<T>::default();
    o.rtol = c.options::<T>().rtol;
    o.atol = c.options::<T>().atol;
    Ok(Outcome {
        values: vec![error_norm(&v[0..2], &v[2..4], &v[4..6], o.atol, o.rtol)],
        steps: None,
    })
}

/// One `initial_step` row: the problem start, `q` in `variant` (`short_work`: q = 2 and a
/// short work slice).
fn start<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("an initial_step row names a problem");
    let y = p.y0::<T>();
    let n = y.len();
    let mut f0 = vec![T::ZERO; n];
    p.rhs(c.t0(), &y, &mut f0);
    let short = c.variant == "short_work";
    let q = if short {
        2
    } else {
        c.variant.parse().expect("q")
    };
    let mut work = vec![T::ZERO; if short { 2 * n - 1 } else { 2 * n }];
    let mut f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    let h = initial_step(&mut f, c.t0(), c.t1(), &y, &f0, q, &c.options(), &mut work)?;
    Ok(Outcome {
        values: vec![h],
        steps: None,
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("error_norm", "-", norm);
    assert_eq!((r.rows, r.error_rows), (23, 0));
    let r = common::replay::<f64, _>("initial_step", "-", start);
    assert_eq!((r.rows, r.error_rows), (74, 2));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("error_norm", "-", norm);
    assert_eq!((r.rows, r.error_rows), (23, 0));
    let r = common::replay::<f32, _>("initial_step", "-", start);
    assert_eq!((r.rows, r.error_rows), (74, 2));
}
