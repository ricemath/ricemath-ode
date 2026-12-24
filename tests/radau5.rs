//! Radau IIA of order 5: reference values (mpmath and scipy, `tests/data/radau5.tsv`), the derived
//! coefficients, the measured order 5, stiff problems, an index 1 problem, Newton failure as an
//! outcome and one invalid input for each limited argument.

use ricemath_ode::radau5::{
    radau5, radau5_fd, radau5_fd_work_len, radau5_interp, radau5_mass, radau5_mass_fd,
    radau5_observe, radau5_tableau, radau5_work_len,
};
use ricemath_ode::{Error, Options};

const DATA: &str = include_str!("data/radau5.tsv");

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

/// The row number stored as the time column of the coefficient rows.
fn row(t: f64) -> usize {
    [0.0, 1.0, 2.0]
        .iter()
        .position(|v| (*v - t).abs() < 0.5)
        .unwrap()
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

fn stiff(_t: f64, y: &[f64], dy: &mut [f64]) {
    dy[0] = -1000.0 * y[0] + y[1];
    dy[1] = y[0] - 2.0 * y[1];
}

fn stiff_jac(_t: f64, _y: &[f64], j: &mut [f64]) {
    j.copy_from_slice(&[-1000.0, 1.0, 1.0, -2.0]);
}

fn robertson(_t: f64, y: &[f64], dy: &mut [f64]) {
    let (r1, r2, r3) = (0.04 * y[0], 1e4 * y[1] * y[2], 3e7 * y[1] * y[1]);
    dy[0] = -r1 + r2;
    dy[1] = r1 - r2 - r3;
    dy[2] = r3;
}

fn robertson_jac(_t: f64, y: &[f64], j: &mut [f64]) {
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

fn vdp(_t: f64, y: &[f64], dy: &mut [f64]) {
    dy[0] = y[1];
    dy[1] = 1000.0 * (1.0 - y[0] * y[0]) * y[1] - y[0];
}

fn vdp_jac(_t: f64, y: &[f64], j: &mut [f64]) {
    j.copy_from_slice(&[
        0.0,
        1.0,
        -2000.0 * y[0] * y[1] - 1.0,
        1000.0 * (1.0 - y[0] * y[0]),
    ]);
}

fn close(got: f64, want: f64, rel: f64, abs: f64) {
    assert!(
        (got - want).abs() <= rel * want.abs() + abs,
        "{got} vs {want}"
    );
}

#[test]
fn coefficients_match_the_radau_polynomial_values() {
    let (c, a) = radau5_tableau::<f64>();
    let nodes = rows("node");
    assert_eq!(nodes.len(), 3);
    for (t, _, v) in nodes {
        close(c[row(t)], v, 1e-15, 0.0);
    }
    let m = rows("matrix");
    assert_eq!(m.len(), 9);
    for (k, (t, j, v)) in m.iter().enumerate() {
        let i = row(*t);
        assert_eq!(k, 3 * i + j);
        close(a[i][*j], *v, 1e-14, 1e-16);
    }
}

#[test]
fn stiff_linear_matches_matrix_exponential() {
    for (t, index, value) in rows("stiff_linear") {
        let mut y = vec![1.0, 1.0];
        let mut work = vec![0.0; radau5_work_len(2)];
        radau5(
            stiff,
            stiff_jac,
            0.0,
            t,
            &mut y,
            &opts(1e-10, 1e-13),
            &mut work,
            &mut [0; 6],
        )
        .unwrap();
        close(y[index], value, 1e-7, 1e-9);
        let mut y = vec![1.0, 1.0];
        let mut work = vec![0.0; radau5_fd_work_len(2)];
        radau5_fd(
            stiff,
            0.0,
            t,
            &mut y,
            &opts(1e-10, 1e-13),
            &mut work,
            &mut [0; 6],
        )
        .unwrap();
        close(y[index], value, 1e-6, 1e-8);
    }
}

#[test]
fn robertson_matches_mpmath_and_scipy() {
    for (t, index, value) in rows("robertson") {
        let mut y = vec![1.0, 0.0, 0.0];
        let mut work = vec![0.0; radau5_work_len(3)];
        radau5(
            robertson,
            robertson_jac,
            0.0,
            t,
            &mut y,
            &opts(1e-10, 1e-14),
            &mut work,
            &mut [0; 9],
        )
        .unwrap();
        close(y[index], value, 1e-6, 1e-12);
    }
    for (t, index, value) in rows("robertson_x") {
        let mut y = vec![1.0, 0.0, 0.0];
        let mut work = vec![0.0; radau5_work_len(3)];
        let stats = radau5(
            robertson,
            robertson_jac,
            0.0,
            t,
            &mut y,
            &opts(1e-9, 1e-13),
            &mut work,
            &mut [0; 9],
        )
        .unwrap();
        assert!(stats.steps < 2000);
        close(y[index], value, 1e-5, 1e-11);
        assert!((y[0] + y[1] + y[2] - 1.0).abs() < 1e-8);
    }
}

#[test]
fn van_der_pol_1000_matches_scipy() {
    for (t, index, value) in rows("vdp1000_x") {
        let mut y = vec![2.0, 0.0];
        let mut work = vec![0.0; radau5_work_len(2)];
        let stats = radau5(
            vdp,
            vdp_jac,
            0.0,
            t,
            &mut y,
            &opts(1e-9, 1e-11),
            &mut work,
            &mut [0; 6],
        )
        .unwrap();
        assert!(stats.jacobians <= stats.steps);
        close(y[index], value, 1e-4, 1e-6);
    }
}

#[test]
fn index_one_problem_is_solved() {
    let f = |_t: f64, y: &[f64], dy: &mut [f64]| {
        dy[0] = -y[0] + y[1];
        dy[1] = y[0] + 2.0 * y[1];
    };
    let jac = |_t: f64, _y: &[f64], j: &mut [f64]| j.copy_from_slice(&[-1.0, 1.0, 1.0, 2.0]);
    let mass = [1.0, 0.0, 0.0, 0.0];
    for (t, index, value) in rows("index1") {
        let mut y = vec![1.0, -0.5];
        let mut work = vec![0.0; radau5_fd_work_len(2)];
        radau5_mass(
            f,
            jac,
            &mass,
            (0.0, t),
            &mut y,
            &opts(1e-10, 1e-12),
            &mut work,
            &mut [0; 6],
        )
        .unwrap();
        close(y[index], value, 1e-7, 1e-9);
        let mut y = vec![1.0, -0.5];
        radau5_mass_fd(
            f,
            &mass,
            (0.0, t),
            &mut y,
            &opts(1e-10, 1e-12),
            &mut work,
            &mut [0; 6],
        )
        .unwrap();
        close(y[index], value, 1e-6, 1e-8);
    }
}

#[test]
fn measured_order_is_five() {
    let f = |_t: f64, y: &[f64], dy: &mut [f64]| {
        dy[0] = -y[0] + y[1];
        dy[1] = y[0] - 3.0 * y[1];
    };
    let jac = |_t: f64, _y: &[f64], j: &mut [f64]| j.copy_from_slice(&[-1.0, 1.0, 1.0, -3.0]);
    let exact = rows("order_linear");
    let mut errs = Vec::new();
    for steps in [4_u32, 8, 16] {
        let h = 1.0 / f64::from(steps);
        let mut o = opts(1e6, 1e6);
        o.first_step = h;
        o.max_step = h;
        let mut y = vec![1.0, 0.0];
        let mut work = vec![0.0; radau5_work_len(2)];
        let stats = radau5(f, jac, 0.0, 1.0, &mut y, &o, &mut work, &mut [0; 6]).unwrap();
        assert_eq!(stats.accepted, steps);
        let e = exact
            .iter()
            .map(|(_, i, v)| (y[*i] - v).abs())
            .fold(0.0, f64::max);
        errs.push(e);
    }
    for pair in errs.windows(2) {
        let order = (pair[0] / pair[1]).log2();
        assert!((4.7..5.6).contains(&order), "order {order} from {errs:?}");
    }
}

#[test]
fn dense_output_follows_the_solution() {
    let mut y = [1.0_f64];
    let mut worst = 0.0_f64;
    let mut obs = |t0: f64, t1: f64, y0: &[f64], z: &[f64]| {
        for k in 0..=4 {
            let theta = f64::from(k) / 4.0;
            let mut out = [0.0];
            radau5_interp(theta, y0, z, &mut out).unwrap();
            let t = t0 + theta * (t1 - t0);
            worst = worst.max((out[0] - (-t).exp()).abs());
        }
    };
    radau5_observe(
        |_, y, dy| dy[0] = -y[0],
        |_, _, j| j[0] = -1.0,
        &mut obs,
        (0.0, 2.0),
        &mut y,
        &opts(1e-8, 1e-10),
        &mut [0.0; 22],
        &mut [0; 3],
    )
    .unwrap();
    assert!(worst < 1e-6, "{worst}");
}

#[test]
fn newton_failure_is_an_outcome_not_a_loop() {
    // A zero Jacobian for a stiff problem: Newton diverges at large steps, the step is halved.
    let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -1000.0 * y[0];
    let zero = |_t: f64, _y: &[f64], j: &mut [f64]| j[0] = 0.0;
    let mut o = opts(1e-6, 1e-9);
    o.first_step = 1.0;
    let mut y = [1.0_f64];
    let stats = radau5(f, zero, 0.0, 1.0, &mut y, &o, &mut [0.0; 22], &mut [0; 3]).unwrap();
    assert!(stats.rejected > 0);
    assert!(y[0].abs() < 1e-3);
    let mut y = [1.0_f64];
    o.max_steps = 2;
    let r = radau5(f, zero, 0.0, 1.0, &mut y, &o, &mut [0.0; 22], &mut [0; 3]);
    assert!(matches!(r, Err(Error::TooManySteps { .. })), "{r:?}");
}

#[test]
fn f32_runs() {
    let mut y = [1.0_f32];
    let mut o = Options::<f32>::default();
    o.rtol = 1e-4;
    o.atol = 1e-6;
    radau5(
        |_, y, dy| dy[0] = -y[0],
        |_, _, j| j[0] = -1.0,
        0.0,
        1.0,
        &mut y,
        &o,
        &mut [0.0; 22],
        &mut [0; 3],
    )
    .unwrap();
    assert!((y[0] - (-1.0_f32).exp()).abs() < 1e-3);
}

#[test]
fn invalid_inputs_are_named() {
    let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let jac = |_t: f64, _y: &[f64], j: &mut [f64]| j[0] = -1.0;
    let o = Options::<f64>::default();
    let run = |t0: f64, t1: f64, y: &mut [f64], o: &Options<f64>, w: usize, p: usize| {
        name(radau5(
            f,
            jac,
            t0,
            t1,
            y,
            o,
            &mut vec![0.0; w],
            &mut vec![0; p],
        ))
    };
    assert_eq!(run(f64::NAN, 1.0, &mut [1.0], &o, 22, 3), "t0");
    assert_eq!(run(0.0, f64::INFINITY, &mut [1.0], &o, 22, 3), "t1");
    assert_eq!(run(0.0, 1.0, &mut [], &o, 22, 3), "y");
    assert_eq!(run(0.0, 1.0, &mut [f64::NAN], &o, 22, 3), "y");
    let mut bad = o;
    bad.rtol = -1.0;
    assert_eq!(run(0.0, 1.0, &mut [1.0], &bad, 22, 3), "rtol");
    assert_eq!(run(0.0, 1.0, &mut [1.0], &o, 21, 3), "work");
    assert_eq!(run(0.0, 1.0, &mut [1.0], &o, 22, 2), "pivots");
    let mass = |m: &[f64], y: &mut [f64]| {
        name(radau5_mass(
            f,
            jac,
            m,
            (0.0, 1.0),
            y,
            &o,
            &mut [0.0; 22],
            &mut [0; 3],
        ))
    };
    assert_eq!(mass(&[], &mut [1.0]), "mass");
    assert_eq!(mass(&[f64::NAN], &mut [1.0]), "mass");
    assert_eq!(
        name(radau5_fd(
            f,
            0.0,
            1.0,
            &mut [1.0],
            &o,
            &mut [0.0; 24],
            &mut [0; 3]
        )),
        "work"
    );
    assert_eq!(
        name(radau5_interp(f64::NAN, &[1.0], &[0.0; 3], &mut [0.0])),
        "theta"
    );
    assert_eq!(name(radau5_interp(0.5, &[1.0], &[0.0; 2], &mut [0.0])), "z");
    assert_eq!(name(radau5_interp(0.5, &[1.0], &[0.0; 3], &mut [])), "out");
}
