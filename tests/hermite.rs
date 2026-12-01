//! Tests of the cubic Hermite form (seed): the replay of every fixture row with the routes O
//! and X, and the exactness for cubics.

mod common;

use common::{Case, Outcome};
use ricemath_ode::{Accepted, Error, Float, hermite};

/// One `hermite` row: `t0`, `t1` in their columns, `extra` holds `y0,y1,f0,f1,t`.
fn value<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let v = c.list::<T>();
    if v.len() != 5 {
        return Err(Error::InvalidInput {
            name: "extra",
            reason: "a hermite row holds 5 numbers",
        });
    }
    let step = Accepted {
        t0: c.t0(),
        t1: c.t1(),
        y0: &v[0..1],
        y1: &v[1..2],
        f0: &v[2..3],
        f1: &v[3..4],
    };
    let mut out = vec![T::ZERO];
    hermite(&step, v[4], &mut out);
    Ok(Outcome {
        values: out,
        steps: None,
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("hermite", "-", value);
    assert_eq!((r.rows, r.error_rows), (30, 0));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("hermite", "-", value);
    assert_eq!((r.rows, r.error_rows), (30, 0));
}

/// Route P: the form is exact for a cubic (here `y = 2 t^3 - t + 1` on `[1, 3]`).
#[test]
fn exact_for_cubics() {
    let y = |t: f64| 2.0 * t * t * t - t + 1.0;
    let dy = |t: f64| 6.0 * t * t - 1.0;
    let step = Accepted {
        t0: 1.0,
        t1: 3.0,
        y0: &[y(1.0)],
        y1: &[y(3.0)],
        f0: &[dy(1.0)],
        f1: &[dy(3.0)],
    };
    for t in [1.0, 1.5, 2.25, 2.9, 3.0] {
        let mut out = [0.0];
        hermite(&step, t, &mut out);
        assert!(
            (out[0] - y(t)).abs() <= 64.0 * f64::EPSILON * y(t).abs(),
            "{t}"
        );
    }
}
