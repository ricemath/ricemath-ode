//! Independent replay and convergence checks for the fixed-step tableaus.

mod common;

use ricemath_ode::fixed::{EULER, HEUN, MIDPOINT, RALSTON, RK4, RK38, SSPRK3, solve_fixed};
use ricemath_ode::{Float, Tableau, work_len};

fn rhs<T: Float>(problem: &str, y: &[T], dy: &mut [T]) {
    match problem {
        "decay" => dy[0] = -y[0],
        "oscillator" => {
            dy[0] = y[1];
            dy[1] = -y[0];
        }
        "logistic" => dy[0] = y[0] * (T::ONE - y[0]),
        _ => panic!("unknown problem {problem}"),
    }
}

fn run<T: Float, const S: usize>(tab: &Tableau<S>, problem: &str, steps: u32) -> Vec<T> {
    let mut y = match problem {
        "decay" => vec![T::ONE],
        "oscillator" => vec![T::ONE, T::ZERO],
        "logistic" => vec![T::from_f64(0.25)],
        _ => panic!("unknown problem {problem}"),
    };
    let mut work = vec![T::ZERO; work_len(S, y.len())];
    let mut calls = 0;
    let f = |_, y: &[T], dy: &mut [T]| {
        calls += 1;
        rhs(problem, y, dy);
    };
    let stats = solve_fixed(tab, f, T::ZERO, T::ONE, steps, &mut y, &mut work).unwrap();
    assert_eq!(
        (stats.steps, stats.accepted, stats.rejected, stats.jacobians),
        (steps, steps, 0, 0)
    );
    assert_eq!(stats.evaluations, steps * u32::try_from(S).unwrap());
    assert_eq!(calls, stats.evaluations);
    y
}

fn check<T: Float, const S: usize>(tab: &Tableau<S>, data: &str) {
    let mut rows = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        assert_eq!(f[0], "solve_fixed");
        if f[1] != tab.name {
            continue;
        }
        let steps: u32 = f[3].parse().unwrap();
        let i: usize = f[4].parse().unwrap();
        let number = |j: usize| f[j].parse::<f64>().unwrap();
        let got = run::<T, S>(tab, f[2], steps)[i].to_f64();
        let (o, k, scale, x) = (number(5), number(6), number(7), number(8));
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((got - o).abs() <= bound, "{line}: {got}, bound {bound}");
        assert!(((got - x).abs() - (o - x).abs()).abs() <= bound + 4.0 * f64::EPSILON);
        rows += 1;
    }
    assert_eq!(rows, 16);
    assert_eq!(tab.error_order, 0);
    assert!(!tab.fsal);
    assert!(tab.e.iter().all(|v| v.abs() < f64::EPSILON));
    assert!((tab.b.iter().sum::<f64>() - 1.0).abs() < 4.0 * f64::EPSILON);
    for (i, (row, c)) in tab.a.iter().zip(tab.c).enumerate() {
        assert!((row.iter().sum::<f64>() - c).abs() < 4.0 * f64::EPSILON);
        assert!(row.iter().skip(i).all(|v| v.abs() < f64::EPSILON));
    }
    let errors: Vec<_> = [8, 16, 32, 64]
        .map(|n| (run::<f64, S>(tab, "decay", n)[0] - libm::exp(-1.0)).abs())
        .into();
    for pair in errors.windows(2) {
        let order = (pair[0] / pair[1]).log2();
        assert!(
            (order - f64::from(tab.order)).abs() < 0.3,
            "{}: {order}",
            tab.name
        );
    }
}

fn replay<T: Float>(data: &str) {
    assert_eq!(data.lines().filter(|s| !s.starts_with('#')).count(), 97);
    check::<T, 1>(&EULER, data);
    check::<T, 2>(&MIDPOINT, data);
    check::<T, 2>(&HEUN, data);
    check::<T, 2>(&RALSTON, data);
    check::<T, 3>(&SSPRK3, data);
    check::<T, 4>(&RK38, data);
    // Exercise the shared replay contract with the existing fixed-step fixture rows.
    let r = common::replay::<T, _>("solve_fixed", "rk4", |c| {
        let p = c.problem().unwrap();
        let mut y = p.y0::<T>();
        let len = work_len(4, y.len()) - usize::from(c.variant == "short_work");
        let stats = solve_fixed(
            &RK4,
            |t, y, dy| p.rhs(t, y, dy),
            c.t0(),
            c.t1(),
            c.count(),
            &mut y,
            &mut vec![T::ZERO; len],
        )?;
        Ok(common::Outcome {
            values: y,
            steps: Some(stats.steps),
        })
    });
    assert_eq!((r.rows, r.error_rows), (30, 3));
}

/// Given generated rows, when f64 solves run, then O/X bounds, counts and P orders hold.
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/fixed_tableaus.tsv"));
}

/// Given generated rows, when f32 solves run, then O/X bounds and counts hold.
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/fixed_tableaus_f32.tsv"));
}

/// Given zero steps, when using any fixed tableau, then no callback runs.
#[test]
fn invalid_steps_precede_callback() {
    fn check<T: Float, const S: usize>(tab: &Tableau<S>) {
        let result = solve_fixed(
            tab,
            |_, _, _| panic!("callback before validation"),
            T::ZERO,
            T::ONE,
            0,
            &mut [T::ONE],
            &mut vec![T::ZERO; work_len(S, 1)],
        );
        assert!(matches!(
            result,
            Err(ricemath_ode::Error::InvalidInput { name: "steps", .. })
        ));
    }
    macro_rules! both {
        ($tab:expr) => {
            check::<f64, { $tab.stages() }>($tab);
            check::<f32, { $tab.stages() }>($tab);
        };
    }
    both!(&EULER);
    both!(&MIDPOINT);
    both!(&HEUN);
    both!(&RALSTON);
    both!(&SSPRK3);
    both!(&RK38);
}
