//! BDF of variable order: reference values (mpmath and scipy, `tests/data/bdf_reference.tab`), the measured
//! order 1 to 5 of fixed-order runs, Robertson and Van der Pol, a change of order, a rejected
//! step, a banded Jacobian, dense output and one invalid input for each limited argument.

use ricemath_ode::bdf::{
    bdf, bdf_band, bdf_band_work_len, bdf_fd, bdf_fd_work_len, bdf_fixed, bdf_interp, bdf_observe,
    bdf_work_len,
};
use ricemath_ode::{Error, Options};

const DATA: &str = include_str!("data/bdf_reference.tab");

/// The values of one problem: `(t, index, value)`.
fn rows(problem: &str) -> Vec<(f64, usize, f64)> {
    DATA.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .filter_map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            (p[2] == problem).then(|| {
                (
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                    p[5].parse().unwrap(),
                )
            })
        })
        .collect()
}

fn value(problem: &str, t: f64, index: usize) -> f64 {
    rows(problem)
        .iter()
        .find(|r| (r.0 - t).abs() < 1e-9 && r.1 == index)
        .unwrap()
        .2
}

fn opts(rtol: f64, atol: f64) -> Options<f64> {
    let mut o = Options::default();
    o.rtol = rtol;
    o.atol = atol;
    o
}

fn name<T>(r: Result<T, Error<f64>>) -> &'static str {
    r.map_or_else(
        |e| match e {
            Error::InvalidInput { name, .. } => name,
            _ => "other",
        },
        |_| "ok",
    )
}

/// A small count as a float.
fn fl(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap())
}

/// A small count as the exponent of `powi`.
fn ki(v: usize) -> i32 {
    i32::try_from(v).unwrap()
}

fn lin(_t: f64, y: &[f64], dy: &mut [f64]) {
    dy[0] = -y[0] + y[1];
    dy[1] = 0.5 * y[0] - 2.0 * y[1];
}

fn lin_jac(_t: f64, _y: &[f64], j: &mut [f64]) {
    j.copy_from_slice(&[-1.0, 1.0, 0.5, -2.0]);
}

fn rob(_t: f64, y: &[f64], dy: &mut [f64]) {
    let (r1, r2, r3) = (0.04 * y[0], 1e4 * y[1] * y[2], 3e7 * y[1] * y[1]);
    dy[0] = -r1 + r2;
    dy[1] = r1 - r2 - r3;
    dy[2] = r3;
}

fn rob_jac(_t: f64, y: &[f64], j: &mut [f64]) {
    j.copy_from_slice(&[
        -0.04,
        1e4 * y[2],
        1e4 * y[1],
        0.04,
        -1e4 * y[2] - 6e7 * y[1],
        -1e4 * y[1],
        0.0,
        6e7 * y[1],
        0.0,
    ]);
}

#[test]
fn work_lengths() {
    assert_eq!(bdf_work_len(2), 54);
    assert_eq!(bdf_fd_work_len(2), 60);
    assert_eq!(bdf_band_work_len(4, 1, 1), 2 * 16 + 92);
    assert_eq!(bdf_work_len(usize::MAX), usize::MAX);
}

/// The derived coefficients: `sum_j alpha_j y(t - j h) = h y'(t) + O(h^(k+1))`.
#[test]
fn derived_coefficients_are_consistent() {
    for k in 1..=5_usize {
        let alpha: Vec<f64> = rows("alpha")
            .iter()
            .filter(|r| (r.0 - fl(k)).abs() < 0.5)
            .map(|r| r.2)
            .collect();
        assert_eq!(alpha.len(), k + 1);
        assert!(alpha.iter().sum::<f64>().abs() < 1e-14);
        let g: f64 = (1..=k).map(|i| 1.0 / fl(i)).sum();
        assert!((alpha[0] - g).abs() < 1e-14);
        // exact for y = t^k: h y'(0) with nodes -j h, h = 1 gives k * 0^(k-1) ... use t0 = 3
        let y = |t: f64| t.powi(ki(k));
        let lhs: f64 = alpha
            .iter()
            .enumerate()
            .map(|(j, a)| a * y(3.0 - fl(j)))
            .sum();
        let rhs = fl(k) * 3.0_f64.powi(ki(k) - 1);
        assert!((lhs - rhs).abs() < 1e-10 * rhs.max(1.0), "order {k}");
    }
}

