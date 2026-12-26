//! Implicit equations F(t, y, y') = 0 of index 1: reference values (mpmath Radau IIA at 30 digits,
//! `tests/data/dae_reference.tab`), closed forms, a product y y', the result of `bdf` for a problem
//! without a constraint, repaired start values, an index-3 pendulum that gives an error, the error
//! that falls with the tolerance, and one invalid input for each limited argument.

use ricemath_ode::bdf::bdf_fd;
use ricemath_ode::dae::{
    dae, dae_band, dae_band_work_len, dae_consistent_start, dae_consistent_start_fd,
    dae_consistent_start_fd_work_len, dae_consistent_start_work_len, dae_differential, dae_fd,
    dae_fd_work_len, dae_observe, dae_work_len,
};
use ricemath_ode::{Error, Options};

const DATA: &str = include_str!("data/dae_reference.tab");

fn value(problem: &str, t: &str, index: usize) -> f64 {
    DATA.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|p| p[2] == problem && p[3] == t && p[4] == index.to_string())
        .map(|p| p[5].parse().unwrap())
        .unwrap()
}

fn opts(rtol: f64, atol: f64) -> Options<f64> {
    let mut o = Options::default();
    o.rtol = rtol;
    o.atol = atol;
    o
}

fn rob_res(_t: f64, y: &[f64], yp: &[f64], f: &mut [f64]) {
    f[0] = yp[0] + 0.04 * y[0] - 1e4 * y[1] * y[2];
    f[1] = yp[1] - 0.04 * y[0] + 1e4 * y[1] * y[2] + 3e7 * y[1] * y[1];
    f[2] = y[0] + y[1] + y[2] - 1.0;
}

fn rob_jac(_t: f64, y: &[f64], _yp: &[f64], c: f64, j: &mut [f64]) {
    j.copy_from_slice(&[
        0.04 + c,
        -1e4 * y[2],
        -1e4 * y[1],
        -0.04,
        1e4 * y[2] + 6e7 * y[1] + c,
        1e4 * y[1],
        1.0,
        1.0,
        1.0,
    ]);
}

fn rob_at(t1: f64, o: &Options<f64>) -> [f64; 3] {
    let mut y = [1.0, 0.0, 0.0];
    let mut yp = [-0.04, 0.04, 0.0];
    let mut work = vec![0.0; dae_work_len(3)];
    dae(
        rob_res,
        rob_jac,
        (0.0, t1),
        &mut y,
        &mut yp,
        o,
        &mut work,
        &mut [0; 3],
    )
    .unwrap();
    y
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs()
}

#[test]
fn robertson_agrees_with_the_reference() {
    for (text, t) in [("0.4", 0.4), ("40", 40.0), ("40000", 4e4)] {
        let y = rob_at(t, &opts(1e-8, 1e-12));
        for (k, v) in y.iter().enumerate() {
            let r = value("robertson", text, k);
            eprintln!(
                "robertson t = {text}, y{k}: relative error {:.2e}",
                rel(*v, r)
            );
            assert!(rel(*v, r) < 1e-5, "t = {text}, k = {k}: {v} against {r}");
        }
    }
}

#[test]
fn robertson_fd_and_observer_agree() {
    let o = opts(1e-8, 1e-12);
    let mut y = [1.0, 0.0, 0.0];
    let mut yp = [-0.04, 0.04, 0.0];
    let mut work = vec![0.0; dae_fd_work_len(3)];
    dae_fd(
        rob_res,
        (0.0, 40.0),
        (&mut y, &mut yp),
        &o,
        (&mut work, &mut [0; 3]),
    )
    .unwrap();
    assert!(rel(y[0], value("robertson", "40", 0)) < 1e-5);
    let mut steps = 0;
    let (mut y, mut yp) = ([1.0, 0.0, 0.0], [-0.04, 0.04, 0.0]);
    let mut work = vec![0.0; dae_work_len(3)];
    dae_observe(
        rob_res,
        rob_jac,
        &mut |_, _, _, _| steps += 1,
        (0.0, 40.0),
        (&mut y, &mut yp),
        &o,
        (&mut work, &mut [0; 3]),
    )
    .unwrap();
    assert!(steps > 10 && rel(y[0], value("robertson", "40", 0)) < 1e-5);
}

