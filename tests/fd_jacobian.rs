//! Replay of the forward-difference Jacobian rows, the linear route P and the solver route P.

use ricemath_ode::rosenbrock23::{fd_jacobian, rosenbrock23};
use ricemath_ode::{Error, Float, Options};

fn rhs<T: Float>(p: &str, t: T, y: &[T], dy: &mut [T]) {
    let c = T::from_f64;
    match p {
        "oscillator" => {
            dy[0] = y[1];
            dy[1] = -y[0];
        }
        "logistic" => dy[0] = y[0] * (c(1.0) - y[0]),
        "kepler" => {
            let r2 = y[0] * y[0] + y[1] * y[1];
            let r3 = r2 * r2.sqrt();
            dy[0] = y[2];
            dy[1] = y[3];
            dy[2] = -y[0] / r3;
            dy[3] = -y[1] / r3;
        }
        "stiff_linear" => {
            dy[0] = c(-501.0) * y[0] + c(500.0) * y[1];
            dy[1] = c(500.0) * y[0] + c(-501.0) * y[1];
        }
        "prothero_robinson" => dy[0] = c(-10000.0) * (y[0] - t.sin()) + t.cos(),
        _ => panic!("unknown problem {p}"),
    }
}

/// Replays every data row of `text` in type `T` and returns the number of rows checked.
fn replay<T: Float>(text: &str) -> usize {
    let mut count = 0;
    let mut cache: Option<(String, Vec<T>, Vec<T>)> = None;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 10, "row {line}");
        let t = T::from_f64(c[3].parse().unwrap());
        let y: Vec<T> = c[4]
            .split(';')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let n = y.len();
        if c[1] == "E" {
            let r = fd_jacobian(
                &mut |_, _, _| {},
                t,
                &y,
                &[],
                &mut [T::ZERO],
                &mut [T::ZERO],
                &mut [T::ZERO; 2],
            );
            assert!(matches!(r, Err(Error::InvalidInput { name: "f0", .. })));
            count += 1;
            continue;
        }
        let key = format!("{}|{}|{}", c[2], c[3], c[4]);
        if cache.as_ref().is_none_or(|k| k.0 != key) {
            let mut f0 = vec![T::ZERO; n];
            rhs(c[2], t, &y, &mut f0);
            let (mut jy, mut jt) = (vec![T::ZERO; n * n], vec![T::ZERO; n]);
            let mut calls = 0;
            fd_jacobian(
                &mut |tt, yy: &[T], d: &mut [T]| {
                    calls += 1;
                    rhs(c[2], tt, yy, d);
                },
                t,
                &y,
                &f0,
                &mut jy,
                &mut jt,
                &mut vec![T::ZERO; 2 * n],
            )
            .unwrap();
            assert_eq!(calls, n + 1);
            cache = Some((key, jy, jt));
        }
        let (_, jy, jt) = cache.as_ref().unwrap();
        let (i, j): (usize, usize) = (c[5].parse().unwrap(), c[6].parse().unwrap());
        let d = if j == n { jt[i] } else { jy[i * n + j] };
        let o: f64 = c[7].parse().unwrap();
        let k: f64 = c[8].parse().unwrap();
        let scale: f64 = c[9].parse().unwrap();
        let bound = k * T::EPSILON.to_f64().sqrt() * 1.0_f64.max(o.abs()).max(scale);
        assert!(
            (d.to_f64() - o).abs() <= bound,
            "row {line}: {} vs {o}",
            d.to_f64()
        );
        count += 1;
    }
    count
}

/// Rows per route: 6 points of each problem, `n * (n + 1)` entries each (n = 2, 1, 4, 2, 1).
const PER_ROUTE: usize = 6 * (6 + 2 + 20 + 6 + 2);

#[test]
fn replay_f64() {
    let rows = replay::<f64>(include_str!("data/fd_jacobian.tsv"));
    assert_eq!(rows, 2 * PER_ROUTE + 1);
}

#[test]
fn replay_f32() {
    let rows = replay::<f32>(include_str!("data/fd_jacobian_f32.tsv"));
    assert_eq!(rows, PER_ROUTE + 1);
}

#[test]
fn linear_matrix_within_bound() {
    let a = [[-501.0_f64, 500.0], [500.0, -501.0]];
    let y = [2.0, -3.0];
    let mut f = |_: f64, y: &[f64], d: &mut [f64]| {
        d[0] = a[0][0] * y[0] + a[0][1] * y[1];
        d[1] = a[1][0] * y[0] + a[1][1] * y[1];
    };
    let mut f0 = [0.0; 2];
    f(0.0, &y, &mut f0);
    let (mut jy, mut jt) = ([0.0; 4], [0.0; 2]);
    fd_jacobian(&mut f, 0.0, &y, &f0, &mut jy, &mut jt, &mut [0.0; 4]).unwrap();
    for (k, v) in jy.iter().enumerate() {
        assert!((v - a[k / 2][k % 2]).abs() < 4.0 * f64::EPSILON.sqrt() * 1000.0);
    }
    assert!(jt.iter().all(|v| v.abs() < 1e-5));
}

fn solve_with(p: &str, fd: bool) -> f64 {
    let n = if p == "stiff_linear" { 2 } else { 1 };
    let mut y = if n == 2 { vec![2.0, 0.0] } else { vec![0.0] };
    let mut work = vec![0.0; n * n + 9 * n];
    let mut jac = |t: f64, y: &[f64], jy: &mut [f64], jt: &mut [f64]| {
        if fd {
            let mut f0 = vec![0.0; y.len()];
            rhs(p, t, y, &mut f0);
            let mut g = |tt, yy: &[f64], d: &mut [f64]| rhs(p, tt, yy, d);
            let mut w = vec![0.0; 2 * y.len()];
            fd_jacobian(&mut g, t, y, &f0, jy, jt, &mut w).unwrap();
        } else if p == "stiff_linear" {
            jy.copy_from_slice(&[-501.0, 500.0, 500.0, -501.0]);
            jt.fill(0.0);
        } else {
            jy[0] = -10000.0;
            jt[0] = 10000.0 * t.cos() - t.sin();
        }
    };
    rosenbrock23(
        |t, y: &[f64], d: &mut [f64]| rhs(p, t, y, d),
        &mut jac,
        0.0,
        1.0,
        &mut y,
        &Options::default(),
        &mut work,
        &mut vec![0; n],
    )
    .unwrap();
    y[0]
}

#[test]
fn solver_matches_exact_jacobian() {
    let o = Options::<f64>::default();
    let tol = o.atol + o.rtol;
    for p in ["stiff_linear", "prothero_robinson"] {
        let (a, b) = (solve_with(p, true), solve_with(p, false));
        assert!(
            (a - b).abs() <= 10.0 * tol * (1.0 + b.abs()),
            "{p}: {a} vs {b}"
        );
    }
}