fn fixed_error(order: usize, steps_per_unit: usize) -> f64 {
    let h = 1.0 / fl(steps_per_unit);
    let grid = |i: usize| fl(i * 32 / steps_per_unit) / 32.0;
    let hist: Vec<f64> = (0..=order)
        .flat_map(|i| (0..2).map(move |p| (i, p)))
        .map(|(i, p)| value("linear", grid(i), p))
        .collect();
    let steps = steps_per_unit - order;
    let mut y = [0.0; 2];
    let mut work = vec![0.0; bdf_work_len(2)];
    bdf_fixed(
        (order, u32::try_from(steps).unwrap()),
        lin,
        lin_jac,
        (0.0, h),
        &hist,
        &mut y,
        &mut work,
        &mut [0; 2],
    )
    .unwrap();
    (y[0] - value("linear", 1.0, 0))
        .abs()
        .max((y[1] - value("linear", 1.0, 1)).abs())
}

#[test]
fn fixed_order_has_measured_order_1_to_5() {
    for order in 1..=5_usize {
        let (e1, e2, e3) = (
            fixed_error(order, 8),
            fixed_error(order, 16),
            fixed_error(order, 32),
        );
        let (p1, p2) = ((e1 / e2).log2(), (e2 / e3).log2());
        let k = fl(order);
        assert!(
            p2 > k - 0.45 && p2 < k + 0.7,
            "order {order}: p1 {p1} p2 {p2} errors {e1} {e2} {e3}"
        );
    }
}

#[test]
fn robertson_short_and_long_agree_with_references() {
    let mut work = vec![0.0; bdf_work_len(3)];
    let mut y = [1.0, 0.0, 0.0];
    bdf(
        rob,
        rob_jac,
        0.0,
        0.4,
        &mut y,
        &opts(1e-8, 1e-12),
        &mut work,
        &mut [0; 3],
    )
    .unwrap();
    for (i, v) in y.iter().enumerate() {
        let r = value("robertson", 0.4, i);
        assert!(
            (v - r).abs() <= 1e-5 * r.abs() + 1e-10,
            "short {i}: {v} {r}"
        );
    }
    let mut y = [1.0, 0.0, 0.0];
    let st = bdf(
        rob,
        rob_jac,
        0.0,
        40.0,
        &mut y,
        &opts(1e-8, 1e-12),
        &mut work,
        &mut [0; 3],
    )
    .unwrap();
    for (i, v) in y.iter().enumerate() {
        let r = value("robertson_x", 40.0, i);
        assert!((v - r).abs() <= 1e-4 * r.abs() + 1e-9, "long {i}: {v} {r}");
    }
    assert!((y.iter().sum::<f64>() - 1.0).abs() < 1e-8);
    assert!(st.jacobians < st.steps, "the Jacobian is reused");
}

#[test]
fn van_der_pol_agrees_with_scipy() {
    let mu = 1000.0;
    let f = |_t: f64, y: &[f64], dy: &mut [f64]| {
        dy[0] = y[1];
        dy[1] = mu * (1.0 - y[0] * y[0]) * y[1] - y[0];
    };
    let j = |_t: f64, y: &[f64], j: &mut [f64]| {
        j.copy_from_slice(&[
            0.0,
            1.0,
            -2.0 * mu * y[0] * y[1] - 1.0,
            mu * (1.0 - y[0] * y[0]),
        ]);
    };
    let mut y = [2.0, 0.0];
    let mut work = vec![0.0; bdf_work_len(2)];
    bdf(
        f,
        j,
        0.0,
        500.0,
        &mut y,
        &opts(1e-9, 1e-10),
        &mut work,
        &mut [0; 2],
    )
    .unwrap();
    for (i, v) in y.iter().enumerate() {
        let r = value("vdp1000_x", 500.0, i);
        assert!((v - r).abs() <= 1e-3 * r.abs().max(1e-2), "{i}: {v} {r}");
    }
}

/// Observed orders change up from 1 and a too large first step is rejected.
#[test]
fn order_changes_and_a_step_is_rejected() {
    let mut orders = Vec::new();
    let mut o = opts(1e-8, 1e-12);
    o.first_step = 0.5;
    let mut y = [1.0, 0.0, 0.0];
    let mut work = vec![0.0; bdf_work_len(3)];
    let st = bdf_observe(
        rob,
        rob_jac,
        &mut |_, _, k, _| orders.push(k),
        (0.0, 10.0),
        &mut y,
        &o,
        &mut work,
        &mut [0; 3],
    )
    .unwrap();
    assert!(st.rejected > 0);
    assert_eq!(orders[0], 1);
    assert!(orders.iter().any(|k| *k >= 3), "orders {orders:?}");
    assert!(orders.windows(2).any(|w| w[1] > w[0]) && orders.windows(2).any(|w| w[1] < w[0]));
    assert_eq!(orders.len(), st.accepted as usize);
}

