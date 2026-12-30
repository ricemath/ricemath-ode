//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_ode::*;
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
            fault(name, "NaN accepted", format!("{name}{a:?}: NaN was accepted"));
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

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    runner: fn(&str, &[f64], Box<dyn FnOnce() -> Result<R, E> + '_>),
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
    sweep_nan("error_norm", [1e-4, 1.0, 1.1, 1e-6, 1e-3], |[e, a, b, at, rt]| {
        Ok::<_, ()>(error_norm(&[e, 0.5 * e], &[a, 1.0], &[b, 1.0], at, rt))
    });
    sweep_nan("hermite", [0.3, 0.9, 1.0, 1.1, 0.5, 0.4, 0.6], |[t0, t1, y0, y1, f0, f1, t]| {
        let step = Accepted { t0, t1, y0: &[y0], y1: &[y1], f0: &[f0], f1: &[f1] };
        let mut out = [0.0];
        hermite(&step, t, &mut out);
        Ok::<_, ()>(out)
    });
    sweep("initial_step", [0.0, 2.0, 1.0, -2.0, 1e-6, 1e-3], |[t0, t1, y, f, at, rt]| {
        let mut o = Options::<f64>::default();
        (o.atol, o.rtol) = (at, rt);
        initial_step(&mut decay, t0, t1, &[y], &[f], 2, &o, &mut [0.0; 2])
    });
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
        run_nan("lu_solve", &[x], || lu_solve(&m, 3, &p, &mut [1.0, 2.0, 3.0]));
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
            assert!(catch_unwind(|| (work_len(n, m), band_len(n, m, m))).is_ok(), "{name}");
            let mut a = [1.0, 2.0, 3.0, 4.0];
            run("lu_factor", &[], || lu_factor(&mut a, n, &mut [0; 2]));
            run("lu_det", &[], || lu_det(&a, n, &[0, 1]));
            run("matrix_norm1", &[], || matrix_norm1(&a, n));
            run("band_lu_factor", &[], || band_lu_factor(&mut a, n, m, m, &mut [0; 2]));
        }
    }
    for steps in [0, 1, u32::MAX] {
        run("solve_fixed", &[], || solve_fixed(&RK4, decay, 0.0, 1e-300, steps.min(3), &mut [1.0], &mut [0.0; 6]));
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
    run("lu_rcond1", &[], || lu_rcond1::<f64>(&[], 1, &[], 1.0, &mut []));
    run("band_lu_solve", &[], || band_lu_solve::<f64>(&[], 3, 1, 1, &[], &mut []));
    run("step", &[], || step(&RK4, &mut decay, 0.0, 0.1, &[1.0], &mut [], &mut [], &mut []));
    run("step", &[], || step(&RK4, &mut decay, 0.0, 0.1, &[], &mut [], &mut [], &mut []));
    run("solve", &[], || solve(&DOPRI5, decay, 0.0, 1.0, &mut [1.0], &Options::default(), &mut []));
    run("solve_fixed", &[], || solve_fixed(&RK4, decay, 0.0, 1.0, 3, &mut [1.0; 2], &mut [0.0]));
    run("initial_step", &[], || initial_step(&mut decay, 0.0, 1.0, &[1.0], &[], 2, &Options::default(), &mut []));
    run_nan("hermite", &[], || {
        let step = Accepted { t0: 0.0, t1: 1.0, y0: &[], y1: &[1.0], f0: &[1.0, 2.0], f1: &[] };
        hermite(&step, 0.5, &mut []);
        hermite(&step, 0.5, &mut [0.0; 3]);
        Ok::<_, ()>(())
    });
    run_nan("error_norm", &[], || Ok::<_, ()>(error_norm(&[1.0, 2.0], &[1.0], &[], 1e-6, 1e-3)));
    finish();
}