#[test]
fn robertson_algebraic_error_left_out_still_agrees() {
    let o = opts(1e-8, 1e-12);
    let (mut y, mut yp) = ([1.0, 0.0, 0.0], [-0.04, 0.04, 0.0]);
    let mut work = vec![0.0; dae_work_len(3)];
    dae_differential(
        rob_res,
        rob_jac,
        &[true, true, false],
        (0.0, 40.0),
        (&mut y, &mut yp),
        &o,
        (&mut work, &mut [0; 3]),
    )
    .unwrap();
    assert!(rel(y[0], value("robertson", "40", 0)) < 1e-4);
    let bad = dae_differential(
        rob_res,
        rob_jac,
        &[true],
        (0.0, 40.0),
        (&mut y, &mut yp),
        &o,
        (&mut work, &mut [0; 3]),
    );
    assert!(matches!(
        bad,
        Err(Error::InvalidInput {
            name: "differential",
            ..
        })
    ));
}

fn known_res(t: f64, y: &[f64], yp: &[f64], f: &mut [f64]) {
    f[0] = yp[0] + y[0] * y[1] - libm::exp(-t) * (libm::sin(t) - 1.0);
    f[1] = y[0] + y[1] - libm::exp(-t) - libm::sin(t);
}

#[test]
fn known_solution_exp_and_sin() {
    // y1 = exp(-t), y2 = sin t, so y1' = -exp(-t) and F1 = 0.
    let o = opts(1e-9, 1e-12);
    for text in ["0.5", "1", "2"] {
        let t: f64 = text.parse().unwrap();
        let (mut y, mut yp) = ([1.0, 0.0], [-1.0, 1.0]);
        let jac = |t: f64, y: &[f64], _: &[f64], c: f64, j: &mut [f64]| {
            let _ = t;
            j.copy_from_slice(&[y[1] + c, y[0], 1.0, 1.0]);
        };
        let mut work = vec![0.0; dae_work_len(2)];
        dae(
            known_res,
            jac,
            (0.0, t),
            &mut y,
            &mut yp,
            &o,
            &mut work,
            &mut [0; 2],
        )
        .unwrap();
        assert!(
            (y[0] - value("known", text, 0)).abs() < 1e-6,
            "y1 at {text}"
        );
        assert!(
            (y[1] - value("known", text, 1)).abs() < 1e-6,
            "y2 at {text}"
        );
    }
}

#[test]
fn product_of_y_and_its_derivative() {
    // F = y y' - t, y(0) = 1: y = sqrt(1 + t^2).
    let o = opts(1e-9, 1e-12);
    for text in ["1", "3"] {
        let t: f64 = text.parse().unwrap();
        let (mut y, mut yp) = ([1.0], [0.0]);
        let mut work = vec![0.0; dae_fd_work_len(1)];
        dae_fd(
            |t, y, yp, f| f[0] = y[0] * yp[0] - t,
            (0.0, t),
            (&mut y, &mut yp),
            &o,
            (&mut work, &mut [0; 1]),
        )
        .unwrap();
        assert!(rel(y[0], value("product", text, 0)) < 1e-6, "t = {text}");
    }
}

