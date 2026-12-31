//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_ode::*;
use ricemath_ode::{bdf, dae, dop853, radau5, rosenbrock23};
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

/// A 3 by 3 matrix that needs a pivot swap, factored; returns the factors and the pivots.
fn factored() -> (Vec<f64>, Vec<usize>) {
    let mut a = vec![0.7, 2.3, -1.1, 3.1, -0.9, 0.4, 1.3, 0.55, 2.9];
    let mut p = vec![0; 3];
    lu_factor(&mut a, 3, &mut p).unwrap();
    (a, p)
}

fn factored_f32() -> (Vec<f32>, Vec<usize>) {
    let mut a = vec![0.7f32, 2.3, -1.1, 3.1, -0.9, 0.4, 1.3, 0.55, 2.9];
    let mut p = vec![0; 3];
    lu_factor(&mut a, 3, &mut p).unwrap();
    (a, p)
}

/// A band matrix (n = 4, kl = 1, ku = 1) in the storage of the library, factored.
fn band() -> (Vec<f64>, Vec<usize>) {
    let mut ab = vec![0.0; band_len(4, 1, 1)];
    for (i, v) in ab.iter_mut().enumerate() {
        let i = f64::from(u32::try_from(i).unwrap());
        *v = 1.7 + 0.37 * i - 0.011 * (i * i);
    }
    let mut p = vec![0; 4];
    band_lu_factor(&mut ab, 4, 1, 1, &mut p).unwrap();
    (ab, p)
}

fn decay(_t: f64, y: &[f64], dy: &mut [f64]) {
    dy[0] = -1.3 * y[0] + 0.21 * y[1];
    dy[1] = 0.77 * y[0] - 2.9 * y[1];
}

fn decay_f32(_t: f32, y: &[f32], dy: &mut [f32]) {
    dy[0] = -1.3 * y[0] + 0.21 * y[1];
    dy[1] = 0.77 * y[0] - 2.9 * y[1];
}

fn run_solve<const S: usize>(tableau: &Tableau<S>) -> (Result<Stats, Error<f64>>, Vec<f64>) {
    let mut y = vec![1.3, -0.45];
    let mut work = vec![0.0; work_len(S, 2)];
    let r = solve(
        tableau,
        decay,
        0.1,
        2.7,
        &mut y,
        &Options::default(),
        &mut work,
    );
    (r, y)
}

fn run_fixed<const S: usize>(tableau: &Tableau<S>) -> (Result<Stats, Error<f64>>, Vec<f64>) {
    let mut y = vec![1.3, -0.45];
    let mut work = vec![0.0; work_len(S, 2)];
    let r = solve_fixed(tableau, decay, 0.1, 2.7, 17, &mut y, &mut work);
    (r, y)
}

fn one_step<const S: usize>(tableau: &Tableau<S>) -> (Result<(), Error<f64>>, Vec<f64>) {
    let (y, mut k) = ([1.3, -0.45], vec![0.0; S * 2]);
    let (mut y_new, mut err) = ([0.0; 2], [0.0; 2]);
    let r = step(
        tableau, &mut decay, 0.1, 0.173, &y, &mut k, &mut y_new, &mut err,
    );
    (r, [y_new, err].concat())
}

fn start_step(q: u32) -> Result<f64, Error<f64>> {
    let (y, mut f0) = ([1.3, -0.45], [0.0; 2]);
    decay(0.1, &y, &mut f0);
    initial_step(
        &mut decay,
        0.1,
        2.7,
        &y,
        &f0,
        q,
        &Options::default(),
        &mut [0.0; 4],
    )
}

fn accepted() -> Accepted<'static, f64> {
    Accepted {
        t0: 0.3,
        t1: 0.91,
        y0: &[1.37, -2.2],
        y1: &[0.83, -1.61],
        f0: &[-1.05, 0.93],
        f1: &[-0.71, 0.59],
    }
}

fn jac(_t: f64, _y: &[f64], j: &mut [f64]) {
    j.copy_from_slice(&[-1.3, 0.21, 0.77, -2.9]);
}

/// The same matrix in the band layout (kl = ku = 1): `A[i][j]` is at `(2 + i - j) + 4 j`.
fn jac_band(_t: f64, _y: &[f64], j: &mut [f64]) {
    j.fill(0.0);
    for (i, c, v) in [(0, 0, -1.3), (0, 1, 0.21), (1, 0, 0.77), (1, 1, -2.9)] {
        j[(2 + i - c) + 4 * c] = v;
    }
}

fn jac_t(_t: f64, _y: &[f64], j: &mut [f64], jt: &mut [f64]) {
    jac(0.0, &[], j);
    jt.fill(0.0);
}

/// The solver result and the final state of a stiff solver run on the decay problem.
type Run = (Result<Stats, Error<f64>>, Vec<f64>);

