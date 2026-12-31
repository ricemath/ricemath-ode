//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_ode::*;
use ricemath_ode::{bdf, dae, dop853, radau5, rosenbrock23};
use std::collections::BTreeMap;
use std::panic::catch_unwind;
use std::sync::{Mutex, PoisonError};

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// The faults found so far in this test: one example for each function and kind of fault.
static FAULTS: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

fn fault(name: &str, kind: &str, text: String) {
    let mut faults = FAULTS.lock().unwrap_or_else(PoisonError::into_inner);
    faults.entry(format!("{name}: {kind}")).or_insert(text);
}

/// Fails the test and names every function that had a fault.
fn finish() {
    let faults = FAULTS.lock().unwrap_or_else(PoisonError::into_inner);
    assert!(faults.is_empty(), "{faults:#?}");
}

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let Ok(result) = catch_unwind(AssertUnwindSafe(call)) else {
        return fault(name, "panic", format!("panic in {name}{a:?}"));
    };
    if let Ok(value) = result {
        if a.iter().any(|x| x.is_nan()) {
            fault(
                name,
                "NaN accepted",
                format!("{name}{a:?}: NaN was accepted"),
            );
        }
        let text = format!("{value:?}");
        if text.contains("NaN") {
            fault(name, "NaN result", format!("{name}{a:?} gave {text}"));
        }
    }
}

/// The same as `run`; NaN is a permitted input of this function and may go through (its documentation says
/// so: the function has no error type and gives no error for a NaN input; a panic is still a fault).
fn run_nan<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    if catch_unwind(AssertUnwindSafe(call)).is_err() {
        fault(name, "panic", format!("panic in {name}{a:?}"));
    }
}

/// A boxed call.
type Job<'a, R, E> = Box<dyn FnOnce() -> Result<R, E> + 'a>;

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    runner: fn(&str, &[f64], Job<'_, R, E>),
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    if call(good).is_err() {
        fault(name, "good input", format!("{name}: the good input fails"));
    }
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    runner(name, &a, Box::new(|| call(a)));
                }
            }
        }
    }
}

fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, |n, a, c| run(n, a, c), call);
}