#[test]
fn no_constraint_gives_the_result_of_bdf() {
    // y' = -y + cos t written as F = y' + y - cos t.
    let o = opts(1e-8, 1e-10);
    let (mut y, mut yp) = ([1.0], [0.0]);
    let mut work = vec![0.0; dae_work_len(1)];
    dae(
        |t, y, yp, f| f[0] = yp[0] + y[0] - libm::cos(t),
        |_, _, _, c, j| j[0] = 1.0 + c,
        (0.0, 5.0),
        &mut y,
        &mut yp,
        &o,
        &mut work,
        &mut [0; 1],
    )
    .unwrap();
    let mut z = [1.0];
    let mut wb = vec![0.0; 100];
    bdf_fd(
        |t, y, dy| dy[0] = -y[0] + libm::cos(t),
        0.0,
        5.0,
        &mut z,
        &o,
        &mut wb,
        &mut [0; 1],
    )
    .unwrap();
    assert!((y[0] - z[0]).abs() < 1e-6, "{} against {}", y[0], z[0]);
    assert!((yp[0] + y[0] - libm::cos(5.0)).abs() < 1e-6);
}

#[test]
fn start_values_are_repaired() {
    // A wrong algebraic y3 and zero derivatives.
    let o = Options::default();
    let mut y = [1.0, 0.0, 0.5];
    let mut yp = [0.0, 0.0, 0.0];
    let mut work = vec![0.0; dae_consistent_start_work_len(3)];
    dae_consistent_start(
        rob_res,
        rob_jac,
        0.0,
        (&mut y, &mut yp),
        &[true, true, false],
        &o,
        (&mut work, &mut [0; 3]),
    )
    .unwrap();
    assert!((y[2] - value("start", "0", 2)).abs() < 1e-9);
    assert!((yp[0] - value("start", "0", 0)).abs() < 1e-9);
    assert!((yp[1] - value("start", "0", 1)).abs() < 1e-9);
    // dae refuses the wrong start and names the repair.
    let (mut y, mut yp) = ([1.0, 0.0, 0.5], [0.0; 3]);
    let mut w = vec![0.0; dae_work_len(3)];
    let r = dae(
        rob_res,
        rob_jac,
        (0.0, 1.0),
        &mut y,
        &mut yp,
        &o,
        &mut w,
        &mut [0; 3],
    );
    match r {
        Err(Error::InvalidInput { reason, .. }) => assert!(reason.contains("dae_consistent_start")),
        _ => panic!("expected an error"),
    }
    // The finite-difference form gives the same repair.
    let (mut y, mut yp) = ([1.0, 0.0, 0.5], [0.0; 3]);
    let mut w = vec![0.0; dae_consistent_start_fd_work_len(3)];
    dae_consistent_start_fd(
        rob_res,
        0.0,
        (&mut y, &mut yp),
        &[true, true, false],
        &o,
        (&mut w, &mut [0; 3]),
    )
    .unwrap();
    assert!((y[2] - value("start", "0", 2)).abs() < 1e-6);
}

#[test]
fn start_of_an_index_2_problem_says_index() {
    // F = (y1' - y2, y1 - sin-free constraint 0 = y2 - 1 differentiated away): the matrix of the
    // unknowns is singular when the algebraic equation does not contain the algebraic variable.
    let o = Options::default();
    let (mut y, mut yp) = ([1.0, 2.0], [0.0, 0.0]);
    let mut w = vec![0.0; dae_consistent_start_work_len(2)];
    let r = dae_consistent_start(
        |_, y, yp, f| {
            f[0] = yp[0] - y[1];
            f[1] = y[0] - 3.0;
        },
        |_, _, _, c, j| j.copy_from_slice(&[c, -1.0, 1.0, 0.0]),
        0.0,
        (&mut y, &mut yp),
        &[true, false],
        &o,
        (&mut w, &mut [0; 2]),
    );
    match r {
        Err(Error::InvalidInput { reason, .. }) => assert!(reason.contains("index above 1")),
        other => panic!("expected an index error, got {other:?}"),
    }
}

