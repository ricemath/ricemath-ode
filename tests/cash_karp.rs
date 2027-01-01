//! Cash-Karp 5(4): fixture replays and tableau, local order, and adaptive solve properties.

mod common;

use common::{Case, Outcome};
use ricemath_ode::cash_karp::CASH_KARP;
use ricemath_ode::{Error, Float, Options, solve, step, work_len};

fn cash_karp_step<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a step row names a problem");
    let y = p.y0::<T>();
    let n = y.len();
    let (t, h) = (c.t0::<T>(), c.t1::<T>() - c.t0::<T>());
    let mut k = vec![T::ZERO; 6 * n];
    p.rhs(t, &y, &mut k[..n]);
    let (mut y_new, mut err) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    let mut f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    step(&CASH_KARP, &mut f, t, h, &y, &mut k, &mut y_new, &mut err)?;
    Ok(Outcome {
        values: if c.variant == "err" { err } else { y_new },
        steps: None,
    })
}

fn cash_karp_solve<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a solve row names a problem");
    let mut y = if c.variant == "empty_y" {
        Vec::new()
    } else {
        p.y0::<T>()
    };
    let len = work_len(6, y.len()) - usize::from(c.variant == "short_work");
    let mut work = vec![T::ZERO; len];
    let f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    let stats = solve(
        &CASH_KARP,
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
    let r = common::replay::<f64, _>("step", "cash_karp", cash_karp_step);
    assert_eq!((r.rows, r.error_rows), (88, 0));
}

#[test]
fn replay_step_f32() {
    let r = common::replay::<f32, _>("step", "cash_karp", cash_karp_step);
    assert_eq!((r.rows, r.error_rows), (88, 0));
}

#[test]
fn replay_solve_f64() {
    let r = common::replay::<f64, _>("solve", "cash_karp", cash_karp_solve);
    assert_eq!((r.rows, r.error_rows), (41, 7));
}

#[test]
fn replay_solve_f32() {
    let r = common::replay::<f32, _>("solve", "cash_karp", cash_karp_solve);
    assert_eq!((r.rows, r.error_rows), (30, 7));
}

/// Route P: stage nodes and solution and error weights are consistent.
#[test]
fn tableau_consistency() {
    assert_eq!(CASH_KARP.stages(), 6);
    assert_eq!(CASH_KARP.order, 5);
    assert_eq!(CASH_KARP.error_order, 4);
    const { assert!(!CASH_KARP.fsal) };
    for (i, (row, c)) in CASH_KARP.a.iter().zip(CASH_KARP.c).enumerate() {
        assert!((row.iter().sum::<f64>() - c).abs() < 1e-15);
        assert!(row.iter().skip(i).all(|a| a.abs() < f64::EPSILON));
    }
    assert!((CASH_KARP.b.iter().sum::<f64>() - 1.0).abs() < 1e-15);
    assert!(CASH_KARP.e.iter().sum::<f64>().abs() < 1e-15);
}

/// Route P: one-step solution error falls as h^6 and the estimate as h^5.
#[test]
fn local_error_order() {
    let run = |h: f64| {
        let mut f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
        let mut k = [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let (mut y, mut err) = ([0.0], [0.0]);
        step(&CASH_KARP, &mut f, 0.0, h, &[1.0], &mut k, &mut y, &mut err).unwrap();
        ((y[0] - libm::exp(-h)).abs(), err[0].abs())
    };
    let (a, ea) = run(0.1);
    let (b, eb) = run(0.05);
    assert!(((a / b).log2() - 6.0).abs() < 0.3, "{a} {b}");
    assert!(((ea / eb).log2() - 5.0).abs() < 0.3, "{ea} {eb}");
}

/// Route P: adaptive decay reaches the exact endpoint and accounts for every attempt.
#[test]
fn adaptive_decay() {
    let mut options = Options::<f64>::default();
    options.rtol = 1e-8;
    options.atol = 1e-10;
    let mut y = [1.0];
    let mut work = [0.0; work_len(6, 1)];
    let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let stats = solve(&CASH_KARP, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
    assert!((y[0] - libm::exp(-1.0)).abs() < 1e-7);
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
                &CASH_KARP,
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
