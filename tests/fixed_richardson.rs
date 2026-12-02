//! Replay and convergence checks for the fixed-step Richardson solve.

mod common;

use ricemath_ode::fixed::{EULER, HEUN, RK4, RK38, richardson_work_len, solve_fixed_richardson};
use ricemath_ode::{BS23, Error, Float, Tableau, work_len};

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

fn start<T: Float>(problem: &str) -> Vec<T> {
    match problem {
        "decay" => vec![T::ONE],
        "oscillator" => vec![T::ONE, T::ZERO],
        _ => vec![T::from_f64(0.25)],
    }
}

type Run<T> = (Vec<T>, Vec<T>, u32, u32);

fn run<T: Float, const S: usize>(tab: &Tableau<S>, problem: &str, steps: u32) -> Run<T> {
    let mut y = start::<T>(problem);
    let mut err = vec![T::ZERO; y.len()];
    let mut work = vec![T::ZERO; richardson_work_len(S, y.len())];
    let mut calls = 0;
    let f = |_, y: &[T], dy: &mut [T]| {
        calls += 1;
        rhs(problem, y, dy);
    };
    let stats = solve_fixed_richardson(tab, f, T::ZERO, T::ONE, steps, &mut y, &mut err, &mut work)
        .unwrap();
    assert_eq!((stats.rejected, stats.jacobians), (0, 0));
    (y, err, stats.steps, stats.evaluations)
}

fn error_name<T: Float, const S: usize>(tab: &Tableau<S>, what: &str) -> &'static str {
    let mut y = [T::ONE];
    let mut err = vec![T::ZERO; usize::from(what != "err")];
    let len = richardson_work_len(S, 1) - usize::from(what == "work");
    let steps = if what == "steps" { u32::MAX } else { 4 };
    let r = solve_fixed_richardson(
        tab,
        |_, y: &[T], dy: &mut [T]| dy[0] = -y[0],
        T::ZERO,
        T::ONE,
        steps,
        &mut y,
        &mut err,
        &mut vec![T::ZERO; len],
    );
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

fn check<T: Float, const S: usize>(tab: &Tableau<S>, data: &str) {
    let mut rows = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        assert_eq!(f[0], "solve_fixed_richardson");
        if f[1] != tab.name {
            continue;
        }
        let steps: u32 = f[3].parse().unwrap();
        if f[9] == "error" {
            let name = if f[5] == "tableau" {
                let bad = Tableau::new("bad", [[0.0]], [1.0], [0.0], [0.0], 0, 0, false);
                error_name::<T, 1>(&bad, f[5])
            } else {
                error_name::<T, S>(tab, f[5])
            };
            assert_eq!(name, f[5], "{line}");
            rows += 1;
            continue;
        }
        let i: usize = f[4].parse().unwrap();
        let number = |j: usize| f[j].parse::<f64>().unwrap();
        let (y, err, n, evals) = run::<T, S>(tab, f[2], steps);
        assert_eq!(n, 3 * steps);
        assert_eq!(evals, 3 * steps * u32::try_from(S).unwrap());
        let (o, k, scale, x) = (number(5), number(6), number(7), number(8));
        let bound = k * T::EPSILON.to_f64() * scale;
        let got = if f[9] == "y" { y[i] } else { err[i] }.to_f64();
        assert!((got - o).abs() <= bound, "{line}: {got}, bound {bound}");
        if f[9] == "y" {
            // Route X: the exact solution is coarse; the extrapolated error follows the oracle.
            assert!(
                ((got - x).abs() - (o - x).abs()).abs() <= bound + 1e-15,
                "{line}"
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 24 + 4 * usize::from(tab.name == "rk4"));
}

fn replay<T: Float>(data: &str) {
    assert_eq!(data.lines().filter(|s| !s.starts_with('#')).count(), 125);
    check::<T, 1>(&EULER, data);
    check::<T, 2>(&HEUN, data);
    check::<T, 4>(&RK4, data);
    check::<T, 4>(&RK38, data);
    check::<T, 4>(&BS23, data);
}

/// Given generated rows, when f64 solves run, then O/X bounds, counts and errors hold.
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/fixed_richardson.tsv"));
}

/// Given generated rows, when f32 solves run, then O/X bounds, counts and errors hold.
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/fixed_richardson_f32.tsv"));
}

/// Given RK4 on decay, when the steps double, then err matches the true error and halves 16 times.
#[test]
fn route_p_rk4_decay() {
    let exact = libm::exp(-1.0);
    let (y, err, _, _) = run::<f64, 4>(&RK4, "decay", 10);
    let two = {
        let mut y = [1.0_f64];
        let mut w = [0.0; work_len(4, 1)];
        ricemath_ode::fixed::solve_fixed(
            &RK4,
            |_, y, dy| dy[0] = -y[0],
            0.0,
            1.0,
            20,
            &mut y,
            &mut w,
        )
        .unwrap();
        y[0]
    };
    assert!((y[0] - exact).abs() < (two - exact).abs());
    let true_err = exact - two;
    assert!(
        (err[0] - true_err).abs() <= 0.2 * true_err.abs(),
        "{} {true_err}",
        err[0]
    );
    let (_, e1, _, _) = run::<f64, 4>(&RK4, "decay", 10);
    let (_, e2, _, _) = run::<f64, 4>(&RK4, "decay", 20);
    let ratio = e1[0] / e2[0];
    assert!(ratio > 8.0 && ratio < 32.0, "{ratio}");
}