#[test]
fn pendulum_of_index_3_gives_an_error() {
    // x' = u, y' = v, u' = -l x, v' = -l y - 1, 0 = x^2 + y^2 - 1; the unknowns are x, y, u, v, l.
    let res = |_: f64, y: &[f64], yp: &[f64], f: &mut [f64]| {
        f[0] = yp[0] - y[2];
        f[1] = yp[1] - y[3];
        f[2] = yp[2] + y[4] * y[0];
        f[3] = yp[3] + y[4] * y[1] + 1.0;
        f[4] = y[0] * y[0] + y[1] * y[1] - 1.0;
    };
    let mut y = [1.0, 0.0, 0.0, 0.0, 0.0];
    let mut yp = [0.0, 0.0, 0.0, -1.0, 0.0];
    let mut work = vec![0.0; dae_fd_work_len(5)];
    let r = dae_fd(
        res,
        (0.0, 1.0),
        (&mut y, &mut yp),
        &opts(1e-6, 1e-8),
        (&mut work, &mut [0; 5]),
    );
    assert!(
        r.is_err(),
        "an index-3 problem must not give a result: {y:?}"
    );
}

#[test]
fn error_falls_with_the_tolerance() {
    let r = value("robertson", "40", 0);
    let errs: Vec<f64> = [1e-4, 1e-6, 1e-8]
        .iter()
        .map(|&t| rel(rob_at(40.0, &opts(t, t * 1e-4))[0], r))
        .collect();
    assert!(errs[0] > errs[1] && errs[1] > errs[2], "{errs:?}");
}