fn sweep_nan<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, |n, a, c| run_nan(n, a, c), call);
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// The same as `sweeps!` for functions that pass IEEE values on: the matrix functions, `step` and
/// `solve_fixed` specify no finiteness check (the test `f4_d3_2` and `f4_d3_3` in tests/sverif.rs pin this),
/// so NaN may be accepted and may be in the result. A panic is still a fault.
macro_rules! sweeps_nan {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_nan(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A usize that a test case can use for a size argument.
const SIZES: [usize; 5] = [0, 1, 3, usize::MAX / 2, usize::MAX];

fn decay(_t: f64, y: &[f64], dy: &mut [f64]) {
    for (d, v) in dy.iter_mut().zip(y) {
        *d = -2.0 * v;
    }
}

fn factors() -> (Vec<f64>, Vec<usize>) {
    let mut a = vec![0.7, 2.3, -1.1, 3.1, -0.9, 0.4, 1.3, 0.55, 2.9];
    let mut p = vec![0; 3];
    lu_factor(&mut a, 3, &mut p).unwrap();
    (a, p)
}

fn band_factors() -> (Vec<f64>, Vec<usize>) {
    let mut ab = vec![1.7, 2.1, 3.3, 0.9, 1.4, 2.2, 3.1, 1.2, 0.8, 1.9, 2.6, 3.5];
    ab.resize(band_len(4, 1, 1), 1.5);
    let mut p = vec![0; 4];
    band_lu_factor(&mut ab, 4, 1, 1, &mut p).unwrap();
    (ab, p)
}

#[test]
fn control_and_interpolation() {
    // `error_norm` and `hermite` return no `Result`: NaN in, NaN out is their documented rule.
    sweep_nan(
        "error_norm",
        [1e-4, 1.0, 1.1, 1e-6, 1e-3],
        |[e, a, b, at, rt]| Ok::<_, ()>(error_norm(&[e, 0.5 * e], &[a, 1.0], &[b, 1.0], at, rt)),
    );
    sweep_nan(
        "hermite",
        [0.3, 0.9, 1.0, 1.1, 0.5, 0.4, 0.6],
        |[t0, t1, y0, y1, f0, f1, t]| {
            let step = Accepted {
                t0,
                t1,
                y0: &[y0],
                y1: &[y1],
                f0: &[f0],
                f1: &[f1],
            };
            let mut out = [0.0];
            hermite(&step, t, &mut out);
            Ok::<_, ()>(out)
        },
    );
    sweep(
        "initial_step",
        [0.0, 2.0, 1.0, -2.0, 1e-6, 1e-3],
        |[t0, t1, y, f, at, rt]| {
            let mut o = Options::<f64>::default();
            (o.atol, o.rtol) = (at, rt);
            initial_step(&mut decay, t0, t1, &[y], &[f], 2, &o, &mut [0.0; 2])
        },
    );
    finish();
}

#[test]
fn linear_algebra() {
    sweeps_nan! {
        lu_factor(a = 2.0, b = 3.0, c = 4.0) => {
            let mut m = [a, b, c, 1.0];
            lu_factor(&mut m, 2, &mut [0; 2]).map(|()| m)
        };
        lu_solve(a = 2.0, b = 3.0, c = 4.0) => {
            let mut x = [a, b];
            lu_solve(&[2.0, 1.0, 0.0, c], 2, &[0, 1], &mut x).map(|()| x)
        };
        lu_solve_transpose(a = 2.0, b = 3.0, c = 4.0) => {
            let mut x = [a, b];
            lu_solve_transpose(&[2.0, 1.0, 0.0, c], 2, &[0, 1], &mut x).map(|()| x)
        };
        lu_det(a = 2.0, b = 3.0) => lu_det(&[a, 1.0, 0.0, b], 2, &[0, 1]);
        matrix_norm1(a = 2.0, b = 3.0) => matrix_norm1(&[a, 1.0, -1.0, b], 2);
        lu_rcond1(a = 2.0, b = 3.0) => {
            lu_rcond1(&[2.0, 1.0, 0.0, b], 2, &[0, 1], a, &mut [0.0; 4])
        };
        band_lu_factor(a = 2.0, b = 3.0) => {
            let mut ab = vec![a, b, 1.0, 2.0, 1.5, 0.5, 1.2, 2.2, 3.0, 1.0, 2.5, 1.1];
            ab.resize(band_len(4, 1, 1), 1.0);
            band_lu_factor(&mut ab, 4, 1, 1, &mut [0; 4]).map(|()| ab)
        };
        band_lu_solve(a = 2.0, b = 3.0) => {
            let (ab, p) = band_factors();
            let mut x = [a, b, 1.0, 2.0];
            band_lu_solve(&ab, 4, 1, 1, &p, &mut x).map(|()| x)
        };
        band_lu_det(a = 2.0) => {
            let (mut ab, p) = band_factors();
            ab[3] = a;
            band_lu_det(&ab, 4, 1, 1, &p)
        };
    }
    let (a, p) = factors();
    for x in SPECIAL {
        let mut m = a.clone();
        m[4] = x;
        run_nan("lu_det", &[x], || lu_det(&m, 3, &p));
        run_nan("lu_solve", &[x], || {
            lu_solve(&m, 3, &p, &mut [1.0, 2.0, 3.0])
        });
    }
    finish();
}

#[test]
fn drivers() {
    sweeps! {
        validate(rtol = 1e-3, atol = 1e-6, first = 0.0, max_step = 1.0) => {
            let mut o = Options::<f64>::default();
            (o.rtol, o.atol, o.first_step, o.max_step) = (rtol, atol, first, max_step);
            o.validate()
        };
    }
    sweeps_nan! {
        step(t = 0.1, h = 0.2, y = 1.0) => {
            let (mut k, mut yn, mut err) = ([0.0; 7], [0.0], [0.0]);
            step(&DOPRI5, &mut decay, t, h, &[y], &mut k, &mut yn, &mut err).map(|()| (yn, err))
        };
        solve_fixed(t0 = 0.0, t1 = 1.0, y = 1.0) => {
            let mut ys = [y];
            solve_fixed(&RK4, decay, t0, t1, 4, &mut ys, &mut [0.0; 6]).map(|_| ys)
        };
    }
    sweeps! {
        solve(t0 = 0.0, t1 = 1.0, y = 1.0, rtol = 1e-3, atol = 1e-6) => {
            let mut o = Options::<f64>::default();
            (o.rtol, o.atol) = (rtol, atol);
            o.max_steps = 200;
            let mut ys = [y];
            solve(&DOPRI5, decay, t0, t1, &mut ys, &o, &mut [0.0; 9]).map(|_| ys)
        };
    }
    // Sizes: no size makes a panic, and `work_len` and `band_len` saturate.
    for n in SIZES {
        for m in SIZES {
            let name = format!("sizes({n}, {m})");
            assert!(
                catch_unwind(|| (work_len(n, m), band_len(n, m, m))).is_ok(),
                "{name}"
            );
            let mut a = [1.0, 2.0, 3.0, 4.0];
            run("lu_factor", &[], || lu_factor(&mut a, n, &mut [0; 2]));
            run("lu_det", &[], || lu_det(&a, n, &[0, 1]));
            run("matrix_norm1", &[], || matrix_norm1(&a, n));
            run("band_lu_factor", &[], || {
                band_lu_factor(&mut a, n, m, m, &mut [0; 2])
            });
        }
    }
    for steps in [0, 1, u32::MAX] {
        run("solve_fixed", &[], || {
            solve_fixed(
                &RK4,
                decay,
                0.0,
                1e-300,
                steps.min(3),
                &mut [1.0],
                &mut [0.0; 6],
            )
        });
    }
    finish();
}

#[test]
fn empty_lists_and_wrong_lengths() {
    run("lu_factor", &[], || lu_factor::<f64>(&mut [], 0, &mut []));
    run("lu_factor", &[], || lu_factor(&mut [1.0], 2, &mut [0; 2]));
    run("lu_solve", &[], || lu_solve::<f64>(&[], 1, &[], &mut []));
    run("lu_det", &[], || lu_det::<f64>(&[], 1, &[]));
    run("matrix_norm1", &[], || matrix_norm1::<f64>(&[], 1));
    run("lu_rcond1", &[], || {
        lu_rcond1::<f64>(&[], 1, &[], 1.0, &mut [])
    });
    run("band_lu_solve", &[], || {
        band_lu_solve::<f64>(&[], 3, 1, 1, &[], &mut [])
    });
    run("step", &[], || {
        step(
            &RK4,
            &mut decay,
            0.0,
            0.1,
            &[1.0],
            &mut [],
            &mut [],
            &mut [],
        )
    });
    run("step", &[], || {
        step(&RK4, &mut decay, 0.0, 0.1, &[], &mut [], &mut [], &mut [])
    });
    run("solve", &[], || {
        solve(
            &DOPRI5,
            decay,
            0.0,
            1.0,
            &mut [1.0],
            &Options::default(),
            &mut [],
        )
    });
    run("solve_fixed", &[], || {
        solve_fixed(&RK4, decay, 0.0, 1.0, 3, &mut [1.0; 2], &mut [0.0])
    });
    run("initial_step", &[], || {
        initial_step(
            &mut decay,
            0.0,
            1.0,
            &[1.0],
            &[],
            2,
            &Options::default(),
            &mut [],
        )
    });
    run_nan("hermite", &[], || {
        let step = Accepted {
            t0: 0.0,
            t1: 1.0,
            y0: &[],
            y1: &[1.0],
            f0: &[1.0, 2.0],
            f1: &[],
        };
        hermite(&step, 0.5, &mut []);
        hermite(&step, 0.5, &mut [0.0; 3]);
        Ok::<_, ()>(())
    });
    run_nan("error_norm", &[], || {
        Ok::<_, ()>(error_norm(&[1.0, 2.0], &[1.0], &[], 1e-6, 1e-3))
    });
    finish();
}

fn decay2(_t: f64, y: &[f64], dy: &mut [f64]) {
    dy[0] = -1.3 * y[0] + 0.21 * y[1];
    dy[1] = 0.77 * y[0] - 2.9 * y[1];
}

fn jac2(_t: f64, _y: &[f64], j: &mut [f64]) {
    j.copy_from_slice(&[-1.3, 0.21, 0.77, -2.9]);
}

fn jac2_band(_t: f64, _y: &[f64], j: &mut [f64]) {
    j.fill(0.0);
    for (i, c, v) in [(0, 0, -1.3), (0, 1, 0.21), (1, 0, 0.77), (1, 1, -2.9)] {
        j[(2 + i - c) + 4 * c] = v;
    }
}

fn jac2_time(_t: f64, _y: &[f64], j: &mut [f64], jt: &mut [f64]) {
    jac2(0.0, &[], j);
    jt.fill(0.0);
}

fn residual(_t: f64, y: &[f64], yp: &[f64], res: &mut [f64]) {
    res[0] = yp[0] + 1.3 * y[0];
    res[1] = y[1] - 0.5 * y[0];
}

fn dae_jac(_t: f64, _y: &[f64], _yp: &[f64], cj: f64, j: &mut [f64]) {
    j.copy_from_slice(&[1.3 + cj, 0.0, -0.5, 1.0]);
}

fn dae_jac_band(_t: f64, _y: &[f64], _yp: &[f64], cj: f64, j: &mut [f64]) {
    j.fill(0.0);
    for (i, c, v) in [(0, 0, 1.3 + cj), (1, 0, -0.5), (1, 1, 1.0)] {
        j[(2 + i - c) + 4 * c] = v;
    }
}

fn options(rtol: f64, atol: f64) -> Options<f64> {
    let mut o = Options::default();
    (o.rtol, o.atol, o.max_steps) = (rtol, atol, 200);
    o
}

#[test]
fn stiff_solvers() {
    sweeps! {
        bdf(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            bdf::bdf(decay2, jac2, t0, t1, &mut ys, &options(rtol, 1e-8), &mut [0.0; 100], &mut [0; 6]).map(|_| ys)
        };
        bdf_fd(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            bdf::bdf_fd(decay2, t0, t1, &mut ys, &options(rtol, 1e-8), &mut [0.0; 100], &mut [0; 6]).map(|_| ys)
        };
        bdf_band(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            bdf::bdf_band(decay2, jac2_band, (1, 1), (t0, t1), &mut ys, &options(rtol, 1e-8), &mut [0.0; 100], &mut [0; 6]).map(|_| ys)
        };
        bdf_observe(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            bdf::bdf_observe(decay2, jac2, &mut |_, _, _, _| {}, (t0, t1), &mut ys, &options(rtol, 1e-8), &mut [0.0; 100], &mut [0; 6]).map(|_| ys)
        };
        bdf_fixed(t0 = 0.1, h = 0.05, y = 1.3) => {
            let mut ys = [y, -0.45];
            bdf::bdf_fixed((2, 9), decay2, jac2, (t0, h), &[1.3, -0.45, 1.1, -0.4, 0.95, -0.36], &mut ys, &mut [0.0; 100], &mut [0; 6]).map(|()| ys)
        };
        bdf_interp(s = 0.3, d1 = 0.5, d2 = -0.2) => {
            let mut out = [0.0; 2];
            bdf::bdf_interp(s, 2, &[1.0, 2.0, d1, d2, 0.3, 0.1], &mut out).map(|()| out)
        };
        radau5(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            radau5::radau5(decay2, jac2, t0, t1, &mut ys, &options(rtol, 1e-8), &mut [0.0; 200], &mut [0; 6]).map(|_| ys)
        };
        radau5_fd(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            radau5::radau5_fd(decay2, t0, t1, &mut ys, &options(rtol, 1e-8), &mut [0.0; 200], &mut [0; 6]).map(|_| ys)
        };
        radau5_observe(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            radau5::radau5_observe(decay2, jac2, &mut |_, _, _, _| {}, (t0, t1), &mut ys, &options(rtol, 1e-8), &mut [0.0; 200], &mut [0; 6]).map(|_| ys)
        };
        radau5_mass(t0 = 0.1, t1 = 1.5, y = 1.3, m = 1.0) => {
            let mut ys = [y, -0.45];
            radau5::radau5_mass(decay2, jac2, &[m, 0.0, 0.0, 1.0], (t0, t1), &mut ys, &options(1e-4, 1e-8), &mut [0.0; 200], &mut [0; 6]).map(|_| ys)
        };
        radau5_mass_fd(t0 = 0.1, t1 = 1.5, y = 1.3, m = 1.0) => {
            let mut ys = [y, -0.45];
            radau5::radau5_mass_fd(decay2, &[m, 0.0, 0.0, 1.0], (t0, t1), &mut ys, &options(1e-4, 1e-8), &mut [0.0; 200], &mut [0; 6]).map(|_| ys)
        };
        radau5_interp(theta = 0.3, y0 = 1.3, z = 0.2) => {
            let mut out = [0.0; 2];
            radau5::radau5_interp(theta, &[y0, -0.45], &[z, 0.1, 0.3, 0.4, 0.5, 0.6], &mut out).map(|()| out)
        };
        rosenbrock23(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            rosenbrock23::rosenbrock23(decay2, jac2_time, t0, t1, &mut ys, &options(rtol, 1e-8), &mut [0.0; 100], &mut [0; 6]).map(|_| ys)
        };
        rosenbrock23_fd(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            rosenbrock23_fd(decay2, t0, t1, &mut ys, &options(rtol, 1e-8), &mut [0.0; 100], &mut [0; 6]).map(|_| ys)
        };
    }
    sweeps_nan! {
        rosenbrock23_step(t = 0.1, h = 0.05, y = 1.3) => {
            let mut out = [0.0; 4];
            rosenbrock23_step(&mut decay2, &mut jac2_time, t, h, &[y, -0.45], &mut out, &mut [0.0; 30], &mut [0; 6]).map(|()| out)
        };
        fd_jacobian(t = 0.1, y = 1.3, f0 = -1.7) => {
            let (mut jy, mut jt) = ([0.0; 4], [0.0; 2]);
            fd_jacobian(&mut decay2, t, &[y, -0.45], &[f0, 0.5], &mut jy, &mut jt, &mut [0.0; 10]).map(|()| (jy, jt))
        };
    }
}

#[test]
fn dae_solvers() {
    sweeps! {
        dae(t1 = 1.5, y = 1.3, yp = -1.69, rtol = 1e-4) => {
            let (mut ys, mut yps) = ([y, 0.65], [yp, -0.845]);
            dae::dae(residual, dae_jac, (0.0, t1), &mut ys, &mut yps, &options(rtol, 1e-8), &mut [0.0; 100], &mut [0; 6]).map(|_| ys)
        };
        dae_fd(t1 = 1.5, y = 1.3, yp = -1.69, rtol = 1e-4) => {
            let (mut ys, mut yps) = ([y, 0.65], [yp, -0.845]);
            dae::dae_fd(residual, (0.0, t1), (&mut ys, &mut yps), &options(rtol, 1e-8), (&mut [0.0; 100], &mut [0; 6])).map(|_| ys)
        };
        dae_observe(t1 = 1.5, y = 1.3, yp = -1.69, rtol = 1e-4) => {
            let (mut ys, mut yps) = ([y, 0.65], [yp, -0.845]);
            dae::dae_observe(residual, dae_jac, &mut |_, _, _, _| {}, (0.0, t1), (&mut ys, &mut yps), &options(rtol, 1e-8), (&mut [0.0; 100], &mut [0; 6])).map(|_| ys)
        };
        dae_differential(t1 = 1.5, y = 1.3, yp = -1.69, rtol = 1e-4) => {
            let (mut ys, mut yps) = ([y, 0.65], [yp, -0.845]);
            dae::dae_differential(residual, dae_jac, &[true, false], (0.0, t1), (&mut ys, &mut yps), &options(rtol, 1e-8), (&mut [0.0; 100], &mut [0; 6])).map(|_| ys)
        };
        dae_band(t1 = 1.5, y = 1.3, yp = -1.69, rtol = 1e-4) => {
            let (mut ys, mut yps) = ([y, 0.65], [yp, -0.845]);
            dae::dae_band(residual, dae_jac_band, (1, 1), (0.0, t1), (&mut ys, &mut yps), &options(rtol, 1e-8), (&mut [0.0; 100], &mut [0; 6])).map(|_| ys)
        };
        dae_consistent_start(t0 = 0.0, y = 1.3, yp = -1.69, rtol = 1e-4) => {
            let (mut ys, mut yps) = ([y, 0.65], [yp, -0.845]);
            dae::dae_consistent_start(residual, dae_jac, t0, (&mut ys, &mut yps), &[true, false], &options(rtol, 1e-8), (&mut [0.0; 100], &mut [0; 6])).map(|_| ys)
        };
        dae_consistent_start_fd(t0 = 0.0, y = 1.3, yp = -1.69, rtol = 1e-4) => {
            let (mut ys, mut yps) = ([y, 0.65], [yp, -0.845]);
            dae::dae_consistent_start_fd(residual, t0, (&mut ys, &mut yps), &[true, false], &options(rtol, 1e-8), (&mut [0.0; 100], &mut [0; 6])).map(|_| ys)
        };
    }
}

#[test]
fn explicit_drivers() {
    let rk = |tableau_work: usize| vec![0.0; tableau_work];
    sweeps! {
        solve_with(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            solve_with(&DOPRI5, decay2, t0, t1, &mut ys, &options(rtol, 1e-8), &mut rk(40), |_: &Accepted<'_, f64>| true).map(|_| ys)
        };
        solve_dense(t0 = 0.1, t_out = 0.5, y = 1.3, rtol = 1e-4) => {
            let (mut ys, mut yo) = ([y, -0.45], [0.0; 4]);
            solve_dense(&DOPRI5, decay2, t0, &mut ys, &[t_out, 2.0], &mut yo, &options(rtol, 1e-8), &mut rk(60)).map(|_| yo)
        };
        solve_integral(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let (mut ys, mut integral) = ([y, -0.45], [0.0; 2]);
            solve_integral(&DOPRI5, decay2, t0, t1, &mut ys, &mut integral, &options(rtol, 1e-8), &mut rk(60)).map(|_| integral)
        };
        solve_event(t0 = 0.1, t1 = 1.5, y = 1.3) => {
            let mut ys = [y, -0.45];
            solve_event(&DOPRI5, decay2, |_t, y: &[f64]| y[0] - 0.8, t0, t1, &mut ys, &options(1e-4, 1e-8), &mut rk(60)).map(|e| (e.found, e.t, ys))
        };
        solve_event_dir(t0 = 0.1, t1 = 1.5, y = 1.3) => {
            let mut ys = [y, -0.45];
            let o = options(1e-4, 1e-8);
            let options = EventOptions::new(&o).with_direction(-1);
            solve_event_dir(&DOPRI5, decay2, |_t, y: &[f64]| y[0] - 0.8, t0, t1, &mut ys, &options, &mut rk(60)).map(|e| (e.found, e.t, ys))
        };
        dop853_solve(t0 = 0.1, t1 = 1.5, y = 1.3, rtol = 1e-4) => {
            let mut ys = [y, -0.45];
            dop853::dop853_solve(decay2, t0, t1, &mut ys, &options(rtol, 1e-8), &mut rk(100)).map(|_| ys)
        };
        dop853_solve_dense(t0 = 0.1, t_out = 0.5, y = 1.3, rtol = 1e-4) => {
            let (mut ys, mut yo) = ([y, -0.45], [0.0; 4]);
            dop853::dop853_solve_dense(decay2, t0, &mut ys, &[t_out, 2.0], &mut yo, &options(rtol, 1e-8), &mut rk(100)).map(|_| yo)
        };
        dop853_solve_event(t0 = 0.1, t1 = 1.5, y = 1.3) => {
            let mut ys = [y, -0.45];
            dop853::dop853_solve_event(decay2, |_t, y: &[f64]| y[0] - 0.8, t0, t1, &mut ys, &options(1e-4, 1e-8), &mut rk(100)).map(|e| (e.found, e.t, ys))
        };
    }
    sweeps_nan! {
        solve_fixed_richardson(t0 = 0.1, t1 = 1.5, y = 1.3) => {
            let (mut ys, mut err) = ([y, -0.45], [0.0; 2]);
            solve_fixed_richardson(&RK4, decay2, t0, t1, 5, &mut ys, &mut err, &mut rk(60)).map(|_| (ys, err))
        };
        dop853_step(t = 0.1, h = 0.05, y = 1.3) => {
            let (mut k, mut yn, mut e5, mut e3) = (rk(40), [0.0; 2], [0.0; 2], [0.0; 2]);
            dop853::dop853_step(&mut decay2, t, h, &[y, -0.45], &mut k, &mut yn, &mut e5, &mut e3).map(|()| (yn, e5, e3))
        };
        dop853_dense_prepare(t = 0.1, h = 0.05, y = 1.3) => {
            let (mut k, mut rc) = (rk(40), [0.0; 14]);
            dop853::dop853_dense_prepare(&mut decay2, t, h, &[y, -0.45], &[1.2, -0.4], &mut k, &mut rc).map(|()| rc)
        };
        dop853_dense_eval(t = 0.1, h = 0.05, x = 0.12) => {
            let mut out = [0.0; 2];
            dop853::dop853_dense_eval(t, h, &[1.3, -0.45], &[0.1; 14], x, &mut out);
            Ok::<_, ()>(out)
        };
        dop853_error_norm(e = 1e-7, y = 1.3, atol = 1e-9, rtol = 1e-6) => {
            Ok::<_, ()>(dop853::dop853_error_norm(&[e, e], &[e, 0.0], &[y, 1.0], &[y, 1.0], atol, rtol))
        };
    }
    finish();
}

#[test]
fn sizes_of_the_work_slices() {
    for n in SIZES {
        for k in SIZES {
            let all = catch_unwind(|| {
                (
                    richardson_work_len(n, k),
                    bdf::bdf_work_len(n),
                    bdf::bdf_fd_work_len(n),
                    bdf::bdf_band_work_len(n, k, k),
                    radau5::radau5_work_len(n),
                    radau5::radau5_fd_work_len(n),
                    rosenbrock23_work_len(n),
                    rosenbrock23_fd_work_len(n),
                    dae::dae_work_len(n),
                    dae::dae_fd_work_len(n),
                    dae::dae_band_work_len(n, k, k),
                    dae::dae_consistent_start_work_len(n),
                    dae::dae_consistent_start_fd_work_len(n),
                    dop853::dop853_work_len(n),
                )
            });
            assert!(all.is_ok(), "a work length panics for ({n}, {k})");
        }
    }
    run("radau5_tableau", &[], || {
        Ok::<_, ()>(radau5::radau5_tableau::<f64>())
    });
    run("Tableau", &[], || {
        Ok::<_, ()>((DOPRI5.stages(), DOPRI5.step_order()))
    });
    finish();
}

// The names of the C header that have no plain Rust function; the C tests check them:
// not here: default_options: the C form of `Options::default`, with no number as argument
// not here: validate_options: the C form of `Options::validate`, swept above as `validate`
// not here: error_kind: reads the variant of an `Error`; it has no number as argument
// not here: error_kind_name: gives a text for an `Error` variant; it has no number as argument
// not here: batch_kernel: gives a text and takes no argument
// not here: method_stages: the C form of `Tableau::stages`, which has no argument
// not here: version: gives a text and has no argument