fn stiff(
    len: usize,
    call: impl FnOnce(&mut [f64], &mut [f64], &mut [usize]) -> Result<Stats, Error<f64>>,
) -> Run {
    let (mut y, mut work) = (vec![1.3, -0.45], vec![0.0; len]);
    (call(&mut y, &mut work, &mut [0; 6]), y)
}

fn options() -> Options<f64> {
    let mut o = Options::default();
    (o.rtol, o.atol) = (1e-6, 1e-9);
    o
}

fn residual(_t: f64, y: &[f64], yp: &[f64], res: &mut [f64]) {
    res[0] = yp[0] + 1.3 * y[0];
    res[1] = y[1] - 0.5 * y[0];
}

fn dae_jac(_t: f64, _y: &[f64], _yp: &[f64], cj: f64, j: &mut [f64]) {
    j.copy_from_slice(&[1.3 + cj, 0.0, -0.5, 1.0]);
}

/// The same matrix as `dae_jac` in the band layout (kl = ku = 1).
fn dae_jac_band(_t: f64, _y: &[f64], _yp: &[f64], cj: f64, j: &mut [f64]) {
    j.fill(0.0);
    for (i, c, v) in [(0, 0, 1.3 + cj), (1, 0, -0.5), (1, 1, 1.0)] {
        j[(2 + i - c) + 4 * c] = v;
    }
}

fn dae_run(
    len: usize,
    call: impl FnOnce(&mut [f64], &mut [f64], &mut [f64], &mut [usize]) -> Result<Stats, Error<f64>>,
) -> (Result<Stats, Error<f64>>, Vec<f64>, Vec<f64>) {
    let (mut y, mut yp, mut work) = (vec![1.3, 0.65], vec![-1.69, -0.845], vec![0.0; len]);
    (call(&mut y, &mut yp, &mut work, &mut [0; 2]), y, yp)
}

fn event_run<const S: usize>(
    tableau: &Tableau<S>,
    direction: i8,
) -> (Result<Event<f64>, Error<f64>>, Vec<f64>) {
    let mut y = vec![1.3, -0.45];
    let mut work = vec![0.0; work_len(S, 2) + 16];
    let o = options();
    let r = solve_event_dir(
        tableau,
        decay,
        |_t, y: &[f64]| y[0] - 0.8,
        0.1,
        2.7,
        &mut y,
        &EventOptions::new(&o).with_direction(direction),
        &mut work,
    );
    (r, y)
}

