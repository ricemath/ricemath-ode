//! Regression tests for automatic first steps and comparison boundaries.
mod common;

use common::{Case, Outcome};
use ricemath_ode::event::{EventOptions, solve_event_dir};
use ricemath_ode::rosenbrock23::{rosenbrock23, rosenbrock23_work_len};
use ricemath_ode::{BS23, Error, Float, Options, error_norm, initial_step, solve_with, work_len};

fn norm_row<T: Float>(case: &Case) -> Result<Outcome<T>, Error<T>> {
    let values = case.list::<T>();
    if values.len() != 6 {
        return Err(Error::InvalidInput {
            name: "extra",
            reason: "an error norm row needs six values",
        });
    }
    let options = case.options::<T>();
    Ok(Outcome {
        values: vec![error_norm(
            &values[0..2],
            &values[2..4],
            &values[4..6],
            options.atol,
            options.rtol,
        )],
        steps: None,
    })
}

#[test]
fn replay_control_norm() {
    let report = common::replay::<f64, _>("error_norm", "-", norm_row);
    assert_eq!((report.rows, report.error_rows), (23, 0));
}

fn automatic_explicit<T: Float>() {
    // A constant solution is exact, and this span fits in one automatic step.
    let span = T::from_f64(1.0 / 4_194_304.0);
    for end in [span, -span] {
        for first in [T::ZERO, -T::ZERO, span] {
            let mut options = Options::default();
            options.first_step = first;
            let mut state = [T::ONE];
            let mut calls = 0;
            let mut observed = 0;
            let report = solve_with(
                &BS23,
                |_, _, dy| {
                    calls += 1;
                    dy.fill(T::ZERO);
                },
                T::ZERO,
                end,
                &mut state,
                &options,
                &mut [T::ZERO; work_len(4, 1)],
                |step| {
                    observed += 1;
                    assert_eq!(step.t0, T::ZERO);
                    assert_eq!(step.t1, end);
                    assert_eq!(step.y0, &[T::ONE]);
                    assert_eq!(step.y1, &[T::ONE]);
                    false
                },
            )
            .unwrap();
            assert_eq!(state, [T::ONE]);
            assert_eq!((report.steps, report.accepted, report.rejected), (1, 1, 0));
            assert_eq!(report.jacobians, 0);
            assert_eq!(observed, 1);
            // Automatic selection probes f once; a positive first step skips it.
            assert_eq!(calls, if first == span { 4 } else { 5 });
            assert_eq!(report.evaluations, calls);
        }
    }
}

#[test]
fn zero_first_step_selects_automatic_explicit_step() {
    automatic_explicit::<f64>();
    automatic_explicit::<f32>();
}

fn automatic_rosenbrock<T: Float>() {
    let span = T::from_f64(1.0 / 4_194_304.0);
    for end in [span, -span] {
        for first in [T::ZERO, -T::ZERO, span] {
            let mut options = Options::default();
            options.first_step = first;
            let mut state = [T::ONE];
            let mut calls = 0;
            let mut jacobians = 0;
            let report = rosenbrock23(
                |_, _, dy| {
                    calls += 1;
                    dy.fill(T::ZERO);
                },
                |_, _, matrix, time_derivative| {
                    jacobians += 1;
                    matrix.fill(T::ZERO);
                    time_derivative.fill(T::ZERO);
                },
                T::ZERO,
                end,
                &mut state,
                &options,
                &mut [T::ZERO; rosenbrock23_work_len(1)],
                &mut [0],
            )
            .unwrap();
            assert_eq!(state, [T::ONE]);
            assert_eq!((report.steps, report.accepted, report.rejected), (1, 1, 0));
            assert_eq!(jacobians, 1);
            assert_eq!(report.jacobians, jacobians);
            assert_eq!(calls, if first == span { 3 } else { 4 });
            assert_eq!(report.evaluations, calls);
        }
    }
}

#[test]
fn zero_first_step_selects_automatic_rosenbrock_step() {
    automatic_rosenbrock::<f64>();
    automatic_rosenbrock::<f32>();
}

