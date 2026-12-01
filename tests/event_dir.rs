//! Directional event fixtures and compatibility properties.
use ricemath_ode::event::{EventOptions, solve_event, solve_event_dir};
use ricemath_ode::{BS23, Error, Float, Options, Tableau, dopri5::DOPRI5, work_len};

fn initial<T: Float>(problem: &str) -> Vec<T> {
    match problem {
        "decay" => vec![T::ONE],
        "oscillator" => vec![T::ONE, T::ZERO],
        _ => vec![T::from_f64(0.5), T::ZERO, T::ZERO, T::from_f64(3.0).sqrt()],
    }
}
fn rhs<T: Float>(problem: &str, _: T, y: &[T], dy: &mut [T]) {
    match problem {
        "decay" => dy[0] = -y[0],
        "oscillator" => {
            dy[0] = y[1];
            dy[1] = -y[0];
        }
        _ => {
            let r2 = y[0] * y[0] + y[1] * y[1];
            let r3 = r2 * r2.sqrt();
            dy.copy_from_slice(&[y[2], y[3], -y[0] / r3, -y[1] / r3]);
        }
    }
}
fn event<T: Float>(problem: &str, _: T, y: &[T]) -> T {
    match problem {
        "decay" => y[0] - T::from_f64(0.5),
        "oscillator" => y[0],
        _ => y[1],
    }
}
fn replay<T: Float, const S: usize>(text: &str, tableau: &Tableau<S>, method: &str) -> usize {
    let mut count = 0;
    for line in text.lines().filter(|l| l.starts_with("solve_event_dir\t")) {
        let c: Vec<_> = line.split('\t').collect();
        if c[1] != method {
            continue;
        }
        let number = |i: usize| c[i].parse::<f64>().unwrap();
        let mut y = initial::<T>(c[2]);
        let mut work = vec![T::ZERO; work_len(S, y.len()) + y.len()];
        let mut options = Options::default();
        options.rtol = T::from_f64(number(8));
        options.atol = T::from_f64(number(9));
        let result = solve_event_dir(
            tableau,
            |t, y, dy| rhs(c[2], t, y, dy),
            |t, y| event(c[2], t, y),
            T::from_f64(number(6)),
            T::from_f64(number(7)),
            &mut y,
            &EventOptions::new(&options).with_direction(c[3].parse().unwrap()),
            &mut work,
        );
        if c[4] == "error" {
            assert!(matches!(
                result,
                Err(Error::InvalidInput {
                    name: "direction",
                    ..
                })
            ));
        } else {
            let ev = result.unwrap();
            let value = match c[4] {
                "found" => {
                    if ev.found {
                        T::ONE
                    } else {
                        T::ZERO
                    }
                }
                "t" => ev.t,
                _ => y[c[10].parse::<usize>().unwrap()],
            };
            let oracle = T::from_f64(number(11));
            let bound =
                T::from_f64(number(12) * number(13)) * (options.atol + options.rtol * oracle.abs());
            assert!((value - oracle).abs() <= bound, "{line}: {value:?}");
            let x = T::from_f64(number(14));
            assert!(
                (x - oracle).abs() <= T::from_f64(100.0) * bound,
                "route X: {line}"
            );
            if c[4] == "found" {
                assert_eq!(value, oracle);
            }
        }
        count += 1;
    }
    count
}
#[test]
fn replay_f64() {
    let text = include_str!("data/event_dir.tsv");
    assert_eq!(replay::<f64, 4>(text, &BS23, "bs23"), 158);
    assert_eq!(replay::<f64, 7>(text, &DOPRI5, "dopri5"), 158);
}
#[test]
fn replay_f32() {
    let text = include_str!("data/event_dir_f32.tsv");
    assert_eq!(replay::<f32, 4>(text, &BS23, "bs23"), 158);
    assert_eq!(replay::<f32, 7>(text, &DOPRI5, "dopri5"), 158);
}
#[test]
fn direction_zero_matches_original() {
    for problem in ["decay", "oscillator", "kepler"] {
        let mut y = initial::<f64>(problem);
        let mut z = y.clone();
        let mut work = vec![0.0; work_len(7, y.len()) + y.len()];
        let options = Options::default();
        let a = solve_event(
            &DOPRI5,
            |t, y, dy| rhs(problem, t, y, dy),
            |t, y| event(problem, t, y),
            0.0,
            7.0,
            &mut y,
            &options,
            &mut work,
        )
        .unwrap();
        let b = solve_event_dir(
            &DOPRI5,
            |t, y, dy| rhs(problem, t, y, dy),
            |t, y| event(problem, t, y),
            0.0,
            7.0,
            &mut z,
            &EventOptions::new(&options),
            &mut work,
        )
        .unwrap();
        assert_eq!(a.t.to_bits(), b.t.to_bits());
        assert_eq!(a.found, b.found);
        assert_eq!(a.stats, b.stats);
        assert!(y.iter().zip(z).all(|(a, b)| a.to_bits() == b.to_bits()));
    }
}

#[test]
fn invalid_direction_is_checked_before_inputs_and_callbacks() {
    let result = solve_event_dir(
        &BS23,
        |_: f64, _, _| panic!("invalid direction must not call f"),
        |_, _| panic!("invalid direction must not call g"),
        f64::NAN,
        f64::NAN,
        &mut [],
        &EventOptions::new(&Options::default()).with_direction(2),
        &mut [],
    );
    assert!(matches!(
        result,
        Err(Error::InvalidInput {
            name: "direction",
            ..
        })
    ));
}

#[test]
fn directed_crossings_at_endpoints_and_in_backward_runs() {
    // Given a linear state, crossing direction follows the integration order.
    for (start, end, initial, direction, found) in [
        (0.0, 1.0, -1.0, 1, true),
        (0.0, 1.0, -1.0, -1, false),
        (1.0, 0.0, 1.0, -1, true),
        (1.0, 0.0, 1.0, 1, false),
        (0.0, 1.0, 0.0, 1, false),
        (1.0, 0.0, 0.0, -1, false),
    ] {
        let mut options = Options::default();
        options.first_step = 1.0;
        let mut y = [initial];
        let mut work = [0.0; work_len(4, 1) + 1];
        // When one step ends at zero, or starts there, apply the direction filter.
        let result = solve_event_dir(
            &BS23,
            |_, _, dy| dy[0] = 1.0,
            |_, y| y[0],
            start,
            end,
            &mut y,
            &EventOptions::new(&options).with_direction(direction),
            &mut work,
        )
        .unwrap();
        // Then only the permitted endpoint crossings count; all runs reach the end.
        assert_eq!(result.found, found);
        assert_eq!(result.t, end);
        assert_eq!(y[0], initial + end - start);
    }
}
