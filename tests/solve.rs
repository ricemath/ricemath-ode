//! Tests of the adaptive driver (seed: `solve` and `solve_with` with `BS23`): the replay of
//! every fixture row with the routes O, X and P, and properties of the driver.

mod common;

use common::{Case, Outcome};
use ricemath_ode::{Accepted, BS23, Error, Float, Options, solve, solve_with, work_len};

/// One `solve` or `solve_with` row: from the problem start at `t0` to `t1`; the variants
/// `short_work` and `empty_y` give a short work slice and an empty state.
fn bs23_solve<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a solve row names a problem");
    let mut y = if c.variant == "empty_y" {
        Vec::new()
    } else {
        p.y0::<T>()
    };
    let n = y.len();
    let len = if c.variant == "short_work" {
        work_len(4, n) - 1
    } else {
        work_len(4, n)
    };
    let mut work = vec![T::ZERO; len];
    let f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    let (t0, t1) = (c.t0::<T>(), c.t1::<T>());
    let stats = if c.function == "solve_with" {
        let mut seen = 0_u32;
        let s = solve_with(
            &BS23,
            f,
            t0,
            t1,
            &mut y,
            &c.options(),
            &mut work,
            |_: &Accepted<'_, T>| {
                seen += 1;
                false
            },
        )?;
        assert_eq!(seen, s.accepted);
        s
    } else {
        solve(&BS23, f, t0, t1, &mut y, &c.options(), &mut work)?
    };
    assert_eq!(stats.steps, stats.accepted + stats.rejected);
    Ok(Outcome {
        values: y,
        steps: Some(stats.steps),
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("solve", "bs23", bs23_solve);
    assert_eq!((r.rows, r.error_rows), (41, 7));
    let r = common::replay::<f64, _>("solve_with", "bs23", bs23_solve);
    assert_eq!((r.rows, r.error_rows), (9, 0));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("solve", "bs23", bs23_solve);
    assert_eq!((r.rows, r.error_rows), (30, 7));
    let r = common::replay::<f32, _>("solve_with", "bs23", bs23_solve);
    assert_eq!((r.rows, r.error_rows), (6, 0));
}

/// Route P: the observer sees adjacent steps from `t0` to `t1`, and `max_step` holds.
#[test]
fn observer_sees_every_step() {
    let mut o = Options::<f64>::default();
    o.max_step = 0.25;
    let mut y = [1.0, 0.0];
    let mut work = [0.0; work_len(4, 2)];
    let mut last = 0.0_f64;
    let f = |_t: f64, y: &[f64], dy: &mut [f64]| {
        dy[0] = y[1];
        dy[1] = -y[0];
    };
    let s = solve_with(
        &BS23,
        f,
        0.0,
        3.0,
        &mut y,
        &o,
        &mut work,
        |a: &Accepted<'_, f64>| {
            assert_eq!(a.t0.to_bits(), last.to_bits());
            assert!(a.t1 - a.t0 <= 0.25 * (1.0 + 4.0 * f64::EPSILON));
            assert!(a.y0.len() == 2 && a.f1.len() == 2);
            last = a.t1;
            false
        },
    )
    .unwrap();
    assert_eq!(last.to_bits(), 3.0_f64.to_bits());
    assert!(s.accepted >= 12);
    assert!((y[0] - 3.0_f64.cos()).abs() < 1e-2);
}

/// Given invalid state or workspace, when solving, then validation precedes the callback.
#[test]
fn invalid_storage_precedes_callback() {
    fn check<T: Float>() {
        for empty in [false, true] {
            let mut y = if empty { vec![] } else { vec![T::ONE] };
            let mut work = [];
            let result = solve(
                &BS23,
                |_, _, _| panic!("callback before validation"),
                T::ZERO,
                T::ONE,
                &mut y,
                &Options::default(),
                &mut work,
            );
            let expected = if empty { "y" } else { "work" };
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
        }
    }
    check::<f64>();
    check::<f32>();
}
