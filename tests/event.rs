//! Replay and route P tests of `solve_event` for `BS23` and `DOPRI5`.

mod common;

use common::{Case, Outcome};
use ricemath_ode::dopri5::DOPRI5;
use ricemath_ode::event::solve_event;
use ricemath_ode::{BS23, Error, Event, Float, Options, Tableau, work_len};

/// One `solve_event` row. The tableau is `c.method`. Variant `found` is 1 or 0, `t` is the
/// event time (or `t1`), and `y` is the state. Work is the solver scratch plus `n` values.
fn solve_event_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    if c.method == "dopri5" {
        solve_event_with(c, &DOPRI5)
    } else {
        solve_event_with(c, &BS23)
    }
}

fn solve_event_with<T: Float, const S: usize>(
    c: &Case,
    tableau: &Tableau<S>,
) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a solve_event row names a problem");
    let mut y = p.y0::<T>();
    let n = y.len();
    let mut work = vec![T::ZERO; work_len(S, n) + n];
    let f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    let g = |t: T, y: &[T]| p.event(t, y);
    let ev = solve_event(
        tableau,
        f,
        g,
        c.t0(),
        c.t1(),
        &mut y,
        &c.options(),
        &mut work,
    )?;
    let values = match c.variant {
        "found" => vec![if ev.found { T::ONE } else { T::ZERO }],
        "t" => vec![ev.t],
        _ => y,
    };
    Ok(Outcome {
        values,
        steps: None,
    })
}

#[test]
fn replay_f64() {
    let bs23 = common::replay::<f64, _>("solve_event", "bs23", solve_event_row);
    assert_eq!((bs23.rows, bs23.error_rows), (38, 0));
    let dopri5 = common::replay::<f64, _>("solve_event", "dopri5", solve_event_row);
    assert_eq!((dopri5.rows, dopri5.error_rows), (38, 0));
}

#[test]
fn replay_f32() {
    let bs23 = common::replay::<f32, _>("solve_event", "bs23", solve_event_row);
    assert_eq!((bs23.rows, bs23.error_rows), (38, 0));
    let dopri5 = common::replay::<f32, _>("solve_event", "dopri5", solve_event_row);
    assert_eq!((dopri5.rows, dopri5.error_rows), (38, 0));
}

/// `y' = -y` from `y(0) = y0` with `g = y - 1/2`, `rtol = 1e-8` and `atol = 1e-10`.
fn decay_to<const S: usize>(tableau: &Tableau<S>, y0: f64, t1: f64) -> (Event<f64>, f64) {
    let mut options = Options::<f64>::default();
    options.rtol = 1e-8;
    options.atol = 1e-10;
    let mut y = [y0];
    let mut work = vec![0.0; work_len(S, 1) + 1];
    let event = solve_event(
        tableau,
        |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0],
        |_t: f64, y: &[f64]| y[0] - 0.5,
        0.0,
        t1,
        &mut y,
        &options,
        &mut work,
    )
    .unwrap();
    (event, y[0])
}

/// Route P: `y' = -y` from 1 crosses one half at `ln 2`.
#[test]
fn decay_crosses_one_half() {
    let root = libm::log(2.0);
    let runs = [decay_to(&BS23, 1.0, 2.0), decay_to(&DOPRI5, 1.0, 2.0)];
    for (event, y_end) in runs {
        assert!(event.found);
        assert!((event.t - root).abs() < 1e-6);
        assert!((y_end - 0.5).abs() < 1e-6);
    }
}

/// Route P: no sign change up to `t1` keeps `found == false`, `t == t1` and `y(t1)`.
#[test]
fn no_sign_change_returns_the_end_state() {
    let t1 = 0.5;
    let (event, y_end) = decay_to(&BS23, 1.0, t1);
    assert!(!event.found);
    assert_eq!(event.t.to_bits(), t1.to_bits());
    assert!((y_end - libm::exp(-t1)).abs() < 1e-6);
}

/// Route P: `g(t0, y0) == 0` is not an event at `t0`.
#[test]
fn zero_at_start_is_not_an_event() {
    let (event, y_end) = decay_to(&BS23, 0.5, 1.0);
    assert!(!event.found);
    assert_eq!(event.t.to_bits(), 1.0_f64.to_bits());
    assert!((y_end - 0.5 * libm::exp(-1.0)).abs() < 1e-6);

    let mut options = Options::<f64>::default();
    options.rtol = 1e-8;
    options.atol = 1e-10;
    options.max_step = 0.5;
    let mut y = [0.0, 1.0];
    let mut work = vec![0.0; work_len(4, 2) + 2];
    let event = solve_event(
        &BS23,
        |_t: f64, y: &[f64], dy: &mut [f64]| {
            dy[0] = y[1];
            dy[1] = -y[0];
        },
        |_t: f64, y: &[f64]| y[0],
        0.0,
        4.0,
        &mut y,
        &options,
        &mut work,
    )
    .unwrap();
    assert!(event.found);
    assert_ne!(event.t.to_bits(), 0.0_f64.to_bits());
    assert!((event.t - core::f64::consts::PI).abs() < 1e-5);
    assert!(y[0].abs() < 1e-4);
    assert!((y[1] + 1.0).abs() < 1e-4);
}

/// Route P: a work slice missing the `n` event-state values is `InvalidInput` `"work"`.
#[test]
fn short_work_is_invalid_input() {
    let options = Options::<f64>::default();
    let mut y = [1.0, 0.0];
    let mut work = [0.0; work_len(4, 2)];
    let err = solve_event(
        &BS23,
        |_t: f64, y: &[f64], dy: &mut [f64]| {
            dy[0] = y[1];
            dy[1] = -y[0];
        },
        |_t: f64, y: &[f64]| y[0],
        0.0,
        1.0,
        &mut y,
        &options,
        &mut work,
    );
    assert!(matches!(
        err,
        Err(Error::InvalidInput { name: "work", .. })
    ));
}