#[test]
fn banded_matches_dense() {
    let res = |_: f64, y: &[f64], yp: &[f64], f: &mut [f64]| {
        f[0] = yp[0] + y[0];
        f[1] = yp[1] + 2.0 * y[1] - y[0];
    };
    let o = opts(1e-8, 1e-10);
    let (mut y, mut yp) = ([1.0, 1.0], [-1.0, -1.0]);
    let mut work = vec![0.0; dae_band_work_len(2, 1, 0)];
    dae_band(
        res,
        |_, _, _, c, ab: &mut [f64]| {
            // kl = 1, ku = 0: column j holds rows j and j + 1 at offset (kl + ku + i - j) + j * (2 kl + ku + 1).
            ab.fill(0.0);
            ab[1] = 1.0 + c;
            ab[2] = -1.0;
            ab[4] = 2.0 + c;
        },
        (1, 0),
        (0.0, 1.0),
        (&mut y, &mut yp),
        &o,
        (&mut work, &mut [0; 2]),
    )
    .unwrap();
    let (mut z, mut zp) = ([1.0, 1.0], [-1.0, -1.0]);
    let mut w = vec![0.0; dae_fd_work_len(2)];
    dae_fd(
        res,
        (0.0, 1.0),
        (&mut z, &mut zp),
        &o,
        (&mut w, &mut [0; 2]),
    )
    .unwrap();
    assert!((y[1] - z[1]).abs() < 1e-6 && (y[0] - z[0]).abs() < 1e-6);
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
fn limits_and_invalid_inputs() {
    let run =
        |t: (f64, f64), y: &mut [f64], yp: &mut [f64], o: &Options<f64>, wl: usize, pl: usize| {
            let mut w = vec![0.0; wl];
            let mut p = vec![0; pl];
            dae(
                |_, y, yp, f| f[0] = yp[0] + y[0],
                |_, _, _, c, j| j[0] = 1.0 + c,
                t,
                y,
                yp,
                o,
                &mut w,
                &mut p,
            )
        };
    let o = Options::default();
    let wl = dae_work_len(1);
    assert_eq!(
        name(run((f64::NAN, 1.0), &mut [1.0], &mut [-1.0], &o, wl, 1)),
        "t0"
    );
    assert_eq!(
        name(run(
            (0.0, f64::INFINITY),
            &mut [1.0],
            &mut [-1.0],
            &o,
            wl,
            1
        )),
        "t1"
    );
    assert_eq!(name(run((0.0, 1.0), &mut [], &mut [], &o, wl, 1)), "y");
    assert_eq!(
        name(run((0.0, 1.0), &mut [1.0], &mut [-1.0, 0.0], &o, wl, 1)),
        "yp"
    );
    assert_eq!(
        name(run((0.0, 1.0), &mut [1.0], &mut [f64::NAN], &o, wl, 1)),
        "yp"
    );
    assert_eq!(
        name(run(
            (0.0, 1.0),
            &mut [1.0],
            &mut [-1.0],
            &opts(0.0, 0.0),
            wl,
            1
        )),
        "atol"
    );
    assert_eq!(
        name(run((0.0, 1.0), &mut [1.0], &mut [-1.0], &o, wl - 1, 1)),
        "work"
    );
    assert_eq!(
        name(run((0.0, 1.0), &mut [1.0], &mut [-1.0], &o, wl, 0)),
        "pivots"
    );
    // t1 = t0 returns at once and leaves the state.
    let mut y = [1.0];
    let s = run((2.0, 2.0), &mut y, &mut [-1.0], &o, wl, 1).unwrap();
    assert!(s.steps == 0 && (y[0] - 1.0).abs() < 1e-15);
    // t1 < t0 integrates backward: y = exp(-t) at t = -1 is e.
    let mut y = [1.0];
    run((0.0, -1.0), &mut y, &mut [-1.0], &opts(1e-9, 1e-12), wl, 1).unwrap();
    assert!((y[0] - core::f64::consts::E).abs() < 1e-5);
    // A NaN residual is an error and never a result.
    let mut w = vec![0.0; wl];
    let r = dae(
        |_, _, _, f| f[0] = f64::NAN,
        |_, _, _, _, _| (),
        (0.0, 1.0),
        &mut [1.0],
        &mut [0.0],
        &o,
        &mut w,
        &mut [0; 1],
    );
    assert!(matches!(r, Err(Error::NonFiniteValue { .. })));
}

#[test]
fn limits_of_band_and_start() {
    let o = Options::default();
    // band: kl and ku below n.
    let mut w = vec![0.0; 100];
    let r = dae_band(
        |_, _, _, _| (),
        |_, _, _, _, _| (),
        (1, 0),
        (0.0, 1.0),
        (&mut [1.0], &mut [0.0]),
        &o,
        (&mut w, &mut [0; 1]),
    );
    assert_eq!(name(r), "kl");
    // consistent start: short work, short differential.
    let mut y = [1.0];
    let mut yp = [0.0];
    let r = dae_consistent_start(
        |_, _, _, _| (),
        |_, _, _, _, _| (),
        0.0,
        (&mut y, &mut yp),
        &[true],
        &o,
        (&mut [0.0; 1], &mut [0; 1]),
    );
    assert_eq!(name(r), "work");
    let r = dae_consistent_start(
        |_, _, _, _| (),
        |_, _, _, _, _| (),
        0.0,
        (&mut y, &mut yp),
        &[],
        &o,
        (&mut [0.0; 8], &mut [0; 1]),
    );
    assert_eq!(name(r), "differential");
}

#[test]
fn work_lengths() {
    assert_eq!(dae_work_len(3), 81);
    assert_eq!(dae_fd_work_len(3), 93);
    assert_eq!(dae_band_work_len(4, 1, 1), 16 + 96);
    assert_eq!(dae_consistent_start_work_len(3), 36);
    assert_eq!(dae_work_len(usize::MAX), usize::MAX);
}

#[test]
fn f32_runs() {
    let (mut y, mut yp) = ([1.0_f32], [-1.0_f32]);
    let mut w = vec![0.0_f32; dae_work_len(1)];
    dae(
        |_, y, yp, f| f[0] = yp[0] + y[0],
        |_, _, _, c, j| j[0] = 1.0 + c,
        (0.0, 1.0),
        &mut y,
        &mut yp,
        &Options::default(),
        &mut w,
        &mut [0; 1],
    )
    .unwrap();
    assert!((y[0] - libm::expf(-1.0)).abs() < 1e-2);
}
