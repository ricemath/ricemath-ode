//! Replay and property tests for classical RK4 and fixed-step integration.

mod common;

use common::{Case, Outcome};
use ricemath_ode::fixed::{RK4, solve_fixed};
use ricemath_ode::{BS23, Error, Float, Tableau, step, work_len};

fn rk4_step<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a step row names a problem");
    let y = p.y0::<T>();
    let n = y.len();
    let (t, h) = (c.t0::<T>(), c.t1::<T>() - c.t0::<T>());
    let mut k = vec![T::ZERO; 4 * n];
    p.rhs(t, &y, &mut k[..n]);
    let (mut y_new, mut err) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    let mut f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    step(&RK4, &mut f, t, h, &y, &mut k, &mut y_new, &mut err)?;
    Ok(Outcome {
        values: y_new,
        steps: None,
    })
}

fn fixed<T: Float>(tableau: &Tableau<4>, c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a fixed solve row names a problem");
    let mut y = p.y0::<T>();
    let n = y.len();
    let len = if c.variant == "short_work" {
        work_len(4, n) - 1
    } else {
        work_len(4, n)
    };
    let mut work = vec![T::ZERO; len];
    let f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    let stats = solve_fixed(
        tableau,
        f,
        c.t0::<T>(),
        c.t1::<T>(),
        c.count(),
        &mut y,
        &mut work,
    )?;
    Ok(Outcome {
        values: y,
        steps: Some(stats.steps),
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("step", "rk4", rk4_step);
    assert_eq!((r.rows, r.error_rows), (44, 0));
    for tableau in [&RK4, &BS23] {
        let r = common::replay::<f64, _>("solve_fixed", tableau.name, |c| fixed(tableau, c));
        assert_eq!((r.rows, r.error_rows), (30, 3));
    }
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("step", "rk4", rk4_step);
    assert_eq!((r.rows, r.error_rows), (44, 0));
    for tableau in [&RK4, &BS23] {
        let r = common::replay::<f32, _>("solve_fixed", tableau.name, |c| fixed(tableau, c));
        assert_eq!((r.rows, r.error_rows), (30, 3));
    }
}

/// Given decay, when the step size halves, then the global error falls as h^4.
#[test]
fn global_error_order() {
    let run = |steps| {
        let mut y = [1.0_f64];
        let mut work = [0.0; work_len(4, 1)];
        solve_fixed(
            &RK4,
            |_t, y, dy| dy[0] = -y[0],
            0.0,
            1.0,
            steps,
            &mut y,
            &mut work,
        )
        .unwrap();
        (y[0] - (-1.0_f64).exp()).abs()
    };
    let slope = (run(20) / run(40)).log2();
    assert!((slope - 4.0).abs() < 0.2, "slope = {slope}");
}

/// Given ten steps, when RK4 runs, then its counters equal the actual calls.
#[test]
fn fixed_stats() {
    let mut calls = 0;
    let mut y = [1.0_f64];
    let mut work = [0.0; work_len(4, 1)];
    let s = solve_fixed(
        &RK4,
        |_t, y, dy| {
            calls += 1;
            dy[0] = -y[0];
        },
        0.0,
        1.0,
        10,
        &mut y,
        &mut work,
    )
    .unwrap();
    assert_eq!((s.steps, s.accepted, s.rejected), (10, 10, 0));
    assert_eq!((s.evaluations, s.jacobians, calls), (40, 0, 40));
}

/// Given zero steps, when solving, then steps is rejected before state and work.
#[test]
fn zero_steps() {
    let e = solve_fixed(&RK4, |_, _, _| {}, 0.0_f64, 1.0, 0, &mut [], &mut []);
    assert!(matches!(
        e,
        Err(Error::InvalidInput { name: "steps", .. })
    ));
}

/// Given equal endpoints, when five steps run, then the state stays unchanged.
#[test]
fn equal_endpoints() {
    let mut y = [1.0_f64, 2.0];
    let mut work = [0.0; work_len(4, 2)];
    let s = solve_fixed(
        &RK4,
        |_t, y, dy| dy.copy_from_slice(y),
        0.5,
        0.5,
        5,
        &mut y,
        &mut work,
    )
    .unwrap();
    assert_eq!(y.map(f64::to_bits), [1.0_f64, 2.0].map(f64::to_bits));
    assert_eq!((s.steps, s.evaluations), (5, 20));
}
