//! Boundary regressions for dense sampling, tolerance validation and Richardson statistics.
mod common;

use common::Outcome;
use ricemath_ode::fixed::{EULER, richardson_work_len, solve_fixed_richardson};
use ricemath_ode::{BS23, Error, Float, Options, Tableau, solve_dense, work_len};

#[test]
fn step_order_at_equal_and_neighboring_orders() {
    // Equal orders select the same integer whichever branch the comparison takes.
    for (order, error_order, expected) in [
        (0, 0, 0),
        (1, 1, 1),
        (3, 2, 2),
        (2, 3, 2),
        (u32::MAX, u32::MAX, u32::MAX),
        (u32::MAX, u32::MAX - 1, u32::MAX - 1),
        (u32::MAX - 1, u32::MAX, u32::MAX - 1),
    ] {
        let tableau = Tableau::new(
            "order boundary",
            [[0.0]],
            [1.0],
            [0.0],
            [0.0],
            order,
            error_order,
            false,
        );
        assert_eq!(tableau.step_order(), expected);
    }
}

#[test]
fn tolerance_boundaries() {
    tolerance_cases::<f32>();
    tolerance_cases::<f64>();
}

fn tolerance_cases<T: Float>() {
    let mut options = Options::<T>::default();
    for (relative, absolute) in [
        (T::ZERO, T::ONE),
        (-T::ZERO, T::ONE),
        (T::ONE, T::ZERO),
        (T::ONE, -T::ZERO),
        (T::ONE, T::ONE),
        (T::ONE, T::TWO),
    ] {
        options.rtol = relative;
        options.atol = absolute;
        assert_eq!(options.validate(), Ok(()));
    }
    for relative in [T::ZERO, -T::ZERO] {
        for absolute in [T::ZERO, -T::ZERO] {
            options.rtol = relative;
            options.atol = absolute;
            assert!(matches!(
                options.validate(),
                Err(Error::InvalidInput { name: "atol", .. })
            ));
        }
    }
}

#[test]
fn richardson_counts_both_runs() {
    richardson_counts::<f32>();
    richardson_counts::<f64>();
}

fn richardson_counts<T: Float>() {
    // y' = 1 integrates exactly; one coarse and two fine Euler steps require three calls.
    let mut work = vec![T::ZERO; richardson_work_len(1, 1)];
    for (steps, total) in [(1, 3), (2, 6), (3, 9)] {
        let mut y = [T::ZERO];
        let mut error = [T::ONE];
        let mut calls = 0;
        let stats = solve_fixed_richardson(
            &EULER,
            |_, _, dy| {
                calls += 1;
                dy.fill(T::ONE);
            },
            T::ZERO,
            T::ONE,
            steps,
            &mut y,
            &mut error,
            &mut work,
        )
        .unwrap();
        assert_eq!(
            (stats.steps, stats.accepted, stats.evaluations),
            (total, total, total)
        );
        assert_eq!(stats.evaluations, calls);
        assert_eq!((stats.rejected, stats.jacobians), (0, 0));
        assert!((y[0] - T::ONE).abs() <= T::from_f64(4.0) * T::EPSILON);
        assert!(error[0].abs() <= T::from_f64(4.0) * T::EPSILON);
    }
}

#[test]
fn dense_negative_times() {
    negative_times::<f32>();
    negative_times::<f64>();
}

fn negative_times<T: Float>() {
    for backward in [false, true] {
        let times = if backward {
            [-1.0, -1.5, -2.0]
        } else {
            [-2.0, -1.5, -1.0]
        };
        let times = times.map(T::from_f64);
        let mut y = [times[0]];
        let mut out = [T::NAN; 3];
        let mut work = vec![T::ZERO; work_len(4, 1)];
        let mut options = Options::default();
        options.first_step = T::from_f64(0.5);
        options.max_step = T::from_f64(0.5);
        let stats = solve_dense(
            &BS23,
            |_, _, dy| dy.fill(T::ONE),
            times[0],
            &mut y,
            &times,
            &mut out,
            &options,
            &mut work,
        )
        .unwrap();
        assert_eq!(stats.steps, 2);
        assert_eq!(stats.accepted, 2);
        assert_eq!(stats.rejected, 0);
        assert_eq!(stats.evaluations, 7);
        for (actual, expected) in out.into_iter().zip(times) {
            assert_eq!(actual.to_f64().to_bits(), expected.to_f64().to_bits());
        }
    }
}

#[test]
fn dense_does_not_sample_a_future_step_when_ratio_underflows() {
    // The first step ends at zero; the next sample lies strictly in the second step.
    // Dividing its positive distance by the first step length underflows to zero,
    // incorrectly sampling the first polynomial, whose h*f1 overflows to infinity.
    // An accepted error norm of one shortens the second step enough to keep its
    // Hermite coefficients finite; its normalized sample coordinate rounds to zero.
    let mut options = Options::<f64>::default();
    options.first_step = 1e200;
    options.rtol = 0.0;
    options.atol = 2.375e307;
    let mut y = [0.0];
    let mut out = [f64::NAN; 2];
    let mut work = vec![0.0; work_len(4, 1)];
    let stats = solve_dense(
        &BS23,
        |t, _, dy| dy.fill(if t == 0.0 { 1.9e108 } else { 0.0 }),
        -1e200,
        &mut y,
        &[1e-200, 1e200],
        &mut out,
        &options,
        &mut work,
    )
    .unwrap();
    assert_eq!(stats.accepted, 3);
    assert_eq!(out[0].to_bits(), 0.0_f64.to_bits());
    assert!(y[0] > 0.5);
    assert_eq!(out[1].to_bits(), y[0].to_bits());
}

#[test]
fn replay_fixed_reference_values() {
    let report = common::replay::<f64, _>("solve_fixed", "rk4", |case| {
        let problem = case.problem().unwrap();
        let mut y = problem.y0::<f64>();
        let len = work_len(4, y.len()) - usize::from(case.variant == "short_work");
        let mut work = vec![0.0; len];
        let steps = case.count();
        let stats = ricemath_ode::fixed::solve_fixed(
            &ricemath_ode::fixed::RK4,
            |t, y, dy| problem.rhs(t, y, dy),
            case.t0(),
            case.t1(),
            steps,
            &mut y,
            &mut work,
        )?;
        Ok(Outcome {
            values: y,
            steps: Some(stats.steps),
        })
    });
    assert!(report.rows > 0);
}
