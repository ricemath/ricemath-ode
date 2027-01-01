//! Replay and property tests for the Fehlberg 4(5) pair.

mod common;

use common::{Case, Outcome};
use ricemath_ode::rkf45::RKF45;
use ricemath_ode::{Error, Float, Options, solve, step, work_len};

fn rkf45_step<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a step row names a problem");
    let y = p.y0::<T>();
    let n = y.len();
    let (t, h) = (c.t0::<T>(), c.t1::<T>() - c.t0::<T>());
    let mut k = vec![T::ZERO; 6 * n];
    p.rhs(t, &y, &mut k[..n]);
    let (mut y_new, mut err) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    let mut f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    step(&RKF45, &mut f, t, h, &y, &mut k, &mut y_new, &mut err)?;
    Ok(Outcome {
        values: if c.variant == "err" { err } else { y_new },
        steps: None,
    })
}

fn rkf45_solve<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a solve row names a problem");
    let mut y = if c.variant == "empty_y" {
        Vec::new()
    } else {
        p.y0::<T>()
    };
    let n = y.len();
    let len = if c.variant == "short_work" {
        work_len(6, n) - 1
    } else {
        work_len(6, n)
    };
    let mut work = vec![T::ZERO; len];
    let f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    let stats = solve(
        &RKF45,
        f,
        c.t0::<T>(),
        c.t1::<T>(),
        &mut y,
        &c.options(),
        &mut work,
    )?;
    assert_eq!(stats.steps, stats.accepted + stats.rejected);
    Ok(Outcome {
        values: y,
        steps: Some(stats.steps),
    })
}

#[test]
fn replay_step_f64() {
    let r = common::replay::<f64, _>("step", "rkf45", rkf45_step);
    assert_eq!((r.rows, r.error_rows), (88, 0));
}

#[test]
fn replay_step_f32() {
    let r = common::replay::<f32, _>("step", "rkf45", rkf45_step);
    assert_eq!((r.rows, r.error_rows), (88, 0));
}

#[test]
fn replay_solve_f64() {
    let r = common::replay::<f64, _>("solve", "rkf45", rkf45_solve);
    assert_eq!((r.rows, r.error_rows), (41, 7));
}

#[test]
fn replay_solve_f32() {
    let r = common::replay::<f32, _>("solve", "rkf45", rkf45_solve);
    assert_eq!((r.rows, r.error_rows), (30, 7));
}

/// Route P: the nodes and weights satisfy the consistency identities.
#[test]
fn tableau_consistency() {
    assert_eq!(RKF45.name, "rkf45");
    assert_eq!(RKF45.stages(), 6);
    assert_eq!(
        (RKF45.order, RKF45.error_order, RKF45.step_order()),
        (5, 4, 4)
    );
    const { assert!(!RKF45.fsal) };
    for (i, (row, c)) in RKF45.a.iter().zip(RKF45.c).enumerate() {
        assert!((row.iter().sum::<f64>() - c).abs() < 1e-15);
        assert!(row.iter().skip(i).all(|a| a.abs() < f64::EPSILON));
    }
    assert!((RKF45.b.iter().sum::<f64>() - 1.0).abs() < 1e-15);
    assert!(RKF45.e.iter().sum::<f64>().abs() < 1e-15);
}

/// Route P: the local solution error falls as h^6 and its estimate as h^5.
#[test]
fn local_error_order() {
    let run = |h: f64| {
        let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
        let mut k = [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let (mut y, mut err) = ([0.0], [0.0]);
        step(&RKF45, &mut f, 0.0, h, &[1.0], &mut k, &mut y, &mut err).unwrap();
        ((y[0] - (-h).exp()).abs(), err[0].abs())
    };
    let (a, ea) = run(0.1);
    let (b, eb) = run(0.05);
    assert!(((a / b).log2() - 6.0).abs() < 0.3, "{a} {b}");
    assert!(((ea / eb).log2() - 5.0).abs() < 0.3, "{ea} {eb}");
}

/// Route P: the adaptive solution reaches the decay endpoint with consistent statistics.
#[test]
fn adaptive_decay() {
    let mut options = Options::<f64>::default();
    options.rtol = 1e-8;
    options.atol = 1e-10;
    let mut y = [1.0];
    let mut work = [0.0; work_len(6, 1)];
    let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let stats = solve(&RKF45, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
    assert!((y[0] - (-1.0_f64).exp()).abs() < 1e-7);
    assert_eq!(stats.steps, stats.accepted + stats.rejected);
}

/// Given invalid state or workspace, when solving, then validation precedes the callback.
#[test]
fn invalid_storage_precedes_callback() {
    fn check<T: Float>() {
        for empty in [false, true] {
            let mut y = if empty { vec![] } else { vec![T::ONE] };
            let mut work = [];
            let result = solve(
                &RKF45,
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