#[test]
fn banded_jacobian_matches_closed_form_and_dense() {
    let n = 20;
    let dx = 1.0 / 21.0;
    let c = 1.0 / (dx * dx);
    let f = move |_t: f64, y: &[f64], dy: &mut [f64]| {
        for i in 0..n {
            let l = if i > 0 { y[i - 1] } else { 0.0 };
            let r = if i + 1 < n { y[i + 1] } else { 0.0 };
            dy[i] = c * (l - 2.0 * y[i] + r);
        }
    };
    let y0: Vec<f64> = (0..n)
        .map(|i| (core::f64::consts::PI * fl(i + 1) * dx).sin())
        .collect();
    let jb = move |_t: f64, _y: &[f64], ab: &mut [f64]| {
        // kl = ku = 1: width 4, A[i][j] at (2 + i - j) + 4 j
        for j in 0..n {
            ab[2 + 4 * j] = -2.0 * c;
            if j > 0 {
                ab[1 + 4 * j] = c; // A[j-1][j]
            }
            if j + 1 < n {
                ab[3 + 4 * j] = c; // A[j+1][j]
            }
        }
    };
    let jd = move |_t: f64, _y: &[f64], j: &mut [f64]| {
        j.fill(0.0);
        for i in 0..n {
            j[i * n + i] = -2.0 * c;
            if i > 0 {
                j[i * n + i - 1] = c;
            }
            if i + 1 < n {
                j[i * n + i + 1] = c;
            }
        }
    };
    let o = opts(1e-8, 1e-10);
    let mut yb = y0.clone();
    let mut wb = vec![0.0; bdf_band_work_len(n, 1, 1)];
    let sb = bdf_band(
        f,
        jb,
        (1, 1),
        (0.0, 0.1),
        &mut yb,
        &o,
        &mut wb,
        &mut vec![0; n],
    )
    .unwrap();
    let mut yd = y0.clone();
    let mut wd = vec![0.0; bdf_work_len(n)];
    let sd = bdf(f, jd, 0.0, 0.1, &mut yd, &o, &mut wd, &mut vec![0; n]).unwrap();
    for i in 0..n {
        let r = value("heat", 0.1, i);
        assert!((yb[i] - r).abs() < 1e-6, "band {i}: {} {r}", yb[i]);
        assert!((yb[i] - yd[i]).abs() < 1e-9, "band vs dense {i}");
    }
    assert_eq!(sb.steps, sd.steps);
}

#[test]
fn finite_difference_jacobian_agrees_with_analytic() {
    let o = opts(1e-8, 1e-12);
    let (mut a, mut b) = ([1.0, 2.0], [1.0, 2.0]);
    bdf(
        lin,
        lin_jac,
        0.0,
        1.0,
        &mut a,
        &o,
        &mut vec![0.0; bdf_work_len(2)],
        &mut [0; 2],
    )
    .unwrap();
    bdf_fd(
        lin,
        0.0,
        1.0,
        &mut b,
        &o,
        &mut vec![0.0; bdf_fd_work_len(2)],
        &mut [0; 2],
    )
    .unwrap();
    for i in 0..2 {
        let r = value("linear", 1.0, i);
        assert!((a[i] - r).abs() < 1e-6 && (b[i] - r).abs() < 1e-6);
    }
}

#[test]
fn backward_integration_and_f32() {
    let o = opts(1e-8, 1e-12);
    let mut y = [libm::exp(-1.0)];
    bdf(
        |_, y, dy| dy[0] = -y[0],
        |_, _, j| j[0] = -1.0,
        1.0,
        0.0,
        &mut y,
        &o,
        &mut [0.0; 25],
        &mut [0; 1],
    )
    .unwrap();
    assert!((y[0] - 1.0).abs() < 1e-6);
    let mut z = [1.0_f32];
    let mut of = Options::<f32>::default();
    of.rtol = 1e-4;
    of.atol = 1e-6;
    bdf(
        |_, y: &[f32], dy: &mut [f32]| dy[0] = -y[0],
        |_, _, j: &mut [f32]| j[0] = -1.0,
        0.0,
        1.0,
        &mut z,
        &of,
        &mut [0.0; 25],
        &mut [0; 1],
    )
    .unwrap();
    assert!((f64::from(z[0]) - libm::exp(-1.0)).abs() < 5e-3);
    assert_eq!(
        bdf(
            |_, _, _| (),
            |_, _, _| (),
            1.0,
            1.0,
            &mut [1.0],
            &Options::default(),
            &mut [0.0; 25],
            &mut [0; 1]
        )
        .unwrap()
        .steps,
        0
    );
}

#[test]
fn dense_output_is_accurate_inside_steps() {
    let o = opts(1e-9, 1e-12);
    let mut worst: f64 = 0.0;
    let mut y = [1.0];
    bdf_observe(
        |_, y, dy| dy[0] = -y[0],
        |_, _, j| j[0] = -1.0,
        &mut |t0, t1, order, d| {
            let mut out = [0.0];
            bdf_interp(-0.5, order, d, &mut out).unwrap();
            let tm = f64::midpoint(t0, t1);
            worst = worst.max((out[0] - libm::exp(-tm)).abs());
            bdf_interp(0.0, order, d, &mut out).unwrap();
            assert!((out[0] - d[0]).abs() < 1e-15);
        },
        (0.0, 5.0),
        &mut y,
        &o,
        &mut [0.0; 25],
        &mut [0; 1],
    )
    .unwrap();
    assert!(worst < 1e-6, "worst {worst}");
}

