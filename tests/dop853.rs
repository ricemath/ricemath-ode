//! DOP853: reference values (mpmath, `tests/data/dop853.tsv`), measured orders 8 and 7, dense
//! output, events and one invalid input for each limited argument.

use ricemath_ode::dop853::{
    dop853_dense_eval, dop853_dense_prepare, dop853_error_norm, dop853_solve, dop853_solve_dense,
    dop853_solve_event, dop853_step, dop853_work_len,
};
use ricemath_ode::{Error, Options};

const DATA: &str = include_str!("data/dop853.tsv");

fn decay(_t: f64, y: &[f64], dy: &mut [f64]) {
    dy[0] = -y[0];
}

fn oscillator(_t: f64, y: &[f64], dy: &mut [f64]) {
    dy[0] = y[1];
    dy[1] = -y[0];
}

/// The reference rows `(problem, t, index, value)` of the generator.
fn rows() -> Vec<(String, f64, usize, f64)> {
    DATA.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            (
                p[2].to_string(),
                p[3].parse().unwrap(),
                p[4].parse().unwrap(),
                p[5].parse().unwrap(),
            )
        })
        .collect()
}

fn tight() -> Options<f64> {
    let mut o = Options::default();
    o.rtol = 1e-13;
    o.atol = 1e-15;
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

#[test]
fn solve_matches_mpmath_values() {
    let data = rows();
    assert_eq!(data.len(), 18);
    for (problem, t, index, value) in data {
        let mut y = if problem == "decay" {
            vec![1.0]
        } else {
            vec![1.0, 0.0]
        };
        let mut work = vec![0.0; dop853_work_len(y.len())];
        let f: fn(f64, &[f64], &mut [f64]) = if problem == "decay" {
            decay
        } else {
            oscillator
        };
        dop853_solve(f, 0.0, t, &mut y, &tight(), &mut work).unwrap();
        let got = y.get(index).copied().unwrap();
        assert!(
            (got - value).abs() < 1e-11,
            "{problem} t={t}: {got} vs {value}"
        );
    }
}

#[test]
fn dense_solve_matches_mpmath_values() {
    let data: Vec<_> = rows()
        .into_iter()
        .filter(|r| r.0 == "oscillator" && r.2 == 0)
        .collect();
    let t_out: Vec<f64> = core::iter::once(0.0)
        .chain(data.iter().map(|r| r.1))
        .collect();
    let mut y = [1.0, 0.0];
    let mut out = vec![0.0; 2 * t_out.len()];
    let mut work = vec![0.0; dop853_work_len(2)];
    let mut o = tight();
    o.rtol = 1e-12;
    dop853_solve_dense(oscillator, 0.0, &mut y, &t_out, &mut out, &o, &mut work).unwrap();
    assert_eq!(&out[..2], &[1.0, 0.0]);
    for (i, r) in data.iter().enumerate() {
        let got = out[2 * (i + 1)];
        assert!((got - r.3).abs() < 1e-9, "t={}: {got} vs {}", r.1, r.3);
    }
}

/// Global error of `steps` fixed steps on the oscillator to `t = 4`.
fn fixed_error(steps: u32) -> f64 {
    let h = 4.0 / f64::from(steps);
    let mut y = [1.0, 0.0];
    let (mut k, mut y_new) = ([0.0; 26], [0.0; 2]);
    let (mut e5, mut e3) = ([0.0; 2], [0.0; 2]);
    let mut f = oscillator;
    for i in 0..steps {
        oscillator(0.0, &y, &mut k[..2]);
        dop853_step(
            &mut f,
            f64::from(i) * h,
            h,
            &y,
            &mut k,
            &mut y_new,
            &mut e5,
            &mut e3,
        )
        .unwrap();
        y = y_new;
    }
    (y[0] - 4.0_f64.cos())
        .abs()
        .max((y[1] + 4.0_f64.sin()).abs())
}

#[test]
fn measured_step_order_is_eight() {
    let (e1, e2) = (fixed_error(8), fixed_error(16));
    let order = (e1 / e2).log2();
    assert!((7.5..8.8).contains(&order), "order {order}");
}

/// Largest error of the dense output on one step of size `h` of the decay problem.
fn dense_error(h: f64) -> f64 {
    let y = [1.0];
    let (mut k, mut y_new) = ([0.0; 16], [0.0]);
    let (mut e5, mut e3, mut rc) = ([0.0], [0.0], [0.0; 7]);
    let mut f = decay;
    k[0] = -1.0;
    dop853_step(&mut f, 0.0, h, &y, &mut k, &mut y_new, &mut e5, &mut e3).unwrap();
    dop853_dense_prepare(&mut f, 0.0, h, &y, &y_new, &mut k, &mut rc).unwrap();
    let mut worst: f64 = 0.0;
    for i in 1..20 {
        let t = h * f64::from(i) / 20.0;
        let mut out = [0.0];
        dop853_dense_eval(0.0, h, &y, &rc, t, &mut out);
        worst = worst.max((out[0] - (-t).exp()).abs());
    }
    worst
}

#[test]
fn measured_dense_order_is_seven() {
    // The local error of a dense output of order 7 is of order 8 in h.
    let (e1, e2) = (dense_error(1.0), dense_error(0.5));
    let order = (e1 / e2).log2();
    assert!((7.0..9.5).contains(&order), "order {order}");
    assert!(e2 < 1e-7);
}

#[test]
fn dense_output_ends_match_the_step() {
    let y = [1.0, 0.0];
    let (mut k, mut y_new) = ([0.0; 32], [0.0; 2]);
    let (mut e5, mut e3, mut rc) = ([0.0; 2], [0.0; 2], [0.0; 14]);
    let mut f = oscillator;
    oscillator(0.0, &y, &mut k[..2]);
    dop853_step(&mut f, 0.0, 0.3, &y, &mut k, &mut y_new, &mut e5, &mut e3).unwrap();
    dop853_dense_prepare(&mut f, 0.0, 0.3, &y, &y_new, &mut k, &mut rc).unwrap();
    let (mut a, mut b) = ([0.0; 2], [0.0; 2]);
    dop853_dense_eval(0.0, 0.3, &y, &rc, 0.0, &mut a);
    dop853_dense_eval(0.0, 0.3, &y, &rc, 0.3, &mut b);
    assert_eq!(a, y);
    for (u, v) in b.iter().zip(&y_new) {
        assert!((u - v).abs() < 1e-15);
    }
}

#[test]
fn error_norm_follows_the_combined_rule() {
    // One value: e5 = (a/sc)^2, e3 = (b/sc)^2, sc = atol + rtol * 1.
    let (a, b): (f64, f64) = (3e-9, 4e-9);
    let sc = 1e-6 + 1e-6;
    let (e5, e3) = ((a / sc) * (a / sc), (b / sc) * (b / sc));
    let want = e5 / ((e5 + 0.01 * e3) * 1.0).sqrt();
    let got = dop853_error_norm(&[a], &[b], &[1.0], &[0.5], 1e-6, 1e-6);
    assert!((got - want).abs() < 1e-15 * want);
    assert_eq!(
        dop853_error_norm(&[0.0], &[0.0], &[1.0], &[1.0], 1e-6, 1e-6),
        0.0
    );
    assert_eq!(
        dop853_error_norm::<f64>(&[], &[], &[], &[], 1e-6, 1e-6),
        0.0
    );
}

#[test]
fn backward_and_f32_runs() {
    let mut y = [libm::exp(-1.0)];
    let mut work = vec![0.0; dop853_work_len(1)];
    dop853_solve(decay, 1.0, 0.0, &mut y, &tight(), &mut work).unwrap();
    assert!((y[0] - 1.0).abs() < 1e-11);
    let mut z = [1.0_f32];
    let mut wf = vec![0.0_f32; dop853_work_len(1)];
    let o = Options::<f32>::default();
    let f = |_t: f32, y: &[f32], dy: &mut [f32]| dy[0] = -y[0];
    dop853_solve(f, 0.0, 1.0, &mut z, &o, &mut wf).unwrap();
    assert!((z[0] - (-1.0_f32).exp()).abs() < 1e-4);
    let mut same = [2.0];
    let stats = dop853_solve(decay, 1.0, 1.0, &mut same, &o64(), &mut work).unwrap();
    assert_eq!((stats.steps, same[0]), (0, 2.0));
}

fn o64() -> Options<f64> {
    Options::default()
}

#[test]
fn event_finds_the_zero_of_the_cosine() {
    let mut y = [1.0, 0.0];
    let mut work = vec![0.0; dop853_work_len(3)];
    let g = |_t: f64, y: &[f64]| y[0];
    let ev = dop853_solve_event(oscillator, g, 0.0, 3.0, &mut y, &tight(), &mut work).unwrap();
    assert!(ev.found);
    assert!((ev.t - core::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert!(y[0].abs() < 1e-9 && (y[1] + 1.0).abs() < 1e-9);
    let mut y = [1.0, 0.0];
    let ev = dop853_solve_event(oscillator, g, 0.0, 1.0, &mut y, &tight(), &mut work).unwrap();
    assert!(!ev.found && (ev.t - 1.0).abs() < 1e-15);
}

#[test]
fn invalid_inputs_name_the_argument() {
    let mut f = decay;
    let mut k = [0.0; 13];
    let (mut yn, mut e5, mut e3) = ([0.0], [0.0], [0.0]);
    let y = [1.0];
    let n = f64::NAN;
    assert_eq!(
        name(dop853_step(
            &mut f, n, 0.1, &y, &mut k, &mut yn, &mut e5, &mut e3
        )),
        "t"
    );
    assert_eq!(
        name(dop853_step(
            &mut f, 0.0, n, &y, &mut k, &mut yn, &mut e5, &mut e3
        )),
        "h"
    );
    assert_eq!(
        name(dop853_step(
            &mut f,
            0.0,
            0.1,
            &[],
            &mut k,
            &mut yn,
            &mut e5,
            &mut e3
        )),
        "y"
    );
    let short = &mut k[..12];
    assert_eq!(
        name(dop853_step(
            &mut f, 0.0, 0.1, &y, short, &mut yn, &mut e5, &mut e3
        )),
        "k"
    );
    assert_eq!(
        name(dop853_step(
            &mut f,
            0.0,
            0.1,
            &y,
            &mut k,
            &mut [],
            &mut e5,
            &mut e3
        )),
        "y_new"
    );
    assert_eq!(
        name(dop853_step(
            &mut f,
            0.0,
            0.1,
            &y,
            &mut k,
            &mut yn,
            &mut [],
            &mut e3
        )),
        "err5"
    );
    assert_eq!(
        name(dop853_step(
            &mut f,
            0.0,
            0.1,
            &y,
            &mut k,
            &mut yn,
            &mut e5,
            &mut []
        )),
        "err3"
    );
}

#[test]
fn invalid_dense_prepare_inputs_name_the_argument() {
    let mut f = decay;
    let (y, yn, n) = ([1.0], [0.9], f64::NAN);
    let (mut k16, mut rc) = ([0.0; 16], [0.0; 7]);
    let r = dop853_dense_prepare(&mut f, 0.0, 0.1, &y, &yn, &mut k16[..15], &mut rc);
    assert_eq!(name(r), "k");
    let r = dop853_dense_prepare(&mut f, 0.0, 0.1, &y, &yn, &mut k16, &mut rc[..6]);
    assert_eq!(name(r), "rc");
    let r = dop853_dense_prepare(&mut f, 0.0, n, &y, &yn, &mut k16, &mut rc);
    assert_eq!(name(r), "h");
}

#[test]
fn invalid_solve_inputs_name_the_argument() {
    let n = f64::NAN;
    let mut work = vec![0.0; dop853_work_len(1)];
    let mut y = [1.0];
    let o = o64();
    assert_eq!(
        name(dop853_solve(decay, n, 1.0, &mut y, &o, &mut work)),
        "t0"
    );
    assert_eq!(
        name(dop853_solve(
            decay,
            0.0,
            f64::INFINITY,
            &mut y,
            &o,
            &mut work
        )),
        "t1"
    );
    assert_eq!(
        name(dop853_solve(decay, 0.0, 1.0, &mut [], &o, &mut work)),
        "y"
    );
    assert_eq!(
        name(dop853_solve(decay, 0.0, 1.0, &mut [n], &o, &mut work)),
        "y"
    );
    let r = dop853_solve(decay, 0.0, 1.0, &mut y, &o, &mut work[..25]);
    assert_eq!(name(r), "work");
    let mut bad = o;
    bad.rtol = -1.0;
    assert_eq!(
        name(dop853_solve(decay, 0.0, 1.0, &mut y, &bad, &mut work)),
        "rtol"
    );
    bad = o;
    bad.max_step = 0.0;
    assert_eq!(
        name(dop853_solve(decay, 0.0, 1.0, &mut y, &bad, &mut work)),
        "max_step"
    );
}

#[test]
fn invalid_dense_and_event_inputs_name_the_argument() {
    let n = f64::NAN;
    let mut work = vec![0.0; dop853_work_len(1)];
    let mut y = [1.0];
    let o = o64();
    let mut out = [0.0; 2];
    let r = dop853_solve_dense(decay, 0.0, &mut y, &[], &mut out, &o, &mut work);
    assert_eq!(name(r), "t_out");
    let r = dop853_solve_dense(decay, 0.0, &mut y, &[1.0, 0.5], &mut out, &o, &mut work);
    assert_eq!(name(r), "t_out");
    let r = dop853_solve_dense(
        decay,
        0.0,
        &mut y,
        &[0.5, 1.0],
        &mut out[..1],
        &o,
        &mut work,
    );
    assert_eq!(name(r), "y_out");
    let r = dop853_solve_dense(decay, n, &mut y, &[0.5], &mut out, &o, &mut work);
    assert_eq!(name(r), "t0");

    let g = |_t: f64, y: &[f64]| y[0] - 0.5;
    let r = dop853_solve_event(decay, g, 0.0, 1.0, &mut y, &o, &mut work);
    assert_eq!(name(r), "work");
}

#[test]
fn step_limit_is_reported() {
    let mut y = [1.0, 0.0];
    let mut work = vec![0.0; dop853_work_len(2)];
    let mut o = tight();
    o.max_steps = 2;
    let r = dop853_solve(oscillator, 0.0, 50.0, &mut y, &o, &mut work);
    assert!(matches!(r, Err(Error::TooManySteps { .. })));
}