#[test]
fn directional_events_ignore_either_signed_zero_at_start() {
    for direction in [-1, 1] {
        for zero in [0.0_f64, -0.0] {
            let mut options = Options::default();
            options.first_step = 1.0;
            let mut state = [1.0];
            let mut event_calls = 0;
            let event = solve_event_dir(
                &BS23,
                |_, _, dy| dy.fill(0.0),
                |t: f64, _| {
                    event_calls += 1;
                    if t.to_bits() == 0 {
                        zero
                    } else {
                        f64::from(direction)
                    }
                },
                0.0,
                1.0,
                &mut state,
                &EventOptions::new(&options).with_direction(direction),
                &mut [0.0; work_len(4, 1) + 1],
            )
            .unwrap();
            assert!(!event.found);
            assert_eq!(event.t.to_bits(), 1.0_f64.to_bits());
            assert_eq!(state.map(f64::to_bits), [1.0_f64.to_bits()]);
            assert_eq!(event_calls, 2);
            assert_eq!(
                (
                    event.stats.steps,
                    event.stats.accepted,
                    event.stats.rejected
                ),
                (1, 1, 0)
            );
        }
    }
}

fn equal_initial_times<T: Float>() {
    for start in [T::ZERO, -T::ZERO, T::ONE] {
        for end in [start, -start].into_iter().filter(|end| *end == start) {
            let mut calls = 0;
            let result = initial_step(
                &mut |_, _, dy: &mut [T]| {
                    calls += 1;
                    dy.fill(T::ZERO);
                },
                start,
                end,
                &[T::ONE],
                &[T::ZERO],
                2,
                &Options::default(),
                &mut [T::ZERO; 2],
            );
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "t1", .. })
            ));
            assert_eq!(calls, 0);
        }
    }
}

#[test]
fn equal_initial_times_are_rejected_before_direction_selection() {
    equal_initial_times::<f64>();
    equal_initial_times::<f32>();
}

#[test]
fn step_order_handles_equal_and_adjacent_orders() {
    for (order, embedded, expected) in [
        (0, 0, 0),
        (3, 2, 2),
        (3, 3, 3),
        (3, 4, 3),
        (u32::MAX, u32::MAX, u32::MAX),
    ] {
        let mut tableau = BS23;
        tableau.order = order;
        tableau.error_order = embedded;
        assert_eq!(tableau.step_order(), expected);
    }
}

fn equal_solver_times<T: Float>() {
    for start in [T::ZERO, -T::ZERO, T::ONE] {
        for end in [start, -start].into_iter().filter(|end| *end == start) {
            let mut state = [T::ONE];
            let mut evaluations = 0;
            let mut observations = 0;
            let explicit = solve_with(
                &BS23,
                |_, _, dy| {
                    evaluations += 1;
                    dy.fill(T::ZERO);
                },
                start,
                end,
                &mut state,
                &Options::default(),
                &mut [T::ZERO; work_len(4, 1)],
                |_| {
                    observations += 1;
                    false
                },
            )
            .unwrap();
            assert_eq!(state, [T::ONE]);
            assert_eq!((evaluations, observations), (0, 0));
            assert_eq!(
                (explicit.steps, explicit.accepted, explicit.rejected),
                (0, 0, 0)
            );
            assert_eq!((explicit.evaluations, explicit.jacobians), (0, 0));

            let mut jacobians = 0;
            let stiff = rosenbrock23(
                |_, _, dy| {
                    evaluations += 1;
                    dy.fill(T::ZERO);
                },
                |_, _, matrix, time_derivative| {
                    jacobians += 1;
                    matrix.fill(T::ZERO);
                    time_derivative.fill(T::ZERO);
                },
                start,
                end,
                &mut state,
                &Options::default(),
                &mut [T::ZERO; rosenbrock23_work_len(1)],
                &mut [0],
            )
            .unwrap();
            assert_eq!(state, [T::ONE]);
            assert_eq!((evaluations, jacobians), (0, 0));
            assert_eq!((stiff.steps, stiff.accepted, stiff.rejected), (0, 0, 0));
            assert_eq!((stiff.evaluations, stiff.jacobians), (0, 0));
        }
    }
}

#[test]
fn equal_solver_times_return_before_direction_selection() {
    equal_solver_times::<f64>();
    equal_solver_times::<f32>();
}