#[test]
fn invalid_inputs_name_the_argument() {
    let o = Options::<f64>::default();
    let run = |t0: f64, t1: f64, y: &mut [f64], o: &Options<f64>, w: usize, p: usize| {
        name(bdf(
            lin,
            lin_jac,
            t0,
            t1,
            y,
            o,
            &mut vec![0.0; w],
            &mut vec![0; p],
        ))
    };
    let w = bdf_work_len(2);
    assert_eq!(run(f64::NAN, 1.0, &mut [1.0, 1.0], &o, w, 2), "t0");
    assert_eq!(run(0.0, f64::INFINITY, &mut [1.0, 1.0], &o, w, 2), "t1");
    assert_eq!(run(0.0, 1.0, &mut [], &o, w, 2), "y");
    assert_eq!(run(0.0, 1.0, &mut [1.0, f64::NAN], &o, w, 2), "y");
    let mut bad = o;
    bad.rtol = -1.0;
    assert_eq!(run(0.0, 1.0, &mut [1.0, 1.0], &bad, w, 2), "rtol");
    assert_eq!(run(0.0, 1.0, &mut [1.0, 1.0], &o, w - 1, 2), "work");
    assert_eq!(run(0.0, 1.0, &mut [1.0, 1.0], &o, w, 1), "pivots");
    assert_eq!(
        name(bdf_fd(
            lin,
            0.0,
            1.0,
            &mut [1.0, 1.0],
            &o,
            &mut vec![0.0; w],
            &mut [0; 2]
        )),
        "work"
    );
}

#[test]
fn invalid_band_fixed_and_interp_inputs() {
    let o = Options::<f64>::default();
    let w = bdf_work_len(2);
    let diag = |kl: usize, ku: usize| {
        name(bdf_band(
            lin,
            lin_jac,
            (kl, ku),
            (0.0, 1.0),
            &mut [1.0, 1.0],
            &o,
            &mut vec![0.0; 200],
            &mut [0; 2],
        ))
    };
    assert_eq!(diag(2, 0), "kl");
    assert_eq!(diag(0, 2), "ku");
    let fixed = |order: usize, h: f64, hist: usize, t0: f64| {
        name(bdf_fixed(
            (order, 1),
            lin,
            lin_jac,
            (t0, h),
            &vec![0.0; hist],
            &mut [1.0, 1.0],
            &mut vec![0.0; w],
            &mut [0; 2],
        ))
    };
    assert_eq!(fixed(0, 0.1, 6, 0.0), "order");
    assert_eq!(fixed(6, 0.1, 14, 0.0), "order");
    assert_eq!(fixed(2, 0.0, 6, 0.0), "h");
    assert_eq!(fixed(2, f64::NAN, 6, 0.0), "h");
    assert_eq!(fixed(2, 0.1, 5, 0.0), "hist");
    assert_eq!(fixed(2, 0.1, 6, f64::NAN), "t0");
    let mut out = [0.0];
    assert_eq!(name(bdf_interp(f64::NAN, 1, &[1.0, 1.0], &mut out)), "s");
    assert_eq!(name(bdf_interp(0.0, 0, &[1.0, 1.0], &mut out)), "order");
    assert_eq!(name(bdf_interp(0.0, 6, &[1.0; 7], &mut out)), "order");
    assert_eq!(name(bdf_interp(0.0, 1, &[1.0, 1.0], &mut [])), "out");
    assert_eq!(name(bdf_interp(0.0, 2, &[1.0, 1.0], &mut out)), "d");
}

#[test]
fn step_limit_and_nonfinite_are_errors() {
    let mut o = opts(1e-10, 1e-12);
    o.max_steps = 3;
    let mut y = [1.0, 0.0, 0.0];
    let r = bdf(
        rob,
        rob_jac,
        0.0,
        40.0,
        &mut y,
        &o,
        &mut vec![0.0; bdf_work_len(3)],
        &mut [0; 3],
    );
    assert!(matches!(r, Err(Error::TooManySteps { .. })));
    let r = bdf(
        |_, _, dy| dy[0] = f64::NAN,
        |_, _, j| j[0] = 0.0,
        0.0,
        1.0,
        &mut [1.0],
        &Options::default(),
        &mut [0.0; 25],
        &mut [0; 1],
    );
    assert!(matches!(r, Err(Error::NonFiniteValue { .. })));
}
