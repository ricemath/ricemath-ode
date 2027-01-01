//! Replay and order, stiffness, and singular-matrix tests for Rosenbrock 2(3).
mod common;

use common::{Case, Outcome};
use ricemath_ode::rosenbrock23::{rosenbrock23, rosenbrock23_step, rosenbrock23_work_len};
use ricemath_ode::{BS23, Error, Float, Options, solve, work_len};

fn replay_step<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("step problem");
    let y = p.y0::<T>();
    let n = y.len();
    let mut out = vec![T::ZERO; 2 * n];
    rosenbrock23_step(
        &mut |t, y, dy| p.rhs(t, y, dy),
        &mut |t, y, jy, jt| p.jac(t, y, jy, jt),
        c.t0(),
        c.t1::<T>() - c.t0::<T>(),
        &y,
        &mut out,
        &mut vec![T::ZERO; rosenbrock23_work_len(n)],
        &mut vec![0; n],
    )?;
    Ok(Outcome {
        values: if c.variant == "err" {
            out[n..].to_vec()
        } else {
            out[..n].to_vec()
        },
        steps: None,
    })
}

fn replay_solve<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("solve problem");
    let mut y = p.y0::<T>();
    let n = y.len();
    let len = rosenbrock23_work_len(n) - usize::from(c.variant == "short_work");
    let np = n - usize::from(c.variant == "short_pivots");
    let stats = rosenbrock23(
        |t, y, dy| p.rhs(t, y, dy),
        |t, y, jy, jt| p.jac(t, y, jy, jt),
        c.t0(),
        c.t1(),
        &mut y,
        &c.options(),
        &mut vec![T::ZERO; len],
        &mut vec![0; np],
    )?;
    assert_eq!(stats.steps, stats.accepted + stats.rejected);
    assert_eq!(stats.jacobians, stats.steps);
    Ok(Outcome {
        values: y,
        steps: Some(stats.steps),
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("rosenbrock23_step", "rosenbrock23", replay_step);
    assert_eq!((r.rows, r.error_rows), (64, 0));
    let r = common::replay::<f64, _>("rosenbrock23", "rosenbrock23", replay_solve);
    assert_eq!((r.rows, r.error_rows), (31, 4));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("rosenbrock23_step", "rosenbrock23", replay_step);
    assert_eq!((r.rows, r.error_rows), (64, 0));
    let r = common::replay::<f32, _>("rosenbrock23", "rosenbrock23", replay_solve);
    assert_eq!((r.rows, r.error_rows), (22, 4));
}

#[test]
fn local_error_order() {
    let run = |h: f64| {
        let p = common::problems::Problem::Decay;
        let mut out = [0.0; 2];
        rosenbrock23_step(
            &mut |t, y, dy| p.rhs(t, y, dy),
            &mut |t, y, jy, jt| p.jac(t, y, jy, jt),
            0.0,
            h,
            &[1.0],
            &mut out,
            &mut [0.0; 10],
            &mut [0],
        )
        .unwrap();
        (out[0] - (-h).exp()).abs()
    };
    assert!(((run(0.04) / run(0.02)).log2() - 3.0).abs() < 0.3);
}

#[test]
fn stiff_efficiency_and_reuse() {
    let p = common::problems::Problem::StiffLinear;
    let mut y = p.y0::<f64>();
    let mut explicit_y = y.clone();
    let mut o = Options::default();
    o.rtol = 1e-6;
    o.atol = 1e-8;
    let mut calls = 0;
    let stats = rosenbrock23(
        |t, y, dy| {
            calls += 1;
            p.rhs(t, y, dy);
        },
        |t, y, jy, jt| p.jac(t, y, jy, jt),
        0.0,
        10.0,
        &mut y,
        &o,
        &mut [0.0; rosenbrock23_work_len(2)],
        &mut [0; 2],
    )
    .unwrap();
    let explicit = solve(
        &BS23,
        |t, y, dy| p.rhs(t, y, dy),
        0.0,
        10.0,
        &mut explicit_y,
        &o,
        &mut [0.0; work_len(4, 2)],
    )
    .unwrap();
    assert!(stats.steps * 4 < explicit.steps);
    assert_eq!(stats.jacobians, stats.steps);
    assert_eq!(stats.evaluations, calls);
    assert_eq!(calls, 2 + 2 * stats.steps);
    assert!(y.iter().all(|v| (*v - (-10.0_f64).exp()).abs() < 1e-4));
}

#[test]
fn singular_matrix() {
    let d = 1.0 / (2.0 + 2.0_f64.sqrt());
    let result = rosenbrock23_step(
        &mut |_, _, dy| dy.fill(1.0),
        &mut |_, _, jy, jt| {
            jy.fill(1.0 / d);
            jt.fill(0.0);
        },
        0.0,
        1.0,
        &[1.0],
        &mut [0.0; 2],
        &mut [0.0; 10],
        &mut [0],
    );
    assert!(matches!(result, Err(Error::SingularMatrix { column: 0 })));
}

/// Given short work or pivot storage, when solving, then neither callback runs.
#[test]
fn invalid_storage_precedes_callbacks() {
    fn check<T: Float>() {
        for short_work in [false, true] {
            let mut work = vec![
                T::ZERO;
                if short_work {
                    0
                } else {
                    rosenbrock23_work_len(1)
                }
            ];
            let mut pivots = vec![0; usize::from(short_work)];
            let result = rosenbrock23(
                |_, _, _| panic!("rhs before validation"),
                |_, _, _, _| panic!("jacobian before validation"),
                T::ZERO,
                T::ONE,
                &mut [T::ONE],
                &Options::default(),
                &mut work,
                &mut pivots,
            );
            let expected = if short_work { "work" } else { "pivots" };
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
        }
    }
    check::<f64>();
    check::<f32>();
}