// The names of the C header that have no plain Rust function; the C tests check them:
// not here: default_options: the C form of `Options::default`, pinned above
// not here: validate_options: the C form of `Options::validate`, pinned above
// not here: error_kind: reads the variant of an `Error`; a C accessor with no Rust function
// not here: error_kind_name: gives a text for an `Error` variant; a C accessor with no Rust function
// not here: method_stages: the C form of `Tableau::stages`, pinned above
// not here: version: gives a text that changes with each release, so it is no pin
// not here: batch_kernel: gives a text that names the kernel of the processor, so it is no pin on all computers

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        error_norm(&[1.3e-4, -2.7e-5], &[1.37, -2.2], &[0.83, -1.61], 1e-6, 1e-3);
        error_norm(&[1.3e-4f32, -2.7e-5], &[1.37, -2.2], &[0.83, -1.61], 1e-6, 1e-3);
        work_len(7, 13);
        band_len(11, 2, 3);
        with(&[0.0; 2], |out| hermite(&accepted(), 0.4137, out));
        with(&[0.0; 2], |out| hermite(&accepted(), 1.23, out));
        factored();
        factored_f32();
        with(&[1.1, -0.37, 2.9], |b| { let (a, p) = factored(); lu_solve(&a, 3, &p, b) });
        with(&[1.1, -0.37, 2.9], |b| { let (a, p) = factored(); lu_solve_transpose(&a, 3, &p, b) });
        { let (a, p) = factored(); lu_det(&a, 3, &p) };
        matrix_norm1(&[0.7, 2.3, -1.1, 3.1, -0.9, 0.4, 1.3, 0.55, 2.9], 3);
        { let (a, p) = factored(); with(&[0.0; 6], |w| lu_rcond1(&a, 3, &p, 6.3, w)) };
        band();
        with(&[1.1, -0.37, 2.9, 0.6], |b| { let (a, p) = band(); band_lu_solve(&a, 4, 1, 1, &p, b) });
        { let (a, p) = band(); band_lu_det(&a, 4, 1, 1, &p) };
        start_step(2);
        start_step(5);
        richardson_work_len(7, 13);
        bdf::bdf_work_len(13);
        bdf::bdf_fd_work_len(13);
        bdf::bdf_band_work_len(13, 2, 3);
        radau5::radau5_work_len(13);
        radau5::radau5_fd_work_len(13);
        rosenbrock23_work_len(13);
        rosenbrock23_fd_work_len(13);
        dae::dae_work_len(13);
        dae::dae_fd_work_len(13);
        dae::dae_band_work_len(13, 2, 3);
        dae::dae_consistent_start_work_len(13);
        dae::dae_consistent_start_fd_work_len(13);
        dop853::dop853_work_len(13);
        radau5::radau5_tableau::<f64>();
        with(&[0.0; 2], |out| radau5::radau5_interp(0.37, &[1.3, -0.45], &[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9], out));
        with(&[0.0; 2], |out| bdf::bdf_interp(0.37, 2, &[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9], out));
        stiff(bdf::bdf_work_len(2), |y, w, p| bdf::bdf(decay, jac, 0.1, 2.7, y, &options(), w, p));
        stiff(bdf::bdf_fd_work_len(2), |y, w, p| bdf::bdf_fd(decay, 0.1, 2.7, y, &options(), w, p));
        stiff(bdf::bdf_band_work_len(2, 1, 1), |y, w, p| bdf::bdf_band(decay, jac_band, (1, 1), (0.1, 2.7), y, &options(), w, p));
        stiff(bdf::bdf_work_len(2), |y, w, p| bdf::bdf_observe(decay, jac, &mut |_, _, _, _| {}, (0.1, 2.7), y, &options(), w, p));
        stiff(radau5::radau5_work_len(2), |y, w, p| radau5::radau5(decay, jac, 0.1, 2.7, y, &options(), w, p));
        stiff(radau5::radau5_fd_work_len(2), |y, w, p| radau5::radau5_fd(decay, 0.1, 2.7, y, &options(), w, p));
        stiff(radau5::radau5_work_len(2), |y, w, p| radau5::radau5_observe(decay, jac, &mut |_, _, _, _| {}, (0.1, 2.7), y, &options(), w, p));
        stiff(radau5::radau5_work_len(2), |y, w, p| radau5::radau5_mass(decay, jac, &[1.0, 0.0, 0.0, 1.0], (0.1, 2.7), y, &options(), w, p));
        stiff(radau5::radau5_fd_work_len(2), |y, w, p| radau5::radau5_mass_fd(decay, &[1.0, 0.0, 0.0, 1.0], (0.1, 2.7), y, &options(), w, p));
        stiff(rosenbrock23_work_len(2), |y, w, p| rosenbrock23(decay, jac_t, 0.1, 2.7, y, &options(), w, p));
        stiff(rosenbrock23_fd_work_len(2), |y, w, p| rosenbrock23_fd(decay, 0.1, 2.7, y, &options(), w, p));
        { let mut out = [0.0; 4]; let r = rosenbrock23_step(&mut decay, &mut jac_t, 0.1, 0.05, &[1.3, -0.45], &mut out, &mut [0.0; 22], &mut [0; 2]); (r, out) };
        { let (mut jy, mut jt) = ([0.0; 4], [0.0; 2]); let r = fd_jacobian(&mut decay, 0.1, &[1.3, -0.45], &[-1.7, 0.5], &mut jy, &mut jt, &mut [0.0; 6]); (r, jy, jt) };
        dae_run(dae::dae_work_len(2), |y, yp, w, p| dae::dae(residual, dae_jac, (0.0, 1.5), y, yp, &options(), w, p));
        dae_run(dae::dae_fd_work_len(2), |y, yp, w, p| dae::dae_fd(residual, (0.0, 1.5), (y, yp), &options(), (w, p)));
        dae_run(dae::dae_work_len(2), |y, yp, w, p| dae::dae_observe(residual, dae_jac, &mut |_, _, _, _| {}, (0.0, 1.5), (y, yp), &options(), (w, p)));
        dae_run(dae::dae_work_len(2), |y, yp, w, p| dae::dae_differential(residual, dae_jac, &[true, false], (0.0, 1.5), (y, yp), &options(), (w, p)));
        dae_run(dae::dae_consistent_start_work_len(2), |y, yp, w, p| dae::dae_consistent_start(residual, dae_jac, 0.0, (y, yp), &[true, false], &options(), (w, p)));
        dae_run(dae::dae_consistent_start_fd_work_len(2), |y, yp, w, p| dae::dae_consistent_start_fd(residual, 0.0, (y, yp), &[true, false], &options(), (w, p)));
        event_run(&DOPRI5, 0);
        event_run(&BS23, -1);
        { let mut y = vec![1.3, -0.45]; let mut w = vec![0.0; work_len(7, 2) + 16]; let r = solve_event(&DOPRI5, decay, |_t, y: &[f64]| y[0] - 0.8, 0.1, 2.7, &mut y, &options(), &mut w); (r, y) };
        { let mut y = vec![1.3, -0.45]; let mut w = vec![0.0; work_len(7, 2)]; let mut seen = 0; let r = solve_with(&DOPRI5, decay, 0.1, 2.7, &mut y, &options(), &mut w, |_: &Accepted<'_, f64>| { seen += 1; true }); (r, y, seen) };
        { let (mut y, mut yo) = (vec![1.3, -0.45], vec![0.0; 6]); let mut w = vec![0.0; work_len(7, 2) + 14]; let r = solve_dense(&DOPRI5, decay, 0.1, &mut y, &[0.5, 1.0, 2.0], &mut yo, &options(), &mut w); (r, y, yo) };
        { let (mut y, mut integral) = (vec![1.3, -0.45], vec![0.0; 2]); let mut w = vec![0.0; work_len(7, 2) + 14]; let r = solve_integral(&DOPRI5, decay, 0.1, 2.7, &mut y, &mut integral, &options(), &mut w); (r, y, integral) };
        { let (mut y, mut err) = (vec![1.3, -0.45], vec![0.0; 2]); let mut w = vec![0.0; richardson_work_len(4, 2)]; let r = solve_fixed_richardson(&RK4, decay, 0.1, 2.7, 9, &mut y, &mut err, &mut w); (r, y, err) };
        { let mut y = vec![1.3, -0.45]; let mut w = vec![0.0; dop853::dop853_work_len(2)]; let r = dop853::dop853_solve(decay, 0.1, 2.7, &mut y, &options(), &mut w); (r, y) };
        { let (mut y, mut yo) = (vec![1.3, -0.45], vec![0.0; 4]); let mut w = vec![0.0; dop853::dop853_work_len(2)]; let r = dop853::dop853_solve_dense(decay, 0.1, &mut y, &[0.5, 2.0], &mut yo, &options(), &mut w); (r, y, yo) };
        { let mut y = vec![1.3, -0.45]; let mut w = vec![0.0; dop853::dop853_work_len(3)]; let r = dop853::dop853_solve_event(decay, |_t, y: &[f64]| y[0] - 0.8, 0.1, 2.7, &mut y, &options(), &mut w); (r, y) };
        { let (mut k, mut yn, mut e5, mut e3) = (vec![0.0; 32], [0.0; 2], [0.0; 2], [0.0; 2]); let r = dop853::dop853_step(&mut decay, 0.1, 0.05, &[1.3, -0.45], &mut k, &mut yn, &mut e5, &mut e3); (r, yn, e5, e3) };
        dop853::dop853_error_norm(&[1e-7, -2e-8], &[3e-7, 1e-8], &[1.3, -0.45], &[1.2, -0.41], 1e-9, 1e-6);
        { let (mut k, mut rc) = (vec![0.0; 32], vec![0.0; 14]); let y = [1.3, -0.45]; let mut yn = [0.0; 2]; let mut e = ([0.0; 2], [0.0; 2]);
          let r = dop853::dop853_step(&mut decay, 0.1, 0.05, &y, &mut k, &mut yn, &mut e.0, &mut e.1).and_then(|()| dop853::dop853_dense_prepare(&mut decay, 0.1, 0.05, &y, &yn, &mut k, &mut rc)); (r, rc.clone(), { let mut o = [0.0; 2]; dop853::dop853_dense_eval(0.1, 0.05, &y, &rc, 0.13, &mut o); o }) };
        dae_run(dae::dae_band_work_len(2, 1, 1), |y, yp, w, p| dae::dae_band(residual, dae_jac_band, (1, 1), (0.0, 1.5), (y, yp), &options(), (w, p)));
        stiff(bdf::bdf_work_len(2), |y, w, p| { bdf::bdf_fixed((2, 9), decay, jac, (0.1, 0.05), &[1.3, -0.45, 1.1, -0.4, 0.95, -0.36], y, w, p).map(|()| Stats::default()) });
        Tableau::stages(&DOPRI5);
        Tableau::step_order(&DOPRI5);
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        one_step(&BS23);
        one_step(&DOPRI5);
        one_step(&RKF45);
        one_step(&CASH_KARP);
        one_step(&RK4);
        run_solve(&BS23);
        run_solve(&DOPRI5);
        run_solve(&RKF45);
        run_solve(&CASH_KARP);
        run_fixed(&RK4);
        run_fixed(&HEUN);
        run_fixed(&MIDPOINT);
        run_fixed(&RALSTON);
        run_fixed(&EULER);
        run_fixed(&SSPRK3);
        run_fixed(&RK38);
        Options::<f64>::default().validate();
        Options::<f32>::default().validate();
        { let mut y = [1.3f32, -0.45]; let mut w = vec![0.0f32; work_len(7, 2)];
          let r = solve(&DOPRI5, decay_f32, 0.1, 2.7, &mut y, &Options::default(), &mut w); (r, y) };
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
